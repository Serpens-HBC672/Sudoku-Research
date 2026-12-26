//! Read-only finders share a registry. Only the dispatcher can commit a deduction.
mod advanced;
mod combinations;
mod fish;
mod gsp;
mod lines;
mod links;
mod locked;
mod proof;
mod rating;
mod singles;
mod subsets;
use combinations::combinations;
pub use gsp::Symmetry;

use crate::board::{bit, cells, digits, units};
use crate::{Board, BruteForceSolver, Check, Error, Grid};
pub use proof::{
    LinkKind, Proof, ProofBranch, ProofContradiction, ProofGroup, ProofNode, ProofPath, ProofRole,
};
pub use rating::{
    assess, evaluate, evaluate_with_fallback, evaluate_with_solver, Assessment, Evaluation,
};
use serde::Serialize;

#[derive(Clone, Copy)]
struct Technique {
    weight: u16, // SE-style hundredths
    yzf_base: u16,
    hodoku_base: u16,
    key: &'static str,
    find: fn(&Board) -> Option<Deduction>,
}
// YZF base points come from the catalog recorded in the solver performance benchmark.
// They do not include any variant-specific adjustments in the reference solver.
// HoDoKu defaults and project extensions are documented in NATIVE.md.
const REGISTRY: &[Technique] = &[
    Technique {
        key: "fullHouse",
        weight: 100,
        yzf_base: 4,
        hodoku_base: 4,
        find: singles::full_house,
    },
    Technique {
        key: "nakedSingle",
        weight: 150,
        yzf_base: 8,
        hodoku_base: 4,
        find: singles::naked,
    },
    Technique {
        key: "hiddenSingle",
        weight: 230,
        yzf_base: 14,
        hodoku_base: 14,
        find: singles::hidden,
    },
    Technique {
        key: "lockedCandidate",
        weight: 260,
        yzf_base: 50,
        hodoku_base: 50,
        find: locked::find,
    },
    Technique {
        key: "gsp",
        weight: 280,
        yzf_base: 55,
        hodoku_base: 60,
        find: gsp::find,
    },
    Technique {
        key: "nakedPair",
        weight: 300,
        yzf_base: 60,
        hodoku_base: 60,
        find: subsets::naked::<2>,
    },
    Technique {
        key: "hiddenPair",
        weight: 340,
        yzf_base: 70,
        hodoku_base: 70,
        find: subsets::hidden::<2>,
    },
    Technique {
        key: "nakedTriple",
        weight: 360,
        yzf_base: 80,
        hodoku_base: 80,
        find: subsets::naked::<3>,
    },
    Technique {
        key: "hiddenTriple",
        weight: 400,
        yzf_base: 100,
        hodoku_base: 100,
        find: subsets::hidden::<3>,
    },
    Technique {
        key: "nakedQuad",
        weight: 500,
        yzf_base: 120,
        hodoku_base: 120,
        find: subsets::naked::<4>,
    },
    Technique {
        key: "hiddenQuad",
        weight: 540,
        yzf_base: 150,
        hodoku_base: 150,
        find: subsets::hidden::<4>,
    },
    Technique {
        key: "xWing",
        weight: 320,
        yzf_base: 140,
        hodoku_base: 140,
        find: fish::find::<2>,
    },
    Technique {
        key: "swordfish",
        weight: 380,
        yzf_base: 150,
        hodoku_base: 150,
        find: fish::find::<3>,
    },
    Technique {
        key: "jellyfish",
        weight: 410,
        yzf_base: 160,
        hodoku_base: 160,
        find: fish::find::<4>,
    },
    Technique {
        key: "almostPair",
        weight: 350,
        yzf_base: 140,
        hodoku_base: 140,
        find: advanced::almost::<2>,
    },
    Technique {
        key: "almostTriple",
        weight: 420,
        yzf_base: 160,
        hodoku_base: 160,
        find: advanced::almost::<3>,
    },
    Technique {
        key: "bugOne",
        weight: 490,
        yzf_base: 100,
        hodoku_base: 100,
        find: advanced::bug_one,
    },
    Technique {
        key: "avoidableRectangle",
        weight: 460,
        yzf_base: 100,
        hodoku_base: 100,
        find: advanced::avoidable,
    },
    Technique {
        key: "skyscraper",
        weight: 400,
        yzf_base: 130,
        hodoku_base: 130,
        find: links::skyscraper,
    },
    Technique {
        key: "twoStringKite",
        weight: 400,
        yzf_base: 150,
        hodoku_base: 150,
        find: links::kite,
    },
    Technique {
        key: "emptyRectangle",
        weight: 400,
        yzf_base: 120,
        hodoku_base: 120,
        find: advanced::empty,
    },
    Technique {
        key: "eriPair",
        weight: 430,
        yzf_base: 130,
        hodoku_base: 130,
        find: advanced::eri,
    },
    Technique {
        key: "wWing",
        weight: 440,
        yzf_base: 150,
        hodoku_base: 150,
        find: advanced::w_wing,
    },
    Technique {
        key: "xyWing",
        weight: 420,
        yzf_base: 160,
        hodoku_base: 160,
        find: advanced::xy,
    },
    Technique {
        key: "xyzWing",
        weight: 430,
        yzf_base: 180,
        hodoku_base: 180,
        find: advanced::xyz,
    },
    Technique {
        key: "xyzRing",
        weight: 470,
        yzf_base: 190,
        hodoku_base: 190,
        find: advanced::xyz_ring,
    },
    Technique {
        key: "bugPlusN",
        weight: 500,
        yzf_base: 190,
        hodoku_base: 190,
        find: advanced::bug,
    },
    Technique {
        key: "bivalueOddagon",
        weight: 510,
        yzf_base: 190,
        hodoku_base: 190,
        find: advanced::oddagon,
    },
    Technique {
        key: "wxyzWing",
        weight: 460,
        yzf_base: 200,
        hodoku_base: 200,
        find: advanced::wxyz,
    },
    Technique {
        key: "uniqueRectangle",
        weight: 450,
        yzf_base: 150,
        hodoku_base: 100,
        find: advanced::rectangle,
    },
    Technique {
        key: "uniqueLoop",
        weight: 500,
        yzf_base: 200,
        hodoku_base: 200,
        find: advanced::unique_loop,
    },
    Technique {
        key: "extendedRectangle",
        weight: 520,
        yzf_base: 200,
        hodoku_base: 200,
        find: advanced::extended,
    },
    Technique {
        key: "finnedXWing",
        weight: 430,
        yzf_base: 140,
        hodoku_base: 130,
        find: advanced::finned::<2>,
    },
    Technique {
        key: "finnedSwordfish",
        weight: 450,
        yzf_base: 220,
        hodoku_base: 200,
        find: advanced::finned::<3>,
    },
    Technique {
        key: "finnedJellyfish",
        weight: 470,
        yzf_base: 250,
        hodoku_base: 250,
        find: advanced::finned::<4>,
    },
    Technique {
        key: "sueDeCoq",
        weight: 550,
        yzf_base: 250,
        hodoku_base: 250,
        find: advanced::sue,
    },
    Technique {
        key: "fireworks",
        weight: 570,
        yzf_base: 250,
        hodoku_base: 250,
        find: advanced::fireworks,
    },
    Technique {
        key: "brokenWing",
        weight: 530,
        yzf_base: 250,
        hodoku_base: 250,
        find: advanced::broken,
    },
    Technique {
        key: "xChain",
        weight: 500,
        yzf_base: 260,
        hodoku_base: 260,
        find: advanced::x_chain,
    },
    Technique {
        key: "xyChain",
        weight: 520,
        yzf_base: 260,
        hodoku_base: 260,
        find: advanced::xy_chain,
    },
    Technique {
        key: "aic",
        weight: 700,
        yzf_base: 280,
        hodoku_base: 280,
        find: advanced::links_als::find::<41>,
    },
    Technique {
        key: "groupedAic",
        weight: 730,
        yzf_base: 290,
        hodoku_base: 300,
        find: advanced::links_als::find::<42>,
    },
    Technique {
        key: "alsXZ",
        weight: 600,
        yzf_base: 300,
        hodoku_base: 300,
        find: advanced::links_als::find::<43>,
    },
    Technique {
        key: "alsXYWing",
        weight: 640,
        yzf_base: 320,
        hodoku_base: 320,
        find: advanced::links_als::find::<44>,
    },
    Technique {
        key: "alsWWing",
        weight: 640,
        yzf_base: 340,
        hodoku_base: 340,
        find: advanced::links_als::find::<45>,
    },
    Technique {
        key: "ahsXZ",
        weight: 620,
        yzf_base: 300,
        hodoku_base: 300,
        find: advanced::links_als::find::<46>,
    },
    Technique {
        key: "ahsXYWing",
        weight: 660,
        yzf_base: 320,
        hodoku_base: 320,
        find: advanced::links_als::find::<47>,
    },
    Technique {
        key: "ahsWWing",
        weight: 660,
        yzf_base: 340,
        hodoku_base: 340,
        find: advanced::links_als::find::<48>,
    },
    Technique {
        key: "alsChain",
        weight: 650,
        yzf_base: 350,
        hodoku_base: 340,
        find: advanced::links_als::find::<49>,
    },
    Technique {
        key: "ahsChain",
        weight: 680,
        yzf_base: 350,
        hodoku_base: 340,
        find: advanced::links_als::find::<50>,
    },
    Technique {
        key: "deathBlossom",
        weight: 750,
        yzf_base: 360,
        hodoku_base: 360,
        find: advanced::fish_blossom::find::<51>,
    },
    Technique {
        key: "complexSwordfish",
        weight: 620,
        yzf_base: 350,
        hodoku_base: 350,
        find: advanced::fish_blossom::find::<52>,
    },
    Technique {
        key: "complexJellyfish",
        weight: 670,
        yzf_base: 350,
        hodoku_base: 370,
        find: advanced::fish_blossom::find::<53>,
    },
    Technique {
        key: "complexSquirmbagFish",
        weight: 720,
        yzf_base: 370,
        hodoku_base: 470,
        find: advanced::fish_blossom::find::<54>,
    },
    Technique {
        key: "blossomLoop",
        weight: 780,
        yzf_base: 400,
        hodoku_base: 400,
        find: advanced::fish_blossom::find::<55>,
    },
    Technique {
        key: "complexAic",
        weight: 800,
        yzf_base: 400,
        hodoku_base: 400,
        find: advanced::fish_blossom::find::<56>,
    },
    Technique {
        key: "cellRegionFC",
        weight: 930,
        yzf_base: 400,
        hodoku_base: 500,
        find: advanced::forcing::find::<57>,
    },
    Technique {
        key: "whip",
        weight: 850,
        yzf_base: 450,
        hodoku_base: 450,
        find: advanced::forcing::find::<58>,
    },
    Technique {
        key: "gWhip",
        weight: 890,
        yzf_base: 475,
        hodoku_base: 470,
        find: advanced::forcing::find::<59>,
    },
    Technique {
        key: "dynamicChain",
        weight: 1060,
        yzf_base: 500,
        hodoku_base: 500,
        find: advanced::forcing::find::<60>,
    },
    Technique {
        key: "braid",
        weight: 920,
        yzf_base: 500,
        hodoku_base: 650,
        find: advanced::forcing::find::<61>,
    },
    Technique {
        key: "gBraid",
        weight: 960,
        yzf_base: 500,
        hodoku_base: 700,
        find: advanced::forcing::find::<62>,
    },
    Technique {
        key: "skLoop",
        weight: 1000,
        yzf_base: 500,
        hodoku_base: 500,
        find: advanced::large_patterns::find::<63>,
    },
    Technique {
        key: "msls",
        weight: 1030,
        yzf_base: 500,
        hodoku_base: 500,
        find: advanced::large_patterns::find::<64>,
    },
    Technique {
        key: "multifish",
        weight: 980,
        yzf_base: 500,
        hodoku_base: 500,
        find: advanced::large_patterns::find::<65>,
    },
    Technique {
        key: "juniorExocet",
        weight: 1040,
        yzf_base: 500,
        hodoku_base: 500,
        find: advanced::large_patterns::find::<66>,
    },
    Technique {
        key: "seniorExocet",
        weight: 1050,
        yzf_base: 600,
        hodoku_base: 600,
        find: advanced::large_patterns::find::<67>,
    },
    Technique {
        key: "weakExocet",
        weight: 1050,
        yzf_base: 500,
        hodoku_base: 500,
        find: advanced::large_patterns::find::<68>,
    },
    Technique {
        key: "tripletOddagon",
        weight: 820,
        yzf_base: 500,
        hodoku_base: 500,
        find: advanced::large_patterns::find::<69>,
    },
    Technique {
        key: "extendedSubsetPrinciple",
        weight: 540,
        yzf_base: 250,
        hodoku_base: 250,
        find: advanced::esp,
    },
    Technique {
        key: "uniqueMatrix",
        weight: 520,
        yzf_base: 220,
        hodoku_base: 220,
        find: advanced::unique_matrix,
    },
    Technique {
        key: "braidAnalysisLite",
        weight: 590,
        yzf_base: 300,
        hodoku_base: 300,
        find: advanced::braid_lite,
    },
    Technique {
        key: "fatRing",
        weight: 620,
        yzf_base: 320,
        hodoku_base: 320,
        find: advanced::fat_ring,
    },
    Technique {
        key: "qiuDeadlyPattern",
        weight: 580,
        yzf_base: 270,
        hodoku_base: 270,
        find: advanced::qiu,
    },
    Technique {
        key: "brokenLoop",
        weight: 640,
        yzf_base: 280,
        hodoku_base: 280,
        find: advanced::broken_loop,
    },
    Technique {
        key: "reverseBug",
        weight: 600,
        yzf_base: 265,
        hodoku_base: 265,
        find: advanced::reverse_bug,
    },
];

