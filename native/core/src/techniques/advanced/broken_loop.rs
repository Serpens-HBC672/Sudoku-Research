//! Broken Loop (Sudoku Studio af01a1a7). A space is either a cell
//! or a house/digit constraint. If every guardian were false each
//! traversed space would require exactly one of its two loop literals.
//! This cannot alternate around an odd cycle.
use super::*;
use crate::board::ALL;

const N: usize = 81 * 9;
fn fact(id: usize) -> Fact {
    Fact {
        cell: id / 9,
        digit: (id % 9 + 1) as u8,
    }
}
fn space(h: usize, d: u8) -> usize {
    81 + 9 * h + d as usize - 1
}

#[derive(Clone, Copy)]
struct Edge {
    to: usize,
    space: usize,
    guard: Option<usize>,
}

fn connect(graph: &mut [Vec<Edge>], space: usize, nodes: &[usize]) {
    if !(2..=3).contains(&nodes.len()) {
        return;
    }
    for &from in nodes {
        for &to in nodes {
            if from == to {
                continue;
            }
            let guard = nodes.iter().copied().find(|&n| n != from && n != to);
            graph[from].push(Edge { to, space, guard });
        }
    }
}

pub(in crate::techniques) fn broken_loop(b: &Board) -> Option<Deduction> {
    find(b, |_| true)
}

fn find(b: &Board, accept: impl Fn(&Deduction) -> bool) -> Option<Deduction> {
    if !b.masks.iter().any(|m| m.count_ones() == 2) {
        return None;
    }
    let mut graph = vec![vec![]; N];
    let mut starts = vec![];
    for (i, &m) in b.masks.iter().enumerate() {
        if !(2..=3).contains(&m.count_ones()) {
            continue;
        }
        let nodes: Vec<_> = digits(m).map(|d| i * 9 + d as usize - 1).collect();
        if nodes.len() == 2 {
            starts.push(nodes[0]);
        }
        connect(&mut graph, i, &nodes);
    }
    let sites: [u128; 9] = std::array::from_fn(|i| places(b, 1 << i));
    for d in 1..=9 {
        let sites = sites[d as usize - 1];
        for h in (18..27).chain(0..18) {
            let set = sites & HOUSE[h];
            if (2..=3).contains(&set.count_ones()) {
                let nodes: Vec<_> = members(set).map(|i| i * 9 + d as usize - 1).collect();
                connect(&mut graph, space(h, d), &nodes);
            }
        }
    }
    let mut search = Search::default();
    for root in starts {
        if let Some(s) = search.walk(b, &graph, &sites, root, &accept) {
            return Some(s);
        }
    }
    None
}

struct Path {
    nodes: Vec<usize>,
    edges: Vec<Edge>,
    guards: Vec<usize>,
}

// Canonical guardian set. With more than two cells all guardians must
// have one digit. Otherwise keep exact masks for the two cells in order.
#[derive(Clone, Copy, Default, PartialEq, Eq, Hash)]
struct Guards {
    cells: u128,
    first: u16,
    rest: u16,
}

impl Guards {
    fn mask(self, cell: usize) -> u16 {
        if self.cells & at(cell) == 0 {
            0
        } else if cell == self.cells.trailing_zeros() as usize {
            self.first
        } else {
            self.rest
        }
    }

    fn contains(self, node: usize) -> bool {
        self.mask(node / 9) & (1 << (node % 9)) != 0
    }

    fn adding(mut self, node: usize, sites: &[u128; 9]) -> Option<Self> {
        let cell = node / 9;
        let digit = 1 << (node % 9);
        let cells = self.cells | at(cell);
        let mask = self.first | self.rest | digit;
        if cells.count_ones() > 2 || cells & !(at(cell) | PEER[cell]) != 0 {
            // Neither Type 1 nor a two-cell Type 3/4 can ever be reached.
            // Adding guardians can only shrink the common Type 2 targets.
            if !mask.is_power_of_two() || common(cells) & sites[node % 9] == 0 {
                return None;
            }
        }
        let first = self.cells.trailing_zeros() as usize;
        if cell < first {
            self.rest = self.first;
            self.first = digit;
        } else if cell == first {
            self.first |= digit;
        } else {
            self.rest |= digit;
        }
        self.cells = cells;
        Some(self)
    }

    fn nodes(self) -> Vec<usize> {
        members(self.cells)
            .flat_map(|i| digits(self.mask(i)).map(move |d| i * 9 + d as usize - 1))
            .collect()
    }
}

