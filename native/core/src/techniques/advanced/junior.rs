//! Junior Exocet extensions. The three cross-lines certify the geometry.
//! Reason only about placements of the two base digits, never completions
//! of the grid. Swappable components require uniqueness of the givens.
use super::large_patterns::{all_sites, has_safe_actions, orient};
use super::*;

#[derive(Clone, Copy)]
struct Frame {
    base: [usize; 2],
    digits: u16,
    targets: [u128; 2],
    cross: u128,
    lines: u128,
}

impl Frame {
    fn cells(self) -> u128 {
        self.targets[0] | self.targets[1] | at(self.base[0]) | at(self.base[1])
    }
    fn twin(self, other: Self) -> bool {
        self.lines == other.lines
            && self.digits == other.digits
            && self.digits.count_ones() == 4
            && self.cells() & other.cells() == 0
    }
}

// Outside the base band no base digit may occupy all three cross-lines.
// Inside, using the digit at the base therefore forces it into a target.
fn confined(sites: u128, lines: [u128; 3]) -> bool {
    for i in members(sites & lines[0]) {
        let rest = sites & !PEER[i];
        for j in members(rest & lines[1]) {
            if rest & lines[2] & !PEER[j] != 0 {
                return false;
            }
        }
    }
    true
}

// A target may straddle two cells only if a non-base digit is locked
// into this pair. In either case at most one base digit can occupy it.
fn target(b: &Board, sites: &[u128; 9], pair: u128, ds: u16) -> Option<u128> {
    let live = members(pair)
        .filter(|&i| b.masks[i] & ds != 0)
        .fold(0, |s, i| s | at(i));
    if live == 0 || members(pair).any(|i| b.grid.0[i] != 0 && bit(b.grid.0[i]) & ds != 0) {
        return None;
    }
    if live.is_power_of_two() {
        return Some(live);
    }
    let locked = digits(union(b, pair) & !ds).any(|d| {
        let p = sites[usize::from(d - 1)];
        HOUSE.iter().any(|h| h & p == pair)
    });
    locked.then_some(live)
}

fn frames(b: &Board, sites: &[u128; 9]) -> Vec<Frame> {
    let mut out = vec![];
    for swap in [false, true] {
        let cell = |r, c| orient(swap, r, c);
        let line = |c| HOUSE[if swap { c } else { 9 + c }];
        for r in 0..9 {
            let band =
                (r / 3 * 3..r / 3 * 3 + 3).fold(0, |s, i| s | HOUSE[if swap { 9 + i } else { i }]);
            for gap in 0..9 {
                let base = [
                    cell(r, gap / 3 * 3 + (gap + 1) % 3),
                    cell(r, gap / 3 * 3 + (gap + 2) % 3),
                ];
                let ds = b.masks[base[0]] | b.masks[base[1]];
                if !(3..=4).contains(&ds.count_ones())
                    || base.iter().any(|&i| b.masks[i].count_ones() < 2)
                {
                    continue;
                }
                let other = |stack| {
                    (stack * 3..stack * 3 + 3).filter_map(|c| {
                        let pair = line(c) & band & !HOUSE[if swap { 9 + r } else { r }];
                        target(b, sites, pair, ds).map(|t| (c, t))
                    })
                };
                for (left, x) in other((gap / 3 + 1) % 3) {
                    for (right, y) in other((gap / 3 + 2) % 3) {
                        let cols = [line(gap), line(left), line(right)];
                        let lines = cols[0] | cols[1] | cols[2];
                        let cross = lines & !band;
                        if digits(ds).all(|d| confined(sites[usize::from(d - 1)] & cross, cols)) {
                            out.push(Frame {
                                base,
                                digits: ds,
                                targets: [x, y],
                                cross,
                                lines,
                            });
                        }
                    }
                }
            }
        }
    }
    out
}

// Each template has one occurrence in every row, column and box.
// The board's live masks already exclude peers of placed digits.
fn templates(sites: u128, base: usize) -> Vec<u128> {
    fn visit(free: u128, rows: u16, used: u128, out: &mut Vec<u128>) {
        if rows == 0 {
            out.push(used);
            return;
        }
        let r = rows.trailing_zeros() as usize;
        for i in members(free & HOUSE[r]) {
            visit(free & !PEER[i], rows & (rows - 1), used | at(i), out)
        }
    }
    let mut out = vec![];
    visit(
        sites & !PEER[base],
        crate::board::ALL ^ (1 << (base / 9)),
        at(base),
        &mut out,
    );
    out
}

/// In the union of two disjoint digit templates, swapping a connected
/// component preserves all houses. Every component must touch a given.
/// This tests X-rule incompatibility directly, without a diagonal heuristic.
fn anchored(pair: u128, givens: u128) -> bool {
    let mut reached = pair & givens;
    let mut fringe = reached;
    while fringe != 0 {
        let i = fringe.trailing_zeros() as usize;
        fringe &= fringe - 1;
        let added = PEER[i] & pair & !reached;
        reached |= added;
        fringe |= added;
    }
    reached == pair
}

#[derive(Clone, Copy)]
struct Pair([(usize, u128); 2]);