// Brute Force stays outside the logical registry. The project SE-style
// weight and base points mark an opt-in search step above the logical weights.
const REVEAL_KEY: &str = "bruteForce";
const REVEAL_RATING: TechniqueRating = TechniqueRating {
    se_weight: 1200,
    yzf_base: 1000,
    hodoku_base: 10_000,
};

pub fn keys() -> impl Iterator<Item = &'static str> {
    REGISTRY
        .iter()
        .map(|t| t.key)
        .chain(std::iter::once(REVEAL_KEY))
}

#[derive(Debug, Serialize, Clone, Copy, PartialEq, Eq)]
pub struct Fact {
    pub cell: usize,
    pub digit: u8,
}

#[derive(Debug, Serialize)]
pub struct Finding {
    pub technique: &'static str,
    #[serde(flatten)]
    pub step: Deduction,
}

#[derive(Debug, Serialize)]
pub struct Deduction {
    pub fill: Option<Fact>,
    pub eliminations: Vec<Fact>,
    pub pattern: Vec<usize>,
    pub digits: Vec<u8>,
    pub unit: Option<usize>,
    pub target: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub symmetry: Option<Symmetry>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proof: Option<Box<Proof>>,
}

impl Deduction {
    fn proof(&mut self) -> &mut Proof {
        self.proof.get_or_insert_with(Box::default)
    }

