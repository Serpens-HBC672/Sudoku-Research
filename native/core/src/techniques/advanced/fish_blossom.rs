//! The proofs here use only candidates. A house supplies one occurrence of
//! each missing digit; an n-cell ALS in a house can omit just one of n+1 digits.
use super::*;
mod guardians;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

pub(in crate::techniques) fn find<const INDEX: u8>(b: &Board) -> Option<Deduction> {
    match INDEX {
        51 => blossom(b),
        52..=54 => complex_fish(b, usize::from(INDEX - 49)),
        55 => Inference::new(b).flower_loop(b),
        56 => {
            let g = Inference::with_als(b, 5);
            g.complex_aic(b).or_else(|| guardians::find(&g, b))
        }
        _ => None,
    }
}

#[derive(Clone)]
struct Petal {
    cells: u128,
    ds: u16,
}

fn petals(b: &Board, max: u32) -> Vec<Petal> {
    let live = (0..81)
        .filter(|&i| (2..=max + 1).contains(&b.masks[i].count_ones()))
        .fold(0, |s, i| s | at(i));
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for h in HOUSE {
        for cells in subsets(h & live) {
            let n = cells.count_ones();
            if n > max {
                continue;
            }
            let ds = union(b, cells);
            if ds.count_ones() == n + 1 && seen.insert(cells) {
                out.push(Petal { cells, ds });
            }
        }
    }
    out
}

fn removables(b: &Board, d: u8) -> u128 {
    (0..81)
        .filter(|&c| b.masks[c] & bit(d) != 0 && b.masks[c] != bit(d))
        .fold(0, |s, c| s | at(c))
}

fn blossom(b: &Board) -> Option<Deduction> {
    let petals = petals(b, 4);
    let pos: [u128; 9] = std::array::from_fn(|i| places(b, bit(i as u8 + 1)));
    for (stem, &ds) in b.masks.iter().enumerate() {
        if !(2..=5).contains(&ds.count_ones()) {
            continue;
        }
        for z in digits(0x1ff ^ ds) {
            // Work victim-first; different stem branches need not have disjoint
            // petals. They are mutually exclusive hypotheses, not simultaneous ALSs.
            let mut live = removables(b, z) & !at(stem);
            let mut choices = Vec::new();
            for a in digits(ds) {
                let mut branch = Vec::new();
                let mut allowed = 0;
                for p in &petals {
                    if p.ds & (bit(a) | bit(z)) != bit(a) | bit(z)
                        || p.cells & at(stem) != 0
                        || p.cells & pos[usize::from(a - 1)] & !PEER[stem] != 0
                    {
                        continue;
                    }
                    let victims = live & common(p.cells & pos[usize::from(z - 1)]) & !p.cells;
                    if victims != 0 {
                        allowed |= victims;
                        branch.push((victims, p.cells));
                    }
                }
                live &= allowed;
                if live == 0 {
                    break;
                }
                choices.push(branch);
            }
            if let Some(victim) = members(live).next() {
                let mut witness = at(stem);
                let mut victims = removables(b, z) & !at(stem);
                let mut proof = Proof::default();
                proof
                    .groups
                    .push(proof_group(b, ProofRole::Pivot, at(stem), ds));
                for (d, branch) in digits(ds).zip(&choices) {
                    let &(v, c) = branch.iter().find(|(v, _)| v & at(victim) != 0)?;
                    witness |= c;
                    victims &= v;
                    proof
                        .groups
                        .push(proof_group(b, ProofRole::Set, c, bit(d) | bit(z)));
                    proof.paths.push(ProofPath::alternating(
                        [
                            ProofNode::single(stem, d),
                            proof_node(c & pos[usize::from(d - 1)], d),
                            proof_node(c & pos[usize::from(z - 1)], z),
                        ],
                        false,
                    ));
                }
                let mut s = step("alsPetals", witness, ds | bit(z), facts(victims, z))?;
                s.proof = Some(Box::new(proof));
                return Some(s);
            }
        }
    }
    None
}

