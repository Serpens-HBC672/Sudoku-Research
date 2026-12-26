//! Cell sets use bits 0..80, digit masks retain the board's d-1 convention.
//! These finders never inspect the answer. The dispatcher verifies uniqueness.
use super::*;
mod almost;
mod braid_lite;
mod broken_loop;
mod chains;
mod esp;
mod fat_ring;
pub(super) mod fish_blossom;
pub(super) mod forcing;
mod geometry;
mod intersections;
mod junior;
pub(super) mod large_patterns;
pub(super) mod links_als;
mod msls;
mod msls_nonrect;
mod qiu;
mod reverse_bug;
#[cfg(test)]
mod tests;
mod unique_matrix;
mod uniqueness;
mod wings;

pub(super) use almost::almost;
pub(super) use braid_lite::braid_lite;
pub(super) use broken_loop::broken_loop;
pub(super) use chains::{broken, x_chain, xy_chain};
pub(super) use esp::esp;
pub(super) use fat_ring::fat_ring;
pub(super) use geometry::{empty, finned};
pub(super) use intersections::{fireworks, sue};
pub(super) use qiu::qiu;
pub(super) use reverse_bug::reverse_bug;
pub(super) use unique_matrix::unique_matrix;
pub(super) use uniqueness::{avoidable, bug, bug_one, extended, oddagon, rectangle, unique_loop};
pub(super) use wings::{eri, w_wing, wxyz, xy, xyz, xyz_ring};

const ALL_CELLS: u128 = (1 << 81) - 1;
const fn at(i: usize) -> u128 {
    1 << i
}

const fn houses() -> [u128; 27] {
    let mut h = [0; 27];
    let mut i = 0;
    while i < 81 {
        h[i / 9] |= at(i);
        h[9 + i % 9] |= at(i);
        h[18 + i / 27 * 3 + i % 9 / 3] |= at(i);
        i += 1;
    }
    h
}

const HOUSE: [u128; 27] = houses();
const PEER: [u128; 81] = {
    let mut p = [0; 81];
    let mut i = 0;
    while i < 81 {
        p[i] = (HOUSE[i / 9] | HOUSE[9 + i % 9] | HOUSE[18 + i / 27 * 3 + i % 9 / 3]) ^ at(i);
        i += 1;
    }
    p
};

fn members(mut set: u128) -> impl Iterator<Item = usize> {
    std::iter::from_fn(move || {
        if set == 0 {
            return None;
        }
        let cell = set.trailing_zeros() as usize;
        set &= set - 1;
        Some(cell)
    })
}

fn subsets(set: u128) -> impl Iterator<Item = u128> {
    // Ascending nonempty submasks. Used only on small sets.
    std::iter::successors(Some(0_u128), move |&s| {
        (s != set).then(|| s.wrapping_sub(set) & set)
    })
    .skip(1)
}

// Studio visits smaller subsets first, breaking ties by descending
// bitset. These zones have at most eight cells. Generate only the
// requested sizes, without allocating and sorting all submasks.
fn ordered_subsets(zone: u128, limit: u32) -> impl Iterator<Item = u128> {
    let count = zone.count_ones();
    (1..=limit.min(count)).flat_map(move |size| {
        let mut first = zone;
        for _ in size..count {
            first &= first - 1;
        }
        std::iter::successors(Some(first), move |&current| {
            // Move the lowest selected cell with a free position below
            // it down one place, filling the suffix from the top.
            let free = zone & !current;
            let movable = current & !(free & free.wrapping_neg()).wrapping_sub(1);
            if movable == 0 {
                return None;
            }
            let mut next = (movable - 1) & zone;
            for _ in size..next.count_ones() {
                next &= next - 1;
            }
            Some(next)
        })
    })
}

#[test]
fn studio_subset_order_matches_sorted_submasks() {
    let cells = at(0) | at(1) | at(8) | at(9) | at(31) | at(63) | at(64) | at(80);
    for zone in std::iter::once(0).chain(subsets(cells)) {
        let mut expected: Vec<_> = subsets(zone).collect();
        expected.sort_unstable_by_key(|&s| (s.count_ones(), !s));
        for limit in 0..=8 {
            assert!(ordered_subsets(zone, limit).eq(expected
                .iter()
                .copied()
                .take_while(|s| s.count_ones() <= limit)));
        }
    }
}

fn common(set: u128) -> u128 {
    members(set).fold(ALL_CELLS, |acc, i| acc & PEER[i])
}

fn union(b: &Board, set: u128) -> u16 {
    members(set).fold(0, |mask, i| mask | b.masks[i])
}

fn places(b: &Board, mask: u16) -> u128 {
    (0..81)
        .filter(|&i| b.masks[i] & mask != 0)
        .fold(0, |s, i| s | at(i))
}

fn facts(set: u128, digit: u8) -> Vec<Fact> {
    members(set).map(|cell| Fact { cell, digit }).collect()
}

fn proof_group(b: &Board, role: ProofRole, set: u128, mask: u16) -> ProofGroup {
    ProofGroup::new(role)
        .cells(members(set))
        .candidates(remove(b, set, mask))
}

fn proof_node(set: u128, digit: u8) -> ProofNode {
    ProofNode {
        cells: members(set).collect(),
        digit,
    }
}

fn remove(b: &Board, set: u128, mask: u16) -> Vec<Fact> {
    members(set)
        .flat_map(|cell| digits(b.masks[cell] & mask).map(move |digit| Fact { cell, digit }))
        .collect()
}

fn step(
    kind: &'static str,
    pattern: u128,
    mask: u16,
    eliminations: Vec<Fact>,
) -> Option<Deduction> {
    if eliminations.is_empty() {
        return None;
    }
    Some(Deduction {
        fill: None,
        eliminations,
        pattern: members(pattern).collect(),
        digits: digits(mask).collect(),
        unit: None,
        target: None,
        symmetry: None,
        kind: Some(kind),
        proof: None,
    })
}

fn pairs(mask: u16) -> impl Iterator<Item = u16> {
    digits(mask).flat_map(move |a| {
        digits(mask)
            .filter(move |&b| b > a)
            .map(move |b| bit(a) | bit(b))
    })
}