    fn fill(cell: usize, digit: u8, unit: Option<usize>) -> Self {
        Self {
            fill: Some(Fact { cell, digit }),
            eliminations: vec![],
            pattern: vec![],
            digits: vec![digit],
            unit,
            target: None,
            symmetry: None,
            kind: None,
            proof: None,
        }
    }
    fn eliminate(
        unit: usize,
        target: Option<usize>,
        pattern: Vec<usize>,
        digits: Vec<u8>,
        eliminations: Vec<Fact>,
    ) -> Option<Self> {
        if eliminations.is_empty() {
            return None;
        }
        Some(Self {
            fill: None,
            eliminations,
            pattern,
            digits,
            unit: Some(unit),
            target,
            symmetry: None,
            kind: None,
            proof: None,
        })
    }

    fn apply(&self, board: &Board, answer: &Grid) -> Result<Board, Error> {
        let valid = |Fact { cell, digit }: Fact| {
            cell < 81 && (1..=9).contains(&digit) && board.masks[cell] & bit(digit) != 0
        };
        if let Some(f) = self.fill {
            if !valid(f) || answer.0[f.cell] != f.digit || !self.eliminations.is_empty() {
                return Err(Error::BadFill);
            }
        } else {
            if self.eliminations.is_empty() {
                return Err(Error::BadElimination);
            }
            for &f in &self.eliminations {
                if !valid(f) || answer.0[f.cell] == f.digit {
                    return Err(Error::BadElimination);
                }
            }
        }
        let next = self.commit(board)?;
        if (0..81).any(|i| next.grid.0[i] == 0 && next.masks[i] == 0) {
            return Err(Error::ZeroCandidates);
        }
        Ok(next)
    }

