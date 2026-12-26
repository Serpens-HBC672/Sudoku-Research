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
    for d in 1..=9 {
        let sites = places(b, bit(d));
        for h in (18..27).chain(0..18) {
            let set = sites & HOUSE[h];
            if (2..=3).contains(&set.count_ones()) {
                let nodes: Vec<_> = members(set).map(|i| i * 9 + d as usize - 1).collect();
                connect(&mut graph, space(h, d), &nodes);
            }
        }
    }
    for root in starts {
        if let Some(s) = walk(b, &graph, root) {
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

// Retain the first shortest route to a literal at each parity with
// the same set of guardians. Alternate routes through a component of
// unconditional strong links otherwise grow exponentially.
fn walk(b: &Board, graph: &[Vec<Edge>], root: usize) -> Option<Deduction> {
    let mut seen = std::collections::HashSet::new();
    let first = graph[root][0];
    let mut queue = std::collections::VecDeque::from([Path {
        nodes: vec![root, first.to],
        edges: vec![first],
        guards: vec![],
    }]);
    while let Some(path) = queue.pop_front() {
        for &edge in &graph[*path.nodes.last().unwrap()] {
            let Edge { to, space, guard } = edge;
            let closes = to == root;
            if (closes && path.nodes.len() % 2 == 0)
                || (!closes && path.nodes.contains(&to))
                || path.guards.contains(&to)
                || path.edges.iter().any(|e| e.space == space)
            {
                continue;
            }
            let mut guards = path.guards.clone();
            if let Some(g) = guard {
                if path.nodes.contains(&g) {
                    continue;
                }
                if let Err(pos) = guards.binary_search(&g) {
                    if !path.compatible(g) {
                        continue;
                    }
                    guards.insert(pos, g);
                }
            }
            if !seen.insert((to, path.nodes.len() % 2, guards.clone())) {
                continue;
            }
            let mut next = Path {
                nodes: path.nodes.clone(),
                edges: path.edges.clone(),
                guards,
            };
            next.nodes.push(to);
            next.edges.push(edge);
            if closes {
                if let Some(mut s) = next.conclusion(b) {
                    next.describe(&mut s);
                    return Some(s);
                }
            } else {
                queue.push_back(next);
            }
        }
    }
    None
}

impl Path {
    // The four supported conclusions require either one common digit
    // or guards in two mutually visible cells.
    fn compatible(&self, g: usize) -> bool {
        if self.guards.iter().all(|&x| x % 9 == g % 9) {
            return true;
        }
        let cells = self.guards.iter().fold(at(g / 9), |s, x| s | at(x / 9));
        cells.count_ones() <= 2 && members(cells).all(|i| cells & !(PEER[i] | at(i)) == 0)
    }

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
