//! Candidate-level proofs on the 324 exactly-one Sudoku constraints.
//! Every right link is either a surviving candidate, or a disjunction of
//! same-digit candidates in a real box/line intersection. There is no
//! solution lookup, guess-and-search, or unrestricted contradiction fallback.
use super::*;

const N: usize = 729;
const VARS: usize = 324;
// A slot can be deleted once. Each of the 324 constraints can therefore
// produce at most nine successive right links (plus one assumption).
type Link = u16;
const NONE: Link = Link::MAX;
const _: () = assert!(9 * VARS + 1 < NONE as usize);

fn id(c: usize, d: u8) -> usize {
    c * 9 + usize::from(d - 1)
}
fn fact(x: usize) -> Fact {
    Fact {
        cell: x / 9,
        digit: (x % 9) as u8 + 1,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Node {
    cells: u128,
    d: u8,
}
impl Node {
    fn single(x: usize) -> Self {
        Self {
            cells: at(x / 9),
            d: fact(x).digit,
        }
    }
    fn is_group(self) -> bool {
        self.cells.count_ones() > 1
    }
}

struct Model {
    /// Slot i means digit i+1 for a cell, or house position i for a house-digit.
    initial: [u16; VARS],
    ids: [[u16; 9]; VARS],
    refs: [[(u16, u16); 4]; N],
    active: Vec<usize>,
    weak: [Vec<u16>; N],
    pos: [u128; 9],
}
impl Model {
    fn new(b: &Board) -> Self {
        let mut m = Self {
            initial: [0; VARS],
            ids: [[0; 9]; VARS],
            refs: [[(0, 0); 4]; N],
            active: Vec::new(),
            weak: std::array::from_fn(|_| Vec::new()),
            pos: [0; 9],
        };
        for c in 0..81 {
            for d in digits(b.masks[c]) {
                let x = id(c, d);
                let digit = x % 9;
                m.active.push(x);
                m.pos[digit] |= at(c);
                let [r, k, h] = units(c);
                for (j, (v, s)) in [
                    (c, digit),
                    (81 + r * 9 + digit, c % 9),
                    (81 + k * 9 + digit, c / 9),
                    (81 + h * 9 + digit, c / 9 % 3 * 3 + c % 3),
                ]
                .into_iter()
                .enumerate()
                {
                    m.ids[v][s] = x as u16;
                    m.initial[v] |= 1 << s;
                    m.refs[x][j] = (v as u16, 1 << s);
                }
            }
        }
        for &x in &m.active {
            let f = fact(x);
            m.weak[x].extend(digits(b.masks[f.cell] & !bit(f.digit)).map(|d| id(f.cell, d) as u16));
            m.weak[x].extend(members(PEER[f.cell] & m.pos[x % 9]).map(|c| id(c, f.digit) as u16));
        }
        m
    }
    fn values(&self, v: usize, mask: u16) -> impl Iterator<Item = usize> + '_ {
        digits(mask).map(move |s| self.ids[v][usize::from(s - 1)] as usize)
    }
    fn right(&self, v: usize, live: u16, group: bool) -> Option<Node> {
        let size = live.count_ones();
        if size == 1 {
            return Some(Node::single(self.values(v, live).next()?));
        }
        if !group || v < 81 || !(2..=3).contains(&size) {
            return None;
        }
        let cells = self.values(v, live).fold(0, |s, x| s | at(x / 9));
        let home = (v - 81) / 9;
        // Rows/columns use a single box; a box uses a single row or column.
        let c = cells.trailing_zeros() as usize;
        if !units(c)
            .iter()
            .any(|&u| u != home && (u >= 18) != (home >= 18) && cells & !HOUSE[u] == 0)
        {
            return None;
        }
        Some(Node {
            cells,
            d: ((v - 81) % 9) as u8 + 1,
        })
    }
}

/// Reasons form a DAG in discovery order. A linear proof needs only a
/// back-pointer to its deepest cause. A fork stays a fork in any descendant.
/// This representation depends on proof structure, not the queue capacity.
#[derive(Default, Clone, Copy, Debug)]
struct Evidence {
    parent: Link,
    height: Link,
    forked: bool,
    grouped: bool,
    dynamic: bool,
    pattern: u128,
}
impl Evidence {
    fn include(&mut self, other: Self) {
        self.height = self.height.max(other.height);
        self.forked |= other.forked;
        self.grouped |= other.grouped;
        self.dynamic |= other.dynamic;
        self.pattern |= other.pattern;
    }
    fn matches(self, n: u8) -> bool {
        match n {
            58 | 59 => self.height >= 2 && !self.forked && self.grouped == (n == 59),
            61 | 62 => self.forked && self.grouped == (n == 62),
            60 => self.height >= 2 && self.dynamic,
            _ => false,
        }
    }
}
struct Run {
    no: [Link; N],
    yes: [Link; N],
    why: Vec<Evidence>,
    ends: Vec<(usize, Evidence)>,
}

impl Run {
    // Merge the actual dependencies of one cell/house constraint. Several
    // references along the same path do not make a braid. Nodes elsewhere
    // in the queue are never counted as evidence for a contradiction.
    fn evidence(&self, m: &Model, v: usize, removed: u16) -> Evidence {
        let mut e = Evidence::default();
        let mut causes = [NONE; 9];
        let mut len = 0;
        for x in m.values(v, removed) {
            let link = self.no[x];
            let reason = self.why[usize::from(link)];
            e.pattern |= at(x / 9);
            if reason.height > e.height {
                e.parent = link;
            }
            e.include(reason);
            if !causes[..len].contains(&link) {
                causes[len] = link;
                len += 1;
            }
        }
        e.dynamic |= m.initial[v].count_ones() >= 3 && len >= 2;
        if !e.forked && len >= 2 {
            e.forked = causes[..len].iter().any(|&link| {
                let mut ancestor = e.parent;
                while self.why[usize::from(ancestor)].height > self.why[usize::from(link)].height {
                    ancestor = self.why[usize::from(ancestor)].parent;
                }
                ancestor != link
            });
        }
        e
    }
}
#[derive(Clone, Copy)]
struct Options {
    static_links: bool,
    groups: bool,
}

/// Propagate one assumption using only the recorded weak links and forced
/// right links. 'no[x]' records the FIRST reason that actually removed x.
/// Thus proof edges point strictly backwards, and no unsupported/circular
/// link or an unnecessarily appended branch can qualify a result.
fn trace(m: &Model, start: usize, positive: bool, opt: Options) -> Run {
    let root = Node::single(start);
    let mut out = Run {
        no: [NONE; N],
        yes: [NONE; N],
        why: vec![Evidence {
            parent: NONE,
            height: 1,
            pattern: root.cells,
            ..Evidence::default()
        }],
        ends: Vec::new(),
    };
    if positive {
        out.yes[start] = 0
    }
    let mut queue = vec![root];
    let mut live = m.initial;
    let mut groups: [Vec<u128>; 9] = std::array::from_fn(|_| Vec::new());
    let mut next = 0;
    while next < queue.len() {
        let node = queue[next];
        let mut touched = [0u64; VARS.div_ceil(64)];
        let mut prune = |x: usize| {
            if out.no[x] != NONE {
                return;
            }
            out.no[x] = next as Link;
            for &(v, slot) in &m.refs[x] {
                let v = usize::from(v);
                live[v] &= !slot;
                if m.initial[v].count_ones() >= 2 {
                    touched[v / 64] |= 1 << (v % 64);
                }
            }
        };
        if next == 0 && !positive {
            prune(start);
        } else if node.is_group() {
            // OR(A,B) only attacks candidates incompatible with EVERY member.
            for c in members(common(node.cells) & m.pos[usize::from(node.d - 1)]) {
                prune(id(c, node.d));
            }
        } else {
            let x = id(node.cells.trailing_zeros() as usize, node.d);
            for &w in &m.weak[x] {
                prune(w as usize);
            }
        }
        // Visit each changed constraint once, in stable unit order.
        for v in touched
            .into_iter()
            .enumerate()
            .flat_map(|(k, word)| members(u128::from(word)).map(move |bit| 64 * k + bit))
        {
            let sz = m.initial[v].count_ones();
            let rem = live[v];
            if opt.static_links && sz != 2 {
                continue;
            }
            let right = m.right(v, rem, opt.groups);
            if rem != 0 && right.is_none() {
                continue;
            }
            if let Some(r) = right {
                // A true singleton or a narrower known disjunction already
                // proves this group. Most links need only one indexed lookup.
                if members(r.cells).any(|c| out.yes[id(c, r.d)] != NONE) {
                    continue;
                }
                if r.is_group() {
                    let known = &mut groups[usize::from(r.d - 1)];
                    if known.iter().any(|cells| cells & !r.cells == 0) {
                        continue;
                    }
                    known.push(r.cells);
                }
            }
            let mut e = out.evidence(m, v, m.initial[v] & !rem);
            if let Some(r) = right {
                let i = queue.len();
                e.height += 1;
                e.grouped |= r.is_group();
                e.pattern |= r.cells;
                if !r.is_group() {
                    out.yes[id(r.cells.trailing_zeros() as usize, r.d)] = i as Link;
                }
                queue.push(r);
                out.why.push(e);
            } else {
                out.ends.push((v, e));
            }
        }
        next += 1;
    }
    out
}

fn result(name: &'static str, e: Evidence, x: usize, yes: bool) -> Option<Deduction> {
    let f = fact(x);
    if yes {
        let mut d = Deduction::fill(f.cell, f.digit, None);
        d.kind = Some(name);
        d.pattern = members(e.pattern | at(f.cell)).collect();
        Some(d)
    } else {
        step(name, e.pattern, bit(f.digit), vec![f])
    }
}

fn branch(x: usize, positive: bool, e: Evidence, exhausted: Option<usize>) -> ProofBranch {
    let contradiction = exhausted.map(|v| {
        if v < 81 {
            ProofContradiction::Cell { cell: v }
        } else {
            ProofContradiction::House {
                house: (v - 81) / 9,
                digit: ((v - 81) % 9) as u8 + 1,
            }
        }
    });
    ProofBranch {
        assumption: fact(x),
        positive,
        cells: members(e.pattern).collect(),
        depth: e.height,
        contradiction,
    }
}

fn add_branches(s: &mut Deduction, branches: impl IntoIterator<Item = ProofBranch>) {
    let proof = s.proof();
    for branch in branches {
        proof
            .groups
            .push(ProofGroup::new(ProofRole::Assumption).candidates([branch.assumption]));
        proof.branches.push(branch);
    }
}

fn explains(run: &Run, x: usize, yes: bool) -> Option<Evidence> {
    run.why
        .get(usize::from(if yes { run.yes[x] } else { run.no[x] }))
        .copied()
}

/// An exhaustive alternative in a cell or house is not a guess: at least
/// one arm MUST hold. A conclusion is returned only if ALL arms imply it.
fn multiple(b: &Board, m: &Model) -> Option<Deduction> {
    let mut cache: Vec<Option<Run>> = (0..N).map(|_| None).collect();
    for v in 0..VARS {
        let source = m.initial[v];
        if source.count_ones() < 3 {
            continue;
        }
        let arms: Vec<_> = m.values(v, source).collect();
        for &x in &arms {
            cache[x].get_or_insert_with(|| {
                trace(
                    m,
                    x,
                    true,
                    Options {
                        static_links: true,
                        groups: false,
                    },
                )
            });
        }
        if arms
            .iter()
            .any(|&x| !cache[x].as_ref().unwrap().ends.is_empty())
        {
            continue;
        }
        if arms
            .iter()
            .all(|&x| cache[x].as_ref().unwrap().why.len() == 1)
        {
            continue; // No arm advances past its initial assumption.
        }
        for yes in [true, false] {
            for &x in &m.active {
                if arms.contains(&x) || b.masks[x / 9].count_ones() < 2 {
                    continue;
                }
                if let Some(e) =
                    intersection(arms.iter().map(|&a| cache[a].as_ref().unwrap()), x, yes)
                {
                    if e.height >= 2 {
                        let mut s = result(
                            if v < 81 {
                                "cellForcing"
                            } else {
                                "regionForcing"
                            },
                            e,
                            x,
                            yes,
                        )?;
                        add_branches(
                            &mut s,
                            arms.iter().filter_map(|&a| {
                                explains(cache[a].as_ref()?, x, yes)
                                    .map(|proof| branch(a, true, proof, None))
                            }),
                        );
                        return Some(s);
                    }
                }
            }
        }
    }
    None
}
fn intersection<'a>(arms: impl Iterator<Item = &'a Run>, x: usize, yes: bool) -> Option<Evidence> {
    let mut common = Evidence::default();
    for r in arms {
        let w = if yes { r.yes[x] } else { r.no[x] };
        if w == NONE {
            return None;
        }
        common.include(r.why[usize::from(w)]);
    }
    Some(common)
}
pub(in crate::techniques) fn find<const INDEX: u8>(b: &Board) -> Option<Deduction> {
    let m = Model::new(b);
    if INDEX == 57 {
        return multiple(b, &m);
    }
    let name = match INDEX {
        58 => "whip",
        59 => "gWhip",
        60 => "dynamicChain",
        61 => "braid",
        62 => "gBraid",
        _ => return None,
    };
    let groups = matches!(INDEX, 59 | 62);
    search::<INDEX>(b, &m, name, groups).or_else(|| {
        if INDEX == 60 {
            search::<60>(b, &m, "groupedDynamicChain", true)
        } else {
            None
        }
    })
}