    fn commit(&self, board: &Board) -> Result<Board, Error> {
        if let Some(f) = self.fill {
            return board.enter(f.cell, f.digit);
        }
        let mut next = board.clone();
        for f in &self.eliminations {
            next.erase(f.cell, f.digit);
        }
        Ok(next)
    }
}

fn spots(board: &Board, unit: usize, digit: u8) -> Vec<usize> {
    cells(unit)
        .into_iter()
        .filter(|&i| board.masks[i] & bit(digit) != 0)
        .collect()
}

/// The original givens determine the reference answer even after many edits.
pub fn suggest(board: &Board, order: &[String]) -> Result<Vec<(Finding, Board)>, Error> {
    search(board, order, true)
}

/// Stop on the first match for hints and automatic play. Only a technique list
/// should pay the cost of running every finder.
pub fn search(board: &Board, order: &[String], all: bool) -> Result<Vec<(Finding, Board)>, Error> {
    search_with_solver(board, order, all, BruteForceSolver::default())
}

/// Run strict search with the given backend for the reference answer.
pub fn search_with_solver(
    board: &Board,
    order: &[String],
    all: bool,
    solver: BruteForceSolver,
) -> Result<Vec<(Finding, Board)>, Error> {
    scan(board, order, all, false, solver)
}

