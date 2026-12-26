//! Extended Subset Principle (Sudoku Studio, af01a1a7).
use super::*;
use crate::board::ALL;

pub(in crate::techniques) fn esp(b: &Board) -> Option<Deduction> {
    find(b, |_| true)
}

fn find(b: &Board, accept: impl Fn(&Deduction) -> bool) -> Option<Deduction> {
    let open = places(b, ALL);
    if open.count_ones() < 5 {
        return None;
    }
    for (line, &row) in HOUSE.iter().enumerate().take(18) {
        for (region, &block) in HOUSE.iter().enumerate().skip(18) {
            let overlap = row & block & open;
            let outside = row & open & !block;
            if overlap == 0 || outside == 0 || (block & open).count_ones() < 3 {
                continue;
            }
            // More than one common digit in even one cross-pair rules out
            // every superset containing that pair.
            let eligible = members(block & open)
                .filter(|&i| members(outside).any(|j| (b.masks[i] & b.masks[j]).count_ones() <= 1))
                .fold(0, |s, i| s | at(i));
            if eligible == 0 {
                continue;
            }
            let mut centers = ordered_subsets(overlap, 3)
                .map(|c| (c, union(b, c)))
                .filter(|&(c, m)| m.count_ones() > c.count_ones() + 1)
                .peekable();
            if centers.peek().is_none() {
                continue;
            }
            let arms: Vec<_> = ordered_subsets(outside, 6)
                .map(|s| (s, union(b, s)))
                .collect();
            for (center, m) in centers {
                let rest = block & open & !center;
                // Unselected intersection cells can participate on the box side.
                for left in ordered_subsets(rest & eligible, rest.count_ones().saturating_sub(1)) {
                    let x = union(b, left);
                    // Each right cell must individually share at most one
                    // digit with the box arm. Only those cells can help
                    // meet the minimum size set by the current union.
                    let available = members(outside)
                        .filter(|&i| (x & b.masks[i]).count_ones() <= 1)
                        .count() as u32;
                    let n = (center | left).count_ones();
                    let minimum = (m | x).count_ones().saturating_sub(n).max(1);
                    if available < minimum {
                        continue;
                    }
                    for &(right, y) in &arms {
                        if right.count_ones() < minimum {
                            continue;
                        }
                        if right.count_ones() > available {
                            break;
                        }
                        let size = n + right.count_ones();
                        if size > 9 {
                            break;
                        }
                        let z = x & y;
                        let mask = m | x | y;
                        if !z.is_power_of_two() || mask.count_ones() != size {
                            continue;
                        }
                        // Every digit except Z is confined to a single house.
                        // N cells cannot be filled with those N-1 digits alone.
                        let pattern = center | left | right;
                        let p = places(b, z);
                        let targets = p & !pattern & common(pattern & p);
                        if targets == 0 {
                            continue;
                        }
                        let out = facts(targets, z.trailing_zeros() as u8 + 1);
                        let mut s = step("extendedSubsetPrinciple", pattern, mask, out)?;
                        s.proof().groups = vec![
                            proof_group(b, ProofRole::Bridge, center, m).houses([line, region]),
                            proof_group(b, ProofRole::Set, left, x).houses([region]),
                            proof_group(b, ProofRole::Set, right, y).houses([line]),
                            proof_group(b, ProofRole::Guardian, pattern & p, z),
                        ];
                        if accept(&s) {
                            return Some(s);
                        }
                    }
                }
            }
        }
    }
    None
}

#[test]
fn esp_five_cells_and_transpose() {
    // Other valid ESPs precede this pattern in both orientations.
    let puzzle =
        "009000706050178000000030000008500000000000940230940010005000020000017000003000090";
    for transposed in [false, true] {
        let map = |i: usize| if transposed { i % 9 * 9 + i / 9 } else { i };
        let input: String = (0..81).map(|i| puzzle.as_bytes()[map(i)] as char).collect();
        let grid = Grid::parse(&input).unwrap();
        let b = Board::new(grid);
        let mut pattern = [3, 4, 5, 21, 25].map(map);
        pattern.sort_unstable();
        let s = find(&b, |s| s.pattern == pattern).unwrap();
        assert_eq!(s.eliminations, facts(at(map(7)) | at(map(23)), 5));
        assert_eq!(s.proof.as_ref().unwrap().groups.len(), 4);
        let Check::Unique(solution) = crate::check(&grid).unwrap() else {
            panic!()
        };
        s.apply(&b, &solution).unwrap();
    }
}
