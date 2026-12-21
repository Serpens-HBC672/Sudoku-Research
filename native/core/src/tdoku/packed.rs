//! Packed standard-Sudoku triads, following Tom Dillon's BSD-2-Clause Tdoku
//! (license and pinned source in the parent module). A 4×4 box contains nine
//! candidate masks, three negative minirow and three negative minicol masks.
//! All bit patterns in the vector types are valid; lane conversions below are
//! value conversions, not unaligned pointer dereferences.
use super::{Check, Error, Grid, Solutions, MAX_SEARCH_NODES};
use core::arch::x86_64::*;
use core::mem::transmute;
type V = __m256i;
type H = __m128i;

#[inline(always)]
const fn v(a: [u16; 16]) -> V {
    unsafe { transmute(a) }
}
#[inline(always)]
const fn h(a: [u16; 8]) -> H {
    unsafe { transmute(a) }
}
const fn idx(i: u16) -> u16 {
    if i == 99 {
        0xffff
    } else {
        (2 * i) | ((2 * i + 1) << 8)
    }
}
const fn sh(a: [u16; 16]) -> V {
    let mut r = [0; 16];
    let mut i = 0;
    while i < 16 {
        r[i] = idx(a[i]);
        i += 1;
    }
    v(r)
}
const fn sh8(a: [u16; 8]) -> H {
    let mut r = [0; 8];
    let mut i = 0;
    while i < 8 {
        r[i] = idx(a[i]);
        i += 1;
    }
    h(r)
}
const PERM: [[usize; 3]; 6] = [
    [0, 1, 2],
    [1, 2, 0],
    [2, 0, 1],
    [2, 1, 0],
    [0, 2, 1],
    [1, 0, 2],
];
const fn shift(peer: usize, k: usize) -> H {
    let mut a = [99; 8];
    let mut i = 0;
    while i < 6 {
        a[i] = (4 + (PERM[i][peer] + k) % 3) as u16;
        i += 1;
    }
    sh8(a)
}
const fn paired_shifts() -> [[V; 9]; 3] {
    let mut t = [[v([0; 16]); 9]; 3];
    let mut k = 0;
    while k < 3 {
        let mut i = 0;
        while i < 9 {
            let a = shift(i % 3, k);
            let b = shift(i / 3, k);
            t[k][i] = unsafe { transmute::<[H; 2], V>([a, b]) };
            i += 1;
        }
        k += 1;
    }
    t
}
const SHIFT: [[V; 9]; 3] = paired_shifts();
const TC0: V = sh([0, 1, 2, 99, 2, 0, 1, 99, 1, 2, 0, 99, 99, 99, 99, 99]);
const TC1: V = sh([4, 5, 3, 99, 5, 3, 4, 99, 3, 4, 5, 99, 99, 99, 99, 99]);
const MIN: V = v([1, 1, 1, 6, 1, 1, 1, 6, 1, 1, 1, 6, 6, 6, 6, 0]);
const CELLS: V = v([
    511, 511, 511, 0, 511, 511, 511, 0, 511, 511, 511, 0, 0, 0, 0, 0,
]);
const ROW: V = sh([1, 2, 3, 0, 5, 6, 7, 4, 1, 2, 3, 0, 5, 6, 7, 4]);
const LR: V = sh([1, 2, 0, 3, 5, 6, 4, 7, 1, 2, 0, 3, 4, 5, 6, 7]);
const RR: V = sh([2, 0, 1, 3, 6, 4, 5, 7, 2, 0, 1, 3, 4, 5, 6, 7]);
const HTR: V = sh([99, 99, 99, 99, 3, 7, 99, 99, 99, 99, 99, 99, 99, 99, 3, 99]);
const fn restore_box(vertical: bool, k: u16) -> V {
    let mut a = [99; 16];
    let mut n = 0;
    while n < 16 {
        let i = n / 4;
        let j = n % 4;
        let (row, col) = if vertical { (j, i) } else { (i, j) };
        a[n] = if row == 3 {
            3
        } else if col == 3 {
            (row as u16 + k) % 3
        } else {
            row as u16
        };
        n += 1;
    }
    sh(a)
}
const fn given_boxes() -> [[V; 16]; 9] {
    let mut t = [[v([0; 16]); 16]; 9];
    let mut d = 0;
    while d < 9 {
        let mut c = 0;
        while c < 16 {
            let mut a = [0; 16];
            let mut j = 0;
            while j < 15 {
                a[j] = if j == c {
                    511 ^ (1 << d)
                } else if (j / 4 < 3 && j % 4 < 3) || j / 4 == c / 4 || j % 4 == c % 4 {
                    1 << d
                } else {
                    0
                };
                j += 1;
            }
            t[d][c] = v(a);
            c += 1;
        }
        d += 1;
    }
    t
}
const GIVENS: [[V; 16]; 9] = given_boxes();
const fn given_bands() -> [[H; 3]; 3] {
    let mut t = [[h([0; 8]); 3]; 3];
    let mut p = 0;
    while p < 3 {
        let mut l = 0;
        while l < 3 {
            let mut a = [0; 8];
            let mut n = 0;
            while n < 6 {
                if PERM[n][p] != l {
                    a[n] = 511;
                }
                n += 1;
            }
            t[p][l] = h(a);
            l += 1;
        }
        p += 1;
    }
    t
}
const BANS: [[H; 3]; 3] = given_bands();

