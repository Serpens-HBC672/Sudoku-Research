//! Alternating inference chains and the almost-locked/hidden-set families.
//! All proofs below refer to the current candidate graph, never a solved grid.
use super::*;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

const MAX_SET_SIZE: u32 = 5;
const MAX_AIC_LINKS: usize = 13;
const PATH_BUDGET: usize = 32_000;

/// Disjunction of the placements of one digit in a set of cells.
#[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
struct Atom {
    cells: u128,
    d: u8,
}

impl Atom {
    fn single(i: usize, d: u8) -> Self {
        Self { cells: at(i), d }
    }

    fn proof(self) -> ProofNode {
        proof_node(self.cells, self.d)
    }

    fn excludes(self, other: Self) -> bool {
        if self.d == other.d {
            other.cells & !common(self.cells) == 0
        } else {
            self.cells.is_power_of_two() && self.cells == other.cells
        }
    }

    fn victims(self, d: u8) -> u128 {
        if d == self.d {
            common(self.cells)
        } else if self.cells.is_power_of_two() {
            self.cells
        } else {
            0
        }
    }
}

type Spots = [u128; 9];
fn spots(b: &Board) -> Spots {
    std::array::from_fn(|d| places(b, 1 << d))
}

fn endpoint_elims(p: &Spots, a: Atom, b: Atom) -> Vec<Fact> {
    (1..=9)
        .flat_map(|d| facts(p[usize::from(d - 1)] & a.victims(d) & b.victims(d), d))
        .collect()
}

// Ignore contradictory candidate diagrams rather than returning a dead cell.
// A proof on a consistent graph can never remove all digits from a cell.
fn conclusion(
    b: &Board,
    kind: &'static str,
    cells: u128,
    mask: u16,
    mut out: Vec<Fact>,
) -> Option<Deduction> {
    if out.is_empty() {
        return None;
    }
    out.sort_by_key(|f| (f.cell, f.digit));
    out.dedup();
    let mut del = [0; 81];
    for f in &out {
        del[f.cell] |= bit(f.digit);
    }
    if out.iter().any(|f| del[f.cell] == b.masks[f.cell]) {
        return None;
    }
    step(kind, cells, mask, out)
}

/// House conjugates, including a partition into two line/box-intersection
/// groups. Each group must be *all* its positions on its side of the partition.
fn conjugates(b: &Board, p: &Spots, grouped: bool) -> Vec<(Atom, Atom)> {
    let mut pairs = BTreeSet::new();
    let mut insert = |a: Atom, c: Atom| {
        pairs.insert(if a < c { (a, c) } else { (c, a) });
    };
    for i in 0..81 {
        if b.masks[i].count_ones() == 2 {
            let ds: Vec<_> = digits(b.masks[i]).collect();
            insert(Atom::single(i, ds[0]), Atom::single(i, ds[1]));
        }
    }
    let is_group = |s: u128| {
        s.is_power_of_two()
            || (grouped
                && s.count_ones() <= 3
                && HOUSE[18..].iter().any(|h| s & !h == 0)
                && HOUSE[..18].iter().any(|h| s & !h == 0))
    };
    for d in 1..=9 {
        for h in HOUSE {
            let cells = h & p[usize::from(d - 1)];
            let n = cells.count_ones();
            if !(2..=if grouped { 6 } else { 2 }).contains(&n) {
                continue;
            }
            for a in subsets(cells) {
                let c = cells ^ a;
                if a < c && is_group(a) && is_group(c) {
                    insert(Atom { cells: a, d }, Atom { cells: c, d });
                }
            }
        }
    }
    pairs.into_iter().collect()
}

