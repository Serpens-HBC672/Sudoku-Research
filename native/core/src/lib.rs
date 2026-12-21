//! Platform-independent Sudoku model. Indices are row-major and zero based.
mod board;
mod brute_force;
mod dlx;
mod generate;
mod tdoku;
pub mod techniques;

pub use board::{Board, Grid, Snapshot};
pub use brute_force::{check, inspect, BruteForceSolver, Check};
pub use generate::{count_solutions, custom, generate, Difficulty};
use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Error {
    InvalidGrid,
    InvalidMasks,
    InvalidMove,
    GivenChanged,
    Conflict,
    NoSolution,
    Multiple,
    SearchLimit,
    WrongEntry,
    WrongExclusion,
    UnknownTechnique,
    BadFill,
    BadElimination,
    ZeroCandidates,
}