#[derive(Clone, Copy)]
struct Band {
    live: H,
    ban: H,
}
#[derive(Clone, Copy)]
struct State {
    bands: [Band; 6],
    boxes: [V; 9],
}
const BAND: Band = Band {
    live: h([511, 511, 511, 511, 511, 511, 0, 0]),
    ban: h([0; 8]),
};

#[target_feature(enable = "avx2,popcnt")]
fn pop9(x: V) -> V {
    let lookup = _mm256_broadcastsi128_si256(unsafe {
        transmute::<[u8; 16], H>([0, 1, 1, 2, 1, 2, 2, 3, 1, 2, 2, 3, 2, 3, 3, 4])
    });
    let a = _mm256_shuffle_epi8(lookup, _mm256_and_si256(x, _mm256_set1_epi16(15)));
    let b = _mm256_shuffle_epi8(lookup, _mm256_srli_epi16::<4>(x));
    _mm256_add_epi16(_mm256_add_epi16(a, b), _mm256_srli_epi16::<8>(x))
}
#[target_feature(enable = "avx2,popcnt")]
fn triads(x: H) -> V {
    let xx = _mm256_broadcastsi128_si256(x);
    _mm256_or_si256(_mm256_shuffle_epi8(xx, TC0), _mm256_shuffle_epi8(xx, TC1))
}
#[target_feature(enable = "avx2,popcnt")]
fn margins(x: V) -> V {
    let y = _mm256_shuffle_epi8(x, HTR);
    let horizontal = _mm_or_si128(_mm256_castsi256_si128(y), _mm256_extracti128_si256::<1>(y));
    _mm256_inserti128_si256::<0>(x, horizontal)
}
#[target_feature(enable = "avx2,popcnt")]
fn counts_ones(c: V, r: V, s: V, t: V) -> V {
    // A candidate in c is unique in this row/column exactly if none of
    // the three rotated peers contains it.
    _mm256_andnot_si256(_mm256_or_si256(r, _mm256_or_si256(s, t)), c)
}
#[target_feature(enable = "avx2,popcnt")]
fn restrict<const VERTICAL: bool>(st: &mut State, box_id: usize, keep: V) -> bool {
    let mut x = st.boxes[box_id];
    if _mm256_testc_si256(keep, x) != 0 {
        return true;
    }
    let (i, j) = (box_id / 3, box_id % 3);
    let mut ban = _mm256_andnot_si256(keep, x);
    loop {
        x = _mm256_andnot_si256(ban, x);
        let n = pop9(x);
        let missing = _mm256_cmpgt_epi16(MIN, n);
        if _mm256_movemask_epi8(missing) != 0 {
            return false;
        }
        let r1 = _mm256_shuffle_epi8(x, ROW);
        let r2 = _mm256_shuffle_epi32::<0xb1>(x);
        let r3 = _mm256_shuffle_epi8(r2, ROW);
        let c1 = _mm256_permute4x64_epi64::<0x39>(x);
        let c2 = _mm256_permute4x64_epi64::<0x4e>(x);
        let c3 = _mm256_permute4x64_epi64::<0x93>(x);
        let asserted = _mm256_or_si256(
            _mm256_and_si256(x, _mm256_cmpeq_epi16(n, MIN)),
            _mm256_or_si256(counts_ones(x, r1, r2, r3), counts_ones(x, c1, c2, c3)),
        );
        let pos = _mm256_and_si256(asserted, CELLS);
        let mut rows = _mm256_or_si256(pos, _mm256_shuffle_epi8(pos, ROW));
        rows = _mm256_or_si256(rows, _mm256_shuffle_epi32::<0xb1>(rows));
        let mut cols = _mm256_or_si256(pos, _mm256_permute4x64_epi64::<0x39>(pos));
        cols = _mm256_or_si256(cols, _mm256_permute4x64_epi64::<0x4e>(cols));
        let elim = _mm256_or_si256(
            _mm256_or_si256(cols, _mm256_shuffle_epi8(cols, LR)),
            _mm256_or_si256(
                _mm256_shuffle_epi8(cols, RR),
                _mm256_or_si256(rows, _mm256_cmpgt_epi16(pos, _mm256_setzero_si256())),
            ),
        );
        ban = _mm256_xor_si256(elim, pos);
        let aa = margins(asserted);
        let pp = margins(elim);
        let out = _mm256_or_si256(
            _mm256_shuffle_epi8(aa, SHIFT[0][box_id]),
            _mm256_or_si256(
                _mm256_shuffle_epi8(pp, SHIFT[1][box_id]),
                _mm256_shuffle_epi8(pp, SHIFT[2][box_id]),
            ),
        );
        st.bands[i].ban = _mm_or_si128(st.bands[i].ban, _mm256_castsi256_si128(out));
        st.bands[j + 3].ban = _mm_or_si128(st.bands[j + 3].ban, _mm256_extracti128_si256::<1>(out));
        if _mm256_testz_si256(ban, x) != 0 {
            break;
        }
    }
    st.boxes[box_id] = x;
    if VERTICAL {
        band::<false>(st, i, j) && band::<true>(st, j, i)
    } else {
        band::<true>(st, j, i) && band::<false>(st, i, j)
    }
}
#[target_feature(enable = "avx2,popcnt")]
fn band<const VERTICAL: bool>(st: &mut State, idx: usize, from: usize) -> bool {
    let band = &mut st.bands[idx + if VERTICAL { 3 } else { 0 }];
    if _mm_testz_si128(band.live, band.ban) != 0 {
        return true;
    }
    let mut live = _mm_andnot_si128(band.ban, band.live);
    let t = triads(live);
    let hit = _mm256_and_si256(t, _mm256_cmpeq_epi16(pop9(t), _mm256_set1_epi16(3)));
    let lo = _mm256_castsi256_si128(hit);
    let hi = _mm256_extracti128_si256::<1>(hit);
    let x = _mm_shuffle_epi32::<0x4e>(lo);
    let z = _mm_shuffle_epi32::<0x4e>(hi);
    let off = _mm_or_si128(
        _mm_or_si128(
            _mm_shuffle_epi8(x, shift(0, 1)),
            _mm_shuffle_epi8(x, shift(0, 2)),
        ),
        _mm_or_si128(
            _mm_or_si128(
                _mm_shuffle_epi8(lo, shift(1, 1)),
                _mm_shuffle_epi8(lo, shift(1, 2)),
            ),
            _mm_or_si128(
                _mm_shuffle_epi8(z, shift(2, 1)),
                _mm_shuffle_epi8(z, shift(2, 2)),
            ),
        ),
    );
    live = _mm_andnot_si128(off, live);
    band.live = live;
    let t = triads(live);
    let lo = _mm256_castsi256_si128(t);
    let peers = [
        lo,
        _mm_shuffle_epi32::<0x4e>(lo),
        _mm256_extracti128_si256::<1>(t),
    ];
    for p in [(from + 1) % 3, (from + 2) % 3, from] {
        let a = _mm_or_si128(peers[p], h([0, 0, 0, 511, 0, 0, 0, 0]));
        let w = _mm256_broadcastsi128_si256(a);
        let keep = _mm256_or_si256(
            _mm256_shuffle_epi8(w, restore_box(VERTICAL, 1)),
            _mm256_shuffle_epi8(w, restore_box(VERTICAL, 2)),
        );
        if !restrict::<VERTICAL>(st, if VERTICAL { p * 3 + idx } else { idx * 3 + p }, keep) {
            return false;
        }
    }
    true
}

