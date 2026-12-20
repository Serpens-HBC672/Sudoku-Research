//! In a unique puzzle a swappable pattern cannot be completed entirely
//! with its base digits. An odd cycle needs an escape even without uniqueness.
use super::*;
use crate::board::ALL;

fn escapes(b: &Board, group: u128, base: u16) -> Option<Deduction> {
    let roofs = members(group)
        .filter(|&i| b.masks[i] & !base != 0)
        .fold(0, |s, i| s | at(i));
    if roofs == 0 {
        return None;
    }
    if roofs.count_ones() == 1 {
        let mut s = step("type1", group, base, remove(b, roofs, base))?;
        describe_escape(b, &mut s, group, base, roofs);
        return Some(s);
    }
    let extra = union(b, roofs) & !base;
    if extra.count_ones() == 1 {
        let mut s = step(
            "type2",
            group,
            base,
            remove(b, common(roofs) & !group, extra),
        )?;
        describe_escape(b, &mut s, group, base, roofs);
        return Some(s);
    }
    // The extra digits collectively occupy at least one slot in a
    // shared house. Treat them as one virtual cell in a naked subset.
    for u in units(roofs.trailing_zeros() as usize) {
        if roofs & !HOUSE[u] != 0 {
            continue;
        }
        let rest = HOUSE[u] & !group & places(b, ALL);
        for aux in subsets(rest) {
            let locked = extra | union(b, aux);
            if locked.count_ones() != aux.count_ones() + 1 {
                continue;
            }
            let out = remove(b, rest & !aux, locked);
            if let Some(mut s) = step("type3", group, base, out) {
                s.pattern.extend(members(aux));
                s.unit = Some(u);
                describe_escape(b, &mut s, group, base, roofs);
                s.proof()
                    .groups
                    .push(proof_group(b, ProofRole::Set, aux, locked).houses([u]));
                return Some(s);
            }
        }
    }
    None
}

fn describe_escape(b: &Board, s: &mut Deduction, group: u128, base: u16, roofs: u128) {
    s.proof().groups = vec![
        proof_group(b, ProofRole::Base, group, base),
        proof_group(b, ProofRole::Guardian, roofs, !base),
    ];
}

pub(in crate::techniques) fn rectangle(b: &Board) -> Option<Deduction> {
    for (floor, &pair) in b.masks.iter().enumerate() {
        if pair.count_ones() != 2 {
            continue;
        }
        for target in members(ALL_CELLS & !(PEER[floor] | at(floor))) {
            let x = floor / 9 * 9 + target % 9;
            let y = target / 9 * 9 + floor % 9;
            if units(x)[2] != units(floor)[2] && units(y)[2] != units(floor)[2] {
                continue;
            }
            if b.masks[x] & b.masks[y] & b.masks[target] & pair != pair {
                continue;
            }
            let group = at(floor) | at(x) | at(y) | at(target);
            if let Some(s) = escapes(b, group, pair) {
                return Some(s);
            }
            for d in digits(pair) {
                let q = places(b, bit(d)) & !group;
                let [r, c, _] = units(target);
                if q & (HOUSE[r] | HOUSE[c]) == 0 {
                    let out = remove(b, at(target), pair ^ bit(d));
                    let mut s = step("hidden", group, pair, out)?;
                    describe_rectangle_links(b, &mut s, group, pair, target, d, &[(x, c), (y, r)]);
                    return Some(s);
                }
                // Type 4: the two roofs must use d once. Using the
                // other base digit as well would complete the rectangle.
                for (u, partner, other) in [(r, y, x), (c, x, y)] {
                    if b.masks[other] == pair && q & HOUSE[u] == 0 {
                        let out = remove(b, at(partner) | at(target), pair ^ bit(d));
                        let mut s = step("type4", group, pair, out)?;
                        describe_rectangle_links(
                            b,
                            &mut s,
                            group,
                            pair,
                            target,
                            d,
                            &[(partner, u)],
                        );
                        return Some(s);
                    }
                }
            }
        }
    }
    None
}

