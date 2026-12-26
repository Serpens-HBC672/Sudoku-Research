//! Qiu's Deadly Pattern, Case 1 (Sudoku Studio af01a1a7).
//! If both corner values occur in the cross, swap the corner values
//! and exchange their opposite occurrences in the cross. Reassign the
//! open cells of the paired rows by alternating edges between digits
//! and columns. Each vertex has degree two except at most one digit
//! and one column of degree one. These endpoints lie on opposite sides
//! of a single odd path, so both can use the row with one more vacancy.
//! Cycles alternate freely. Boxes are preserved since the two rows
//! share a band and the corner columns share a stack. Uniqueness thus
//! requires at least one corner value outside the cross in its box.
use super::*;
use crate::board::ALL;

fn line_pairs() -> impl Iterator<Item = (usize, usize)> {
    (0..9).flat_map(|i| (i + 1..i / 3 * 3 + 3).map(move |j| (i, j)))
}

pub(in crate::techniques) fn qiu(b: &Board) -> Option<Deduction> {
    let open = places(b, ALL);
    for axis in [0, 9] {
        let cell = |i: usize, j: usize| if axis == 0 { 9 * i + j } else { 9 * j + i };
        for (a, c) in line_pairs() {
            let lines = [axis + a, axis + c];
            let paired = HOUSE[lines[0]] | HOUSE[lines[1]];
            let mut mismatch = 0;
            let mut diff = 0;
            for j in 0..9 {
                let x = b.grid.0[cell(a, j)];
                let y = b.grid.0[cell(c, j)];
                mismatch += usize::from((x == 0) != (y == 0));
                if x != 0 {
                    diff ^= bit(x);
                }
                if y != 0 {
                    diff ^= bit(y);
                }
            }
            if mismatch > 1 || diff.count_ones() > 1 || paired & open == 0 {
                continue;
            }
            for k in (0..9).filter(|k| k / 3 != a / 3) {
                for (i, j) in line_pairs() {
                    let (x, y) = (cell(k, i), cell(k, j));
                    let shared = b.masks[x] & b.masks[y];
                    if shared == 0 {
                        continue;
                    }
                    let left = paired & HOUSE[9 - axis + i];
                    let right = paired & HOUSE[9 - axis + j];
                    if left & open == 0 || right & open == 0 {
                        continue;
                    }
                    let cross = left | right;
                    let corner = at(x) | at(y);
                    let region = units(cell(a, i))[2];
                    let rest = HOUSE[region] & !cross;
                    let mask = b.masks[x] | b.masks[y];
                    if members(cross & !open)
                        .any(|p| b.grid.0[p] == 0 || bit(b.grid.0[p]) & mask != 0)
                    {
                        continue;
                    }
                    let inside = union(b, cross);
                    let locked = inside & !union(b, rest);
                    if locked.count_ones() < 2 {
                        continue;
                    }
                    let pattern = Qiu {
                        b,
                        lines,
                        region,
                        cross,
                        corner,
                        mask,
                        locked,
                    };
                    if let Some(s) = pattern.check(shared, open, inside) {
                        return Some(s);
                    }
                }
            }
        }
    }
    None
}

