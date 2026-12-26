//! Reverse BUG (Sudoku Studio af01a1a7).
//! Each touched house contributes two cells. If all selected vacancies
//! took the pair, these houses would contain both digits in the pattern.
//! Exchanging the two digits everywhere OUTSIDE the pattern would then
//! preserve every house and every given. With fewer than 18 cells this
//! changes the solution, so at least one vacancy must use another digit.
use super::*;
use crate::board::ALL;

pub(in crate::techniques) fn reverse_bug(b: &Board) -> Option<Deduction> {
    let mut values = [0u128; 10];
    let mut givens = 0;
    let mut open = 0;
    for i in 0..81 {
        if b.givens.0[i] != 0 {
            givens |= at(i);
        }
        if b.grid.0[i] != 0 {
            values[b.grid.0[i] as usize] |= at(i);
        } else if b.masks[i].count_ones() >= 2 {
            open |= at(i);
        }
    }
    if open == 0 {
        return None;
    }
    for pair in pairs(ALL) {
        let filled = digits(pair).fold(0, |s, d| s | values[d as usize]);
        if filled.count_ones() >= 16 || filled & givens == 0 {
            continue;
        }
        let mut checked = vec![];
        for scope in std::iter::once(ALL_CELLS)
            .chain(HOUSE[..18].chunks_exact(3).map(|c| c[0] | c[1] | c[2]))
        {
            let fixed = filled & scope;
            // Only player-entered values may lie outside a partial pattern.
            if filled & givens & !scope != 0 || checked.contains(&fixed) || fixed.count_ones() > 13
            {
                continue;
            }
            checked.push(fixed);
            let search = Search {
                b,
                pair,
                fixed,
                open,
            };
            let n = fixed.count_ones();
            for k in (2 - n % 2..=4).step_by(2) {
                if !(4..=14).contains(&(n + k)) {
                    continue;
                }
                let mut choices = vec![];
                search.extend(0, k, &mut choices);
                choices.sort_unstable_by(|a, b| b.cmp(a));
                for holes in choices {
                    if let Some(mut s) = search.deduce(holes) {
                        if let Some(cycles) = cycles(fixed | holes) {
                            for cycle in cycles {
                                s.proof()
                                    .groups
                                    .push(ProofGroup::new(ProofRole::Base).cells(cycle));
                            }
                            s.proof().groups.push(proof_group(
                                b,
                                ProofRole::Guardian,
                                holes,
                                !pair,
                            ));
                            return Some(s);
                        }
                    }
                }
            }
        }
    }
    None
}

struct Search<'a> {
    b: &'a Board,
    pair: u16,
    fixed: u128,
    open: u128,
}

impl Search<'_> {
    // Each singly occupied house needs one more position. Branch on
    // the smallest such domain. With at most four holes and a nonempty
    // fixed part there is no room for a separate four-hole component.
    fn extend(&self, holes: u128, left: u32, out: &mut Vec<u128>) {
        let pattern = self.fixed | holes;
        let mut free = self.open & !holes;
        let mut pending = [0u128; 12];
        let mut n = 0;
        for group in HOUSE.chunks_exact(9) {
            let mut count = 0;
            for &h in group {
                match (pattern & h).count_ones() {
                    0 => (),
                    1 => {
                        count += 1;
                        if count > left {
                            return;
                        }
                        pending[n] = h;
                        n += 1;
                    }
                    2 => free &= !h,
                    _ => return,
                }
            }
        }
        if left == 0 {
            out.push(holes);
            return;
        }
        let Some(domain) = pending[..n]
            .iter()
            .map(|h| h & free)
            .min_by_key(|s| s.count_ones())
        else {
            return;
        };
        for i in members(domain) {
            let next = holes | at(i);
            // Only type 2 can have more than two holes.
            if next.count_ones() + left - 1 > 2
                && (union(self.b, next) & !self.pair).count_ones() > 1
            {
                continue;
            }
            self.extend(next, left - 1, out);
        }
    }

    fn deduce(&self, holes: u128) -> Option<Deduction> {
        let Self { b, pair, fixed, .. } = *self;
        let shape = fixed | holes;
        if holes.is_power_of_two() {
            return step("type1", shape, pair, remove(b, holes, pair));
        }
        let mask = union(b, holes);
        let extra = mask & !pair;
        if extra.is_power_of_two() {
            if let Some(s) = step(
                "type2",
                shape,
                pair | extra,
                remove(b, common(holes), extra),
            ) {
                return Some(s);
            }
        }
        if holes.count_ones() != 2 {
            return None;
        }
        let mut iter = members(holes);
        let (x, y) = (iter.next()?, iter.next()?);
        if PEER[x] & at(y) != 0 {
            if extra.count_ones() < 2 {
                return None;
            }
            for h in units(x).into_iter().filter(|&h| HOUSE[h] & at(y) != 0) {
                let rest = HOUSE[h] & places(b, ALL) & !holes;
                for aux in subsets(rest) {
                    if aux.count_ones() + 1 != extra.count_ones() || union(b, aux) != extra {
                        continue;
                    }
                    if let Some(mut s) = step(
                        "type3",
                        shape | aux,
                        pair | extra,
                        remove(b, rest & !aux, extra),
                    ) {
                        s.proof()
                            .groups
                            .push(proof_group(b, ProofRole::Set, aux, extra).houses([h]));
                        return Some(s);
                    }
                }
            }
        } else {
            // Both holes cannot take d. If the outer end of a
            // conjugate pair sees the other hole, neither possible
            // end of the pair permits d in that hole.
            let d = mask & pair;
            if !d.is_power_of_two() || b.masks[x] & b.masks[y] & d == 0 {
                return None;
            }
            let sites = places(b, d);
            for (h, &house) in HOUSE.iter().enumerate() {
                let link = house & sites;
                if link.count_ones() != 2 || link & holes == 0 {
                    continue;
                }
                let outer = link & !holes;
                let target = holes & !link;
                if common(outer) & target == 0 {
                    continue;
                }
                let mut s = step("type4", shape | outer, pair, remove(b, target, d))?;
                s.proof()
                    .groups
                    .push(proof_group(b, ProofRole::Bridge, link, d).houses([h]));
                return Some(s);
            }
        }
        None
    }
}

// A closed component is either one Hamiltonian cycle or inadmissible.
// Components can be separated because no occupied house can span two
// cycles that already contain two cells per touched house.
fn cycles(mut set: u128) -> Option<Vec<Vec<usize>>> {
    fn walk(start: usize, last: usize, remaining: u128, path: &mut Vec<usize>) -> bool {
        if remaining == 0 {
            return PEER[last] & at(start) != 0;
        }
        for i in members(PEER[last] & remaining) {
            path.push(i);
            if walk(start, i, remaining ^ at(i), path) {
                return true;
            }
            path.pop();
        }
        false
    }
    let mut result = vec![];
    while set != 0 {
        let start = set.trailing_zeros() as usize;
        let mut group = at(start);
        loop {
            let next = members(group).fold(group, |s, i| s | PEER[i] & set);
            if next == group {
                break;
            }
            group = next;
        }
        let mut path = vec![start];
        if !walk(start, start, group ^ at(start), &mut path) {
            return None;
        }
        result.push(path);
        set &= !group;
    }
    Some(result)
}