fn describe_rectangle_links(
    b: &Board,
    s: &mut Deduction,
    group: u128,
    pair: u16,
    target: usize,
    digit: u8,
    links: &[(usize, usize)],
) {
    let proof = s.proof();
    proof
        .groups
        .push(proof_group(b, ProofRole::Base, group, pair));
    for &(cell, house) in links {
        proof.groups.push(
            proof_group(b, ProofRole::Bridge, at(cell) | at(target), bit(digit)).houses([house]),
        );
        proof.paths.push(ProofPath::alternating(
            [
                ProofNode::single(cell, digit),
                ProofNode::single(target, digit),
            ],
            true,
        ));
    }
}

// Select N matching positions on parallel lines. If all use the same N
// digits on each side, swapping both sides preserves lines and boxes.
// Across different bands/stacks each affected box must be saturated too.
pub(in crate::techniques) fn extended(b: &Board) -> Option<Deduction> {
    for axis in [lines::Axis::Row, lines::Axis::Column] {
        for a in 0..8 {
            for c in a + 1..9 {
                let mut eligible = 0;
                for i in 0..9 {
                    let shared = b.masks[axis.cell(a, i)] & b.masks[axis.cell(c, i)];
                    if shared.count_ones() >= 2 {
                        eligible |= at(i);
                    }
                }
                for positions in subsets(eligible) {
                    let n = positions.count_ones();
                    if !(3..=8).contains(&n) {
                        continue;
                    }
                    let mut group = 0;
                    let mut shared = 0;
                    for i in members(positions) {
                        let (x, y) = (axis.cell(a, i), axis.cell(c, i));
                        group |= at(x) | at(y);
                        shared |= b.masks[x] & b.masks[y];
                    }
                    if shared.count_ones() < n || (union(b, group) & !shared).count_ones() > 3 {
                        continue;
                    }
                    for mask in subsets(shared.into()).filter(|s| s.count_ones() == n) {
                        let mask = mask as u16;
                        if members(group).any(|i| (b.masks[i] & mask).count_ones() < 2) {
                            continue;
                        }
                        if a / 3 != c / 3
                            && (0..3).any(|k| {
                                let chunk = positions & (7 << (3 * k));
                                let mut block = 0;
                                for i in members(chunk) {
                                    block |= at(axis.cell(a, i)) | at(axis.cell(c, i));
                                }
                                (union(b, block) & mask).count_ones() != chunk.count_ones()
                            })
                        {
                            continue;
                        }
                        if let Some(mut s) = escapes(b, group, mask) {
                            s.unit = Some(
                                units(axis.cell(a, 0))[usize::from(axis == lines::Axis::Column)],
                            );
                            s.target = Some(
                                units(axis.cell(c, 0))[usize::from(axis == lines::Axis::Column)],
                            );
                            return Some(s);
                        }
                    }
                }
            }
        }
    }
    None
}

pub(in crate::techniques) fn unique_loop(b: &Board) -> Option<Deduction> {
    cycles(b, false)
}

pub(in crate::techniques) fn oddagon(b: &Board) -> Option<Deduction> {
    cycles(b, true)
}

fn cycles(b: &Board, odd: bool) -> Option<Deduction> {
    let mut budget = 12000;
    for pair in pairs(ALL) {
        let mut nodes = 0;
        let mut pure = 0;
        for (i, &mask) in b.masks.iter().enumerate() {
            if mask & pair == pair {
                nodes |= at(i);
                if mask == pair {
                    pure |= at(i);
                }
            }
        }
        if pure.count_ones() < 2 || pure == nodes {
            continue;
        }
        let graph = Cycle {
            b,
            nodes,
            pure,
            pair,
            odd,
        };
        for start in members(pure) {
            if let Some(s) = graph.walk(&mut vec![start], at(start), &mut budget) {
                return Some(s);
            }
            if budget == 0 {
                return None;
            }
        }
    }
    None
}

struct Cycle<'a> {
    b: &'a Board,
    nodes: u128,
    pure: u128,
    pair: u16,
    odd: bool,
}

