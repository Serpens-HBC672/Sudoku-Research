//! Rust adaptation of Tdoku's triad DPLL solver for standard 9×9 grids.
//! Based on t-dillon/tdoku, commit af426180dc53aef89b82868e7b3fdfcf42165654,
//! src/solver_dpll_triad_simd.cc.
//!
//! BSD 2-Clause License
//! Copyright (c) 2019, Tom Dillon
//! All rights reserved.
//!
//! Redistribution and use in source and binary forms, with or without
//! modification, are permitted provided that the following conditions are met:
//!
//! 1. Redistributions of source code must retain the above copyright notice, this
//!    list of conditions and the following disclaimer.
//!
//! 2. Redistributions in binary form must reproduce the above copyright notice,
//!    this list of conditions and the following disclaimer in the documentation
//!    and/or other materials provided with the distribution.
//!
//! THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS"
//! AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE
//! IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE
//! ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE
//! LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL
//! DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR
//! SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER
//! CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY,
//! OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
//! OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.

use crate::board::{bit, cells, digits, units, Grid, ALL};
use crate::brute_force::{Check, Solutions, MAX_SEARCH_NODES};
use crate::Error;
#[cfg(target_arch = "x86_64")]
mod packed;
mod simd;

const INITIAL_CONFIGS: [u16; 8] = [ALL, ALL, ALL, ALL, ALL, ALL, 0, 0];

pub(crate) fn inspect(grid: &Grid) -> Result<(Check, Vec<usize>), Error> {
    #[cfg(target_arch = "x86_64")]
    if is_x86_feature_detected!("avx2") && is_x86_feature_detected!("popcnt") {
        // SAFETY: both CPU features required by the packed backend were checked.
        return unsafe { packed::inspect(grid) };
    }

    let (used, conflicts) = grid.constraints();
    if !conflicts.is_empty() {
        return Err(Error::Conflict);
    }

    let mut state = State {
        candidates: std::array::from_fn(|cell| {
            let given = grid.0[cell];
            if given != 0 {
                return bit(given);
            }
            let [row, col, box_id] = units(cell);
            ALL & !(used[row] | used[col] | used[box_id])
        }),
        bands: [INITIAL_CONFIGS; 6],
    };
    let mut solutions = Solutions::new();
    let mut remaining = MAX_SEARCH_NODES;
    state.visit((1 << 15) - 1, &mut solutions, &mut remaining)?;
    Ok(solutions.finish())
}

type Triads = [[[usize; 3]; 3]; 3];
type TriadMasks = [[u16; 3]; 3];

const TRIADS: [Triads; 6] = {
    let mut bands = [[[[0; 3]; 3]; 3]; 6];
    let mut band = 0;
    while band < 6 {
        let mut peer = 0;
        while peer < 3 {
            let mut line = 0;
            while line < 3 {
                let mut offset = 0;
                while offset < 3 {
                    let major = band % 3 * 3 + line;
                    let minor = peer * 3 + offset;
                    bands[band][peer][line][offset] = if band < 3 {
                        major * 9 + minor
                    } else {
                        minor * 9 + major
                    };
                    offset += 1;
                }
                line += 1;
            }
            peer += 1;
        }
        band += 1;
    }
    bands
};

// Worklist bits 0..9 are boxes; bits 9..15 are bands and stacks.
const fn band_bit(band: usize) -> u16 {
    1 << (9 + band)
}

