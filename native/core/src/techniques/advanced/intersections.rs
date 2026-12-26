use super::*;
use crate::board::ALL;

// A digit may occur on one flank and in the intersection, never on
// both flanks. Equality of union size and cell count then locks all
// the digits, including those present only in an auxiliary set.
pub(in crate::techniques) fn sue(b: &Board) -> Option<Deduction> {
    let open = (0..81)
        .filter(|&i| b.masks[i].count_ones() >= 2)
        .fold(0, |s, i| s | at(i));
    for (u, &region) in HOUSE.iter().enumerate().skip(18) {
        for (v, &line) in HOUSE.iter().enumerate().take(18) {
            let overlap = line & region & open;
            if overlap.count_ones() < 2 {
                continue;
            }
            for middle in subsets(overlap).filter(|s| s.count_ones() >= 2) {
                let m = union(b, middle);
                if m.count_ones() < middle.count_ones() + 2 {
                    continue;
                }
                let flank = |zone| {
                    subsets(zone)
                        .filter_map(|s| {
                            let mask = union(b, s);
                            (mask.count_ones() > s.count_ones() && (mask & m).count_ones() >= 2)
                                .then_some((s, mask))
                        })
                        .collect::<Vec<_>>()
                };
                let side = flank(region & open & !line);
                for (a, x) in flank(line & open & !region) {
                    for &(c, y) in &side {
                        let group = middle | a | c;
                        let mask = x | y | m;
                        if x & y != 0 || group.count_ones() != mask.count_ones() {
                            continue;
                        }
                        let mut out = vec![];
                        for d in digits(mask) {
                            let p = places(b, bit(d));
                            out.extend(facts(p & !group & common(p & group), d));
                        }
                        if let Some(mut s) = step("sueDeCoq", group, mask, out) {
                            s.unit = Some(v);
                            s.target = Some(u);
                            s.proof().groups = vec![
                                proof_group(b, ProofRole::Bridge, middle, m),
                                proof_group(b, ProofRole::Set, a, x).houses([v]),
                                proof_group(b, ProofRole::Set, c, y).houses([u]),
                            ];
                            return Some(s);
                        }
                    }
                }
            }
        }
    }
    None
}

// For each digit the row and column either use the stem or occupy
// distinct, non-attacking cells. At least one outside leaf must be
// used in the latter case because the two inside arms share a box.
fn supports(p: u128, stem: usize) -> Vec<u128> {
    let [r, c, _] = units(stem);
    let mut out = vec![];
    for i in members(p & HOUSE[r]) {
        for j in members(p & HOUSE[c] & !PEER[i]) {
            out.push(at(i) | at(j));
        }
    }
    out
}

pub(in crate::techniques) fn fireworks(b: &Board) -> Option<Deduction> {
    let open = places(b, ALL);
    for stem in members(open) {
        let [r, c, region] = units(stem);
        let row = HOUSE[r] & !HOUSE[region];
        let col = HOUSE[c] & !HOUSE[region];
        for mask in subsets(b.masks[stem].into()).filter(|m| (2..=3).contains(&m.count_ones())) {
            let mask = mask as u16;
            let p = places(b, mask);
            if (p & row).count_ones() != 1 || (p & col).count_ones() != 1 {
                continue;
            }
            let group = at(stem) | (p & (row | col));
            if mask.count_ones() == 3 {
                if let Some(mut s) = step("triple", group, mask, remove(b, group, !mask)) {
                    describe_firework(b, &mut s, stem, p & row, p & col, mask);
                    return Some(s);
                }
                continue;
            }
            // Dual fireworks: intersect the exclusions of every
            // compatible pair of row/column placements.
            let mut ds = digits(mask);
            let (d, e) = (ds.next()?, ds.next()?);
            let (x, y) = (places(b, bit(d)), places(b, bit(e)));
            let (left, right) = (supports(x, stem), supports(y, stem));
            let (mut vx, mut vy) = (x, y);
            let mut possible = false;
            for &a in &left {
                for &z in &right {
                    if a & z != 0 {
                        continue;
                    }
                    possible = true;
                    vx &= members(a).fold(z, |s, i| s | PEER[i]);
                    vy &= members(z).fold(a, |s, i| s | PEER[i]);
                }
            }
            if possible {
                let mut out = facts(vx, d);
                out.extend(facts(vy, e));
                if let Some(mut s) = step("dual", group, mask, out) {
                    s.unit = Some(r);
                    s.target = Some(c);
                    describe_firework(b, &mut s, stem, p & row, p & col, mask);
                    return Some(s);
                }
            }
        }
    }
    quadruple(b, open)
}

