//! Search irregular multi-sector locked sets as two or three independently
//! selected house slices. Only the shared rank-zero cover certifies an action.
use super::{
    large_patterns::{locked_cells, positions},
    *,
};
use std::collections::BTreeSet;

const SLICES_PER_HOUSE: usize = 12;
const MAX_PROOFS_PER_HOUSE: usize = 96;

#[derive(Clone, Copy)]
struct Slice {
    cells: u128,
    digits: u16,
}

fn cross(a: Slice, b: Slice) -> bool {
    a.cells & b.cells == 0 && a.digits & b.digits != 0
}

fn nonrectangular(s: u128, empty: u128) -> bool {
    let spans = |houses: &[u128]| {
        houses
            .iter()
            .copied()
            .filter(|&h| h & s != 0)
            .fold(0, |u, h| u | h)
    };
    spans(&HOUSE[..9]) & spans(&HOUSE[9..18]) & empty != s
        && HOUSE[..9].iter().filter(|&&h| s & h != 0).count() >= 2
        && HOUSE[9..18].iter().filter(|&&h| s & h != 0).count() >= 2
        && HOUSE[18..].iter().filter(|&&h| s & h != 0).count() >= 2
}

pub(in crate::techniques) fn find(b: &Board) -> Option<Deduction> {
    let p = positions(b);
    let empty = p.iter().fold(0, |a, &s| a | s);
    let eligible = (0..81)
        .filter(|&i| (2..=5).contains(&b.masks[i].count_ones()))
        .fold(0, |s, i| s | at(i));
    let slices: [Vec<Slice>; 27] = HOUSE.map(|h| {
        let mut lanes: Vec<_> = subsets(h & eligible)
            .filter_map(|cells| {
                let n = cells.count_ones();
                if !(2..=5).contains(&n) {
                    return None;
                }
                let digits = union(b, cells);
                (n + 1..=n + 2)
                    .contains(&digits.count_ones())
                    .then_some(Slice { cells, digits })
            })
            .collect();
        lanes.sort_unstable_by_key(|s| {
            let n = s.cells.count_ones();
            (s.digits.count_ones().saturating_sub(n), 5 - n, s.cells)
        });
        lanes.truncate(SLICES_PER_HOUSE);
        lanes
    });
    // Prefer two slices. In the three-slice pass, the middle slice
    // may touch either end; no particular band/stack shape is assumed.
    for width in [2, 3] {
        let mut seen = BTreeSet::new();
        for first in 0..26 {
            let mut budget = MAX_PROOFS_PER_HOUSE;
            let mut prove = |cells: u128, budget: &mut usize| {
                if !(6..=14).contains(&cells.count_ones())
                    || !nonrectangular(cells, empty)
                    || !seen.insert(cells)
                {
                    return None;
                }
                *budget -= 1;
                locked_cells(b, &p, cells, (1 << 27) - 1, "mslsIrregular")
            };
            'scan: for &a in &slices[first] {
                for second in first + 1..27 {
                    for &c in &slices[second] {
                        if a.cells & c.cells != 0 {
                            continue;
                        }
                        let cells = a.cells | c.cells;
                        if width == 2 {
                            if cross(a, c) {
                                if let Some(s) = prove(cells, &mut budget) {
                                    return Some(s);
                                }
                            }
                            if budget == 0 {
                                break 'scan;
                            }
                        } else {
                            for middle in &slices[second + 1..] {
                                for &m in middle {
                                    let links = [cross(a, c), cross(a, m), cross(c, m)]
                                        .into_iter()
                                        .filter(|&linked| linked)
                                        .count();
                                    if cells & m.cells != 0 || links < 2 {
                                        continue;
                                    }
                                    if let Some(s) = prove(cells | m.cells, &mut budget) {
                                        return Some(s);
                                    }
                                    if budget == 0 {
                                        break 'scan;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn solved(i: usize) -> u8 {
        ((i / 9 * 3 + i / 27 + i % 9) % 9 + 1) as u8
    }

    #[test]
    fn uneven_slices_saturate_rows_and_boxes_in_both_orientations() {
        for transpose in [false, true] {
            let at_original = |i| if transpose { i % 9 * 9 + i / 9 } else { i };
            let mut b = Board::new(Grid::EMPTY);
            let a = bit(1) | bit(2);
            let c = bit(7) | bit(8);
            let four = bit(4);
            let five = bit(5);
            let selected = [
                (0, a | five),
                (1, a | five),
                (3, a | four),
                (10, c | five),
                (12, c | four),
                (13, c | four),
            ];
            for (i, m) in selected {
                b.masks[at_original(i)] = m;
            }
            let answer = |i| solved(at_original(i));
            for i in 0..81 {
                assert_ne!(b.masks[i] & bit(answer(i)), 0);
            }
            let result = find(&b).expect("two uneven three-cell sectors");
            assert_eq!(result.kind, Some("mslsIrregular"));
            assert!(result.eliminations.contains(&Fact {
                cell: at_original(8),
                digit: 1,
            }));
            for f in result.eliminations {
                assert_ne!(f.digit, answer(f.cell));
                b.masks[f.cell] &= !bit(f.digit);
                assert_ne!(b.masks[f.cell], 0);
            }

            // The extra cell option needs an additional independent link.
            // Both the original and near-miss masks admit the explicit answer.
            let mut broken = Board::new(Grid::EMPTY);
            for (i, m) in selected {
                broken.masks[at_original(i)] = m;
            }
            broken.masks[at_original(0)] |= bit(9);
            for i in 0..81 {
                assert_ne!(broken.masks[i] & bit(answer(i)), 0);
            }
            assert!(find(&broken).is_none());
        }
    }

    #[test]
    fn three_slices_needed_to_pay_for_three_box_links() {
        let mut b = Board::new(Grid::EMPTY);
        let groups = [
            ([0, 3, 7], bit(1) | bit(8)),
            ([10, 12, 16], bit(2) | bit(7)),
            ([20, 23, 26], bit(3) | bit(9)),
        ];
        let cross = [bit(5), bit(4), bit(6)];
        let mut pattern = 0;
        for (indices, local) in groups {
            for (i, d) in indices.into_iter().zip(cross) {
                b.masks[i] = local | d;
                assert_ne!(b.masks[i] & bit(solved(i)), 0);
                pattern |= at(i);
            }
        }
        let d = find(&b).expect("three independent near-locked slices");
        assert_eq!(d.pattern, members(pattern).collect::<Vec<_>>());
        for f in d.eliminations {
            assert_ne!(f.digit, solved(f.cell));
            b.masks[f.cell] &= !bit(f.digit);
            assert_ne!(b.masks[f.cell], 0);
        }
    }
}
