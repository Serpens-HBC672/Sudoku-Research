use super::{Board, Check, Error, Grid, Technique, REGISTRY};
use serde::Serialize;

#[derive(Serialize, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct Assessment {
    steps: usize,
    // SE-style scores are fixed-point hundredths. YZF base points are integers.
    peak: u16,
    sum: u32,
    hardest: Option<&'static str>,
    hardest_count: usize,
    ep: u16,
    ed: u16,
    yzf_sum: u32,
    solved: bool,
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
    fn record(&mut self, technique: Technique, placed: bool, before_first_fill: &mut bool) {
        let score = technique.weight;
        if self.steps == 0 {
            self.ed = score;
        }
        if *before_first_fill {
            self.ep = self.ep.max(score);
            *before_first_fill = !placed;
        }
        self.steps += 1;
        self.sum += u32::from(score);
        self.yzf_sum += u32::from(technique.yzf_base);
        if score > self.peak {
            self.peak = score;
            self.hardest = Some(technique.key);
            self.hardest_count = 1;
        } else if self.hardest == Some(technique.key) {
            self.hardest_count += 1;
        }
    }
}

/// Replay from original clues in stable ascending rating order. Both scores
/// describe this same verified trace, independently of hint preferences.
pub fn evaluate(grid: Grid) -> Result<Evaluation, Error> {
    let (result, differences) = crate::inspect(&grid)?;
    let answer = match result {
        Check::Unique(solution) => solution,
        Check::NoSolution => return Err(Error::NoSolution),
        Check::Multiple => return Ok(Evaluation::Multiple(differences)),
    };
    let mut registry = REGISTRY.to_vec();
    registry.sort_by_key(|t| t.weight);
    let mut board = Board::new(grid);
    let mut report = Assessment::default();
    let mut before_first_fill = true;
    while board.grid != answer {
        let Some((tech, step)) = registry
            .iter()
            .find_map(|t| (t.find)(&board).map(|s| (t, s)))
        else {
            return Ok(Evaluation::Rated(report));
        };
        board = step.apply(&board, &answer)?;
        report.record(*tech, step.fill.is_some(), &mut before_first_fill);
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
            report.record(find(key), filled, &mut before_first_fill);
        }
        assert_eq!(report.ed, 260);
        assert_eq!(report.ep, 320);
        assert_eq!(report.peak, 700);
        assert_eq!(report.sum, 2210);
        assert_eq!(report.hardest_count, 2);
        assert_eq!(report.yzf_sum, 764);
    }
}
