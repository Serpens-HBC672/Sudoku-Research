use super::{
    reveal_step, Board, BruteForceSolver, Check, Error, Grid, TechniqueRating, REGISTRY,
    REVEAL_KEY, REVEAL_RATING,
};
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Serialize, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct Assessment {
    steps: usize,
    // SE-style scores are fixed-point hundredths. YZF base points are integers.
    peak: u16,
    sum: u32,
    hardest: Option<&'static str>,
    hardest_count: usize,
    brute_force_steps: usize,
    hardest_logical: Option<&'static str>,
    #[serde(skip)]
    logical_peak: u16,
    ep: u16,
    ed: u16,
    yzf_sum: u32,
    hodoku_sum: u32,
    hodoku_steps: usize,
    family_peaks: BTreeMap<&'static str, &'static str>,
    #[serde(skip)]
    family_weights: BTreeMap<&'static str, u16>,
    solved: bool,
}

fn family(key: &str) -> Option<&'static str> {
    Some(match key {
        "nakedPair"
        | "hiddenPair"
        | "nakedTriple"
        | "hiddenTriple"
        | "nakedQuad"
        | "hiddenQuad"
        | "almostPair"
        | "almostTriple"
        | "sueDeCoq"
        | "extendedSubsetPrinciple"
        | "alsXZ"
        | "alsXYWing"
        | "alsWWing"
        | "ahsXZ"
        | "ahsXYWing"
        | "ahsWWing"
        | "alsChain"
        | "ahsChain"
        | "deathBlossom"
        | "blossomLoop" => "sets",
        "xChain" | "xyChain" | "aic" | "groupedAic" | "complexAic" | "cellRegionFC" | "whip"
        | "gWhip" | "dynamicChain" | "brokenLoop" | "braid" | "gBraid" => "chains",
        "skLoop" | "msls" => "rank",
        "xWing"
        | "swordfish"
        | "jellyfish"
        | "finnedXWing"
        | "finnedSwordfish"
        | "finnedJellyfish"
        | "complexSwordfish"
        | "complexJellyfish"
        | "complexSquirmbagFish"
        | "multifish" => "fish",
        _ => return None,
    })
}

/// Preserve differing cells for the editor without solving the grid twice.
pub enum Evaluation {
    Rated(Assessment),
    Multiple(Vec<usize>),
}

pub fn assess(grid: Grid) -> Result<Assessment, Error> {
    match evaluate(grid)? {
        Evaluation::Rated(report) => Ok(report),
        Evaluation::Multiple(_) => Err(Error::Multiple),
    }
}

impl Assessment {
    fn record(
        &mut self,
        key: &'static str,
        rating: TechniqueRating,
        placed: bool,
        before_first_fill: &mut bool,
    ) {
        let score = rating.se_weight;
        if key == REVEAL_KEY {
            self.brute_force_steps += 1;
        } else if score > self.logical_peak {
            self.logical_peak = score;
            self.hardest_logical = Some(key);
        }
        if self.steps == 0 {
            self.ed = score;
        }
        if *before_first_fill {
            self.ep = self.ep.max(score);
            *before_first_fill = !placed;
        }
        self.steps += 1;
        self.sum += u32::from(score);
        self.yzf_sum += u32::from(rating.yzf_base);
        self.hodoku_sum += u32::from(rating.hodoku_base);
        self.hodoku_steps += 1;
        if let Some(family) = family(key) {
            let peak = self.family_weights.entry(family).or_default();
            if score > *peak {
                *peak = score;
                self.family_peaks.insert(family, key);
            }
        }
        if score > self.peak {
            self.peak = score;
            self.hardest = Some(key);
            self.hardest_count = 1;
        } else if self.hardest == Some(key) {
            self.hardest_count += 1;
        }
    }
}

/// Replay from original clues in stable ascending rating order. All scores
/// describe this same verified trace, independently of hint preferences.
pub fn evaluate(grid: Grid) -> Result<Evaluation, Error> {
    evaluate_with_solver(grid, BruteForceSolver::default())
}

/// Use the selected solver to check uniqueness before replaying logical steps.
pub fn evaluate_with_solver(grid: Grid, solver: BruteForceSolver) -> Result<Evaluation, Error> {
    evaluate_with_fallback(grid, solver, false)
}

/// After a stall, an opted-in replay reveals one cell and tries logic again.
pub fn evaluate_with_fallback(
    grid: Grid,
    solver: BruteForceSolver,
    allow_brute_force: bool,
) -> Result<Evaluation, Error> {
    let (result, differences) = solver.inspect(&grid)?;
    let answer = match result {
        Check::Unique(solution) => solution,
        Check::NoSolution => return Err(Error::NoSolution),
        Check::Multiple => return Ok(Evaluation::Multiple(differences)),
    };
    let mut registry = REGISTRY.to_vec();
    registry.sort_by_key(|t| (t.weight, t.yzf_base));
    let mut board = Board::new(grid);
    let mut report = Assessment::default();
    let mut before_first_fill = true;
    while board.grid != answer {
        let logical = registry
            .iter()
            .find_map(|t| (t.find)(&board).map(|step| (t.key, t.rating(), step)));
        let (key, rating, step) = match logical {
            Some(found) => found,
            None if allow_brute_force => (
                REVEAL_KEY,
                REVEAL_RATING,
                reveal_step(&board, &answer).ok_or(Error::BadFill)?,
            ),
            None => return Ok(Evaluation::Rated(report)),
        };
        board = step.apply(&board, &answer)?;
        report.record(key, rating, step.fill.is_some(), &mut before_first_fill);
    }
    report.solved = true;
    Ok(Evaluation::Rated(report))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn early_peak_stops_after_first_placement() {
        let find = |key| *REGISTRY.iter().find(|t| t.key == key).unwrap();
        let mut report = Assessment::default();
        let mut before_first_fill = true;
        for (key, filled) in [
            ("lockedCandidate", false),
            ("xWing", false),
            ("nakedSingle", true),
            ("aic", false),
            ("aic", false),
        ] {
            report.record(key, find(key).rating(), filled, &mut before_first_fill);
        }
        assert_eq!(report.ed, 260);
        assert_eq!(report.ep, 320);
        assert_eq!(report.peak, 700);
        assert_eq!(report.sum, 2130);
        assert_eq!(report.hardest_count, 2);
        assert_eq!(report.yzf_sum, 758);
        assert_eq!(report.hodoku_sum, 754);
        assert_eq!(report.hodoku_steps, report.steps);
        assert_eq!(report.family_peaks["chains"], "aic");
    }
}