fn aic(b: &Board, p: &Spots, grouped: bool) -> Option<Deduction> {
    let pairs = conjugates(b, p, grouped);
    let nodes: Vec<_> = pairs
        .iter()
        .flat_map(|&(a, c)| [a, c])
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    if nodes.is_empty() {
        return None;
    }
    let mut strong = vec![Vec::new(); nodes.len()];
    let mut weak = strong.clone();
    for (a, c) in pairs {
        let i = nodes.binary_search(&a).ok()?;
        let j = nodes.binary_search(&c).ok()?;
        strong[i].push(j);
        strong[j].push(i);
    }
    for (i, &a) in nodes.iter().enumerate() {
        for (j, &c) in nodes[..i].iter().enumerate() {
            if a.excludes(c) {
                weak[i].push(j);
                weak[j].push(i);
            }
        }
    }
    // Encode (atom, truth, has_group) as one state; a predecessor reconstructs
    // the actual chain (including every member of grouped nodes).
    let mut seen = vec![0usize; nodes.len() * 4];
    let mut pred = vec![0; seen.len()];
    for (start, &a) in nodes.iter().enumerate() {
        for truth in [false, true] {
            let root = start * 4 + usize::from(truth) * 2 + usize::from(!a.cells.is_power_of_two());
            let stamp = 2 * start + usize::from(truth) + 1;
            seen[root] = stamp;
            let mut queue = VecDeque::from([(root, 0)]);
            while let Some((state, depth)) = queue.pop_front() {
                if depth == MAX_AIC_LINKS {
                    continue;
                }
                let is_true = state & 2 != 0;
                let neighbors = if is_true {
                    &weak[state / 4]
                } else {
                    &strong[state / 4]
                };
                for &j in neighbors {
                    let c = nodes[j];
                    let has_group = state & 1 != 0 || !c.cells.is_power_of_two();
                    let next = j * 4 + usize::from(!is_true) * 2 + usize::from(has_group);
                    if seen[next] == stamp {
                        continue;
                    }
                    seen[next] = stamp;
                    pred[next] = state;
                    queue.push_back((next, depth + 1));
                    if depth < 2 || is_true != truth || has_group != grouped {
                        continue;
                    }
                    let mut s = if truth {
                        if j != start {
                            continue;
                        }
                        conclusion(b, "aicWeakLoop", a.cells, bit(a.d), facts(a.cells, a.d))
                    } else if j == start && a.cells.is_power_of_two() {
                        let mut s = Deduction::fill(a.cells.trailing_zeros() as usize, a.d, None);
                        s.kind = Some("aicStrongLoop");
                        Some(s)
                    } else {
                        conclusion(
                            b,
                            if grouped {
                                "groupedAicEndpoints"
                            } else {
                                "aicEndpoints"
                            },
                            0,
                            0,
                            endpoint_elims(p, a, c),
                        )
                    };
                    if let Some(ref mut finding) = s {
                        let mut path = vec![next];
                        let mut t = next;
                        while t != root {
                            t = pred[t];
                            path.push(t);
                        }
                        path.reverse();
                        finding.pattern = path
                            .iter()
                            .flat_map(|&u| members(nodes[u / 4].cells))
                            .collect();
                        finding.digits = path.iter().map(|&u| nodes[u / 4].d).collect();
                        finding.proof().paths.push(ProofPath::alternating(
                            path.iter().map(|&u| {
                                let atom = nodes[u / 4];
                                proof_node(atom.cells, atom.d)
                            }),
                            !truth,
                        ));
                        return s;
                    }
                }
            }
        }
    }
    None
}

#[derive(Clone, Copy)]
struct Set {
    cells: u128,
    ds: u16,
}

fn als_sets(b: &Board) -> Vec<Set> {
    let mut sets = BTreeMap::new();
    let eligible = (0..81)
        .filter(|&i| b.masks[i].count_ones() >= 2 && b.masks[i].count_ones() <= MAX_SET_SIZE + 1)
        .fold(0, |s, i| s | at(i));
    for h in HOUSE {
        for s in subsets(h & eligible) {
            let n = s.count_ones();
            if n > MAX_SET_SIZE {
                continue;
            }
            let ds = union(b, s);
            if ds.count_ones() == n + 1 {
                sets.insert(s, ds);
            }
        }
    }
    let mut result: Vec<_> = sets
        .into_iter()
        .map(|(cells, ds)| Set { cells, ds })
        .collect();
    result.sort_by_key(|s| (s.cells.count_ones(), s.cells));
    result
}
fn port(p: &Spots, s: Set, d: u8) -> Atom {
    Atom {
        cells: s.cells & p[usize::from(d - 1)],
        d,
    }
}