impl Cycle<'_> {
    fn walk(&self, path: &mut Vec<usize>, used: u128, budget: &mut usize) -> Option<Deduction> {
        *budget = budget.checked_sub(1)?;
        let end = *path.last()?;
        let n = path.len();
        let edges = if self.odd {
            PEER[end]
        } else {
            HOUSE[units(end)[(n - 1) % 2]]
        };
        if n >= 5 && (n % 2 == 1) == self.odd && edges & at(path[0]) != 0 {
            let even = path.iter().step_by(2).fold(0, |s, &i| s | at(i));
            if self.odd
                || HOUSE.iter().all(|&h| {
                    let count = (used & h).count_ones();
                    count == 0 || (count == 2 && (even & h).count_ones() == 1)
                })
            {
                if let Some(mut s) = escapes(self.b, used, self.pair) {
                    s.pattern[..n].copy_from_slice(path);
                    return Some(s);
                }
            }
        }
        if n >= 12 {
            return None;
        }
        for j in members(edges & self.nodes & !used) {
            if (self.pure & at(j) != 0 && j < path[0])
                || ((used | at(j)) & !self.pure).count_ones() > 3
            {
                continue;
            }
            if !self.odd
                && units(j)
                    .iter()
                    .any(|&u| (HOUSE[u] & used).count_ones() >= 2)
            {
                continue;
            }
            path.push(j);
            let result = self.walk(path, used | at(j), budget);
            path.pop();
            if result.is_some() || *budget == 0 {
                return result;
            }
        }
        None
    }
}

#[derive(Default, Clone)]
struct Counts {
    once: [u16; 27],
    twice: [u16; 27],
}

impl Counts {
    fn add(&mut self, i: usize, pair: u16) -> bool {
        for u in units(i) {
            if self.twice[u] & pair != 0 {
                return false;
            }
            self.twice[u] |= self.once[u] & pair;
            self.once[u] ^= pair;
        }
        true
    }
}

pub(in crate::techniques) fn bug(b: &Board) -> Option<Deduction> {
    let mut counts = Counts::default();
    let mut multi = vec![];
    let mut extra = 0;
    for (i, &mask) in b.masks.iter().enumerate() {
        if b.grid.0[i] != 0 {
            continue;
        }
        match mask.count_ones() {
            0 | 1 => return None,
            2 => {
                if !counts.add(i, mask) {
                    return None;
                }
            }
            n => {
                extra += n - 2;
                multi.push(i);
            }
        }
    }
    if extra < 2 || multi.len() > 5 {
        return None;
    }
    choose_pairs(b, &multi, counts, &mut vec![], &mut 16384)
}

fn choose_pairs(
    b: &Board,
    multi: &[usize],
    counts: Counts,
    extras: &mut Vec<Fact>,
    budget: &mut usize,
) -> Option<Deduction> {
    *budget = budget.checked_sub(1)?;
    if let Some((&i, rest)) = multi.split_first() {
        for pair in pairs(b.masks[i]) {
            let mut next = counts.clone();
            if next.add(i, pair) {
                let len = extras.len();
                extras.extend(remove(b, at(i), !pair));
                let s = choose_pairs(b, rest, next, extras, budget);
                extras.truncate(len);
                if s.is_some() || *budget == 0 {
                    return s;
                }
            }
        }
        return None;
    }
    if counts.once != [0; 27] {
        return None;
    }
    // Without an extra, flipping every bivalue cell gives a second solution.
    let mut out = vec![];
    for (cell, &mask) in b.masks.iter().enumerate() {
        for digit in digits(mask) {
            if extras.iter().all(|f| {
                if cell == f.cell {
                    digit != f.digit
                } else {
                    digit == f.digit && PEER[cell] & at(f.cell) != 0
                }
            }) {
                out.push(Fact { cell, digit });
            }
        }
    }
    let mut s = step("bug+n", 0, 0, out)?;
    s.pattern = extras.iter().map(|f| f.cell).collect();
    s.digits = extras.iter().map(|f| f.digit).collect();
    let group = extras.iter().fold(0, |cells, fact| cells | at(fact.cell));
    s.proof().groups = vec![ProofGroup::new(ProofRole::Guardian)
        .cells(members(group))
        .candidates(extras.iter().copied())];
    Some(s)
}