struct Qiu<'a> {
    b: &'a Board,
    lines: [usize; 2],
    region: usize,
    cross: u128,
    corner: u128,
    mask: u16,
    locked: u16,
}
impl Qiu<'_> {
    fn result(&self, kind: &'static str, out: Vec<Fact>) -> Option<Deduction> {
        let b = self.b;
        let mut s = step(kind, self.cross | self.corner, self.mask, out)?;
        s.proof().groups = vec![
            proof_group(b, ProofRole::Base, self.corner, self.mask),
            proof_group(b, ProofRole::Cover, self.cross, self.locked).houses([self.region]),
            ProofGroup::new(ProofRole::Bridge)
                .cells(members(HOUSE[self.lines[0]] | HOUSE[self.lines[1]]))
                .houses(self.lines),
        ];
        Some(s)
    }

    fn check(&self, shared: u16, open: u128, inside: u16) -> Option<Deduction> {
        let Self {
            b,
            corner,
            mask,
            locked,
            cross,
            ..
        } = *self;
        let extras = mask & !shared;
        let houses = || {
            units(corner.trailing_zeros() as usize)
                .into_iter()
                .filter(|&h| corner & !HOUSE[h] == 0)
        };
        if shared & !locked == 0 {
            let roofs = corner & places(b, extras);
            if roofs.is_power_of_two() {
                return self.result("type1", remove(b, roofs, shared));
            }
            if roofs == corner
                && shared.count_ones() >= 2
                && shared.count_ones() + 1 == extras.count_ones()
            {
                for h in houses() {
                    let rest = HOUSE[h] & open & !corner;
                    // One virtual slot for the escape, plus k real slots.
                    for aux in subsets(rest) {
                        if aux.count_ones() + 1 != extras.count_ones() || union(b, aux) != extras {
                            continue;
                        }
                        if let Some(mut s) = self.result("type3", remove(b, rest & !aux, extras)) {
                            s.pattern.extend(members(aux));
                            s.proof()
                                .groups
                                .push(proof_group(b, ProofRole::Set, aux, extras).houses([h]));
                            return Some(s);
                        }
                    }
                }
            }
            for d in digits(shared) {
                for h in houses() {
                    if union(b, HOUSE[h] & !corner) & bit(d) == 0 {
                        if let Some(mut s) =
                            self.result("type4", remove(b, corner, shared ^ bit(d)))
                        {
                            s.proof().groups.push(
                                proof_group(b, ProofRole::Bridge, corner, bit(d)).houses([h]),
                            );
                            return Some(s);
                        }
                    }
                }
            }
        }
        let outside = mask & !locked;
        if shared & locked != 0 && outside.is_power_of_two() {
            if mask.count_ones() <= 4 {
                if let Some(s) = self.result("locked", remove(b, cross, outside)) {
                    return Some(s);
                }
            }
            // An extra present at both corners belongs to their
            // intersection too. Count it relative to the locked set.
            if shared & outside != 0 {
                if let Some(s) = self.result("type2", remove(b, common(corner), outside)) {
                    return Some(s);
                }
            }
        }
        self.external(inside, open)
    }

    fn external(&self, inside: u16, open: u128) -> Option<Deduction> {
        let Self { b, mask, cross, .. } = *self;
        if mask & !inside != 0 || mask.count_ones() > (cross & open).count_ones() {
            return None;
        }
        let rest = HOUSE[self.region] & open & !cross;
        let mirror = rest & !(HOUSE[self.lines[0]] | HOUSE[self.lines[1]]);
        if mirror != rest {
            return None;
        }
        let truth = mirror & places(b, mask);
        let extra = union(b, truth) & mask;
        let mut s = if mirror.is_power_of_two() {
            self.result("externalType1", remove(b, mirror, !mask))
        } else {
            None
        }
        .or_else(|| {
            if !extra.is_power_of_two() {
                return None;
            }
            self.result("externalType2", remove(b, common(truth), extra))
        })?;
        s.proof()
            .groups
            .push(proof_group(b, ProofRole::Guardian, truth, extra).houses([self.region]));
        Some(s)
    }
}

#[test]
fn corner_escape_and_external_guards() {
    let mut b = Board::new(Grid::EMPTY);
    b.masks.fill(0);
    for i in [0, 1, 9, 10] {
        b.masks[i] = bit(1) | bit(2);
    }
    for i in [27, 28] {
        b.masks[i] = 7;
    }
    b.masks[30] = bit(3) | bit(4);
    fn make(b: &Board) -> Qiu<'_> {
        Qiu {
            b,
            lines: [0, 1],
            region: 18,
            cross: at(0) | at(1) | at(9) | at(10),
            corner: at(27) | at(28),
            mask: 7,
            locked: 3,
        }
    }
    let s = make(&b).check(7, places(&b, ALL), 3).unwrap();
    assert_eq!(s.kind, Some("type2"));
    assert_eq!(s.eliminations, facts(at(30), 3));
    b.masks[10] |= bit(3);
    b.masks[18] = bit(3) | bit(4);
    let s = make(&b).external(7, places(&b, ALL)).unwrap();
    assert_eq!(s.kind, Some("externalType1"));
    assert_eq!(s.eliminations, facts(at(18), 4));
    b.masks[19] = bit(3) | bit(5);
    b.masks[22] = bit(3) | bit(6);
    let s = make(&b).external(7, places(&b, ALL)).unwrap();
    assert_eq!(s.kind, Some("externalType2"));
    assert!(s.eliminations.contains(&Fact { cell: 22, digit: 3 }));
    b.masks[2] = bit(3) | bit(6);
    assert!(make(&b).external(7, places(&b, ALL)).is_none());
}
