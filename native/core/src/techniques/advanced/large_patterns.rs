//! Rank-zero and geometric deductions. Capacities are at-most-one constraints;
//! a conclusion needs a certificate on the current pencilmarks, never a solution.
use super::*;

pub(in crate::techniques) fn find<const INDEX: u8>(b: &Board) -> Option<Deduction> {
    match INDEX {
        63 => sk(b),
        64 => super::msls::find(b),
        65 => multifish(b),
        66 => exocet::<66>(b).or_else(|| super::junior::find(b)),
        67 | 68 => exocet::<INDEX>(b),
        69 => tridagon(b),
        _ => None,
    }
}

pub(super) fn positions(b: &Board) -> [u128; 9] {
    std::array::from_fn(|n| places(b, 1 << n))
}

// Minimum house cover of identical candidates (exact within allowed houses).
// A greedy independent set is a lower bound, so it is safe to discard a
// branch once the remaining allowance is below it.
fn min_cover(set: u128, allowed: u32, limit: u32) -> Option<u32> {
    if set == 0 {
        return Some(0);
    }
    if limit == 0 {
        return None;
    }
    let pivot = set.trailing_zeros() as usize;
    let mut choices = units(pivot).map(|h| (h, set & !HOUSE[h]));
    choices.sort_unstable_by_key(|x| x.1.count_ones());
    let mut lower = 0;
    let mut rest = set;
    while rest != 0 {
        let i = rest.trailing_zeros() as usize;
        lower += 1;
        rest &= !(at(i) | PEER[i]);
    }
    if lower > limit {
        return None;
    }
    let mut best = None;
    let mut cap = limit;
    for (h, next) in choices {
        if allowed & (1 << h) == 0 {
            continue;
        }
        if let Some(tail) = min_cover(next, allowed, cap - 1) {
            let cover = tail | 1 << h;
            let n = cover.count_ones();
            best = Some(cover);
            if n <= lower {
                break;
            }
            cap = n - 1;
        }
    }
    best
}

pub(super) fn house_union(mut mask: u32) -> u128 {
    let mut cells = 0;
    while mask != 0 {
        cells |= HOUSE[mask.trailing_zeros() as usize];
        mask &= mask - 1;
    }
    cells
}

pub(super) fn has_safe_actions(b: &Board, out: &[Fact]) -> bool {
    let mut masks = b.masks;
    for f in out {
        masks[f.cell] &= !bit(f.digit);
        if masks[f.cell] == 0 {
            return false;
        }
    }
    !out.is_empty()
}

pub(super) fn locked_cells(
    b: &Board,
    pos: &[u128; 9],
    set: u128,
    houses: u32,
    kind: &'static str,
) -> Option<Deduction> {
    let mut budget = set.count_ones();
    let mut covers = [0; 9];
    for (d, &p) in pos.iter().enumerate() {
        covers[d] = min_cover(set & p, houses, budget)?;
        budget -= covers[d].count_ones();
    }
    // One true candidate per cell; each link can accommodate at most one.
    // Equality saturates every selected house-digit link.
    if budget != 0 {
        return None;
    }
    let mut out = Vec::new();
    for (d, cover) in covers.into_iter().enumerate() {
        out.extend(facts(house_union(cover) & pos[d] & !set, d as u8 + 1));
    }
    if !has_safe_actions(b, &out) {
        return None;
    }
    let mut s = step(kind, set, union(b, set), out)?;
    let groups = &mut s.proof().groups;
    groups.push(ProofGroup::new(ProofRole::Base).cells(members(set)));
    for (d, cover) in covers
        .into_iter()
        .enumerate()
        .filter(|&(_, cover)| cover != 0)
    {
        let digit = d as u8 + 1;
        groups.push(
            ProofGroup::new(ProofRole::Cover)
                .houses((0..27).filter(|i| cover & (1 << i) != 0))
                .candidates(facts(set & pos[d], digit)),
        );
    }
    Some(s)
}

fn sk(b: &Board) -> Option<Deduction> {
    let pos = positions(b);
    let pair = |a: usize, c: usize| a < c && a / 3 != c / 3;
    for r in 0..9 {
        for s in r + 1..9 {
            if !pair(r, s) {
                continue;
            }
            for c in 0..9 {
                for e in c + 1..9 {
                    if !pair(c, e) {
                        continue;
                    }
                    let mut links = (1 << r) | (1 << s) | (1 << (9 + c)) | (1 << (9 + e));
                    let mut ring = 0;
                    for row in [r, s] {
                        for col in [c, e] {
                            let center = row * 9 + col;
                            let bx = units(center)[2];
                            links |= 1 << bx;
                            ring |= (HOUSE[row] | HOUSE[9 + col]) & HOUSE[bx] & !at(center);
                        }
                    }
                    // Eight genuine dominoes; do not label a collapsed subset an SK loop.
                    if members(ring).any(|i| b.masks[i].count_ones() < 2) {
                        continue;
                    }
                    if let Some(s) = locked_cells(b, &pos, ring, links, "skLoop") {
                        return Some(s);
                    }
                }
            }
        }
    }
    None
}

