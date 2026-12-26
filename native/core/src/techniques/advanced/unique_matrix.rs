//! Unique Matrix (Sudoku Studio, af01a1a7). On one band, take one
//! column from each stack, or transpose. Each box then repeats one
//! column constraint. A 3x3 filling using at most four digits always
//! admits another filling with the same row and column digit sets.
//! The dispatcher's unique-givens check therefore forces an escape.
use super::*;
use crate::board::ALL;

const MATRICES: [u128; 162] = {
    let mut result = [0; 162];
    let mut i = 0;
    while i < 162 {
        let lines = if i < 81 { 0 } else { 9 };
        let cross = 9 - lines;
        let start = lines + i / 27 % 3 * 3;
        let chute = HOUSE[start] | HOUSE[start + 1] | HOUSE[start + 2];
        result[i] = chute
            & (HOUSE[cross + i / 9 % 3] | HOUSE[cross + 3 + i / 3 % 3] | HOUSE[cross + 6 + i % 3]);
        i += 1;
    }
    result
};

pub(in crate::techniques) fn unique_matrix(b: &Board) -> Option<Deduction> {
    let open = places(b, ALL);
    for matrix in MATRICES.iter().copied().filter(|s| s & open == *s) {
        let mask = union(b, matrix);
        if mask.count_ones() == 5 {
            if let Some(s) =
                single_extra(b, matrix, mask, true).or_else(|| single_extra(b, matrix, mask, false))
            {
                return Some(s);
            }
        }
        if mask.count_ones() >= 5 {
            if let Some(s) = shared_house(b, matrix, mask, open) {
                return Some(s);
            }
        }
    }
    None
}

// Only the escape sites *in the matrix* must share a house. Candidates
// elsewhere in that house are potential victims, not escape sites.
fn shared_house(b: &Board, matrix: u128, mask: u16, open: u128) -> Option<Deduction> {
    let mut type_four = None;
    for (u, &house) in HOUSE.iter().enumerate() {
        let trio = matrix & house;
        if trio.count_ones() != 3 {
            continue;
        }
        let fixed = union(b, matrix & !house);
        // The six other cells contain two full triples of distinct digits.
        if !(3..=4).contains(&fixed.count_ones()) {
            continue;
        }
        let rest = house & open & !matrix;
        let outside = union(b, rest);
        let inside = union(b, trio);
        let choices = if fixed.count_ones() == 4 {
            0
        } else {
            mask & !fixed
        };
        for extra_base in (choices == 0)
            .then_some(0)
            .into_iter()
            .chain(digits(choices).map(bit))
        {
            let base = fixed | extra_base;
            let extra = mask & !base;
            let guardians = trio & places(b, extra);
            // At least one of the three cells must consume an extra.
            // Together with k auxiliary cells this locks k+1 digits.
            if extra.count_ones() >= 2 && extra & !outside == 0 {
                for aux in subsets(rest) {
                    let locked = union(b, aux);
                    if locked.count_ones() != aux.count_ones() + 1 || extra & !locked != 0 {
                        continue;
                    }
                    if let Some(mut s) = step(
                        "type3",
                        matrix | aux,
                        base | locked,
                        remove(b, rest & !aux, locked),
                    ) {
                        s.unit = Some(u);
                        s.proof().groups = vec![
                            proof_group(b, ProofRole::Base, matrix, base),
                            proof_group(b, ProofRole::Guardian, guardians, extra),
                            proof_group(b, ProofRole::Set, aux, locked).houses([u]),
                        ];
                        return Some(s);
                    }
                }
            }
            // Two different base digits must each have live locations
            // here and none outside the trio in this house. Together
            // with one escape they exhaust all three available slots.
            let confined = base & inside & !outside;
            if type_four.is_none() && confined.count_ones() == 2 {
                if let Some(mut s) = step("type4", matrix, base, remove(b, trio, base & !confined))
                {
                    s.unit = Some(u);
                    s.proof().groups = vec![
                        proof_group(b, ProofRole::Base, matrix, base),
                        proof_group(b, ProofRole::Guardian, guardians, extra),
                        proof_group(b, ProofRole::Cover, trio, confined).houses([u]),
                    ];
                    type_four = Some(s);
                }
            }
        }
    }
    type_four
}

fn single_extra(b: &Board, matrix: u128, mask: u16, type_one: bool) -> Option<Deduction> {
    for digit in digits(mask) {
        let extra = bit(digit);
        let base = mask ^ extra;
        let guardians = members(matrix)
            .filter(|&i| b.masks[i] & extra != 0)
            .fold(0, |s, i| s | at(i));
        let result = if type_one {
            if !guardians.is_power_of_two() {
                continue;
            }
            step("type1", matrix, base, remove(b, guardians, base))
        } else {
            step(
                "type2",
                matrix,
                base,
                remove(b, common(guardians) & !matrix, extra),
            )
        };
        if let Some(mut s) = result {
            s.proof().groups = vec![
                proof_group(b, ProofRole::Base, matrix, base),
                proof_group(b, ProofRole::Guardian, guardians, extra),
            ];
            return Some(s);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn matrix_geometry_and_deadly_fillings() {
        let sets: std::collections::BTreeSet<_> = MATRICES.into_iter().collect();
        assert_eq!(sets.len(), 162);
        for matrix in sets {
            for group in HOUSE.chunks(9) {
                assert_eq!(
                    group
                        .iter()
                        .filter(|&&h| (h & matrix).count_ones() == 3)
                        .count(),
                    3
                );
            }
        }
        // Every completion has a different witness preserving all six
        // line masks, hence preserving every affected box as well.
        let mut counts = std::collections::BTreeMap::new();
        for mut code in 0..4usize.pow(9) {
            let mut signature = [0u8; 6];
            for i in 0..9 {
                let d = 1 << (code & 3);
                code >>= 2;
                signature[i / 3] |= d;
                signature[3 + i % 3] |= d;
            }
            if signature.iter().all(|m| m.count_ones() == 3) {
                *counts.entry(signature).or_insert(0) += 1;
            }
        }
        assert_eq!(counts.len(), 256);
        assert!(counts.values().all(|&n| n > 1));
    }
}