fn describe_firework(b: &Board, s: &mut Deduction, stem: usize, row: u128, col: u128, mask: u16) {
    let [r, c, region] = units(stem);
    s.proof().groups = vec![
        proof_group(b, ProofRole::Pivot, at(stem), mask).houses([region]),
        proof_group(b, ProofRole::Wing, row, mask).houses([r]),
        proof_group(b, ProofRole::Wing, col, mask).houses([c]),
    ];
}

// For each digit the pivot row and column must both be satisfied.
// Without a placement on the three corners, the two placements would
// have to be distinct cells of the pivot box, which is impossible.
fn firework_mask(b: &Board, pivot: usize, leaves: u128) -> u16 {
    let [r, c, h] = units(pivot);
    let lines = HOUSE[r] | HOUSE[c];
    let mut mask = union(b, leaves | at(pivot)) & !union(b, lines & !HOUSE[h] & !leaves);
    for i in members(lines) {
        if b.grid.0[i] != 0 {
            mask &= !bit(b.grid.0[i]);
        }
    }
    mask
}

pub(super) fn quadruple(b: &Board, open: u128) -> Option<Deduction> {
    // Opposite corners in different bands and stacks. Both diagonals
    // are visited by choosing the upper pivot first.
    for p in members(open) {
        for q in members(open).filter(|&q| q / 27 > p / 27 && q % 9 / 3 != p % 9 / 3) {
            let leaves = at(p / 9 * 9 + q % 9) | at(q / 9 * 9 + p % 9);
            if leaves & open != leaves {
                continue;
            }
            let x = firework_mask(b, p, leaves);
            if x.count_ones() < 2 {
                continue;
            }
            let y = firework_mask(b, q, leaves);
            if y.count_ones() < 2 || (x | y).count_ones() < 4 {
                continue;
            }
            for a in pairs(x) {
                if b.masks[p] & a == 0 {
                    continue;
                }
                for z in pairs(y & !a) {
                    if b.masks[q] & z == 0 {
                        continue;
                    }
                    // Four distinct digits must occupy four corners once
                    // each. Neither pair can occupy the opposite pivot.
                    let mut out = remove(b, at(p), !a);
                    out.extend(remove(b, at(q), !z));
                    out.extend(remove(b, leaves, !(a | z)));
                    for (i, pair) in [(p, a), (q, z)] {
                        let [r, c, h] = units(i);
                        // If a digit uses a leaf, its other line still
                        // needs a placement in this pivot box.
                        out.extend(remove(b, HOUSE[h] & !(HOUSE[r] | HOUSE[c]), pair));
                    }
                    if !super::large_patterns::has_safe_actions(b, &out) {
                        continue;
                    }
                    let mut s = step("quadruple", leaves | at(p) | at(q), a | z, out)?;
                    for (i, pair) in [(p, a), (q, z)] {
                        s.proof()
                            .groups
                            .push(proof_group(b, ProofRole::Pivot, at(i), pair).houses(units(i)));
                        s.proof()
                            .groups
                            .push(proof_group(b, ProofRole::Wing, leaves, pair));
                    }
                    return Some(s);
                }
            }
        }
    }
    None
}