fn multifish(b: &Board) -> Option<Deduction> {
    // Two digit truths in each of two parallel houses; cover with shared
    // cell links plus transverse house-digit links. A mixed cover (not two
    // independent fish) is required. Both orientations are searched.
    let pos = positions(b);
    for offset in [0, 9] {
        for a in 0..9 {
            for bline in a + 1..9 {
                let base = (1 << (offset + a)) | (1 << (offset + bline));
                let base_cells = house_union(base);
                for x in 0..9 {
                    for y in x + 1..9 {
                        let p = [pos[x] & base_cells, pos[y] & base_cells];
                        if p.iter().any(|s| {
                            [a, bline]
                                .into_iter()
                                .any(|i| (s & HOUSE[offset + i]).count_ones() < 2)
                        }) {
                            continue;
                        }
                        let shared = p[0] & p[1];
                        if shared == 0 || shared.count_ones() > 7 {
                            continue;
                        }
                        for cell_links in subsets(shared).filter(|s| s.count_ones() <= 3) {
                            let mut left = 4 - cell_links.count_ones();
                            let mut covers = [0; 2];
                            let mut ok = true;
                            for j in 0..2 {
                                match min_cover(p[j] & !cell_links, !base, left) {
                                    Some(c) => {
                                        covers[j] = c;
                                        left -= c.count_ones();
                                    }
                                    None => {
                                        ok = false;
                                        break;
                                    }
                                }
                            }
                            if !ok || left != 0 {
                                continue;
                            }
                            // A genuine crossing link must consume possibilities in both base houses.
                            if !covers.iter().enumerate().any(|(j, &links)| {
                                (0..27).any(|u| {
                                    links & (1 << u) != 0
                                        && [a, bline].into_iter().all(|i| {
                                            p[j] & !cell_links & HOUSE[offset + i] & HOUSE[u] != 0
                                        })
                                })
                            }) {
                                continue;
                            }
                            let ds = (1 << x) | (1 << y);
                            let mut out = remove(b, cell_links, !ds);
                            for (j, d) in [x, y].into_iter().enumerate() {
                                out.extend(facts(
                                    house_union(covers[j]) & pos[d] & !base_cells,
                                    d as u8 + 1,
                                ));
                            }
                            if has_safe_actions(b, &out) {
                                let mut s = step("multiFish", p[0] | p[1], ds, out)?;
                                let groups = &mut s.proof().groups;
                                groups.extend([
                                    proof_group(b, ProofRole::Base, p[0], 1 << x)
                                        .houses([offset + a, offset + bline]),
                                    proof_group(b, ProofRole::Base, p[1], 1 << y),
                                    proof_group(b, ProofRole::Bridge, cell_links, ds),
                                ]);
                                for (j, d) in [x, y].into_iter().enumerate() {
                                    let houses = (0..27).filter(|&i| covers[j] & (1 << i) != 0);
                                    groups.push(
                                        proof_group(
                                            b,
                                            ProofRole::Cover,
                                            p[j] & house_union(covers[j]),
                                            1 << d,
                                        )
                                        .houses(houses),
                                    );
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

pub(super) fn orient(swap: bool, r: usize, c: usize) -> usize {
    if swap {
        9 * c + r
    } else {
        9 * r + c
    }
}

pub(super) fn all_sites(b: &Board) -> [u128; 9] {
    let mut all = positions(b);
    for (i, &d) in b.grid.values().iter().enumerate() {
        if d != 0 {
            all[d as usize - 1] |= at(i);
        }
    }
    all
}

// If digit d occupies either base cell, its occurrences in the three
// cross lines must be pairwise compatible. Of the arrangements that miss
// target T, take their intersection: any cell in it can be a second target.
// No arrangement at all is not a certificate (do not exploit a broken diagram).
fn forced_second(b: &Board, sites: &[u128; 9], base: u128, lines: [u128; 3], t: usize) -> u128 {
    let mut required = ALL_CELLS;
    for i in members(base) {
        for d in digits(b.masks[i]) {
            let viable = sites[d as usize - 1] & !(PEER[i] | at(i));
            let cols = lines.map(|l| l & viable);
            let mut any = false;
            for a in members(cols[0]) {
                for c in members(cols[1] & !PEER[a]) {
                    let last = cols[2] & !PEER[a] & !PEER[c];
                    if last == 0 {
                        continue;
                    }
                    any = true;
                    if a == t || c == t {
                        continue;
                    }
                    let rest = last & !at(t);
                    if rest == 0 {
                        continue;
                    }
                    // Intersection over all possibilities for the third column.
                    required &= at(a) | at(c) | if rest.is_power_of_two() { rest } else { 0 };
                    if required == 0 {
                        return 0;
                    }
                }
            }
            if !any {
                return 0;
            }
        }
    }
    required
}

fn possible(b: &Board, cell: usize) -> u16 {
    match b.grid.values()[cell] {
        0 => b.masks[cell],
        d => bit(d),
    }
}

// Summaries of single-digit placements, conditioned on a chosen base cell.
// An intersected square is compulsory for this digit in every placement.
// Do not infer anything from an impossible assumption or a missing template.
fn template_intersection(allowed: u128) -> Option<u128> {
    fn visit(r: usize, free: u128, placed: u128, common: &mut Option<u128>) {
        if r == 9 {
            *common = Some(common.map_or(placed, |c| c & placed));
            return;
        }
        for i in members(free & HOUSE[r]) {
            visit(r + 1, free & !PEER[i], placed | at(i), common);
        }
    }
    let mut result = None;
    visit(0, allowed, 0, &mut result);
    result
}

fn base_templates(b: &Board, sites: &[u128; 9], base: u128) -> [Option<u128>; 9] {
    let mut must = [None; 9];
    for d in digits(union(b, base)) {
        let mut msg = Some(ALL_CELLS);
        for i in members(base).filter(|&i| b.masks[i] & bit(d) != 0) {
            msg = msg
                .zip(template_intersection(sites[d as usize - 1] & !PEER[i]))
                .map(|(a, b)| a & b);
        }
        must[d as usize - 1] = msg;
    }
    must
}

fn fixed_target(
    b: &Board,
    base: u128,
    live: usize,
    fixed: usize,
    must: &[Option<u128>; 9],
    kind: &'static str,
    cross: u128,
) -> Option<Deduction> {
    let d = b.grid.0[fixed];
    let ds = union(b, base);
    if d == 0 || ds & bit(d) == 0 || b.masks[live] & ds == 0 || b.masks[live] == 0 {
        return None;
    }
    // For the known digit the fixed target already witnesses the implication.
    // ALL other base digits must land in the single live cell when selected.
    // Since the two bases are peers they cannot both take distinct nonfixed
    // digits: that would force two digits into the same target.
    if !digits(ds).all(|v| {
        must[v as usize - 1].is_some_and(|p| p & if v == d { at(fixed) } else { at(live) } != 0)
    }) {
        return None;
    }
    let mut out = remove(b, at(live), !ds | bit(d));
    out.extend(remove(b, common(base) & !at(live), bit(d)));
    if !has_safe_actions(b, &out) {
        return None;
    }
    exocet_step(b, kind, (base, at(live) | at(fixed), cross), ds, out)
}

fn exocet_step(
    b: &Board,
    kind: &'static str,
    shape: (u128, u128, u128),
    ds: u16,
    out: Vec<Fact>,
) -> Option<Deduction> {
    let (base, targets, cross) = shape;
    let mut s = step(kind, base | targets | cross, ds, out)?;
    s.proof().groups = vec![
        proof_group(b, ProofRole::Base, base, ds),
        proof_group(b, ProofRole::Target, targets, ds),
        proof_group(b, ProofRole::Cover, cross, ds),
    ];
    Some(s)
}

fn exocet<const INDEX: u8>(b: &Board) -> Option<Deduction> {
    let sites = all_sites(b);
    for swap in [false, true] {
        let at_rc = |r, c| orient(swap, r, c);
        let col = |c: usize| HOUSE[if swap { c } else { 9 + c }];
        for r in 0..9 {
            for stack in 0..3 {
                for gap in 0..3 {
                    let gc = stack * 3 + gap;
                    let base = (0..3)
                        .filter(|&c| c != gap)
                        .fold(0, |s, c| s | at(at_rc(r, stack * 3 + c)));
                    if members(base).any(|i| b.masks[i].count_ones() < 2) {
                        continue;
                    }
                    let ds = union(b, base);
                    if !(3..=4).contains(&ds.count_ones()) || INDEX == 68 && ds.count_ones() != 4 {
                        continue;
                    }
                    let mut must = None;
                    for left in (0..3).filter(|&s| s != stack) {
                        let right = 3 - stack - left;
                        if INDEX != 67 && right < left {
                            continue;
                        }
                        for lc in left * 3..left * 3 + 3 {
                            for rc in right * 3..right * 3 + 3 {
                                let cols = [col(gc), col(lc), col(rc)];
                                let mut cross = cols.into_iter().fold(0, |s, c| s | c);
                                let band_mask = (r / 3 * 3..r / 3 * 3 + 3)
                                    .fold(0, |s, br| s | HOUSE[if swap { 9 + br } else { br }]);
                                cross &= !band_mask;
                                if INDEX != 68 {
                                    let rr: Vec<_> =
                                        (r / 3 * 3..r / 3 * 3 + 3).filter(|&p| p != r).collect();
                                    let lt = at(at_rc(rr[0], lc)) | at(at_rc(rr[1], lc));
                                    let rt = at(at_rc(rr[0], rc)) | at(at_rc(rr[1], rc));
                                    let mut check = |j: usize, i: usize| {
                                        if b.grid.0[j] == 0
                                            || ds & bit(b.grid.0[j]) == 0
                                            || b.masks[i] & ds == 0
                                            || (b.masks[i] | bit(b.grid.0[j])) & ds != ds
                                        {
                                            return None;
                                        }
                                        fixed_target(
                                            b,
                                            base,
                                            i,
                                            j,
                                            must.get_or_insert_with(|| {
                                                base_templates(b, &sites, base)
                                            }),
                                            if INDEX == 66 {
                                                "juniorExocetFixedTarget"
                                            } else {
                                                "seniorExocetFixedEndo"
                                            },
                                            cross,
                                        )
                                    };
                                    if INDEX == 66 {
                                        for t in members(lt) {
                                            for u in members(rt) {
                                                if possible(
                                                    b,
                                                    (lt ^ at(t)).trailing_zeros() as usize,
                                                ) & ds
                                                    == 0
                                                    && possible(
                                                        b,
                                                        (rt ^ at(u)).trailing_zeros() as usize,
                                                    ) & ds
                                                        == 0
                                                {
                                                    if let Some(hit) =
                                                        check(t, u).or_else(|| check(u, t))
                                                    {
                                                        return Some(hit);
                                                    }
                                                }
                                            }
                                        }
                                    } else {
                                        for i in members(lt) {
                                            if possible(b, (lt ^ at(i)).trailing_zeros() as usize)
                                                & ds
                                                != 0
                                            {
                                                continue;
                                            }
                                            for j in members(cross & !col(lc)) {
                                                if let Some(hit) = check(j, i) {
                                                    return Some(hit);
                                                }
                                            }
                                        }
                                    }
                                }
                                for rr in (r / 3 * 3..r / 3 * 3 + 3).filter(|&x| x != r) {
                                    let t = at_rc(rr, lc);
                                    let companion_row = 3 * (r / 3 * 3 + 1) - r - rr;
                                    if b.masks[t] & ds == 0
                                        || possible(b, at_rc(companion_row, lc)) & ds != 0
                                    {
                                        continue;
                                    }
                                    let seconds = if INDEX == 67 {
                                        cross
                                    } else {
                                        (r / 3 * 3..r / 3 * 3 + 3)
                                            .filter(|&sr| {
                                                sr != r
                                                    && possible(
                                                        b,
                                                        at_rc(3 * (r / 3 * 3 + 1) - r - sr, rc),
                                                    ) & ds
                                                        == 0
                                            })
                                            .fold(0, |s, sr| s | at(at_rc(sr, rc)))
                                    };
                                    let seconds = members(seconds)
                                        .filter(|&i| {
                                            b.masks[i] & ds != 0
                                                && ((b.masks[t] | b.masks[i]) & ds) == ds
                                                && (b.masks[t] | b.masks[i]) & !ds != 0
                                        })
                                        .fold(0, |s, i| s | at(i));
                                    if seconds == 0 {
                                        continue;
                                    }
                                    let second = forced_second(b, &sites, base, cols, t);
                                    if INDEX != 68 {
                                        if let Some(u) = members(second & seconds).next() {
                                            let targets = at(t) | at(u);
                                            let out = remove(b, targets, !ds);
                                            if has_safe_actions(b, &out) {
                                                return exocet_step(
                                                    b,
                                                    if INDEX == 66 {
                                                        "juniorExocet"
                                                    } else {
                                                        "seniorExocet"
                                                    },
                                                    (base, targets, cross),
                                                    ds,
                                                    out,
                                                );
                                            }
                                        }
                                    } else if second & seconds == 0
                                        && weak_layout(b, ds, swap, r, [gc, lc, rc], cross)
                                    {
                                        for u in members(seconds) {
                                            let targets = at(t) | at(u);
                                            let mut out = Vec::new();
                                            for v in [t, u] {
                                                if b.masks[v] & !ds != 0
                                                    && weak_forces(b, &sites, ds, base, v)
                                                {
                                                    out.extend(remove(b, at(v), !ds));
                                                }
                                            }
                                            if has_safe_actions(b, &out) {
                                                return exocet_step(
                                                    b,
                                                    "weakExocet",
                                                    (base, targets, cross),
                                                    ds,
                                                    out,
                                                );
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    None
}

// Weak pattern: a 2-by-3 rectangle of value cells with exactly one gap
// (one line in each external band), interlocking diagonal pairs of fixed
// base digits in four blocks, and a disjoint balancing given. Geometry
// narrows the search; actual eliminations must also pass the four-symbol proof.
fn weak_layout(b: &Board, ds: u16, swap: bool, base_r: usize, cs: [usize; 3], cross: u128) -> bool {
    let vals = b.grid.values();
    let mut rs = [0usize; 2];
    let mut n = 0;
    for r in 0..9 {
        if r / 3 == base_r / 3 {
            continue;
        }
        if cs.iter().any(|&c| vals[orient(swap, r, c)] != 0) {
            if n == 2 {
                return false;
            }
            rs[n] = r;
            n += 1;
        }
    }
    if n != 2 || rs[0] / 3 == rs[1] / 3 {
        return false;
    }
    let mut gap = None;
    for r in rs {
        for c in cs {
            let i = orient(swap, r, c);
            if (vals[i] == 0 || ds & bit(vals[i]) != 0) && gap.replace((i, c)).is_some() {
                return false;
            }
        }
    }
    let Some((missing, mc)) = gap else {
        return false;
    };
    if mc / 3 == cs[0] / 3 {
        return false;
    }
    let mut pairs = [0; 4];
    let mut balancer = 0;
    for (bi, r) in rs.into_iter().enumerate() {
        for c in 0..9 {
            for br in r / 3 * 3..r / 3 * 3 + 3 {
                let i = orient(swap, br, c);
                if cross & at(i) != 0 || vals[i] == 0 || ds & bit(vals[i]) == 0 {
                    continue;
                }
                if c / 3 == cs[0] / 3 {
                    if br != r && PEER[i] & at(missing) == 0 {
                        balancer += 1;
                    }
                } else if br != r {
                    pairs[bi * 2 + usize::from(c / 3 == cs[2] / 3)] |= bit(vals[i]);
                }
            }
        }
    }
    balancer == 1
        && pairs[0].count_ones() == 2
        && pairs[1].count_ones() == 2
        && pairs[0] == pairs[3]
        && pairs[1] == pairs[2]
        && pairs[0] | pairs[1] == ds
}

// Four symbols only, never the full puzzle or its answer. Every solution
// restricts to four disjoint single-symbol templates. Exhaustion proves the
// target must contain a base digit. Budget exhaustion is UNKNOWN, not false.
fn weak_forces(b: &Board, sites: &[u128; 9], ds: u16, base: u128, target: usize) -> bool {
    fn templates(r: usize, allowed: u128, occupied: u128, out: &mut Vec<u128>) {
        if r == 9 {
            out.push(occupied);
            return;
        }
        for i in members(allowed & HOUSE[r]) {
            templates(r + 1, allowed & !PEER[i], occupied | at(i), out);
        }
    }
    fn compatible(lists: &[Vec<u128>], chosen: u128, base: u128, fuel: &mut usize) -> Option<bool> {
        let Some((head, tail)) = lists.split_first() else {
            return Some(chosen & base == base);
        };
        for &s in head {
            *fuel = fuel.checked_sub(1)?;
            if chosen & s == 0 && compatible(tail, chosen | s, base, fuel)? {
                return Some(true);
            }
        }
        Some(false)
    }
    let mut lists = Vec::new();
    for d in digits(ds) {
        let mut list = Vec::new();
        let mut s = sites[d as usize - 1] & !at(target);
        // Respect all fixed occurrences even when invoked on synthetic masks.
        for (i, &v) in b.grid.values().iter().enumerate() {
            if v == d {
                s &= !PEER[i];
            }
        }
        templates(0, s, 0, &mut list);
        lists.push(list);
    }
    lists.sort_by_key(Vec::len);
    compatible(&lists, 0, base, &mut 100_000) == Some(false)
}

const PERMS: [[usize; 3]; 6] = [
    [0, 1, 2],
    [0, 2, 1],
    [1, 0, 2],
    [1, 2, 0],
    [2, 0, 1],
    [2, 1, 0],
];

fn tricolor(groups: &[[usize; 3]; 4], depth: usize, colors: [u128; 3]) -> bool {
    if depth == 4 {
        return true;
    }
    for perm in PERMS {
        // Color names are interchangeable. Fixing the first triple removes
        // six copies without changing whether a coloring exists.
        if depth == 0 && perm != PERMS[0] {
            continue;
        }
        let mut next = colors;
        let g = groups[depth];
        if (0..3).any(|k| PEER[g[k]] & colors[perm[k]] != 0) {
            continue;
        }
        for k in 0..3 {
            next[perm[k]] |= at(g[k]);
        }
        if tricolor(groups, depth + 1, next) {
            return true;
        }
    }
    false
}

fn tridagon(b: &Board) -> Option<Deduction> {
    visit_tridagons(b, |pattern, ds, extras| {
        // At least one extra is true. Eliminate literals conflicting
        // with every possible guardian (same-cell or same-digit peer).
        let guardians = extras.iter().fold(0, |s, &i| s | at(i));
        let extra_digits = union(b, guardians) & !ds;
        if extras.len() == 2 && extra_digits.count_ones() == 2 {
            return tridagon_xz(b, pattern, ds, guardians, extra_digits);
        }
        let mut out = Vec::new();
        if extras.len() == 1 {
            out = remove(b, guardians, ds);
        }
        if extra_digits.is_power_of_two() {
            out.extend(remove(b, common(guardians), extra_digits));
        }
        if has_safe_actions(b, &out) {
            let mut s = step("tripletOddagon", pattern, ds, out)?;
            s.proof().groups = vec![
                proof_group(b, ProofRole::Base, pattern, ds),
                proof_group(b, ProofRole::Guardian, guardians, !ds),
            ];
            return Some(s);
        }
        None
    })
}

// Studio Trivalue Oddagon XZ. The tricolor check already proved that
// one guardian is true. Determine X from the actual linked cell, never
// from the ordering of the two extra digits.
fn tridagon_xz(
    b: &Board,
    pattern: u128,
    base: u16,
    guardians: u128,
    extra: u16,
) -> Option<Deduction> {
    for link in members(places(b, extra) & !pattern) {
        if b.masks[link] != extra {
            continue;
        }
        let near = guardians & PEER[link];
        if !near.is_power_of_two() {
            continue;
        }
        let far = guardians ^ near;
        let z = union(b, far) & extra;
        if !z.is_power_of_two() || union(b, near) & extra != extra ^ z {
            continue;
        }
        // If the link is X, the near guardian cannot be X. Thus either
        // the far guardian or the link is Z.
        let out = remove(b, common(far | at(link)) & !pattern, z);
        if has_safe_actions(b, &out) {
            let mut s = step("xz", pattern | at(link), base | extra, out)?;
            s.proof().groups = vec![
                proof_group(b, ProofRole::Base, pattern, base),
                proof_group(b, ProofRole::Guardian, near, extra ^ z),
                proof_group(b, ProofRole::Guardian, far, z),
                proof_group(b, ProofRole::Bridge, at(link), extra),
            ];
            return Some(s);
        }
    }
    None
}

pub(super) fn visit_tridagons(
    b: &Board,
    mut accept: impl FnMut(u128, u16, &[usize]) -> Option<Deduction>,
) -> Option<Deduction> {
    let mut counts = [0u8; 512];
    for &m in &b.masks {
        if m.count_ones() == 3 {
            counts[m as usize] += 1;
        }
    }
    for (mask, &count) in counts.iter().enumerate().filter(|(_, c)| **c >= 9) {
        let ds = mask as u16;
        let eligible: [Vec<[usize; 3]>; 9] = std::array::from_fn(|bx| {
            let first = (bx / 3) * 27 + (bx % 3) * 3;
            PERMS
                .iter()
                .map(|p| [first + p[0], first + 9 + p[1], first + 18 + p[2]])
                // Previous deductions can remove a base color. The
                // impossibility proof below even allows all three.
                .filter(|g| g.iter().all(|&i| b.masks[i] & ds != 0))
                .collect()
        });
        let _ = count;
        for top in 0..2 {
            for bottom in top + 1..3 {
                for l in 0..2 {
                    for r in l + 1..3 {
                        for &a in &eligible[top * 3 + l] {
                            for &bb in &eligible[top * 3 + r] {
                                for &c in &eligible[bottom * 3 + l] {
                                    for &d in &eligible[bottom * 3 + r] {
                                        let groups = [a, bb, c, d];
                                        let pattern =
                                            groups.iter().flatten().fold(0, |s, &i| s | at(i));
                                        let extras: Vec<_> = members(pattern)
                                            .filter(|&i| b.masks[i] & !ds != 0)
                                            .collect();
                                        if extras.is_empty()
                                            || extras.len() > 3
                                            || tricolor(&groups, 0, [0; 3])
                                        {
                                            continue;
                                        }
                                        if let Some(s) = accept(pattern, ds, &extras) {
                                            return Some(s);
                                        }
                                    }
                                }
                            }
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
    fn sparse() -> Board {
        let mut b = Board::new(Grid::EMPTY);
        b.masks.fill(0);
        b
    }
    fn has(s: &Deduction, i: usize, d: u8) -> bool {
        s.eliminations.contains(&Fact { cell: i, digit: d })
    }

    // Complete, independently constructed Sudoku solutions, not answer filters.
    // Lift the isolated diagram by supplying every otherwise absent cell with
    // its witness candidate. Run the public finder on this satisfiable state,
    // not just on the sparse drawing, and verify every returned action.
    fn witnessed<const ID: u8>(mut b: Board, text: &str) {
        let witness = Grid::parse(text).unwrap();
        for h in 0..27 {
            assert_eq!(
                cells(h).into_iter().fold(0, |m, i| m | bit(witness.0[i])),
                511
            );
        }
        for (i, &d) in witness.values().iter().enumerate() {
            if b.grid.0[i] != 0 {
                assert_eq!(b.grid.0[i], d);
                continue;
            }
            if b.masks[i] == 0 {
                b.masks[i] = bit(d);
            }
            assert_ne!(b.masks[i] & bit(d), 0, "diagram excludes witness at {i}");
        }
        let hit = find::<ID>(&b).expect("witness-preserving positive on a full board");
        assert!(!hit.eliminations.is_empty());
        for f in &hit.eliminations {
            assert_ne!(f.digit, witness.0[f.cell]);
        }
    }
    #[test]
    fn eight_dominoes_and_a_broken_link() {
        let mut b = sparse();
        // Eight sectors around four boxes, each contributes two shared links.
        let sectors = [0, 18, 9, 21, 3, 22, 12, 19];
        for k in 0..8 {
            let h = sectors[k];
            let j = sectors[(k + 1) % 8];
            let ds = (3u16 << (2 * (k % 4))) | (3u16 << (2 * ((k + 1) % 4)));
            for i in members(HOUSE[h] & HOUSE[j]) {
                let is_pivot = [0, 3].contains(&(i / 9)) && [0, 3].contains(&(i % 9));
                if !is_pivot {
                    b.masks[i] = ds;
                }
            }
        }
        b.masks[8] = bit(1) | bit(9);
        let hit = find::<63>(&b).unwrap();
        witnessed::<63>(
            b.clone(),
            "813427569462859137579613248328741695695382471741596823156974382237168954984235716",
        );
        assert!(has(&hit, 8, 1));
        b.masks[1] |= bit(9);
        assert!(find::<63>(&b).is_none());
    }

    #[test]
    fn multiple_sector_capacity_is_exact() {
        let mut b = sparse();
        for (i, r) in [0, 3, 6].into_iter().enumerate() {
            for (j, c) in [0, 3, 6].into_iter().enumerate() {
                b.masks[r * 9 + c] = 3 << (2 * i) | bit(7 + j as u8);
            }
        }
        b.masks[8] = bit(1) | bit(9);
        let hit = find::<64>(&b).unwrap();
        witnessed::<64>(
            b.clone(),
            "234856179879123564651794823426375918317982456598461732742538691983617245165249387",
        );
        assert!(has(&hit, 8, 1));
        b.masks[0] |= bit(6);
        assert!(find::<64>(&b).is_none());
    }

    #[test]
    fn fish_with_mixed_cell_and_house_links() {
        let mut b = sparse();
        for (i, ds) in [(0, 7), (31, 7), (7, 9), (8, 18), (34, 9), (35, 18)] {
            b.masks[i] = ds;
        }
        let hit = find::<65>(&b).unwrap();
        witnessed::<65>(
            b.clone(),
            "236478915597123468148569273653917842412386597879254136365841729921735684784692351",
        );
        assert!(has(&hit, 0, 3) && has(&hit, 31, 3));
        b.masks[3] = bit(1) | bit(2) | bit(9);
        assert!(find::<65>(&b).is_none());
    }

    fn exo_diagram(senior: bool) -> Board {
        let mut b = sparse();
        b.masks[0] = 7;
        b.masks[1] = 7;
        b.masks[12] = 15;
        b.masks[if senior { 42 } else { 24 }] = 15;
        for r in [3, 6] {
            for c in [2, 3, 6] {
                b.masks[9 * r + c] = 7;
            }
        }
        b
    }
    #[test]
    fn two_external_targets_vs_one_endo_target() {
        let b = exo_diagram(false);
        let je = find::<66>(&b).unwrap();
        witnessed::<66>(
            b.clone(),
            "123456897789123456456789213561247389238591674947638521692375148814962735375814962",
        );
        assert!(has(&je, 12, 4) && has(&je, 24, 4));
        let b = exo_diagram(true);
        let se = find::<67>(&b).unwrap();
        witnessed::<67>(
            b.clone(),
            "123456798986173425457829613861245379375961284249738561592387146614592837738614952",
        );
        assert!(has(&se, 12, 4) && has(&se, 42, 4));
    }
    #[test]
    fn third_cross_line_occurrence_invalidates_target_pair() {
        let mut b = exo_diagram(false);
        let cols = [HOUSE[11], HOUSE[12], HOUSE[15]];
        assert_ne!(
            forced_second(&b, &all_sites(&b), at(0) | at(1), cols, 12) & at(24),
            0
        );
        b.masks[78] = 7;
        assert_eq!(
            forced_second(&b, &all_sites(&b), at(0) | at(1), cols, 12) & at(24),
            0
        );
    }

    // Original balanced geometry with a separately constructed solution witness.
    // Singles outside the cross-lines isolate the four-symbol compatibility proof.
    fn balanced() -> Board {
        let witness = Grid::parse(
            "346297158591348726782561493425983671978416235613752984137625849264839517859174362",
        )
        .unwrap();
        let mut g = Grid::EMPTY;
        for i in [29, 33, 56, 57, 60, 40, 50, 43, 53, 67, 77, 70, 80, 63] {
            g.0[i] = witness.0[i];
        }
        let mut b = Board::new(g);
        let legal = b.masks;
        for (i, &v) in witness.values().iter().enumerate() {
            if b.masks[i] != 0 {
                b.masks[i] = bit(v);
            }
        }
        for r in 3..9 {
            for c in [2, 3, 6] {
                let i = r * 9 + c;
                b.masks[i] |= legal[i] & 15;
            }
        }
        for i in [0, 1] {
            b.masks[i] |= legal[i] & 15;
        }
        for i in [12, 24] {
            b.masks[i] = legal[i];
        }
        b
    }
    #[test]
    fn weak_balanced_exocet_not_a_junior_alias() {
        let b = balanced();
        witnessed::<68>(
            b.clone(),
            "346297158591348726782561493425983671978416235613752984137625849264839517859174362",
        );
        let cross = (HOUSE[11] | HOUSE[12] | HOUSE[15]) & !(HOUSE[0] | HOUSE[1] | HOUSE[2]);
        assert!(weak_layout(&b, 15, false, 0, [2, 3, 6], cross));
        let pair = forced_second(
            &b,
            &all_sites(&b),
            at(0) | at(1),
            [HOUSE[11], HOUSE[12], HOUSE[15]],
            12,
        );
        assert_eq!(pair & at(24), 0); // three-line Junior certificate fails
        let hit = find::<68>(&b).expect("balanced four-symbol contradiction");
        assert!(hit
            .eliminations
            .iter()
            .any(|f| [12, 24].contains(&f.cell) && f.digit > 4));
        let mut broken = b;
        broken.grid.0[63] = 0;
        assert!(!weak_layout(&broken, 15, false, 0, [2, 3, 6], cross));
    }

    #[test]
    fn fixed_outer_and_inner_targets_need_a_base_implication() {
        // Four independently completed boards: interchange the two base columns,
        // and/or interchange the two nonfixed base digits. The union of the
        // pencilmarks is deliberately less informative than any single board.
        for (text, fixed, live, key) in [
            (
                "123456897789123456456789213561247389238591674947638521692375148814962735375814962",
                12,
                24,
                "juniorExocetFixedTarget",
            ),
            (
                "123456798986173425457829613861245379375961284249738561592387146614592837738614952",
                42,
                12,
                "seniorExocetFixedEndo",
            ),
        ] {
            let sol = Grid::parse(text).unwrap();
            let base = at(0) | at(1);
            let v = sol.0[live];
            let mut g = Grid::EMPTY;
            g.0[fixed] = sol.0[fixed];
            let mut b = Board::new(g);
            for i in 0..81 {
                if i == fixed {
                    continue;
                }
                b.masks[i] = 0;
                for sw in [false, true] {
                    let j = if sw && i % 9 < 2 {
                        i / 9 * 9 + 1 - i % 9
                    } else {
                        i
                    };
                    let a = sol.0[j];
                    b.masks[i] |= bit(a);
                    if a == v || a == 3 {
                        b.masks[i] |= bit(v) | bit(3);
                    }
                }
            }
            b.masks[live] |= bit(9);
            let cache = base_templates(&b, &all_sites(&b), base);
            let hit = fixed_target(&b, base, live, fixed, &cache, key, 0).unwrap();
            assert!(has(&hit, live, 9));
            // Break the implication, without breaking the old solution: add
            // another transverse placement of v avoiding the live target.
            let c = live % 9;
            for i in 0..81 {
                let j = if i % 9 == c {
                    i + 1
                } else if i % 9 == c + 1 {
                    i - 1
                } else {
                    i
                };
                if sol.0[j] == v && i != fixed {
                    b.masks[i] |= bit(v);
                }
            }
            let cache = base_templates(&b, &all_sites(&b), base);
            assert!(fixed_target(&b, base, live, fixed, &cache, key, 0).is_none());
        }
    }

    #[test]
    fn triplet_parity_is_proved_not_assumed() {
        let mut b = sparse();
        let triplets = [[0, 10, 20], [3, 13, 23], [27, 37, 47], [30, 41, 49]];
        for i in triplets.into_iter().flatten() {
            b.masks[i] = 7;
        }
        b.masks[49] |= bit(4);
        assert!(!tricolor(&triplets, 0, [0; 3]));
        let hit = find::<69>(&b).unwrap();
        witnessed::<69>(
            b.clone(),
            "154267398926538174873491256285173469439682517761945823317856942642319785598724631",
        );
        assert!(has(&hit, 49, 1) && has(&hit, 49, 3));
        let mut even = triplets;
        even[3] = [30, 40, 50];
        assert!(tricolor(&even, 0, [0; 3]));
    }
}