fn als_group(b: &Board, set: Set) -> ProofGroup {
    proof_group(b, ProofRole::Set, set.cells, set.ds)
}

fn als_path(p: &Spots, sets: &[Set], labels: &[u8], z: u8) -> ProofPath {
    let node = |s, d| proof_node(port(p, s, d).cells, d);
    let mut nodes = vec![node(sets[0], z)];
    for (sets, &digit) in sets.windows(2).zip(labels) {
        nodes.extend([node(sets[0], digit), node(sets[1], digit)]);
    }
    nodes.push(node(sets[sets.len() - 1], z));
    ProofPath::alternating(nodes, true)
}

fn restrictions(p: &Spots, a: Set, c: Set) -> u16 {
    if a.cells & c.cells != 0 {
        return 0;
    }
    digits(a.ds & c.ds)
        .filter(|&d| port(p, a, d).excludes(port(p, c, d)))
        .fold(0, |s, d| s | bit(d))
}

fn als_xz(b: &Board, p: &Spots, sets: &[Set]) -> Option<Deduction> {
    for (i, &a) in sets.iter().enumerate() {
        for &c in &sets[..i] {
            let r = restrictions(p, a, c);
            if r == 0 {
                continue;
            }
            let mut out = vec![];
            for z in digits(a.ds & c.ds) {
                if r & !bit(z) != 0 {
                    let v =
                        p[usize::from(z - 1)] & common(port(p, a, z).cells | port(p, c, z).cells);
                    out.extend(facts(v, z));
                }
            }
            if r.count_ones() == 2 {
                // Each set must miss exactly one restricted digit. Therefore
                // every nonrestricted digit must occur in that set.
                for s in [a, c] {
                    for z in digits(s.ds & !r) {
                        out.extend(facts(
                            p[usize::from(z - 1)] & common(port(p, s, z).cells),
                            z,
                        ));
                    }
                }
            }
            if let Some(mut s) = conclusion(
                b,
                if r.count_ones() == 2 {
                    "alsDoubleRcc"
                } else {
                    "alsXz"
                },
                a.cells | c.cells,
                a.ds | c.ds,
                out,
            ) {
                let common_targets = s
                    .eliminations
                    .iter()
                    .fold(0, |mask, fact| mask | bit(fact.digit))
                    & a.ds
                    & c.ds;
                let proof = s.proof();
                proof.groups = vec![als_group(b, a), als_group(b, c)];
                for x in digits(r) {
                    proof.groups.push(proof_group(
                        b,
                        ProofRole::Bridge,
                        port(p, a, x).cells | port(p, c, x).cells,
                        bit(x),
                    ));
                }
                for z in digits(common_targets) {
                    for x in digits(r & !bit(z)) {
                        proof.paths.push(als_path(p, &[a, c], &[x], z));
                    }
                }
                return Some(s);
            }
        }
    }
    None
}