#[target_feature(enable = "avx2,popcnt")]
fn visit(st: &mut State, solutions: &mut Solutions, budget: &mut usize) -> Result<(), Error> {
    let mut scores = [65535u16; 8];
    for (score, b) in scores.iter_mut().zip(st.bands.iter()) {
        let a: [u64; 2] = unsafe { transmute(b.live) };
        *score = ((a[0].count_ones() + a[1].count_ones()) as u16).wrapping_sub(10);
    }
    let best = _mm_cvtsi128_si32(_mm_minpos_epu16(h(scores))) as u32;
    if best as u16 > 44 {
        let mut grid = [0; 81];
        for (idx, b) in st.boxes.iter().enumerate() {
            let cells: [u16; 16] = unsafe { transmute(*b) };
            for r in 0..3 {
                for c in 0..3 {
                    let x = cells[4 * r + c];
                    debug_assert!(x.is_power_of_two());
                    grid[(idx / 3 * 3 + r) * 9 + idx % 3 * 3 + c] = 1 + x.trailing_zeros() as u8;
                }
            }
        }
        solutions.record(Grid(grid));
        return Ok(());
    }
    let bi = (best >> 16) as usize;
    let cfg = st.bands[bi].live;
    let a: [u16; 8] = unsafe { transmute(cfg) };
    let (mut one, mut two, mut three, mut four) = (0u16, 0u16, 0u16, 0u16);
    for &x in &a[..6] {
        four |= three & x;
        three |= two & x;
        two |= one & x;
        one |= x;
    }
    let select = if two & !three != 0 {
        two & !three
    } else if three & !four != 0 {
        three & !four
    } else {
        four
    };
    let digit = select & select.wrapping_neg();
    let masks = _mm_and_si128(cfg, _mm_set1_epi16(digit as i16));
    let mut m: [u64; 2] = unsafe { transmute(masks) };
    let word = usize::from(m[0] == 0);
    m[word] &= m[word] - 1;
    let others: H = unsafe { transmute(m) };
    let mut assigned = *st;
    assigned.bands[bi].ban = _mm_or_si128(assigned.bands[bi].ban, others);
    let i = bi % 3;
    *budget = budget.checked_sub(1).ok_or(Error::SearchLimit)?;
    if if bi < 3 {
        band::<false>(&mut assigned, i, 0)
    } else {
        band::<true>(&mut assigned, i, 0)
    } {
        visit(&mut assigned, solutions, budget)?;
        if solutions.is_multiple() {
            return Ok(());
        }
    }
    *budget = budget.checked_sub(1).ok_or(Error::SearchLimit)?;
    st.bands[bi].ban = _mm_or_si128(st.bands[bi].ban, _mm_xor_si128(masks, others));
    if if bi < 3 {
        band::<false>(st, i, 0)
    } else {
        band::<true>(st, i, 0)
    } {
        visit(st, solutions, budget)?
    }
    Ok(())
}