fn alternatives(b: &Board, sites: &[u128; 9], frame: Frame, givens: u128) -> Vec<Pair> {
    let [a, c] = frame.base;
    let choices = |i: usize| {
        digits(b.masks[i])
            .map(|d| {
                let k = usize::from(d - 1);
                (k, templates(sites[k], i))
            })
            .collect::<Vec<_>>()
    };
    let mut out = vec![];
    let right = choices(c);
    for (d, first) in choices(a) {
        for (e, second) in &right {
            if d == *e {
                continue;
            }
            for &p in &first {
                for &q in second {
                    if p & q != 0 {
                        continue;
                    }
                    if !frame
                        .targets
                        .iter()
                        .all(|t| ((p | q) & t).is_power_of_two())
                    {
                        continue;
                    }
                    if anchored(p | q, givens) {
                        out.push(Pair([(d, p), (*e, q)]))
                    }
                }
            }
        }
    }
    out
}

struct Support<'a> {
    sites: &'a [u128; 9],
    allowed: [u128; 9],
    any: bool,
}

impl Support<'_> {
    // Project a joint placement onto each still-open digit. Every house
    // must retain a position. A single remaining position reserves a mirror
    // cell. Never recurse into another technique or assume a missing digit.
    fn record(&mut self, first: Pair, second: Option<Pair>) {
        let mut chosen = [0; 9];
        let mut used = 0;
        for (d, p) in first
            .0
            .into_iter()
            .chain(second.into_iter().flat_map(|s| s.0))
        {
            if chosen[d] == p {
                continue;
            }
            if chosen[d] != 0 || p & used != 0 {
                return;
            }
            chosen[d] = p;
            used |= p;
        }
        let mut fixed = used;
        for (d, &all) in self.sites.iter().enumerate() {
            if chosen[d] != 0 {
                continue;
            }
            let free = all & !used;
            let mut must = 0;
            for h in HOUSE {
                let positions = free & h;
                if positions == 0 {
                    return;
                }
                if positions.is_power_of_two() && (all & h) != positions {
                    must |= positions;
                }
            }
            if fixed & must != 0 {
                return;
            }
            chosen[d] = must;
            fixed |= must;
        }
        for (d, &p) in chosen.iter().enumerate() {
            // For a selected digit, all nine occurrences are known.
            self.allowed[d] |= if p & used != 0 {
                p
            } else {
                p | (self.sites[d] & !fixed)
            };
        }
        self.any = true;
    }
    fn finding(&self, b: &Board, a: Frame, twin: Option<Frame>) -> Option<Deduction> {
        if !self.any {
            return None;
        }
        let mut out = Vec::new();
        for (d, &all) in self.sites.iter().enumerate() {
            let lost = all & !self.allowed[d];
            if members(lost).any(|i| b.grid.0[i] != 0) {
                return None;
            }
            out.extend(facts(lost, d as u8 + 1));
        }
        if !has_safe_actions(b, &out) {
            return None;
        }
        let cells = a.cells() | a.cross | twin.map_or(0, |f| f.cells() | f.cross);
        let mut s = step(
            if twin.is_some() {
                "doubleJuniorExocet"
            } else {
                "juniorExocetLinked"
            },
            cells,
            a.digits,
            out,
        )?;
        for frame in std::iter::once(a).chain(twin) {
            let groups = &mut s.proof().groups;
            groups.push(proof_group(
                b,
                ProofRole::Base,
                at(frame.base[0]) | at(frame.base[1]),
                frame.digits,
            ));
            groups.extend(
                frame
                    .targets
                    .map(|set| proof_group(b, ProofRole::Target, set, frame.digits)),
            );
            groups.push(proof_group(b, ProofRole::Cover, frame.cross, frame.digits));
        }
        Some(s)
    }
}

pub(super) fn find(b: &Board) -> Option<Deduction> {
    let sites = all_sites(b);
    let frames = frames(b, &sites);
    let givens = (0..81)
        .filter(|&i| b.givens.0[i] != 0)
        .fold(0, |s, i| s | at(i));
    if givens == 0 {
        return None;
    }
    let cache: Vec<_> = frames.iter().map(|_| std::cell::OnceCell::new()).collect();
    let get = |i: usize| cache[i].get_or_init(|| alternatives(b, &sites, frames[i], givens));
    for (i, &a) in frames.iter().enumerate() {
        let pairs = get(i);
        if pairs.is_empty() {
            continue;
        }
        for (j, &other) in frames.iter().enumerate().skip(i + 1) {
            if !a.twin(other) {
                continue;
            }
            let mut s = Support {
                sites: &sites,
                allowed: [0; 9],
                any: false,
            };
            for &p in pairs {
                for &q in get(j) {
                    s.record(p, Some(q))
                }
            }
            if let Some(d) = s.finding(b, a, Some(other)) {
                return Some(d);
            }
        }
        let mut s = Support {
            sites: &sites,
            allowed: [0; 9],
            any: false,
        };
        for &p in pairs {
            s.record(p, None)
        }
        if let Some(d) = s.finding(b, a, None) {
            return Some(d);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn each_swappable_component_needs_its_own_given() {
        let a = at(0) | at(3) | at(9) | at(12);
        let b = at(41) | at(44) | at(50) | at(53);
        assert!(anchored(a | b, at(0) | at(41)));
        assert!(!anchored(a | b, at(0) | at(12)));
    }
}