/// Interactive mode may offer a correction or an explicitly identified reveal.
/// A mixed technique list and logical assessment never include an answer reveal;
/// selecting only the named search fallback is an explicit reveal request.
pub fn hint(board: &Board, order: &[String], all: bool) -> Result<Vec<(Finding, Board)>, Error> {
    hint_with_solver(board, order, all, BruteForceSolver::default())
}

/// Run interactive hints with the given backend for the reference answer.
pub fn hint_with_solver(
    board: &Board,
    order: &[String],
    all: bool,
    solver: BruteForceSolver,
) -> Result<Vec<(Finding, Board)>, Error> {
    scan(board, order, all, true, solver)
}

fn scan(
    original: &Board,
    order: &[String],
    all: bool,
    interactive: bool,
    solver: BruteForceSolver,
) -> Result<Vec<(Finding, Board)>, Error> {
    // Explicit reveals must validate the actual board. Only ordinary
    // interactive hints may reason on a temporary view to propose a fix.
    let reveal_only = order.len() == 1 && order[0] == REVEAL_KEY;
    let can_correct = interactive && !reveal_only;
    if !can_correct && !original.conflicts.is_empty() {
        return Err(Error::Conflict);
    }
    let answer = match solver.check(&original.givens)? {
        Check::Unique(answer) => answer,
        Check::NoSolution => return Err(Error::NoSolution),
        Check::Multiple => return Err(Error::Multiple),
    };
    let view = original.without_wrong_entries(&answer);
    if !can_correct && view.is_some() {
        return Err(Error::WrongEntry);
    }
    let board = view.as_ref().unwrap_or(original);
    for (i, &mask) in board.excluded.iter().enumerate() {
        if mask & bit(answer.0[i]) != 0 {
            return Err(Error::WrongExclusion);
        }
    }
    // Selecting only the named search fallback opts into an answer reveal.
    // A saved/default catalog containing that key is NOT such a request.
    // In particular it never appears in a list of ordinary available moves.
    if reveal_only {
        return search_reveal(original, &answer);
    }
    let mut chain = Vec::with_capacity(REGISTRY.len());
    for (index, key) in order.iter().enumerate() {
        if order[..index].contains(key) {
            return Err(Error::UnknownTechnique);
        }
        if key == REVEAL_KEY {
            continue;
        }
        let technique = REGISTRY
            .iter()
            .find(|t| t.key == key)
            .ok_or(Error::UnknownTechnique)?;
        chain.push(technique);
    }
    let mut result = vec![];
    for technique in chain {
        if let Some(step) = (technique.find)(board) {
            let next = step.apply(board, &answer)?;
            result.push((
                Finding {
                    technique: technique.key,
                    step,
                },
                next,
            ));
            if !all {
                break;
            }
        }
    }
    if interactive && !all && result.is_empty() {
        // min_by_key returns the first minimum in row-major order.
        if let Some(cell) = (0..81)
            .filter(|&i| board.grid.0[i] == 0)
            .min_by_key(|&i| board.masks[i].count_ones())
        {
            let step = Deduction::fill(cell, answer.0[cell], None);
            let next = step.apply(board, &answer)?;
            result.push((
                Finding {
                    technique: "advanced",
                    step,
                },
                next,
            ));
        }
    }
    if view.is_some() {
        return reconcile_entries(original, &answer, result);
    }
    Ok(result)
}