// One entry per accepted BFS extension. Parent indices keep the complete
// path available for cycle checks without copying it at every fork.
#[derive(Clone, Copy)]
struct Visit {
    edge: Edge,
    parent: Option<usize>,
    guards: Guards,
    odd: bool,
}

#[derive(Default)]
struct Search {
    queue: Vec<Visit>,
    seen: std::collections::HashSet<(usize, bool, Guards)>,
}

impl Search {
    fn walk(
        &mut self,
        b: &Board,
        graph: &[Vec<Edge>],
        sites: &[u128; 9],
        root: usize,
        accept: &impl Fn(&Deduction) -> bool,
    ) -> Option<Deduction> {
        self.seen.clear();
        self.queue.clear();
        self.queue.push(Visit {
            edge: graph[root][0],
            parent: None,
            guards: Guards::default(),
            odd: false,
        });
        let mut head = 0;
        while head < self.queue.len() {
            let visit = self.queue[head];
            'edge: for &edge in &graph[visit.edge.to] {
                let Edge { to, space, guard } = edge;
                let closes = to == root;
                if (closes && !visit.odd) || visit.guards.contains(to) || guard == Some(root) {
                    continue;
                }
                let mut guards = visit.guards;
                if let Some(g) = guard {
                    let Some(next) = guards.adding(g, sites) else {
                        continue;
                    };
                    guards = next;
                }
                let mut cursor = Some(head);
                while let Some(i) = cursor {
                    let prev = &self.queue[i];
                    if prev.edge.space == space || prev.edge.to == to || guard == Some(prev.edge.to)
                    {
                        continue 'edge;
                    }
                    cursor = prev.parent;
                }
                // Retain the first shortest route at each parity and guardian set.
                if !self.seen.insert((to, visit.odd, guards)) {
                    continue;
                }
                if closes {
                    if guards.cells == 0 {
                        continue;
                    }
                    let mut path = Path {
                        nodes: vec![],
                        edges: vec![edge],
                        guards: guards.nodes(),
                    };
                    if let Some(mut s) = path.conclusion(b) {
                        if !accept(&s) {
                            continue;
                        }
                        let mut cursor = Some(head);
                        while let Some(i) = cursor {
                            path.edges.push(self.queue[i].edge);
                            cursor = self.queue[i].parent;
                        }
                        path.edges.reverse();
                        path.nodes.push(root);
                        path.nodes.extend(path.edges.iter().map(|e| e.to));
                        path.describe(&mut s);
                        return Some(s);
                    }
                } else {
                    self.queue.push(Visit {
                        edge,
                        parent: Some(head),
                        guards,
                        odd: !visit.odd,
                    });
                }
            }
            head += 1;
        }
        None
    }
}

impl Path {
    fn conclusion(&self, b: &Board) -> Option<Deduction> {
        let (&first, rest) = self.guards.split_first()?;
        let f = fact(first);
        if rest.is_empty() {
            let mut s = Deduction::fill(f.cell, f.digit, None);
            s.kind = Some("type1");
            return Some(s);
        }
        let cells = self.guards.iter().fold(0, |s, x| s | at(x / 9));
        let mask = self.guards.iter().fold(0, |m, &x| m | bit(fact(x).digit));
        if mask.is_power_of_two() {
            if let Some(s) = step("type2", cells, mask, remove(b, common(cells), mask)) {
                return Some(s);
            }
        }
        if cells.count_ones() != 2 {
            return None;
        }
        let houses = || {
            units(f.cell)
                .into_iter()
                .filter(|&h| cells & !HOUSE[h] == 0)
        };
        if self.guards.len() == 2 && mask.count_ones() == 2 {
            for h in houses() {
                let pool = HOUSE[h] & !cells & places(b, ALL);
                for aux in subsets(pool) {
                    let locked = mask | union(b, aux);
                    if locked.count_ones() != aux.count_ones() + 1 {
                        continue;
                    }
                    if let Some(mut s) =
                        step("type3", cells | aux, locked, remove(b, pool & !aux, locked))
                    {
                        s.proof()
                            .groups
                            .push(proof_group(b, ProofRole::Set, aux, locked).houses([h]));
                        return Some(s);
                    }
                }
            }
        }
        let common_digits = members(cells).fold(ALL & !mask, |m, i| m & b.masks[i]);
        for d in digits(common_digits) {
            for h in houses() {
                if union(b, HOUSE[h] & !cells) & bit(d) != 0 {
                    continue;
                }
                let mut out = vec![];
                for i in members(cells) {
                    let keep = self
                        .guards
                        .iter()
                        .filter(|g| **g / 9 == i)
                        .fold(bit(d), |m, &g| m | bit(fact(g).digit));
                    out.extend(remove(b, at(i), !keep));
                }
                if let Some(mut s) = step("type4", cells, mask | bit(d), out) {
                    s.proof()
                        .groups
                        .push(proof_group(b, ProofRole::Bridge, cells, bit(d)).houses([h]));
                    return Some(s);
                }
            }
        }
        None
    }