const fn box_dependencies(box_index: usize) -> u16 {
    (1 << box_index) | band_bit(box_index / 3) | band_bit(3 + box_index % 3)
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct State {
    candidates: [u16; 81],
    // Three horizontal bands, three vertical stacks. Each permutation
    // holds a 9-bit mask of the digits that can still use it.
    // The last two lanes are zero padding for the 128-bit kernels.
    bands: [[u16; 8]; 6],
}

impl State {
    fn propagate_box(&mut self, box_index: usize, dirty: &mut u16) -> bool {
        let box_cells = cells(box_index + 18);
        let mut changed = false;
        let mut fixed = 0;
        for cell in box_cells {
            let mask = self.candidates[cell];
            if mask == 0 {
                return false;
            }
            if mask.is_power_of_two() {
                if fixed & mask != 0 {
                    return false;
                }
                fixed |= mask;
            }
        }

        let mut seen = 0;
        let mut repeated = 0;
        for cell in box_cells {
            let mask = &mut self.candidates[cell];
            if !mask.is_power_of_two() {
                changed |= *mask & fixed != 0;
                *mask &= !fixed;
                if *mask == 0 {
                    return false;
                }
            }
            repeated |= seen & *mask;
            seen |= *mask;
        }
        if seen != ALL {
            return false;
        }
        let hidden = seen & !repeated;
        for cell in box_cells {
            let mask = &mut self.candidates[cell];
            let required = *mask & hidden;
            if required != 0 {
                if !required.is_power_of_two() {
                    return false;
                }
                changed |= *mask != required;
                *mask = required;
            }
        }
        if changed {
            *dirty |= box_dependencies(box_index);
        }
        true
    }

    fn propagate_band(&mut self, band: usize, dirty: &mut u16) -> bool {
        let triads = &TRIADS[band];
        let mut allowed = triads.map(|peer| {
            peer.map(|line| {
                self.candidates[line[0]] | self.candidates[line[1]] | self.candidates[line[2]]
            })
        });
        let configs = &mut self.bands[band];
        restrict_configs(configs, &allowed);
        if configs.iter().fold(0, |union, mask| union | mask) != ALL {
            return false;
        }
        let mut possible = positive_triads(configs);

        // A triad contains three distinct digits. If just three remain
        // possible, each must occur in that triad and nowhere else in its box.
        let mut has_required = false;
        for (peer, &[a, b, c]) in possible.iter().enumerate() {
            let mut required = [0; 3];
            for (line, mask) in [a, b, c].into_iter().enumerate() {
                match mask.count_ones() {
                    0..=2 => return false,
                    3 => required[line] = mask,
                    _ => {}
                }
            }
            let [x, y, z] = required;
            has_required |= (x | y | z) != 0;
            allowed[peer] = [a & !(y | z), b & !(x | z), c & !(x | y)];
        }
        if has_required {
            let before = *configs;
            restrict_configs(configs, &allowed);
            if *configs != before {
                if configs.iter().fold(0, |union, mask| union | mask) != ALL {
                    return false;
                }
                possible = positive_triads(configs);
            }
        }

        for (peer, lines) in triads.iter().enumerate() {
            let mut changed = false;
            for (line, triad_cells) in lines.iter().enumerate() {
                let keep = possible[peer][line];
                for &cell in triad_cells {
                    let mask = &mut self.candidates[cell];
                    let next = *mask & keep;
                    if next == 0 {
                        return false;
                    }
                    changed |= next != *mask;
                    *mask = next;
                }
            }
            if changed {
                let box_index = if band < 3 {
                    band * 3 + peer
                } else {
                    peer * 3 + band - 3
                };
                *dirty |= box_dependencies(box_index);
            }
        }
        true
    }

    fn propagate(&mut self, mut dirty: u16) -> bool {
        while dirty != 0 {
            let constraint = dirty.trailing_zeros() as usize;
            dirty &= dirty - 1;
            let valid = if constraint < 9 {
                self.propagate_box(constraint, &mut dirty)
            } else {
                self.propagate_band(constraint - 9, &mut dirty)
            };
            if !valid {
                return false;
            }
        }
        true
    }

    fn visit(
        &mut self,
        dirty: u16,
        solutions: &mut Solutions,
        remaining: &mut usize,
    ) -> Result<(), Error> {
        *remaining = remaining.checked_sub(1).ok_or(Error::SearchLimit)?;
        if !self.propagate(dirty) {
            return Ok(());
        }

        let best_band = self
            .bands
            .iter()
            .enumerate()
            .filter_map(|(band, configs)| {
                let count: u32 = configs.iter().map(|mask| mask.count_ones()).sum();
                (count > 9).then_some((band, count))
            })
            .min_by_key(|&(_, count)| count);
        let Some((band, _)) = best_band else {
            // Each box/digit now has exactly one local row and column.
            // Their intersection fixes its cell.
            debug_assert!(self.candidates.iter().all(|mask| mask.is_power_of_two()));
            let answer = Grid(self.candidates.map(|mask| mask.trailing_zeros() as u8 + 1));
            solutions.record(answer);
            return Ok(());
        };

        let configs = &self.bands[band];
        let (_, digit, permutation) = digits(ALL)
            .filter_map(|digit| {
                let mask = bit(digit);
                let count = configs.iter().filter(|&&config| config & mask != 0).count();
                if count < 2 {
                    return None;
                }
                let first = configs.iter().position(|&config| config & mask != 0)?;
                Some((count, mask, first))
            })
            .min_by_key(|&(count, _, _)| count)
            .expect("an unfixed band has a digit with multiple permutations");

        // DPLL branches on assigning this permutation and on excluding it.
        let mut assigned = *self;
        for (index, config) in assigned.bands[band].iter_mut().enumerate() {
            if index != permutation {
                *config &= !digit;
            }
        }
        assigned.visit(band_bit(band), solutions, remaining)?;
        if !solutions.is_multiple() {
            self.bands[band][permutation] &= !digit;
            self.visit(band_bit(band), solutions, remaining)?;
        }
        Ok(())
    }
}

fn restrict_configs(configs: &mut [u16; 8], allowed: &TriadMasks) {
    // Each lane picks one triad from each box, with the three local
    // rows (or columns) forming one of the six possible permutations.
    let [[a, b, c], [d, e, f], [g, h, i]] = *allowed;
    simd::intersect(
        configs,
        &[a, b, c, c, a, b, 0, 0],
        &[e, f, d, e, f, d, 0, 0],
        &[i, g, h, g, h, i, 0, 0],
    );
}

fn positive_triads(configs: &[u16; 8]) -> TriadMasks {
    // Each triad is present in two permutations. Join their digit masks
    // in box/line order, with the ninth triad handled outside the vector.
    let [a, b, c, d, e, f, _, _] = *configs;
    let [p0, p1, p2, p3, p4, p5, p6, p7] =
        simd::union(&[a, b, c, c, a, b, b, c], &[e, f, d, f, d, e, d, e]);
    [[p0, p1, p2], [p3, p4, p5], [p6, p7, a | f]]
}