/// The caller validated uniqueness, current entries and erased candidates.
/// As in the offline catalog, minimize live candidates; tied cells are
/// visited in row-major order. No search result enters logical detection.
fn reveal_step(board: &Board, answer: &Grid) -> Option<Deduction> {
    let cell = (0..81)
        .filter(|&i| board.grid.0[i] == 0 && board.masks[i] & bit(answer.0[i]) != 0)
        .min_by_key(|&i| board.masks[i].count_ones())?;
    let mut step = Deduction::fill(cell, answer.0[cell], None);
    step.kind = Some("searchReveal");
    step.pattern.push(cell);
    Some(step)
}

fn search_reveal(board: &Board, answer: &Grid) -> Result<Vec<(Finding, Board)>, Error> {
    let Some(step) = reveal_step(board, answer) else {
        return Ok(vec![]);
    };
    let next = step.apply(board, answer)?;
    Ok(vec![(
        Finding {
            technique: REVEAL_KEY,
            step,
        },
        next,
    )])
}

/// Check the natural deduction first. Offer a correction only when its fill
/// or first relevant elimination actually reaches a wrong cell. Preserve all
/// other guesses on the real board and deduplicate fixes in list mode.
fn reconcile_entries(
    original: &Board,
    answer: &Grid,
    steps: Vec<(Finding, Board)>,
) -> Result<Vec<(Finding, Board)>, Error> {
    let mut seen = [false; 81];
    let mut suggestions = Vec::with_capacity(steps.len());
    for (finding, _) in steps {
        let touched = finding
            .step
            .fill
            .iter()
            .chain(&finding.step.eliminations)
            .map(|fact| fact.cell)
            .find(|&cell| original.grid.0[cell] != 0 && original.grid.0[cell] != answer.0[cell]);
        let proposal = if let Some(cell) = touched {
            if seen[cell] {
                continue;
            }
            seen[cell] = true;
            Finding {
                technique: "fix",
                step: Deduction::fill(cell, answer.0[cell], None),
            }
        } else {
            finding
        };
        let next = proposal.step.commit(original)?;
        suggestions.push((proposal, next));
    }
    Ok(suggestions)
}