/// BUG+1 requires exactly one extra candidate. Counts::add rejects a third
/// occurrence, and zero remaining odd parities proves 0 or 2 in *every* house.
pub(in crate::techniques) fn bug_one(b: &Board) -> Option<Deduction> {
    let mut counts = Counts::default();
    let mut pivot = None;
    for (i, &mask) in b.masks.iter().enumerate() {
        if b.grid.0[i] != 0 {
            continue;
        }
        match mask.count_ones() {
            2 if counts.add(i, mask) => {}
            3 if pivot.is_none() => pivot = Some(i),
            _ => return None,
        }
    }
    let i = pivot?;
    for d in digits(b.masks[i]) {
        let mut skeleton = counts.clone();
        if skeleton.add(i, b.masks[i] ^ bit(d)) && skeleton.once == [0; 27] {
            // Without d, exchanging the two values in each empty cell
            // would produce a second completion of the original givens.
            let mut s = Deduction::fill(i, d, None);
            s.pattern.push(i);
            s.proof().groups.push(
                ProofGroup::new(ProofRole::Pivot)
                    .cells([i])
                    .houses(units(i)),
            );
            return Some(s);
        }
    }
    None
}

/// Two adjacent, later-filled corners form a base. Completing the other
/// corners with the same pair reversed would admit a second solution by
/// swapping all four digits. This requires two boxes and no givens.
pub(in crate::techniques) fn avoidable(b: &Board) -> Option<Deduction> {
    let filled = (0..81)
        .filter(|&i| b.grid.0[i] != 0 && b.givens.0[i] == 0)
        .fold(0, |set, i| set | at(i));
    if filled.count_ones() < 2 {
        return None;
    }
    for a in members(filled) {
        for (axis, line, pos) in [
            (lines::Axis::Row, a / 9, a % 9),
            (lines::Axis::Column, a % 9, a / 9),
        ] {
            for q in pos + 1..9 {
                let c = axis.cell(line, q);
                if filled & at(c) == 0 {
                    continue;
                }
                for other in 0..9 {
                    if line == other || (line / 3 == other / 3) == (pos / 3 == q / 3) {
                        continue;
                    }
                    let x = axis.cell(other, pos);
                    let y = axis.cell(other, q);
                    if let Some(s) = avoidable_roof(b, a, c, x, y) {
                        return Some(s);
                    }
                }
            }
        }
    }
    None
}

fn avoidable_roof(b: &Board, a: usize, c: usize, x: usize, y: usize) -> Option<Deduction> {
    if b.givens.0[x] != 0 || b.givens.0[y] != 0 {
        return None;
    }
    let (p, q) = (b.grid.0[a], b.grid.0[c]);
    let pair = bit(p) | bit(q);
    let pattern = at(a) | at(c) | at(x) | at(y);
    let mut s = match (b.grid.0[x], b.grid.0[y]) {
        (v, 0) if v == q => step("type1", pattern, pair, remove(b, at(y), bit(p))),
        (0, v) if v == p => step("type1", pattern, pair, remove(b, at(x), bit(q))),
        (0, 0) if b.masks[x] & bit(q) != 0 && b.masks[y] & bit(p) != 0 => {
            // The only other value must occur in one of the two roofs.
            let extra = (b.masks[x] | b.masks[y]) & !pair;
            if extra.count_ones() != 1 {
                return None;
            }
            step("type2", pattern, pair, remove(b, PEER[x] & PEER[y], extra))
        }
        _ => None,
    }?;
    let fixed = members(pattern).filter(|&cell| b.grid.0[cell] != 0);
    s.proof().groups = vec![
        ProofGroup::new(ProofRole::Base).cells(fixed),
        proof_group(b, ProofRole::Target, at(x) | at(y), pair),
    ];
    if s.kind == Some("type2") {
        s.proof()
            .groups
            .push(proof_group(b, ProofRole::Guardian, at(x) | at(y), !pair));
    }
    Some(s)
}