    fn describe(&self, s: &mut Deduction) {
        let loop_cells = self.nodes.iter().fold(0, |a, i| a | at(i / 9));
        let roofs = self.guards.iter().fold(0, |a, i| a | at(i / 9));
        let extras = s.pattern.iter().fold(0, |a, &i| a | at(i));
        s.pattern = members(loop_cells | roofs | extras).collect();
        let mask = self
            .nodes
            .iter()
            .chain(&self.guards)
            .fold(0, |m, &i| m | bit(fact(i).digit));
        s.digits = digits(s.digits.iter().fold(mask, |m, &d| m | bit(d))).collect();
        let proof = s.proof();
        proof.groups.push(
            ProofGroup::new(ProofRole::Base)
                .cells(members(loop_cells))
                .candidates(self.nodes[..self.nodes.len() - 1].iter().copied().map(fact)),
        );
        proof.groups.push(
            ProofGroup::new(ProofRole::Guardian)
                .cells(members(roofs))
                .candidates(self.guards.iter().copied().map(fact)),
        );
        let mut links = vec![];
        for (pair, edge) in self.nodes.windows(2).zip(&self.edges) {
            links.push(if edge.guard.is_some() {
                LinkKind::Weak
            } else {
                LinkKind::Strong
            });
            if edge.space >= 81 {
                proof.groups.push(
                    ProofGroup::new(ProofRole::Cover)
                        .houses([(edge.space - 81) / 9])
                        .candidates(pair.iter().copied().chain(edge.guard).map(fact)),
                );
            }
        }
        proof.paths.push(ProofPath {
            nodes: self
                .nodes
                .iter()
                .copied()
                .map(fact)
                .map(|f| ProofNode::single(f.cell, f.digit))
                .collect(),
            links,
        });
    }
}

#[test]
fn distinct_constraints_and_no_unguarded_claim() {
    let mut spaces = std::collections::BTreeSet::from_iter(0..81);
    for h in 0..27 {
        for d in 1..=9 {
            assert!(spaces.insert(space(h, d)));
        }
    }
    assert_eq!(spaces.len(), 324);
    let mut b = Board::new(Grid::EMPTY);
    b.masks.fill(0);
    for i in [0, 3, 9, 12] {
        b.masks[i] = 3;
    }
    assert!(broken_loop(&b).is_none());
}

#[test]
fn row_and_column_with_same_index_can_both_occur() {
    // Sudoku Studio #825. Restrict acceptance to the later Type 2
    // so an earlier Type 4 cannot hide a missing path.
    let grid = Grid::parse(
        "..5974..3..4..579.739..8.454.6.531.9..1.493..398.6145..175.28.4.42.86...8.34.7...",
    )
    .unwrap();
    let mut b = Board::new(grid);
    for drc in [
        212, 218, 618, 621, 124, 224, 125, 229, 629, 234, 744, 258, 259, 297, 697, 198,
    ] {
        let i = (drc / 10 % 10 - 1) * 9 + drc % 10 - 1;
        b.masks[i] &= !bit((drc / 100) as u8);
    }
    let s = find(&b, |s| {
        s.kind == Some("type2") && s.eliminations.contains(&Fact { cell: 73, digit: 6 })
    })
    .unwrap();
    assert_eq!(s.eliminations, [Fact { cell: 73, digit: 6 }]);
    let Check::Unique(solution) = crate::check(&grid).unwrap() else {
        panic!()
    };
    s.apply(&b, &solution).unwrap();
}

#[test]
fn guardian_masks_preserve_assignments_and_prune_only_dead_sets() {
    let sites = [0; 9];
    let one = Guards::default().adding(9, &sites).unwrap();
    let pair = one.adding(1, &sites).unwrap();
    assert_eq!(pair.nodes(), vec![1, 9]);
    assert_eq!(pair.adding(0, &sites).unwrap().nodes(), vec![0, 1, 9]);
    assert!(pair.adding(18, &sites).is_none());
    let same = one.adding(0, &sites).unwrap();
    assert!(same.adding(18, &sites).is_none());
    let targets = [at(3); 9];
    assert_eq!(same.adding(18, &targets).unwrap().nodes(), vec![0, 9, 18]);
}