pub fn advanced_order() -> Vec<&'static str> {
    let mut logical = by_weight(REGISTRY);
    logical.push(REVEAL_KEY);
    logical
}

// Preserve the initial Android hint order. New keys follow registry order.
const ANDROID_FIRST: [&str; 14] = [
    "nakedSingle",
    "hiddenSingle",
    "lockedCandidate",
    "gsp",
    "nakedPair",
    "hiddenPair",
    "nakedTriple",
    "hiddenTriple",
    "nakedQuad",
    "hiddenQuad",
    "xWing",
    "swordfish",
    "skyscraper",
    "twoStringKite",
];

// Keep the native additions out of the app until their resources are ready.
fn android_registry() -> &'static [Technique] {
    &REGISTRY[..69]
}

pub fn android_catalog() -> (Vec<&'static str>, Vec<&'static str>) {
    let remaining = android_registry()
        .iter()
        .map(|t| t.key)
        .filter(|key| !ANDROID_FIRST.contains(key));
    (
        ANDROID_FIRST.into_iter().chain(remaining).collect(),
        by_weight(android_registry()),
    )
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TechniqueRating {
    se_weight: u16,
    yzf_base: u16,
    hodoku_base: u16,
}

impl Technique {
    fn rating(self) -> TechniqueRating {
        TechniqueRating {
            se_weight: self.weight,
            yzf_base: self.yzf_base,
            hodoku_base: self.hodoku_base,
        }
    }
}

pub fn android_ratings() -> std::collections::BTreeMap<&'static str, TechniqueRating> {
    REGISTRY
        .iter()
        .map(|t| (t.key, t.rating()))
        .chain(std::iter::once((REVEAL_KEY, REVEAL_RATING)))
        .collect()
}

fn by_weight(registry: &[Technique]) -> Vec<&'static str> {
    let mut chain = registry.iter().collect::<Vec<_>>();
    chain.sort_by_key(|t| std::cmp::Reverse(t.weight));
    chain.into_iter().map(|t| t.key).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_finder_results_do_not_mutate_board() {
        let mut solution = Grid::EMPTY;
        solution.0[0] = 1;
        let original = Board::new(Grid::EMPTY);
        let bad = Deduction::fill(0, 2, None);
        assert_eq!(bad.apply(&original, &solution).unwrap_err(), Error::BadFill);
        let erase =
            Deduction::eliminate(0, None, vec![], vec![1], vec![Fact { cell: 0, digit: 1 }])
                .unwrap();
        assert_eq!(
            erase.apply(&original, &solution).unwrap_err(),
            Error::BadElimination
        );
        let mut excluded = [0; 81];
        excluded[1] = 511 ^ bit(1);
        let limited = Board::restore(Grid::EMPTY, Grid::EMPTY, &excluded).unwrap();
        assert_eq!(
            Deduction::fill(0, 1, None)
                .apply(&limited, &solution)
                .unwrap_err(),
            Error::ZeroCandidates
        );
        assert_eq!(original.grid(), &Grid::EMPTY);
        assert_eq!(original.masks(), &[511; 81]);
    }
}
