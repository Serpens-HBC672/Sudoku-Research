//! Exact solvers available to Rust callers.
use crate::{dlx, generate, tdoku, Error, Grid};
use serde::Deserialize;

#[derive(Debug, PartialEq, Eq)]
pub enum Check {
    NoSolution,
    Unique(Grid),
    Multiple,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum BruteForceSolver {
    Backtracking,
    #[default]
    Dlx,
    Tdoku,
}

impl BruteForceSolver {
    pub const ALL: [Self; 3] = [Self::Backtracking, Self::Dlx, Self::Tdoku];

    pub const fn key(self) -> &'static str {
        match self {
            Self::Backtracking => "backtracking",
            Self::Dlx => "dlx",
            Self::Tdoku => "tdoku",
        }
    }

    pub fn check(self, grid: &Grid) -> Result<Check, Error> {
        self.inspect(grid).map(|(result, _)| result)
    }

    /// Stop at two solutions. For a multiple result, return the indices
    /// where the two witnesses found by this solver differ.
    pub fn inspect(self, grid: &Grid) -> Result<(Check, Vec<usize>), Error> {
        match self {
            Self::Backtracking => generate::inspect(grid),
            Self::Dlx => dlx::inspect(grid),
            Self::Tdoku => tdoku::inspect(grid),
        }
    }
}

pub fn check(grid: &Grid) -> Result<Check, Error> {
    BruteForceSolver::default().check(grid)
}

pub fn inspect(grid: &Grid) -> Result<(Check, Vec<usize>), Error> {
    BruteForceSolver::default().inspect(grid)
}

pub(crate) const MAX_SEARCH_NODES: usize = 2_000_000;

pub(crate) struct Solutions {
    first: Option<Grid>,
    second: Option<Grid>,
}

impl Solutions {
    pub(crate) fn new() -> Self {
        Self {
            first: None,
            second: None,
        }
    }

    pub(crate) fn record(&mut self, solution: Grid) {
        if self.first.is_none() {
            self.first = Some(solution);
        } else {
            self.second = Some(solution);
        }
    }

    pub(crate) fn is_multiple(&self) -> bool {
        self.second.is_some()
    }

    pub(crate) fn count(&self) -> u8 {
        u8::from(self.first.is_some()) + u8::from(self.second.is_some())
    }

    pub(crate) fn unique(&self) -> Option<Grid> {
        self.first.filter(|_| self.second.is_none())
    }

    pub(crate) fn finish(self) -> (Check, Vec<usize>) {
        match (self.first, self.second) {
            (None, _) => (Check::NoSolution, vec![]),
            (Some(first), None) => (Check::Unique(first), vec![]),
            (Some(first), Some(second)) => (
                Check::Multiple,
                (0..81).filter(|&i| first.0[i] != second.0[i]).collect(),
            ),
        }
    }
}