fn search<const INDEX: u8>(
    b: &Board,
    m: &Model,
    name: &'static str,
    groups: bool,
) -> Option<Deduction> {
    let opt = Options {
        static_links: false,
        groups,
    };
    let matches = |e: &Evidence| e.matches(INDEX) && (!groups || e.grouped);
    for &x in &m.active {
        if b.masks[x / 9].count_ones() < 2 {
            continue;
        }
        let t = trace(m, x, true, opt);
        if let Some(&(v, e)) = t.ends.iter().find(|(_, e)| matches(e)) {
            let mut s = result(name, e, x, false)?;
            add_branches(&mut s, [branch(x, true, e, Some(v))]);
            return Some(s);
        }
        if INDEX == 60 {
            let f = trace(m, x, false, opt);
            if let Some(&(v, e)) = f.ends.iter().find(|(_, e)| matches(e)) {
                let mut s = result(name, e, x, true)?;
                add_branches(&mut s, [branch(x, false, e, Some(v))]);
                return Some(s);
            }
            if !t.ends.is_empty()
                || !f.ends.is_empty()
                || !t.why.iter().chain(&f.why).any(|e| e.dynamic)
            {
                continue;
            }
            for yes in [true, false] {
                for &y in &m.active {
                    if x == y || b.masks[y / 9].count_ones() < 2 {
                        continue;
                    }
                    if let Some(e) = intersection([&t, &f].into_iter(), y, yes) {
                        if matches(&e) {
                            let mut s = result(name, e, y, yes)?;
                            add_branches(
                                &mut s,
                                [(true, &t), (false, &f)].into_iter().filter_map(
                                    |(positive, run)| {
                                        explains(run, y, yes)
                                            .map(|proof| branch(x, positive, proof, None))
                                    },
                                ),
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

#[cfg(test)]
mod tests {
    use super::*;
    fn mask(s: &[u8]) -> u16 {
        s.iter().fold(0, |m, &d| m | bit(d))
    }
    fn board(entries: &[(usize, &[u8])]) -> Board {
        // Start from a full diagram, not a sea of artificial zero/singleton domains.
        let mut b = Board::new(Grid::EMPTY);
        for &(c, s) in entries {
            b.masks[c] = mask(s)
        }
        b
    }
    fn row_slots(b: &mut Board, row: usize, d: u8, slots: &[usize]) {
        for k in 0..9 {
            if !slots.contains(&k) {
                b.masks[9 * row + k] &= !bit(d)
            }
        }
    }
    fn proof(b: &Board, n: u8, x: usize) -> Option<Evidence> {
        trace(
            &Model::new(b),
            x,
            true,
            Options {
                groups: matches!(n, 59 | 62),
                static_links: false,
            },
        )
        .ends
        .into_iter()
        .map(|(_, e)| e)
        .find(|e| e.matches(n))
    }
    fn excludes(s: &Deduction, c: usize, d: u8) -> bool {
        s.eliminations.contains(&Fact { cell: c, digit: d })
    }
    #[test]
    fn three_cell_arms_must_all_conclude() {
        let mut b = board(&[(0, &[1, 2, 3]), (3, &[1, 9]), (4, &[2, 9]), (5, &[3, 9])]);
        let s = find::<57>(&b).unwrap();
        assert_eq!(s.kind, Some("cellForcing"));
        assert!(s
            .eliminations
            .iter()
            .all(|f| [1, 2, 3, 9].contains(&f.digit)));
        let target = id(8, 9);
        let check = |b: &Board| {
            let m = Model::new(b);
            let arms: Vec<_> = (1..=3)
                .map(|d| {
                    trace(
                        &m,
                        id(0, d),
                        true,
                        Options {
                            static_links: true,
                            groups: false,
                        },
                    )
                })
                .collect();
            intersection(arms.iter(), target, false).is_some()
        };
        assert!(check(&b));
        b.masks[5] |= bit(4);
        assert!(!check(&b)); // The third arm no longer forces a nine.
    }
    #[test]
    fn region_exhaustion_is_not_cell_exhaustion() {
        let mut b = board(&[(36, &[1, 9]), (30, &[1, 9]), (42, &[1, 9])]);
        row_slots(&mut b, 0, 1, &[0, 3, 6]);
        let m = Model::new(&b);
        let arms: Vec<_> = m
            .values(81, m.initial[81])
            .map(|x| {
                trace(
                    &m,
                    x,
                    true,
                    Options {
                        static_links: true,
                        groups: false,
                    },
                )
            })
            .collect();
        assert_eq!(arms.len(), 3);
        assert!(intersection(arms.iter(), id(40, 9), false).is_some());
        let s = find::<57>(&b).unwrap();
        assert_eq!(s.kind, Some("regionForcing"));
    }
    #[test]
    fn whip_has_a_connected_last_link() {
        let mut b = board(&[(1, &[1, 2]), (2, &[1, 2])]);
        assert!(proof(&b, 58, id(0, 1)).is_some());
        assert!(excludes(&find::<58>(&b).unwrap(), 0, 1));
        b.masks[2] |= bit(3);
        assert!(proof(&b, 58, id(0, 1)).is_none());
    }
    #[test]
    fn grouped_whip_needs_the_whole_intersection() {
        let mut b = board(&[]);
        row_slots(&mut b, 1, 1, &[1, 3, 4]);
        row_slots(&mut b, 2, 1, &[1, 5]);
        assert!(proof(&b, 59, id(0, 1)).unwrap().grouped);
        assert!(excludes(&find::<59>(&b).unwrap(), 0, 1));
        b.masks[9 + 7] |= bit(1); // Now the surviving disjunction straddles two boxes.
        assert!(proof(&b, 59, id(0, 1)).is_none());
    }
    #[test]
    fn braid_requires_two_indispensable_branches() {
        let mut b = board(&[(3, &[1, 2]), (27, &[1, 3]), (30, &[2, 3])]);
        let e = proof(&b, 61, id(0, 1)).unwrap();
        assert!(e.forked);
        assert!(!e.matches(58));
        assert!(excludes(&find::<61>(&b).unwrap(), 0, 1));
        b.masks[27] |= bit(4);
        assert!(proof(&b, 61, id(0, 1)).is_none());
    }
    #[test]
    fn grouped_braid_requires_both_group_and_fork() {
        let mut b = board(&[(3, &[1, 2]), (21, &[1, 2])]);
        row_slots(&mut b, 1, 1, &[1, 3, 4]);
        let e = proof(&b, 62, id(0, 1)).unwrap();
        assert!(e.grouped && !e.matches(59) && !e.matches(61));
        assert!(excludes(&find::<62>(&b).unwrap(), 0, 1));
        b.masks[21] |= bit(3);
        assert!(proof(&b, 62, id(0, 1)).is_none());
    }
    #[test]
    fn dynamic_requires_a_new_link_not_a_static_bivalue() {
        let mut b = board(&[(1, &[1, 2]), (9, &[1, 3]), (10, &[2, 3, 4]), (11, &[1, 4])]);
        assert!(proof(&b, 60, id(0, 1)).unwrap().dynamic);
        assert!(excludes(&find::<60>(&b).unwrap(), 0, 1));
        b.masks[10] |= bit(5);
        assert!(proof(&b, 60, id(0, 1)).is_none());
    }
}