// These Franken fish have parallel base lines, with optionally one disjoint
// box replacing a line on either side. Fins may be outside the named covers
// if every victim sees all of them. No use of a fin is assumed in the proof.
fn complex_fish(b: &Board, k: usize) -> Option<Deduction> {
    for d in 1..=9 {
        let p = places(b, bit(d));
        let targets = removables(b, d);
        if targets == 0 || p.count_ones() < (2 * k + 1) as u32 {
            continue;
        }
        for flip in [false, true] {
            let base_lines: [u128; 9] =
                std::array::from_fn(|i| HOUSE[usize::from(flip) * 9 + i] & p);
            let covers: [u128; 9] = std::array::from_fn(|i| HOUSE[usize::from(!flip) * 9 + i] & p);
            let boxes: [u128; 9] = std::array::from_fn(|i| HOUSE[18 + i] & p);
            for base_box in [None].into_iter().chain((0..9).map(Some)) {
                let extra = base_box.map_or(0, |i| boxes[i]);
                if base_box.is_some() && extra.count_ones() < 2 {
                    continue;
                }
                let available = base_lines
                    .iter()
                    .enumerate()
                    .filter(|&(_, s)| s.count_ones() >= 2 && s & extra == 0)
                    .fold(0u128, |a, (i, _)| a | at(i));
                for bs in subsets(available)
                    .filter(|s| s.count_ones() as usize == k - usize::from(base_box.is_some()))
                {
                    let mut all = extra;
                    let mut bases = [0u128; 5];
                    let mut n = 0;
                    for i in members(bs) {
                        all |= base_lines[i];
                        bases[n] = base_lines[i];
                        n += 1;
                    }
                    if base_box.is_some() {
                        bases[n] = extra;
                    }
                    for &box_cover in [0u128].iter().chain(&boxes) {
                        if box_cover == 0 && base_box.is_none() {
                            continue;
                        }
                        if box_cover != 0 && (all & box_cover).count_ones() < 2 {
                            continue;
                        }
                        if box_cover != 0 && extra != 0 && extra == box_cover {
                            continue;
                        }
                        let slots = k - usize::from(box_cover != 0);
                        let outside = all & !box_cover;
                        // A missing cover line must have *all* its outside
                        // candidates in one fin box. Bin the omittable lines
                        // by that box, instead of testing every victim.
                        let mut all_lines = 0u16;
                        let mut omittable = [0u16; 9];
                        for (i, &line) in covers.iter().enumerate() {
                            let seen = line & outside;
                            if seen == 0 {
                                continue;
                            }
                            all_lines |= 1 << i;
                            let bx = units(seen.trailing_zeros() as usize)[2] - 18;
                            if seen & !boxes[bx] == 0 {
                                omittable[bx] |= 1 << i;
                            }
                        }
                        if all_lines.count_ones() < slots as u32 {
                            continue;
                        }
                        let surplus = all_lines.count_ones() - slots as u32;
                        for (fi, &possible) in omittable.iter().enumerate() {
                            if surplus == 0 && fi != 0 || possible.count_ones() < surplus {
                                continue;
                            }
                            for missing in std::iter::once(0)
                                .chain(subsets(u128::from(possible)))
                                .filter(|s| s.count_ones() == surplus)
                            {
                                let mut cover = box_cover;
                                let mut core = [0u128; 5];
                                let mut q = 0;
                                for i in members(u128::from(all_lines) ^ missing) {
                                    cover |= covers[i];
                                    core[q] = covers[i];
                                    q += 1;
                                }
                                if box_cover != 0 {
                                    core[q] = box_cover;
                                }
                                let fins = all & !cover;
                                let victims = targets & cover & !all & common(fins);
                                if victims == 0 {
                                    continue;
                                }
                                // Exclude reducible padding: each side must
                                // genuinely connect; a proper subset of bases
                                // must use more covers than its own size.
                                if !irreducible(&bases[..k], &core[..k]) {
                                    continue;
                                }
                                let mut s = step(
                                    if fins == 0 {
                                        "franken"
                                    } else {
                                        "finnedFranken"
                                    },
                                    all,
                                    bit(d),
                                    facts(victims, d),
                                )?;
                                let base_houses = members(bs)
                                    .map(|i| usize::from(flip) * 9 + i)
                                    .chain(base_box.map(|i| 18 + i));
                                let cover_houses = members(u128::from(all_lines) ^ missing)
                                    .map(|i| usize::from(!flip) * 9 + i)
                                    .chain(
                                        boxes
                                            .iter()
                                            .position(|&p| p == box_cover && p != 0)
                                            .map(|i| 18 + i),
                                    );
                                let groups = &mut s.proof().groups;
                                groups.extend([
                                    proof_group(b, ProofRole::Base, all & cover, bit(d))
                                        .houses(base_houses),
                                    ProofGroup::new(ProofRole::Cover).houses(cover_houses),
                                ]);
                                if fins != 0 {
                                    groups.push(proof_group(b, ProofRole::Fin, fins, bit(d)));
                                }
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

fn irreducible(bases: &[u128], covers: &[u128]) -> bool {
    let k = bases.len();
    let mut adj = [0u16; 5];
    for (i, &base) in bases.iter().enumerate() {
        for (j, &cover) in covers.iter().enumerate() {
            if base & cover != 0 {
                adj[i] |= 1 << j;
            }
        }
        if adj[i].count_ones() < 2 {
            return false;
        }
    }
    let all = (1usize << k) - 1;
    let mut unions = [0u16; 32];
    for s in 1..all {
        unions[s] = unions[s & (s - 1)] | adj[s.trailing_zeros() as usize];
        if unions[s].count_ones() <= s.count_ones() {
            return false;
        }
    }
    true
}

#[derive(Clone, Copy)]
struct Group {
    cells: u128,
    d: u8,
}

struct Inference {
    nodes: Vec<Group>,
    ids: BTreeMap<(u128, u8), usize>,
    // [(destination, supporting cells, non-atomic evidence)]
    strong: Vec<Vec<(usize, u128, bool)>>,
    weak: Vec<Vec<usize>>,
    complex: bool,
}

#[derive(Clone, Copy)]
struct Trace {
    prev: usize,
    support: u128,
    depth: u8,
    complex: bool,
}

impl Inference {
    fn id(&mut self, cells: u128, d: u8) -> usize {
        if let Some(&i) = self.ids.get(&(cells, d)) {
            return i;
        }
        let i = self.nodes.len();
        self.nodes.push(Group { cells, d });
        self.ids.insert((cells, d), i);
        self.strong.push(Vec::new());
        self.weak.push(Vec::new());
        i
    }

    fn link(&mut self, a: Group, b: Group, witness: u128, extended: bool) {
        let i = self.id(a.cells, a.d);
        let j = self.id(b.cells, b.d);
        if i == j || self.strong[i].iter().any(|&(n, _, _)| n == j) {
            return;
        }
        self.strong[i].push((j, witness, extended));
        self.strong[j].push((i, witness, extended));
        self.complex |= extended;
    }

    fn new(b: &Board) -> Self {
        Self::with_als(b, 3)
    }
    fn with_als(b: &Board, max: u32) -> Self {
        let mut g = Self {
            nodes: Vec::new(),
            ids: BTreeMap::new(),
            strong: Vec::new(),
            weak: Vec::new(),
            complex: false,
        };
        let pos: [u128; 9] = std::array::from_fn(|i| places(b, bit(i as u8 + 1)));
        for (c, &m) in b.masks.iter().enumerate() {
            let cs = at(c);
            for d in digits(m) {
                g.id(cs, d);
            }
            if m.count_ones() == 2 {
                let mut ds = digits(m);
                g.link(
                    Group {
                        cells: cs,
                        d: ds.next().unwrap(),
                    },
                    Group {
                        cells: cs,
                        d: ds.next().unwrap(),
                    },
                    cs,
                    false,
                );
            }
        }
        for (di, &positions) in pos.iter().enumerate() {
            let d = di as u8 + 1;
            for &h in &HOUSE {
                let s = h & positions;
                if s.count_ones() == 2 {
                    let i = s & s.wrapping_neg();
                    g.link(Group { cells: i, d }, Group { cells: s ^ i, d }, s, false);
                } else if (3..=6).contains(&s.count_ones()) {
                    // Each half of the partition is an OR proposition. Require
                    // a second house for each non-singleton group so it can link out.
                    for &other in &HOUSE {
                        if other == h {
                            continue;
                        }
                        let a = s & other;
                        let z = s & !other;
                        if a == 0 || z == 0 || a.count_ones() > 3 || z.count_ones() > 3 {
                            continue;
                        }
                        if z.count_ones() > 1 && !HOUSE.iter().any(|&h2| h2 != h && z & !h2 == 0) {
                            continue;
                        }
                        g.link(Group { cells: a, d }, Group { cells: z, d }, s, true);
                    }
                }
            }
        }
        for p in petals(b, max).iter().filter(|p| p.cells.count_ones() >= 2) {
            for mask in pairs(p.ds) {
                let mut ds = digits(mask);
                let x = ds.next().unwrap();
                let y = ds.next().unwrap();
                let a = Group {
                    cells: p.cells & pos[usize::from(x - 1)],
                    d: x,
                };
                let z = Group {
                    cells: p.cells & pos[usize::from(y - 1)],
                    d: y,
                };
                g.link(a, z, p.cells, true);
            }
        }
        // Even a graph with only elementary links can join two
        // different escapes from a rectangle or a triplet oddagon.
        let mut by_digit: [Vec<usize>; 9] = std::array::from_fn(|_| Vec::new());
        for (i, a) in g.nodes.iter().enumerate() {
            by_digit[usize::from(a.d - 1)].push(i);
        }
        for (i, &a) in g.nodes.iter().enumerate() {
            let visible = common(a.cells);
            for &j in &by_digit[usize::from(a.d - 1)] {
                if g.nodes[j].cells & !visible == 0 {
                    g.weak[i].push(j);
                }
            }
            if a.cells.count_ones() == 1 {
                let c = a.cells.trailing_zeros() as usize;
                for d in digits(b.masks[c] & !bit(a.d)) {
                    g.weak[i].push(g.ids[&(a.cells, d)]);
                }
            }
        }
        g
    }

    // The vertex (group,truth) represents a proposition about the group,
    // not a claim that each member of a group is individually true.
    fn trace(&self, start: usize, on: bool, flower_stem: Option<u128>) -> Vec<Trace> {
        let root = start * 2 + usize::from(on);
        let mut tr = vec![
            Trace {
                prev: usize::MAX,
                support: 0,
                depth: 0,
                complex: false
            };
            self.nodes.len() * 2
        ];
        tr[root].prev = root;
        let mut queue = VecDeque::from([root]);
        while let Some(lit) = queue.pop_front() {
            let from = lit / 2;
            let t = tr[lit];
            if t.depth >= 9 {
                continue;
            }
            if lit != root && flower_stem == Some(self.nodes[from].cells) {
                continue;
            }
            let mut visit = |next: usize, witness: u128, extended: bool| {
                let n = next * 2 + usize::from(lit % 2 == 0);
                if tr[n].prev != usize::MAX {
                    return;
                }
                if lit == root && flower_stem == Some(self.nodes[next].cells) {
                    return;
                }
                tr[n] = Trace {
                    prev: lit,
                    support: witness,
                    depth: t.depth + 1,
                    complex: t.complex || extended,
                };
                queue.push_back(n);
            };
            if lit % 2 == 1 {
                for &j in &self.weak[from] {
                    visit(j, 0, false);
                }
            } else {
                for &(j, s, extended) in &self.strong[from] {
                    visit(j, s, extended);
                }
            }
        }
        tr
    }

    fn witness(&self, tr: &[Trace], mut lit: usize) -> u128 {
        let mut s = 0;
        loop {
            s |= self.nodes[lit / 2].cells | tr[lit].support;
            if tr[lit].prev == lit {
                return s;
            }
            lit = tr[lit].prev;
        }
    }

    fn proof_path(&self, tr: &[Trace], mut literal: usize) -> ProofPath {
        let mut nodes = Vec::with_capacity(tr[literal].depth as usize + 1);
        loop {
            let group = self.nodes[literal / 2];
            nodes.push(proof_node(group.cells, group.d));
            let previous = tr[literal].prev;
            if previous == literal {
                nodes.reverse();
                return ProofPath::alternating(nodes, literal % 2 == 0);
            }
            literal = previous;
        }
    }

    fn complex_aic(&self, b: &Board) -> Option<Deduction> {
        if !self.complex {
            return None;
        }
        for (i, &g) in self.nodes.iter().enumerate() {
            if g.cells.count_ones() != 1 {
                continue;
            }
            let c = g.cells.trailing_zeros() as usize;
            if b.masks[c].count_ones() < 2 {
                continue;
            }
            for assumption in [false, true] {
                let tr = self.trace(i, assumption, None);
                let end = i * 2 + usize::from(!assumption);
                if !tr[end].complex || tr[end].depth < 3 {
                    continue;
                }
                let proof = self.witness(&tr, end);
                let mut s = if assumption {
                    step("complexWeakLoop", proof, bit(g.d), facts(at(c), g.d))?
                } else {
                    Deduction::fill(c, g.d, None)
                };
                if !assumption {
                    s.kind = Some("complexStrongLoop");
                    s.pattern = members(proof).collect();
                }
                s.proof().paths.push(self.proof_path(&tr, end));
                s.proof()
                    .groups
                    .push(ProofGroup::new(ProofRole::Set).cells(members(proof)));
                return Some(s);
            }
        }
        None
    }

    fn flower_loop(&self, b: &Board) -> Option<Deduction> {
        if !self.complex {
            return None;
        }
        for (c, &m) in b.masks.iter().enumerate() {
            if !(3..=5).contains(&m.count_ones()) {
                continue;
            }
            let stem = at(c);
            let roots: Vec<_> = digits(m).map(|d| self.ids[&(stem, d)]).collect();
            let mut branch_traces = Vec::new();
            let mut ring = 0;
            let mut ring_path = None;
            let mut victims: BTreeSet<usize> = BTreeSet::new();
            for (k, &root) in roots.iter().enumerate() {
                let tr = self.trace(root, true, Some(stem));
                if ring == 0 {
                    // A genuine alternate path ties two different candidates of
                    // the stem: the trivial in-cell exclusion was suppressed.
                    for &other in &roots {
                        let t = tr[other * 2];
                        if other != root && t.depth >= 3 && t.complex {
                            ring = self.witness(&tr, other * 2);
                            ring_path = Some(self.proof_path(&tr, other * 2));
                            break;
                        }
                    }
                }
                if k == 0 {
                    victims.extend(self.nodes.iter().enumerate().filter_map(|(idx, g)| {
                        let t = tr[idx * 2];
                        let mask = b.masks[g.cells.trailing_zeros() as usize];
                        (g.cells.count_ones() == 1
                            && g.cells != stem
                            && mask.count_ones() >= 2
                            && t.depth > 0)
                            .then_some(idx)
                    }));
                } else {
                    victims.retain(|&idx| tr[idx * 2].depth > 0);
                }
                if victims.is_empty() {
                    break;
                }
                branch_traces.push(tr);
            }
            if branch_traces.len() != roots.len() || ring == 0 {
                continue;
            }
            if let Some(&i) = victims.iter().next() {
                let g = self.nodes[i];
                let proof = branch_traces
                    .iter()
                    .fold(ring, |s, tr| s | self.witness(tr, i * 2));
                let mut s = step("cellBlossomLoop", proof, m | bit(g.d), facts(g.cells, g.d))?;
                let diagram = s.proof();
                diagram
                    .groups
                    .push(proof_group(b, ProofRole::Pivot, stem, m));
                diagram.paths.extend(ring_path);
                diagram
                    .paths
                    .extend(branch_traces.iter().map(|tr| self.proof_path(tr, i * 2)));
                return Some(s);
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn diagram(full: bool, cells: &[(usize, u16)]) -> Board {
        let mut board = Board::new(Grid::EMPTY);
        if !full {
            board.masks.fill(0);
        }
        for &(i, v) in cells {
            board.masks[i] = v;
        }
        board
    }
    #[test]
    fn blossom_requires_one_witness_for_every_stem_value() {
        let ds = |a, b| bit(a) | bit(b);
        let mut b = diagram(
            false,
            &[
                (0, bit(1) | bit(2) | bit(3)),
                (4, ds(1, 7)),
                (9, ds(2, 7)),
                (1, ds(3, 7)),
                (2, ds(7, 8)),
            ],
        );
        // Victim 2 sees 4 via row, and both 1 and 9 via box.
        let s = find::<51>(&b).unwrap();
        assert!(s.eliminations.contains(&Fact { cell: 2, digit: 7 }));
        b.masks[0] |= bit(9);
        assert!(
            !find::<51>(&b).is_some_and(|s| s.eliminations.contains(&Fact { cell: 2, digit: 7 }))
        );
    }

    fn fish_diagram(k: usize) -> Board {
        // An alternating cycle of k base rows and k cover units. The
        // right-hand top box replaces the last cover column; its two
        // intersections occupy *different* columns.
        let rows: &[usize] = match k {
            3 => &[0, 3, 1],
            4 => &[0, 3, 6, 1],
            _ => &[0, 3, 6, 4, 1],
        };
        let mut b = diagram(false, &[(26, bit(1) | bit(9))]);
        for (i, &r) in rows.iter().enumerate() {
            let left = if i == 0 { 6 } else { i - 1 };
            let right = if i == k - 1 { 7 } else { i };
            b.masks[r * 9 + left] = bit(1);
            b.masks[r * 9 + right] = bit(1);
        }
        b
    }

    #[test]
    fn genuine_box_cover_at_orders_three_four_and_five() {
        for k in 3..=5 {
            let b = fish_diagram(k);
            let s = complex_fish(&b, k).unwrap();
            assert_eq!(s.eliminations, vec![Fact { cell: 26, digit: 1 }]);
            assert_eq!(s.kind, Some("franken"));
            // Every base/candidate incidence is necessary to an irreducible cycle.
            let mut missing = b.clone();
            missing.masks[3 * 9] = 0;
            assert!(complex_fish(&missing, k).is_none());
        }
    }

    #[test]
    fn finned_franken_victim_must_see_every_fin() {
        let mut b = fish_diagram(4);
        b.masks[8] = bit(1); // still covered by the box
        b.masks[3 * 9 + 8] = bit(1); // extra fin, victim sees it in col 9
        let s = find::<53>(&b).unwrap();
        assert_eq!(s.kind, Some("finnedFranken"));
        assert!(s.eliminations.contains(&Fact { cell: 26, digit: 1 }));
    }

    #[test]
    fn stem_ring_and_its_other_branch_both_have_to_reach_victim() {
        let mut b = diagram(
            true,
            &[
                (0, bit(1) | bit(2) | bit(3)),
                (4, bit(1) | bit(4)),
                (5, bit(2) | bit(4)),
                (1, bit(3) | bit(4)),
                (2, bit(4) | bit(8)),
            ],
        );
        let g = Inference::new(&b);
        let s = g.flower_loop(&b).unwrap();
        assert!(s.eliminations.iter().all(|f| f.digit == 4));
        b.masks[1] |= bit(9); // third branch no longer forces 4
        assert!(find::<55>(&b).is_none());
    }

    #[test]
    fn als_strong_link_changes_digit_in_a_complex_alternating_chain() {
        let mut b = diagram(
            true,
            &[
                (0, bit(1) | bit(2)),
                (4, bit(2) | bit(3)),
                (40, bit(3) | bit(1)),
                (36, bit(1) | bit(5) | bit(6)),
            ],
        );
        let g = Inference::new(&b);
        let target = g.ids[&(at(36), 1)];
        let proof = g.trace(target, true, None);
        assert!(proof[target * 2].complex);
        assert!(find::<56>(&b).is_some());
        b.masks[40] |= bit(8); // no forced 1 on the far end
        let g = Inference::new(&b);
        assert_eq!(
            g.trace(g.ids[&(at(36), 1)], true, None)[g.ids[&(at(36), 1)] * 2].depth,
            0
        );
    }
}