// Each ALS misses just one digit. If its input RCC is absent, its
// other RCC is present and excludes the input RCC of the next ALS.
struct AlsGraph<'a> {
    b: &'a Board,
    p: &'a Spots,
    sets: &'a [Set],
    adj: Vec<Vec<(usize, u16)>>,
    min: usize,
    max: usize,
    budget: usize,
}
impl AlsGraph<'_> {
    fn walk(
        &mut self,
        path: &mut Vec<usize>,
        labels: &mut Vec<u8>,
        cells: u128,
    ) -> Option<Deduction> {
        let first = self.sets[path[0]];
        let i = *path.last()?;
        let tail = self.sets[i];
        if path.len() >= self.min {
            let ends = bit(labels[0]) | bit(*labels.last()?);
            for z in digits(first.ds & tail.ds & !ends) {
                // A strong discontinuity: both terminal propositions are
                // the exact same singleton. Assuming that placement false
                // propagates along the RCCs and requires it to be true.
                let endpoints = port(self.p, first, z).cells | port(self.p, tail, z).cells;
                if self.min > 3 && endpoints.is_power_of_two() {
                    let mut s = Deduction::fill(endpoints.trailing_zeros() as usize, z, None);
                    s.kind = Some("alsStrongLoop");
                    s.pattern = members(cells).collect();
                    s.digits = labels.clone();
                    s.digits.push(z);
                    self.describe(&mut s, path, labels, z);
                    return Some(s);
                }
                let v = self.p[usize::from(z - 1)]
                    & !cells
                    & common(port(self.p, first, z).cells | port(self.p, tail, z).cells);
                if let Some(mut s) = conclusion(
                    self.b,
                    if self.min == 3 {
                        "alsXyWing"
                    } else {
                        "alsRccChain"
                    },
                    cells,
                    0,
                    facts(v, z),
                ) {
                    s.digits = labels.clone();
                    s.digits.push(z);
                    self.describe(&mut s, path, labels, z);
                    return Some(s);
                }
            }
        }
        // Intersecting endpoints close this path; they are not reusable as
        // an intermediate ALS. Adjacent RCCs always join disjoint sets.
        if path.len() == self.max || (path.len() > 1 && first.cells & tail.cells != 0) {
            return None;
        }
        for k in 0..self.adj[i].len() {
            let (j, r) = self.adj[i][k];
            let overlap = self.sets[j].cells & cells;
            if overlap != 0
                && !(self.min > 3
                    && path.len() + 1 >= self.min
                    && !path.contains(&j)
                    && overlap.is_power_of_two()
                    && overlap & first.cells != 0)
            {
                continue;
            }
            for x in digits(r) {
                if labels.last() == Some(&x) {
                    continue;
                }
                self.budget = self.budget.checked_sub(1)?;
                path.push(j);
                labels.push(x);
                let res = self.walk(path, labels, cells | self.sets[j].cells);
                labels.pop();
                path.pop();
                if res.is_some() {
                    return res;
                }
            }
        }
        None
    }

    fn describe(&self, s: &mut Deduction, path: &[usize], labels: &[u8], z: u8) {
        let sets: Vec<_> = path.iter().map(|&i| self.sets[i]).collect();
        let proof = s.proof();
        proof.groups = sets.iter().map(|&set| als_group(self.b, set)).collect();
        proof.paths.push(als_path(self.p, &sets, labels, z));
    }
}
fn als_chain(b: &Board, p: &Spots, sets: &[Set], wing: bool) -> Option<Deduction> {
    let mut adj = vec![vec![]; sets.len()];
    for (i, &a) in sets.iter().enumerate() {
        for (j, &c) in sets[..i].iter().enumerate() {
            let r = restrictions(p, a, c);
            if r != 0 {
                adj[i].push((j, r));
                adj[j].push((i, r));
            }
        }
    }
    let mut g = AlsGraph {
        b,
        p,
        sets,
        adj,
        min: if wing { 3 } else { 4 },
        max: if wing { 3 } else { 6 },
        budget: PATH_BUDGET,
    };
    for (i, s) in sets.iter().enumerate() {
        if let Some(d) = g.walk(&mut vec![i], &mut vec![], s.cells) {
            return Some(d);
        }
        if g.budget == 0 {
            break;
        }
    }
    None
}

