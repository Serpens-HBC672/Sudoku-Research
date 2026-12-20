//! All escapes from a deadly pattern form an OR. Each candidate in
//! each escape cell is a separate branch, even for the same digit.
use super::*;

struct Branches<'a> {
    g: &'a Inference,
    // Cache negative endpoints only. Reconstruct supporting paths
    // once a common victim exists, not for every possible rectangle.
    cache: Vec<Option<[u128; 9]>>,
}
impl Branches<'_> {
    fn prove(
        &mut self,
        b: &Board,
        pattern: u128,
        base: u16,
        kind: &'static str,
    ) -> Option<Deduction> {
        let roots = remove(b, pattern, !base);
        if roots.len() < 2 {
            return None;
        }
        let mut common = [ALL_CELLS; 9];
        let g = self.g;
        for f in &roots {
            let root = g.ids[&(at(f.cell), f.digit)];
            let deletes = self.cache[root].get_or_insert_with(|| {
                let tree = g.trace(root, true, None);
                let mut out = [0; 9];
                for (i, n) in g.nodes.iter().enumerate() {
                    if tree[2 * i].depth > 0 {
                        out[usize::from(n.d - 1)] |= n.cells;
                    }
                }
                out
            });
            for (p, &mask) in common.iter_mut().zip(deletes.iter()) {
                *p &= mask;
            }
            if common == [0; 9] {
                return None;
            }
        }
        for (di, victims) in common.into_iter().enumerate() {
            let d = di as u8 + 1;
            for c in members(victims) {
                if b.masks[c].count_ones() < 2 {
                    continue;
                }
                let mut support = pattern;
                let mut chained = false;
                let mut paths = Vec::with_capacity(roots.len());
                for root in &roots {
                    let tr = g.trace(g.ids[&(at(root.cell), root.digit)], true, None);
                    let end = g
                        .nodes
                        .iter()
                        .enumerate()
                        .filter(|(k, n)| n.d == d && n.cells & at(c) != 0 && tr[k * 2].depth > 0)
                        .map(|(k, _)| 2 * k)
                        .min_by_key(|&k| tr[k].depth)?;
                    chained |= tr[end].depth >= 3;
                    support |= g.witness(&tr, end);
                    paths.push(g.proof_path(&tr, end));
                }
                if chained {
                    let mut s = step(kind, support, base, vec![Fact { cell: c, digit: d }])?;
                    let proof = s.proof();
                    proof.groups = vec![
                        proof_group(b, ProofRole::Base, pattern, base),
                        ProofGroup::new(ProofRole::Guardian).candidates(roots),
                    ];
                    proof.paths = paths;
                    return Some(s);
                }
            }
        }
        None
    }
}

pub(super) fn find(g: &Inference, b: &Board) -> Option<Deduction> {
    let mut arms = Branches {
        g,
        cache: vec![None; g.nodes.len()],
    };
    if let Some(s) = large_patterns::visit_tridagons(b, |set, ds, _| {
        arms.prove(b, set, ds, "tripletOddagonForceChain")
    }) {
        return Some(s);
    }
    // Exactly two boxes and four open corners. Using only the base
    // pair would admit a swap that preserves every original given.
    for i in 0..81 {
        if b.masks[i].count_ones() < 2 {
            continue;
        }
        for r in i / 9 + 1..9 {
            for c in i % 9 + 1..9 {
                if (r / 3 == i / 27) == (c / 3 == i % 9 / 3) {
                    continue;
                }
                let j = i / 9 * 9 + c;
                let k = r * 9 + i % 9;
                let l = r * 9 + c;
                let ds = b.masks[i] & b.masks[j] & b.masks[k] & b.masks[l];
                if ds.count_ones() < 2 {
                    continue;
                }
                let pattern = at(i) | at(j) | at(k) | at(l);
                for base in pairs(ds) {
                    if let Some(s) = arms.prove(b, pattern, base, "urForceChain") {
                        return Some(s);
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

    #[test]
    fn every_rectangle_escape_must_eliminate_the_victim() {
        let mut b = Board::new(Grid::EMPTY);
        let base = bit(1) | bit(2);
        for i in [1, 2, 4, 5, 8] {
            b.masks[i] &= !bit(3);
        }
        b.masks[0] = base | bit(3);
        b.masks[3] = base | bit(4);
        b.masks[9] = base;
        b.masks[12] = base;
        b.masks[6] = bit(3) | bit(5);
        b.masks[7] = bit(3) | bit(4);
        let prove = |b: &Board| {
            let g = Inference::new(b);
            let mut arms = Branches {
                g: &g,
                cache: vec![None; g.nodes.len()],
            };
            arms.prove(b, at(0) | at(3) | at(9) | at(12), base, "urForceChain")
        };
        // One arm sees the victim directly. The other forces 3 in cell 7.
        assert_eq!(
            prove(&b).unwrap().eliminations,
            [Fact { cell: 6, digit: 3 }]
        );
        b.masks[3] |= bit(6);
        assert!(prove(&b).is_none());
    }
}