#[target_feature(enable = "avx2,popcnt")]
pub(super) fn inspect(grid: &Grid) -> Result<(Check, Vec<usize>), Error> {
    inspect_with_budget(grid, MAX_SEARCH_NODES)
}
#[target_feature(enable = "avx2,popcnt")]
fn inspect_with_budget(grid: &Grid, mut budget: usize) -> Result<(Check, Vec<usize>), Error> {
    let mut st = State {
        bands: [BAND; 6],
        boxes: [v([511; 16]); 9],
    };
    let mut used = [[0u16; 9]; 3];
    for (pos, &digit) in grid.0.iter().enumerate() {
        if digit == 0 {
            continue;
        }
        let row = pos / 9;
        let col = pos % 9;
        let (i, j) = (row / 3, col / 3);
        let b = i * 3 + j;
        let mask = 1u16 << (digit - 1);
        if (used[0][row] | used[1][col] | used[2][b]) & mask != 0 {
            return Err(Error::Conflict);
        }
        used[0][row] |= mask;
        used[1][col] |= mask;
        used[2][b] |= mask;
        st.boxes[b] = _mm256_andnot_si256(
            GIVENS[(digit - 1) as usize][row % 3 * 4 + col % 3],
            st.boxes[b],
        );
        let d = _mm_set1_epi16(mask as i16);
        st.bands[i].ban = _mm_or_si128(st.bands[i].ban, _mm_and_si128(d, BANS[j][row % 3]));
        st.bands[3 + j].ban = _mm_or_si128(st.bands[3 + j].ban, _mm_and_si128(d, BANS[i][col % 3]));
    }
    let mut found = Solutions::new();
    budget = budget.checked_sub(1).ok_or(Error::SearchLimit)?;
    if band::<false>(&mut st, 0, 1)
        && band::<true>(&mut st, 0, 1)
        && band::<false>(&mut st, 1, 2)
        && band::<true>(&mut st, 1, 2)
        && band::<false>(&mut st, 2, 0)
        && band::<true>(&mut st, 2, 0)
    {
        visit(&mut st, &mut found, &mut budget)?;
    }
    Ok(found.finish())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn search_budget_is_not_an_unsatisfiable_result() {
        if is_x86_feature_detected!("avx2") && is_x86_feature_detected!("popcnt") {
            for limit in [0, 1] {
                assert_eq!(
                    unsafe { inspect_with_budget(&Grid::EMPTY, limit) },
                    Err(Error::SearchLimit)
                );
            }
        }
    }
}