fn als_w(b: &Board, p: &Spots, sets: &[Set]) -> Option<Deduction> {
    let mut bridges: [Vec<(Atom, Atom)>; 9] = std::array::from_fn(|_| vec![]);
    for (a, c) in conjugates(b, p, true) {
        if a.d == c.d {
            bridges[usize::from(a.d - 1)].push((a, c));
        }
    }
    // A port can see the same bridge endpoints in every pairing.
    // Reuse one bitset per set and digit, preserving the original order.
    let visible: Vec<Spots> = sets
        .iter()
        .map(|&s| {
            let mut masks = [0; 9];
            for d in digits(s.ds) {
                let k = usize::from(d - 1);
                masks[k] = p[k] & common(port(p, s, d).cells);
            }
            masks
        })
        .collect();
    for (i, &a) in sets.iter().enumerate() {
        for (j, &c) in sets[..i].iter().enumerate() {
            if a.cells & c.cells != 0 {
                continue;
            }
            let shared = a.ds & c.ds;
            if shared.count_ones() < 2 {
                continue;
            }
            for x in digits(shared) {
                let k = usize::from(x - 1);
                let left = visible[i][k];
                let right = visible[j][k];
                if left == 0 || right == 0 {
                    continue;
                }
                for &(u, v) in &bridges[k] {
                    if (u.cells | v.cells) & (a.cells | c.cells) != 0 {
                        continue;
                    }
                    if !(u.cells & !left == 0 && v.cells & !right == 0
                        || v.cells & !left == 0 && u.cells & !right == 0)
                    {
                        continue;
                    }
                    for z in digits(shared & !bit(x)) {
                        let z_index = usize::from(z - 1);
                        let victims =
                            visible[i][z_index] & visible[j][z_index] & !(a.cells | c.cells);
                        if let Some(mut s) = conclusion(
                            b,
                            "alsWWing",
                            a.cells | c.cells | u.cells | v.cells,
                            bit(x) | bit(z),
                            facts(victims, z),
                        ) {
                            let (u, v) = if u.cells & !left == 0 && v.cells & !right == 0 {
                                (u, v)
                            } else {
                                (v, u)
                            };
                            let node = |a: Atom| proof_node(a.cells, a.d);
                            let proof = s.proof();
                            proof.groups = vec![
                                als_group(b, a),
                                als_group(b, c),
                                proof_group(b, ProofRole::Bridge, u.cells | v.cells, bit(x)),
                            ];
                            proof.paths.push(ProofPath::alternating(
                                [
                                    node(port(p, a, z)),
                                    node(port(p, a, x)),
                                    node(u),
                                    node(v),
                                    node(port(p, c, x)),
                                    node(port(p, c, z)),
                                ],
                                true,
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

fn ahs_sets(p: &Spots) -> Vec<Set> {
    let mut sets = BTreeSet::new();
    for h in HOUSE {
        let local = p.map(|s| s & h);
        let actual = local
            .iter()
            .enumerate()
            .filter(|(_, s)| **s != 0 && s.count_ones() <= MAX_SET_SIZE + 1)
            .fold(0_u128, |acc, (i, _)| acc | at(i));
        for ds in subsets(actual) {
            let n = ds.count_ones();
            if n > MAX_SET_SIZE {
                continue;
            }
            let cells = members(ds).fold(0, |s, j| s | local[j]);
            if cells.count_ones() == n + 1 {
                sets.insert((cells, ds as u16));
            }
        }
    }
    sets.into_iter()
        .map(|(cells, ds)| Set { cells, ds })
        .collect()
}

fn ahs_xz(b: &Board, sets: &[Set]) -> Option<Deduction> {
    for (i, &a) in sets.iter().enumerate() {
        for &c in &sets[..i] {
            // In each AHS at most one cell is occupied by an outside digit.
            // At these shared cells the two required digit sets conflict.
            let both = a.cells & c.cells;
            let x = members(both)
                .filter(|&i| b.masks[i] & a.ds & c.ds == 0)
                .fold(0, |s, i| s | at(i));
            if x == 0 {
                continue;
            }
            let mut out = remove(b, both & !x, !(a.ds | c.ds));
            if x.count_ones() == 2 {
                // The two outside slots must both be used up on the two Xs.
                out.extend(remove(b, a.cells & !x, !a.ds));
                out.extend(remove(b, c.cells & !x, !c.ds));
                out.extend(remove(b, x, !(a.ds | c.ds)));
            }
            if let Some(mut s) = conclusion(b, "ahsXz", a.cells | c.cells, a.ds | c.ds, out) {
                s.proof().groups = vec![
                    als_group(b, a),
                    als_group(b, c),
                    proof_group(b, ProofRole::Bridge, x, a.ds | c.ds),
                ];
                return Some(s);
            }
        }
    }
    None
}

// AHS experiment: k house digits in k+1 cells imply exactly one
// outside-digit placement. When there are just two such literals they
// form an exclusive pair even when they differ in both digit and cell.
#[derive(Clone, Copy)]
struct Choice {
    set: Set,
    events: [Atom; 2],
}
fn choices(b: &Board, sets: &[Set]) -> Vec<Choice> {
    let mut seen = BTreeSet::new();
    let mut out = vec![];
    for &s in sets {
        let mut events = members(s.cells)
            .flat_map(|i| digits(b.masks[i] & !s.ds).map(move |d| Atom::single(i, d)));
        let (Some(a), Some(c)) = (events.next(), events.next()) else {
            continue;
        };
        if events.next().is_none() && seen.insert((a, c)) {
            out.push(Choice {
                set: s,
                events: [a, c],
            });
        }
    }
    out
}

fn ahs_path(b: &Board, p: &Spots, choices: &[Choice], len: usize) -> Option<Deduction> {
    // Each oriented node represents (entry OR exit). Traversing a weak
    // link from this exit to the next entry propagates entry=false.
    let n = choices.len() * 2;
    let entry = |i: usize| choices[i / 2].events[i % 2];
    let exit = |i: usize| entry(i ^ 1);
    let mut edges = vec![vec![]; n];
    for (i, successors) in edges.iter_mut().enumerate() {
        for j in 0..n {
            if i / 2 != j / 2 && exit(i).excludes(entry(j)) {
                successors.push(j);
            }
        }
    }
    let mut budget = PATH_BUDGET;
    for root in 0..n {
        let mut stack = vec![vec![root]];
        while let Some(path) = stack.pop() {
            let i = *path.last()?;
            if path.len() == len {
                let u = entry(root);
                let v = exit(i);
                if u == v {
                    continue;
                }
                let cells = path.iter().fold(0, |s, &j| s | choices[j / 2].set.cells);
                if let Some(mut s) = conclusion(
                    b,
                    if len == 3 {
                        "ahsXyWing"
                    } else {
                        "ahsEventChain"
                    },
                    cells,
                    bit(u.d) | bit(v.d),
                    endpoint_elims(p, u, v),
                ) {
                    let proof = s.proof();
                    proof.groups = path
                        .iter()
                        .map(|&j| als_group(b, choices[j / 2].set))
                        .collect();
                    proof.paths.push(ProofPath::alternating(
                        path.iter()
                            .flat_map(|&j| [entry(j).proof(), exit(j).proof()]),
                        true,
                    ));
                    return Some(s);
                }
                continue;
            }
            for &j in edges[i].iter().rev() {
                if path.iter().any(|&k| {
                    k / 2 == j / 2
                        || [entry(k), exit(k)]
                            .iter()
                            .any(|&a| a == entry(j) || a == exit(j))
                }) {
                    continue;
                }
                // The XY variant uses two links on different digits.
                if len == 3
                    && (exit(i).d != entry(j).d || path.len() == 2 && exit(root).d == exit(i).d)
                {
                    continue;
                }
                budget = budget.checked_sub(1)?;
                let mut next = path.clone();
                next.push(j);
                stack.push(next);
            }
        }
    }
    None
}

fn ahs_w(b: &Board, p: &Spots, choices: &[Choice]) -> Option<Deduction> {
    let bridges = conjugates(b, p, false);
    for (i, left) in choices.iter().enumerate() {
        for right in &choices[..i] {
            if left.events.iter().any(|a| right.events.contains(a)) {
                continue;
            }
            for a in 0..2 {
                for c in 0..2 {
                    let u = left.events[a];
                    let v = right.events[c];
                    let outside = [left.events[1 - a], right.events[1 - c]];
                    for &(x, y) in &bridges {
                        if x.d != y.d
                            || [x, y]
                                .iter()
                                .any(|n| left.events.contains(n) || right.events.contains(n))
                        {
                            continue;
                        }
                        if !(u.excludes(x) && v.excludes(y) || u.excludes(y) && v.excludes(x)) {
                            continue;
                        }
                        if let Some(mut s) = conclusion(
                            b,
                            "ahsWWing",
                            left.set.cells | right.set.cells | x.cells | y.cells,
                            bit(u.d) | bit(v.d) | bit(outside[0].d) | bit(outside[1].d),
                            endpoint_elims(p, outside[0], outside[1]),
                        ) {
                            let (x, y) = if u.excludes(x) && v.excludes(y) {
                                (x, y)
                            } else {
                                (y, x)
                            };
                            let proof = s.proof();
                            proof.groups = vec![
                                als_group(b, left.set),
                                als_group(b, right.set),
                                proof_group(b, ProofRole::Bridge, x.cells | y.cells, bit(x.d)),
                            ];
                            proof.paths.push(ProofPath::alternating(
                                [outside[0], u, x, y, v, outside[1]].map(Atom::proof),
                                true,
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

pub(in crate::techniques) fn find<const INDEX: u8>(b: &Board) -> Option<Deduction> {
    let p = spots(b);
    match INDEX {
        41 | 42 => aic(b, &p, INDEX == 42),
        43 | 44 | 45 | 49 => {
            let sets = als_sets(b);
            match INDEX {
                43 => als_xz(b, &p, &sets),
                45 => als_w(b, &p, &sets),
                _ => als_chain(b, &p, &sets, INDEX == 44),
            }
        }
        46 | 47 | 48 | 50 => {
            let sets = ahs_sets(&p);
            if INDEX == 46 {
                ahs_xz(b, &sets)
            } else {
                let c = choices(b, &sets);
                if INDEX == 48 {
                    ahs_w(b, &p, &c)
                } else {
                    ahs_path(b, &p, &c, if INDEX == 47 { 3 } else { 4 })
                }
            }
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Synthetic candidate states around a known valid Latin Sudoku. All
    // explicitly set masks retain that solution; no private input is used.
    fn answer(i: usize) -> u8 {
        ((i / 9 * 3 + i / 27 + i % 9) % 9 + 1) as u8
    }
    fn board(entries: &[(usize, &str)]) -> Board {
        let mut b = Board::new(Grid::EMPTY);
        for &(i, s) in entries {
            b.masks[i] = s.bytes().fold(0, |m, d| m | bit(d - b'0'));
        }
        b
    }
    fn restrict(b: &mut Board, h: usize, ds: u16, allowed: &[usize]) {
        for i in members(HOUSE[h]) {
            if !allowed.contains(&i) {
                b.masks[i] &= !ds;
            }
        }
    }
    fn checked<const K: u8>(b: &Board) -> Deduction {
        for i in 0..81 {
            assert_ne!(b.masks[i] & bit(answer(i)), 0, "fixture lost answer at {i}");
        }
        let old = b.masks;
        let d = find::<K>(b).unwrap_or_else(|| panic!("no hit #{K}"));
        assert_eq!(old, b.masks);
        assert!(!d.pattern.is_empty());
        if let Some(f) = d.fill {
            assert_eq!(f.digit, answer(f.cell));
        }
        let mut m = b.masks;
        for f in &d.eliminations {
            assert_ne!(f.digit, answer(f.cell));
            assert_ne!(m[f.cell] & bit(f.digit), 0);
            m[f.cell] &= !bit(f.digit);
            assert_ne!(m[f.cell], 0);
        }
        assert!(find::<K>(&Board::new(Grid::EMPTY)).is_none());
        d
    }
    #[test]
    fn ordinary_and_grouped_inference() {
        checked::<41>(&board(&[(0, "15"), (3, "14"), (30, "45")]));
        let mut b = board(&[(39, "48"), (65, "48")]);
        restrict(&mut b, 3, bit(4), &[29, 30, 31]);
        let d = checked::<42>(&b);
        assert!(d.pattern.contains(&30) && d.pattern.contains(&31));
    }
    #[test]
    fn singly_and_doubly_linked_almost_locked_sets() {
        let b = board(&[(0, "14"), (3, "14")]);
        let d = checked::<43>(&b);
        assert_eq!(d.kind, Some("alsDoubleRcc"));
        assert!(d.eliminations.contains(&Fact { cell: 1, digit: 4 }));
        // Only digit 1 is restricted across these two ALSes. The extra
        // occurrence of 5 at r4c4 prevents it being a second RCC.
        let b = board(&[(0, "15"), (3, "14"), (30, "45")]);
        let d = checked::<43>(&b);
        assert!(d.eliminations.iter().any(|f| f.digit == 5));
    }
    #[test]
    fn three_set_wing_and_longer_rcc_chain() {
        let b = board(&[(0, "15"), (3, "14"), (30, "45")]);
        assert_eq!(checked::<44>(&b).kind, Some("alsXyWing"));
        let b = board(&[(0, "12"), (3, "14"), (30, "45"), (27, "25")]);
        assert_eq!(checked::<49>(&b).kind, Some("alsRccChain"));
    }
    #[test]
    fn strong_als_loop_fills_its_single_shared_endpoint() {
        let b = board(&[(0, "12"), (1, "23"), (2, "35"), (10, "45"), (9, "24")]);
        let cells = [at(0) | at(1), at(2), at(10), at(0) | at(9)];
        let sets = cells.map(|cells| Set {
            cells,
            ds: union(&b, cells),
        });
        let p = spots(&b);
        let mut g = AlsGraph {
            b: &b,
            p: &p,
            sets: &sets,
            adj: vec![
                vec![(1, bit(3))],
                vec![(2, bit(5))],
                vec![(3, bit(4))],
                vec![],
            ],
            min: 4,
            max: 6,
            budget: PATH_BUDGET,
        };
        for (i, d) in [3, 5, 4].into_iter().enumerate() {
            assert_ne!(restrictions(&p, sets[i], sets[i + 1]) & bit(d), 0);
        }
        let d = g.walk(&mut vec![0], &mut vec![], cells[0]).unwrap();
        assert_eq!(d.kind, Some("alsStrongLoop"));
        assert_eq!(
            d.fill,
            Some(Fact {
                cell: 0,
                digit: answer(0)
            })
        );
    }
    #[test]
    fn grouped_external_strong_bridge_for_als_wing() {
        let mut b = board(&[(39, "48"), (65, "48")]);
        restrict(&mut b, 3, bit(4), &[29, 30, 31]);
        let d = checked::<45>(&b);
        assert!(d.pattern.contains(&30) && d.pattern.contains(&31));
        // An uncovered bridge position invalidates that proof.
        b.masks[34] |= bit(4);
        assert!(find::<45>(&b).is_none());
    }
    #[test]
    fn hidden_sets_require_restricted_intersection() {
        let mut b = board(&[]);
        restrict(&mut b, 0, bit(1) | bit(2), &[0, 1, 2]);
        restrict(&mut b, 18, bit(2) | bit(4), &[1, 2, 9]);
        b.masks[2] &= !bit(2);
        let d = checked::<46>(&b);
        assert!(d.eliminations.contains(&Fact { cell: 1, digit: 9 }));
    }
    // One digit confined in its row to a and b. The only candidates
    // outside that digit are the two named events, so exactly one holds.
    fn two_event_house(b: &mut Board, a: usize, c: usize, x: u8, z: u8) {
        assert_eq!(a / 9, c / 9);
        let h = answer(a);
        assert_ne!(h, x);
        assert_ne!(h, z);
        restrict(b, a / 9, bit(h), &[a, c]);
        b.masks[a] = bit(h) | bit(x);
        b.masks[c] = bit(h) | bit(z);
    }
    #[test]
    fn distinct_hidden_three_and_four_pair_chains() {
        let mut b = board(&[]);
        two_event_house(&mut b, 0, 4, 4, 5);
        two_event_house(&mut b, 31, 34, 5, 9);
        two_event_house(&mut b, 61, 55, 9, 4);
        assert_eq!(checked::<47>(&b).kind, Some("ahsXyWing"));
        let mut c = board(&[]);
        two_event_house(&mut c, 0, 4, 9, 5);
        two_event_house(&mut c, 31, 34, 5, 9);
        two_event_house(&mut c, 61, 55, 9, 4);
        two_event_house(&mut c, 10, 14, 4, 9);
        assert_eq!(checked::<50>(&c).kind, Some("ahsEventChain"));
    }
    #[test]
    fn hidden_wing_requires_external_conjugate() {
        let mut b = board(&[]);
        two_event_house(&mut b, 0, 3, 9, 4);
        two_event_house(&mut b, 56, 60, 4, 9);
        restrict(&mut b, 3, bit(4), &[29, 30]);
        assert_eq!(checked::<48>(&b).kind, Some("ahsWWing"));
        b.masks[34] |= bit(4);
        assert!(find::<48>(&b).is_none());
    }
}
