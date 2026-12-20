//! Rectangular multi-sector locked sets. Enumerate every eligible rectangle
//! in a supported shape, without a prefix cutoff or an elapsed-time limit.
use super::large_patterns::{house_union, locked_cells, positions};
use super::*;

const SHAPES: [(usize, usize); 10] = [
    (3, 3),
    (3, 4),
    (4, 3),
    (2, 4),
    (4, 2),
    (4, 4),
    (3, 5),
    (5, 3),
    (4, 5),
    (5, 4),
];

struct Lines {
    mask: u32,
    cells: u128,
    partners: u32,
}

// A line with fewer than two open cells cannot contribute a sector.
// Cache that check per projection, not per rectangle.
fn projections(empty: u128, offset: usize) -> [Vec<Lines>; 6] {
    let mut groups: [Vec<Lines>; 6] = std::array::from_fn(|_| Vec::new());
    for mask in 1u32..512 {
        let width = mask.count_ones() as usize;
        if !(2..=5).contains(&width) {
            continue;
        }
        let cells = house_union(mask << offset) & empty;
        let mut partners = 0u32;
        for i in 0..9 {
            if (cells & HOUSE[9 - offset + i]).count_ones() >= 2 {
                partners |= 1 << i;
            }
        }
        if partners.count_ones() >= 2 {
            groups[width].push(Lines {
                mask,
                cells,
                partners,
            });
        }
    }
    groups
}

/// Pairwise non-peer positions for the same digit need distinct links.
/// A greedy packing gives a lower bound. Reject only if even this bound
/// exceeds the number of cells. Ties still require the exact cover proof.
pub(super) fn fits(pos: &[u128; 9], set: u128) -> bool {
    let mut available = set.count_ones();
    for &p in pos {
        let mut sites = set & p;
        while sites != 0 {
            if available == 0 {
                return false;
            }
            available -= 1;
            let i = sites.trailing_zeros() as usize;
            sites &= !(PEER[i] | at(i));
        }
    }
    true
}

pub(super) fn find(b: &Board) -> Option<Deduction> {
    let pos = positions(b);
    let empty = pos.iter().fold(0, |a, x| a | x);
    let rows = projections(empty, 0);
    let cols = projections(empty, 9);
    for (nr, nc) in SHAPES {
        for r in &rows[nr] {
            if r.partners.count_ones() < nc as u32 {
                continue;
            }
            for c in &cols[nc] {
                if c.mask & !r.partners != 0 || r.mask & !c.partners != 0 {
                    continue;
                }
                let set = r.cells & c.cells;
                if set.count_ones() < 6 || !fits(&pos, set) {
                    continue;
                }
                let houses = r.mask | (c.mask << 9) | (0x1ff << 18);
                if let Some(hit) = locked_cells(b, &pos, set, houses, "msls") {
                    return Some(hit);
                }
            }
        }
    }
    super::msls_nonrect::find(b)
}
