//! Sudoku Studio Fat/Fit Ring and the three-cell XYZ reductions (af01a1a7).
use super::*;
use crate::board::ALL;

// At a cross (r,c), cache digits whose box candidates all lie on
// r or c, with a nonempty arm on each side of the intersection.
fn rectangles(sites: &[u128; 9]) -> [u16; 81] {
    std::array::from_fn(|i| {
        let [r, c, h] = units(i);
        let mut mask = 0;
        for (d, &p) in sites.iter().enumerate() {
            let q = p & HOUSE[h];
            if q & !(HOUSE[r] | HOUSE[c]) == 0 && q & !HOUSE[r] != 0 && q & !HOUSE[c] != 0 {
                mask |= 1 << d;
            }
        }
        mask
    })
}

pub(in crate::techniques) fn fat_ring(b: &Board) -> Option<Deduction> {
    find(b, false)
}
pub(super) fn xyz(b: &Board) -> Option<Deduction> {
    find(b, true)
}

// A digit spanning both arms has exactly one site on each. Otherwise
// no single off-axis box cross could cover all its sites.
fn find(b: &Board, xyz_only: bool) -> Option<Deduction> {
    let open = places(b, ALL);
    let sites = std::array::from_fn(|i| places(b, 1 << i));
    let er = rectangles(&sites);
    for pivot in members(open) {
        let [r, c, _] = units(pivot);
        let center = b.masks[pivot];
        if xyz_only && center.count_ones() > 3 {
            continue;
        }
        let mut allowed = [0u128; 9];
        let mut horizontal = 0;
        let mut vertical = 0;
        for a in members(HOUSE[r] & open & !at(pivot)) {
            for v in members(HOUSE[c] & open & !at(pivot)) {
                let shared = b.masks[a] & b.masks[v];
                let cross = v / 9 * 9 + a % 9;
                if shared != 0
                    && (a % 9 / 3 == pivot % 9 / 3
                        || v / 27 == pivot / 27
                        || shared & !er[cross] != 0)
                {
                    continue;
                }
                if xyz_only
                    && (!shared.is_power_of_two()
                        || (center | b.masks[a] | b.masks[v]).count_ones() != 3)
                {
                    continue;
                }
                allowed[a % 9] |= at(v);
                horizontal |= at(a);
                vertical |= at(v);
            }
        }
        if horizontal == 0 {
            continue;
        }
        let limit = if xyz_only { 1 } else { 6 };
        for left in arms(horizontal, limit) {
            let mut candidates = vertical;
            let mut x = 0;
            let mut repeated = 0;
            for a in members(left) {
                candidates &= allowed[a % 9];
                repeated |= x & b.masks[a];
                x |= b.masks[a];
            }
            if candidates == 0
                || (center | x).count_ones() > 1 + left.count_ones() + candidates.count_ones()
            {
                continue;
            }
            for right in arms(candidates, limit.min(7 - left.count_ones())) {
                let shape = left | right | at(pivot);
                let y = union(b, right);
                let mask = center | x | y;
                if mask.count_ones() != shape.count_ones() || repeated & y != 0 {
                    continue;
                }
                let shared = x & y;
                if digits(shared).any(|d| (sites[d as usize - 1] & right).count_ones() != 1) {
                    continue;
                }
                let fit = shape.count_ones() == 3
                    && shared.is_power_of_two()
                    && members(shape).all(|i| b.masks[i].count_ones() == 2);
                let xyz = shape.count_ones() == 3 && shared.is_power_of_two() && !fit;
                if xyz != xyz_only {
                    continue;
                }
                let kind = if fit {
                    "fitRing"
                } else if xyz {
                    "complete"
                } else {
                    "fatRing"
                };
                if let Some(s) = deduce(b, &sites, pivot, shape, mask, shared, kind) {
                    return Some(s);
                }
            }
        }
    }
    None
}

fn arms(zone: u128, limit: u32) -> Vec<u128> {
    let mut arms: Vec<_> = subsets(zone).filter(|s| s.count_ones() <= limit).collect();
    arms.sort_unstable_by_key(|s| (s.count_ones(), !s));
    arms
}

fn deduce(
    b: &Board,
    sites: &[u128; 9],
    pivot: usize,
    shape: u128,
    mask: u16,
    shared: u16,
    mut kind: &'static str,
) -> Option<Deduction> {
    let [r, c, _] = units(pivot);
    let mut out = vec![];
    // Each digit now occurs at most once: placing both arm sites
    // would empty its covering box. Equality forces every digit once.
    for d in digits(mask & !shared) {
        let p = sites[d as usize - 1];
        let inside = p & shape;
        let row = inside.trailing_zeros() as usize / 9;
        let line = if inside & !HOUSE[row] == 0 { row } else { c };
        out.extend(facts(p & HOUSE[line] & !shape, d));
    }
    let mut bridges = vec![];
    for d in digits(shared) {
        let p = sites[d as usize - 1];
        let arms = p & shape & !at(pivot);
        let a = (arms & HOUSE[r]).trailing_zeros() as usize;
        let v = (arms & HOUSE[c]).trailing_zeros() as usize;
        let region = units(v / 9 * 9 + a % 9)[2];
        let bridge = p & HOUSE[region];
        if kind == "complete" && bridge.count_ones() > 2 {
            kind = "grouped";
        }
        out.extend(facts(bridge & common(p & shape), d));
        bridges.push((bridge, region, d));
    }
    let mut s = step(kind, shape, mask, out)?;
    s.proof().groups = vec![
        proof_group(b, ProofRole::Pivot, at(pivot), mask).houses([r, c]),
        proof_group(b, ProofRole::Wing, shape & HOUSE[r] & !at(pivot), mask).houses([r]),
        proof_group(b, ProofRole::Wing, shape & HOUSE[c] & !at(pivot), mask).houses([c]),
    ];
    for (bridge, region, d) in bridges {
        s.proof()
            .groups
            .push(proof_group(b, ProofRole::Bridge, bridge, bit(d)).houses([region]));
    }
    Some(s)
}
