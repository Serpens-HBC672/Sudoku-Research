//! Braid Analysis Lite (Sudoku Studio, af01a1a7). No chain propagation.
use super::*;
use crate::board::ALL;

const BRAIDS: [[usize; 3]; 6] = [
    [0, 4, 8],
    [0, 7, 5],
    [1, 3, 8],
    [1, 5, 6],
    [2, 3, 7],
    [2, 4, 6],
];

pub(in crate::techniques) fn braid_lite(b: &Board) -> Option<Deduction> {
    let open = places(b, ALL);
    for chute in 0..6 {
        let segments: [_; 9] = std::array::from_fn(|i| {
            let line = chute * 3 + i / 3;
            let region = if chute < 3 {
                18 + chute * 3 + i % 3
            } else {
                18 + i % 3 * 3 + chute - 3
            };
            let segment = HOUSE[line] & HOUSE[region];
            // Exclude the lowest index first, matching descending pair order.
            members(segment)
                .filter_map(|unused| {
                    let pair = segment ^ at(unused);
                    let m = union(b, pair);
                    (pair & open == pair && m.count_ones() > 2 && b.masks[unused] & m == 0)
                        .then_some((pair, m))
                })
                .collect::<Vec<_>>()
        });
        for [i, j, k] in BRAIDS {
            for &(a, m) in &segments[i] {
                for &(second, y) in &segments[j] {
                    if m != y {
                        continue;
                    }
                    for &(c, z) in &segments[k] {
                        if z == m {
                            if let Some(s) = check_pairs(b, [a, second, c], m) {
                                return Some(s);
                            }
                        }
                    }
                }
            }
        }
    }
    None
}

fn check_pairs(b: &Board, groups: [u128; 3], mask: u16) -> Option<Deduction> {
    let boxes = groups.map(|g| units(g.trailing_zeros() as usize)[2]);
    // If a digit is in the source pair, its peers are unavailable in
    // the destination box. All remaining locations must be in its pair.
    let sites = places(b, mask);
    let implies =
        |i: usize, j: usize| sites & HOUSE[boxes[j]] & !common(groups[i]) & !groups[j] == 0;
    for i in 0..3 {
        let j = (i + 1) % 3;
        let k = (i + 2) % 3;
        if !(implies(i, j) && implies(j, k) || implies(i, k) && implies(k, j)) {
            return None;
        }
    }
    // A digit in any pair now appears in all three. Test each unordered
    // pair in both orientations independently at each segment.
    let mut supported = 0;
    for p in pairs(mask) {
        if groups
            .iter()
            .all(|&g| members(g).all(|i| b.masks[i] & p != 0))
        {
            // Each pair's union is mask, so both digits are available.
            supported |= p;
        }
    }
    if supported == 0 || supported == mask {
        return None;
    }
    let pattern = groups.into_iter().fold(0, |s, g| s | g);
    let invalid = mask & !supported;
    let out = digits(invalid)
        .flat_map(|d| facts(pattern & places(b, bit(d)), d))
        .collect();
    let mut s = step("braidAnalysisLite", pattern, mask, out)?;
    for (i, &g) in groups.iter().enumerate() {
        let [r, c, region] = units(g.trailing_zeros() as usize);
        let line = if HOUSE[r] & g == g { r } else { c };
        s.proof()
            .groups
            .push(proof_group(b, ProofRole::Set, g, mask).houses([line, region]));
        let sources = (0..3)
            .filter(|&j| j != i && implies(j, i))
            .fold(0, |s, j| s | groups[j]);
        s.proof()
            .groups
            .push(proof_group(b, ProofRole::Bridge, sources, mask).houses([region]));
    }
    Some(s)
}
