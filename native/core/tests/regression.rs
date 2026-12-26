use serde_json::{json, Value};
use sudoku_core::{
    check, count_solutions, generate, techniques, Board, Check, Difficulty, Error, Grid,
};

#[path = "support/advanced.rs"]
mod advanced;
mod support;
use support::corpus;

fn order() -> Vec<String> {
    techniques::keys().map(str::to_owned).collect()
}

fn archived_findings(steps: &[(techniques::Finding, Board)]) -> Value {
    Value::Array(
        steps
            .iter()
            .map(|(finding, _)| {
                let mut value = json!(finding);
                value.as_object_mut().unwrap().remove("proof");
                value
            })
            .collect(),
    )
}

// Preserve the collaborator's historical groups independently of insertions.
const NEW: [&str; 6] = [
    "fullHouse",
    "jellyfish",
    "almostPair",
    "almostTriple",
    "bugOne",
    "avoidableRectangle",
];
const STUDIO: &[&str] = &[
    "extendedSubsetPrinciple",
    "uniqueMatrix",
    "braidAnalysisLite",
    "fatRing",
    "qiuDeadlyPattern",
    "brokenLoop",
    "reverseBug",
];

fn previous_order() -> Vec<String> {
    order()
        .into_iter()
        .filter(|k| !NEW.contains(&k.as_str()) && !STUDIO.contains(&k.as_str()))
        .collect()
}

#[test]
fn all_reference_solutions() {
    for (index, (puzzle, solution)) in corpus().into_iter().enumerate() {
        assert_eq!(
            check(&puzzle),
            Ok(Check::Unique(solution)),
            "case {}",
            index + 1
        );
    }
}

#[test]
fn five_finders_match_baseline_including_misses() {
    let expected: Vec<Value> =
        serde_json::from_str(include_str!("../../../fixtures/first-findings.json")).unwrap();
    assert_eq!(expected.len(), 57);
    // Freeze this subset so registering a new finder does not invalidate old fixtures.
    let keys = [
        "nakedSingle",
        "hiddenSingle",
        "lockedCandidate",
        "nakedPair",
        "hiddenPair",
    ]
    .map(str::to_owned);
    for (index, (grid, _)) in corpus().into_iter().enumerate() {
        let board = Board::new(grid);
        let steps = techniques::suggest(&board, &keys).unwrap();
        let mut actual = archived_findings(&steps);
        let mut archived = expected[index].clone();
        let archived_steps = archived.as_array_mut().unwrap();
        let is_hidden = |step: &Value| step["technique"] == "hiddenSingle";
        // The web oracle also reported naked singles as hidden singles. Keep
        // the archived trace, and compare its other findings in those cases.
        if archived_steps
            .iter()
            .filter(|step| is_hidden(step))
            .any(|step| {
                let cell = step["fill"]["cell"].as_u64().unwrap() as usize;
                board.masks()[cell].count_ones() == 1
            })
        {
            archived_steps.retain(|step| !is_hidden(step));
            actual
                .as_array_mut()
                .unwrap()
                .retain(|step| !is_hidden(step));
        }
        assert_eq!(actual, archived, "case {}", index + 1);
    }
}

#[test]
fn replay_until_stalled_preserves_givens_and_answer() {
    let (mut total_moves, mut solved) = (0_usize, 0_usize);
    let keys: Vec<_> = order().into_iter().filter(|k| k != "bruteForce").collect();
    for (index, (grid, answer)) in corpus().into_iter().enumerate() {
        let (board, trace) = support::replay(grid, answer, &keys);
        total_moves += trace.len();
        let complete = *board.grid() == answer;
        assert!(
            complete || matches!(index + 1, 21 | 22 | 24 | 39 | 40),
            "logic regressed on case {}",
            index + 1
        );
        solved += usize::from(complete);
    }
    eprintln!(
        "public traces: 57 puzzles, {total_moves} verified transitions, {solved} logically solved"
    );
}

#[test]
fn registry_respects_filter_and_order() {
    let board = Board::new(corpus()[0].0);
    let keys = vec!["hiddenPair".to_owned(), "hiddenSingle".to_owned()];
    let steps = techniques::suggest(&board, &keys).unwrap();
    assert_eq!(steps[0].0.technique, "hiddenPair");
    assert_eq!(steps[1].0.technique, "hiddenSingle");
    assert!(techniques::suggest(&board, &[]).unwrap().is_empty());
    assert_eq!(
        techniques::suggest(&board, &["unknown".into()]).unwrap_err(),
        Error::UnknownTechnique
    );
}

#[test]
fn generated_boards_are_unique_by_both_algorithms() {
    for level in [Difficulty::Easy, Difficulty::Medium, Difficulty::Hard] {
        for seed in [0, 42, 1234, 2026] {
            let grid = generate(level, seed).unwrap();
            assert_eq!(grid, generate(level, seed).unwrap());
            assert_eq!(count_solutions(&grid), Ok(1));
            assert!(matches!(check(&grid), Ok(Check::Unique(_))));
            assert!(grid.values().iter().filter(|&&d| d == 0).count() >= 40);
        }
    }
}

#[test]
fn input_and_error_boundaries() {
    assert_eq!(Grid::parse(&".........\n".repeat(9)), Ok(Grid::EMPTY));
    for text in [".".repeat(80), "0".repeat(82), "X".repeat(81)] {
        assert_eq!(Grid::parse(&text), Err(Error::InvalidGrid));
    }
    assert_eq!(check(&Grid::EMPTY), Ok(Check::Multiple));
    assert_eq!(count_solutions(&Grid::EMPTY), Ok(2));
    let conflict = Board::new(Grid::EMPTY)
        .enter(0, 1)
        .unwrap()
        .enter(2, 1)
        .unwrap();
    assert_eq!(check(conflict.grid()), Err(Error::Conflict));
    assert_eq!(conflict.snapshot().conflicts, vec![0, 2]);
    let (puzzle, answer) = corpus()[0];
    let board = Board::new(puzzle);
    assert_eq!(board.enter(2, 1).unwrap_err(), Error::GivenChanged);
    assert_eq!(board.enter(81, 0).unwrap_err(), Error::InvalidMove);
    assert_eq!(
        Board::restore(puzzle, Grid::EMPTY, &[0; 81]).unwrap_err(),
        Error::GivenChanged
    );
    assert_eq!(
        Board::restore(puzzle, puzzle, &[512; 81]).unwrap_err(),
        Error::InvalidMasks
    );
    let wrong = board.candidate(0, answer.values()[0], true).unwrap();
    assert_eq!(
        techniques::suggest(&wrong, &order()).unwrap_err(),
        Error::WrongExclusion
    );
    let digit = (1..=9)
        .find(|&d| board.masks()[0] & (1 << (d - 1)) != 0 && d != answer.values()[0])
        .unwrap();
    let wrong = board.enter(0, digit).unwrap();
    assert_eq!(check(wrong.grid()), Ok(Check::NoSolution));
    assert_eq!(
        techniques::suggest(&wrong, &order()).unwrap_err(),
        Error::WrongEntry
    );
}

#[test]
fn five_more_finders_match_archived_oracle() {
    let expected: Vec<Value> =
        serde_json::from_str(include_str!("../../../fixtures/subset-findings.json")).unwrap();
    let keys = [
        "gsp",
        "nakedTriple",
        "hiddenTriple",
        "nakedQuad",
        "hiddenQuad",
    ]
    .map(str::to_owned);
    assert_eq!(expected.len(), 57);
    for (index, (grid, _)) in corpus().into_iter().enumerate() {
        let steps = techniques::suggest(&Board::new(grid), &keys).unwrap();
        assert_eq!(
            archived_findings(&steps),
            expected[index],
            "case {}",
            index + 1
        );
    }
}

#[test]
fn custom_counts_and_advanced_order() {
    for clues in [17, 21, 22, 30, 45] {
        let grid = sudoku_core::custom(clues, 42).unwrap();
        assert_eq!(grid.values().iter().filter(|&&d| d != 0).count(), clues);
        assert_eq!(count_solutions(&grid), Ok(1));
    }
    assert_eq!(sudoku_core::custom(16, 1), Err(Error::InvalidMove));
    assert_eq!(
        techniques::android_catalog().1.first(),
        Some(&"dynamicChain")
    );
    let full = techniques::advanced_order();
    let previous = previous_order()[..34].to_vec();
    let legacy: Vec<_> = full
        .iter()
        .copied()
        .filter(|k| previous.iter().any(|old| old == k))
        .collect();
    assert_eq!(legacy.first(), Some(&"fireworks"));
    assert_eq!(legacy.last(), Some(&"nakedSingle"));
    assert_eq!(full.first(), Some(&"dynamicChain"));
    assert_eq!(
        full[full.len() - 3..],
        ["nakedSingle", "fullHouse", "bruteForce"]
    );
    let (_, differences) = sudoku_core::inspect(&Grid::EMPTY).unwrap();
    assert!(!differences.is_empty());
    for (puzzle, _) in corpus() {
        let report = json!(techniques::assess(puzzle).unwrap());
        assert!(report["steps"].as_u64().unwrap() <= 729);
    }
}

#[test]
fn line_finders_match_archived_oracle_including_order() {
    let expected: Vec<Value> =
        serde_json::from_str(include_str!("../../../fixtures/line-findings.json")).unwrap();
    let keys = ["xWing", "swordfish", "skyscraper", "twoStringKite"].map(str::to_owned);
    assert_eq!(expected.len(), 57);
    assert_eq!(&previous_order()[10..14], &keys);
    for (index, (grid, answer)) in corpus().into_iter().enumerate() {
        let steps = techniques::suggest(&Board::new(grid), &keys).unwrap();
        assert_eq!(
            archived_findings(&steps),
            expected[index],
            "case {}",
            index + 1
        );
        for (f, next) in steps {
            let proof = f.step.proof.as_ref().expect("line proof");
            assert!(!proof.groups.is_empty());
            for action in f.step.eliminations {
                assert_ne!(answer.values()[action.cell], action.digit);
                assert_eq!(next.masks()[action.cell] & (1 << (action.digit - 1)), 0);
            }
        }
    }
}

#[test]
fn pencil_eraser_and_fill_preserve_the_right_origins() {
    let board = Board::new(Grid::EMPTY)
        .candidate(1, 3, true)
        .unwrap()
        .candidate(1, 4, true)
        .unwrap()
        .candidate(2, 3, false)
        .unwrap()
        .candidate(80, 3, true)
        .unwrap();
    let filled = board.enter(0, 3).unwrap();
    assert!(filled.snapshot().manual.is_empty());
    assert_eq!(filled.snapshot().excluded[1], 1 << 3);
    let restored = filled.enter(0, 0).unwrap();
    assert_ne!(restored.masks()[1] & (1 << 2), 0);
    assert_eq!(restored.masks()[1] & (1 << 3), 0);
    assert_eq!(restored.masks()[80] & (1 << 2), 0);
    let written = restored.candidate(1, 4, false).unwrap();
    assert_eq!(written.snapshot().manual[1], 1 << 3);
    assert_eq!(written.snapshot().excluded[1], 0);
    let conflict = filled.candidate(2, 3, false).unwrap();
    assert_eq!(conflict.snapshot().manual[2], 1 << 2);
    assert_eq!(conflict.masks(), filled.masks());
    assert!(conflict
        .candidate(2, 3, true)
        .unwrap()
        .snapshot()
        .manual
        .is_empty());
}

#[test]
fn reveal_is_not_a_technique_and_respects_erased_candidates() {
    let (puzzle, answer) = corpus()[0];
    let mut board = Board::new(puzzle);
    let target = (0..81)
        .rev()
        .find(|&i| board.masks()[i].count_ones() > 1)
        .unwrap();
    for d in 1..=9 {
        if d != answer.values()[target] && board.masks()[target] & (1 << (d - 1)) != 0 {
            board = board.candidate(target, d, true).unwrap();
        }
    }
    let first = (0..81)
        .find(|&i| board.masks()[i].count_ones() == 1)
        .unwrap();
    assert!(techniques::hint(&board, &[], true).unwrap().is_empty());
    assert!(techniques::search(&board, &[], false).unwrap().is_empty());
    let steps = techniques::hint(&board, &[], false).unwrap();
    assert_eq!(steps[0].0.technique, "advanced");
    assert_eq!(steps[0].0.step.fill.unwrap().cell, first);
    assert_eq!(board.grid(), &puzzle);
}

#[test]
fn interactive_corrections_only_touch_the_next_deduction() {
    let (puzzle, answer) = corpus()[0];
    let chain = previous_order();
    let later_wrong = Board::new(puzzle).enter(0, 6).unwrap();
    let steps = techniques::hint(&later_wrong, &chain, false).unwrap();
    assert_eq!(steps[0].0.step.fill.unwrap().cell, 64);
    assert_eq!(steps[0].1.grid().values()[0], 6);
    let both = later_wrong.enter(64, 1).unwrap();
    let fixes = techniques::hint(&both, &chain, false).unwrap();
    let (fix, next) = &fixes[0];
    assert_eq!(fix.technique, "fix");
    assert_eq!(fix.step.fill.unwrap().cell, 64);
    assert_eq!(next.grid().values()[64], answer.values()[64]);
    assert_eq!(next.grid().values()[0], 6);
    assert_eq!(both.grid().values()[64], 1);

    // In case 11 the first three line patterns all eliminate a 3 at cell 80.
    let board = Board::new(corpus()[10].0).enter(80, 3).unwrap();
    let list = techniques::hint(&board, &chain[10..14], true).unwrap();
    assert_eq!(list.len(), 2);
    assert_eq!(list[0].0.technique, "fix");
    assert_eq!(list[0].0.step.fill.unwrap().cell, 80);
    assert_eq!(list[1].0.technique, "twoStringKite");
    assert_eq!(list[1].1.grid().values()[80], 3);
}

#[test]
fn advanced_finders_preserve_all_reference_answers() {
    let keys = previous_order();
    assert_eq!(keys.len(), 64);
    assert_eq!(techniques::android_catalog().0[..14], keys[..14]);
    let mut hits = 0;
    let mut modern = [0_u16; 29];
    let (mut fills, mut eliminations) = (0_usize, 0_usize);
    for (grid, answer) in corpus() {
        let b = Board::new(grid);
        let steps = techniques::suggest(&b, &keys[14..]).unwrap();
        for (finding, next) in &steps {
            hits += 1;
            let s = &finding.step;
            if let Some(idx) = keys[34..63].iter().position(|k| k == finding.technique) {
                modern[idx] += 1;
                fills += usize::from(s.fill.is_some());
                eliminations += s.eliminations.len();
            }
            assert!(!s.pattern.is_empty());
            if let Some(f) = s.fill {
                assert_eq!(answer.values()[f.cell], f.digit);
            }
            for f in &s.eliminations {
                assert_ne!(answer.values()[f.cell], f.digit);
                assert_eq!(next.masks()[f.cell] & (1 << (f.digit - 1)), 0);
            }
            for (i, &mask) in next.masks().iter().enumerate() {
                if next.grid().values()[i] == 0 {
                    assert_ne!(mask & (1 << (answer.values()[i] - 1)), 0);
                }
            }
        }
        if steps.len() >= 2 {
            let last = steps.last().unwrap().0.technique;
            let reverse = [last.to_owned(), steps[0].0.technique.to_owned()];
            let first = techniques::search(&b, &reverse, false).unwrap();
            assert_eq!(first.len(), 1);
            assert_eq!(first[0].0.technique, last);
        }
    }
    assert!(hits > 0);
    eprintln!("YZF 41..69 public initial hits (57 puzzles): {modern:?}; {fills} fills, {eliminations} eliminations");
}

#[test]
fn yzf_catalog_and_reveal_are_separate_from_logic() {
    let catalog = order();
    let (android, advanced_android) = techniques::android_catalog();
    assert_eq!(&android[69..], STUDIO);
    assert_eq!(android.len(), catalog.len() - 1);
    assert_eq!(advanced_android.len(), android.len());
    assert!(android.iter().all(|key| advanced_android.contains(key)));
    assert!(!android.contains(&"bruteForce"));
    assert_eq!(&catalog[69..catalog.len() - 1], STUDIO);
    assert_eq!(catalog.last().unwrap(), "bruteForce");
    let all: Vec<_> = catalog
        .into_iter()
        .filter(|k| !STUDIO.contains(&k.as_str()))
        .collect();
    assert_eq!(all.len(), 70);
    assert_eq!(
        all.iter().collect::<std::collections::BTreeSet<_>>().len(),
        70
    );
    assert_eq!(all[0], "fullHouse");
    assert_eq!(&all[13..18], &NEW[1..]);
    assert_eq!(&all[18..20], ["skyscraper", "twoStringKite"]);
    assert_eq!(all[69], "bruteForce");
    let advanced = techniques::advanced_order();
    assert_eq!(advanced.len(), 70 + STUDIO.len());
    assert!(STUDIO.iter().all(|k| advanced.contains(k)));
    assert!(all.iter().all(|k| advanced.contains(&k.as_str())));
    let keys = previous_order();
    assert_eq!(
        &keys[34..],
        [
            "aic",
            "groupedAic",
            "alsXZ",
            "alsXYWing",
            "alsWWing",
            "ahsXZ",
            "ahsXYWing",
            "ahsWWing",
            "alsChain",
            "ahsChain",
            "deathBlossom",
            "complexSwordfish",
            "complexJellyfish",
            "complexSquirmbagFish",
            "blossomLoop",
            "complexAic",
            "cellRegionFC",
            "whip",
            "gWhip",
            "dynamicChain",
            "braid",
            "gBraid",
            "skLoop",
            "msls",
            "multifish",
            "juniorExocet",
            "seniorExocet",
            "weakExocet",
            "tripletOddagon",
            "bruteForce",
        ]
    );
    assert_eq!(
        keys.iter().collect::<std::collections::BTreeSet<_>>().len(),
        64
    );
    let only = ["bruteForce".to_owned()];
    let (grid, answer) = corpus()[0];
    let original = Board::new(grid);
    let expected = (0..81)
        .filter(|&c| grid.values()[c] == 0)
        .min_by_key(|&c| original.masks()[c].count_ones())
        .unwrap();
    let result = techniques::suggest(&original, &only).unwrap();
    assert_eq!(result.len(), 1);
    let fact = result[0].0.step.fill.unwrap();
    assert_eq!(
        (fact.cell, fact.digit),
        (expected, answer.values()[expected])
    );
    assert_eq!(result[0].0.step.kind, Some("searchReveal"));
    assert_eq!(result[0].1.grid().values()[expected], fact.digit);
    let mixed = [only[0].clone(), "nakedSingle".to_owned()];
    assert!(techniques::suggest(&original, &mixed)
        .unwrap()
        .iter()
        .all(|(f, _)| f.technique != "bruteForce"));
    assert!(techniques::suggest(&Board::new(answer), &only)
        .unwrap()
        .is_empty());
    assert_eq!(
        techniques::suggest(&Board::new(Grid::EMPTY), &only).unwrap_err(),
        Error::Multiple
    );
    let removed = original.candidate(expected, fact.digit, true).unwrap();
    assert_eq!(
        techniques::suggest(&removed, &only).unwrap_err(),
        Error::WrongExclusion
    );
}

#[test]
fn advanced_only_traces_preserve_each_live_solution_candidate() {
    let keys = previous_order();
    let mut steps = 0;
    for (grid, answer) in corpus().into_iter().step_by(8) {
        let mut b = Board::new(grid);
        for _ in 0..6 {
            let Some((finding, next)) = techniques::search(&b, &keys[34..63], false)
                .unwrap()
                .into_iter()
                .next()
            else {
                break;
            };
            assert!(!finding.step.pattern.is_empty());
            assert_eq!(next.givens(), &grid);
            assert!(next.grid() != b.grid() || next.masks() != b.masks());
            for i in 0..81 {
                let prev = b.grid().values()[i];
                let v = next.grid().values()[i];
                let correct = answer.values()[i];
                if prev != 0 {
                    assert_eq!(prev, v);
                }
                if v == 0 {
                    assert_ne!(next.masks()[i], 0);
                    assert_ne!(next.masks()[i] & (1 << (correct - 1)), 0);
                } else {
                    assert_eq!(v, correct);
                }
            }
            steps += 1;
            b = next;
        }
    }
    assert!(
        steps > 1,
        "expected at least two new logical steps across public cases"
    );
    eprintln!("advanced-only public replay: {steps} verified transitions");
}

#[test]
fn explicit_fallback_always_uses_live_mrv_on_the_public_corpus() {
    let only = ["bruteForce".to_owned()];
    for (grid, answer) in corpus() {
        let b = Board::new(grid);
        let c = (0..81)
            .filter(|&i| grid.values()[i] == 0)
            .min_by_key(|&i| b.masks()[i].count_ones())
            .unwrap();
        let steps = techniques::search(&b, &only, false).unwrap();
        let step = &steps[0].0.step;
        assert_eq!(step.kind, Some("searchReveal"));
        let fact = step.fill.unwrap();
        assert_eq!((fact.cell, fact.digit), (c, answer.values()[c]));
        assert!(step.eliminations.is_empty());
    }
}

#[test]
fn historical_all_finder_replay_still_checks_alternatives_at_each_step() {
    // Retain the earlier all-mode intermediate-state coverage as well as the
    // full first-hit trace. A later invalid suggestion must not be
    // hidden merely because a higher-ranked technique was successful.
    let keys: Vec<_> = previous_order().into_iter().take(34).collect();
    for (grid, answer) in corpus() {
        let mut board = Board::new(grid);
        let mut moves = 0;
        loop {
            let steps = techniques::suggest(&board, &keys).unwrap();
            for (_, candidate) in &steps {
                assert_eq!(candidate.givens(), &grid);
                assert!(candidate.grid() != board.grid() || candidate.masks() != board.masks());
                for (i, &v) in candidate.grid().values().iter().enumerate() {
                    if v == 0 {
                        assert_ne!(candidate.masks()[i] & (1 << (answer.values()[i] - 1)), 0);
                    } else {
                        assert_eq!(v, answer.values()[i]);
                    }
                }
            }
            let Some((_, next)) = steps.into_iter().next() else {
                break;
            };
            moves += 1;
            assert!(moves <= 729);
            board = next;
        }
    }
}

#[test]
fn reveal_hint_rejects_wrong_entries_conflicts_and_exclusions() {
    let (grid, solution) = corpus()[0];
    let b = Board::new(grid);
    let only = ["bruteForce".to_owned()];
    for all in [false, true] {
        assert_eq!(
            techniques::hint(&b, &only, all).unwrap()[0].0.step.kind,
            Some("searchReveal")
        );
        for (invalid, error) in [
            (b.enter(0, 1).unwrap(), Error::WrongEntry),
            (b.enter(0, 6).unwrap(), Error::Conflict),
            (
                b.candidate(0, solution.values()[0], true).unwrap(),
                Error::WrongExclusion,
            ),
        ] {
            assert_eq!(techniques::hint(&invalid, &only, all).unwrap_err(), error);
            assert_eq!(techniques::search(&invalid, &only, all).unwrap_err(), error);
        }
    }
}

#[test]
fn avoidable_requires_later_fills_with_a_unique_witness() {
    let (grid, solution) = corpus()[0];
    let only = ["avoidableRectangle".to_owned()];
    let b = Board::new(grid)
        .enter(7, 4)
        .unwrap()
        .enter(4, 7)
        .unwrap()
        .enter(16, 7)
        .unwrap();
    assert_eq!(check(b.grid()), Ok(Check::Unique(solution)));
    let hits = techniques::suggest(&b, &only).unwrap();
    assert_eq!(
        hits[0].0.step.eliminations,
        [techniques::Fact { cell: 13, digit: 4 }]
    );
    assert_eq!(solution.values()[13], 9);
    for i in [4, 7, 16] {
        let given = Board::new(grid).enter(i, solution.values()[i]).unwrap();
        let fixed = Board::restore(*given.grid(), *b.grid(), &[0; 81]).unwrap();
        assert_eq!(fixed.masks(), b.masks());
        assert!(techniques::suggest(&fixed, &only).unwrap().is_empty());
    }
}

#[test]
fn six_new_finders_are_safe_individually_on_public_starting_grids() {
    let mut hits = [0; 6];
    for (grid, answer) in corpus() {
        let board = Board::new(grid);
        for (i, key) in NEW.iter().enumerate() {
            let result = techniques::suggest(&board, &[key.to_string()]).unwrap();
            if let Some((finding, next)) = result.first() {
                assert_eq!(finding.technique, *key);
                assert_eq!(next.givens(), &grid);
                assert!(!finding.step.pattern.is_empty());
                for f in &finding.step.eliminations {
                    assert_ne!(f.digit, answer.values()[f.cell]);
                    assert_ne!(
                        next.masks()[f.cell] & (1 << (answer.values()[f.cell] - 1)),
                        0
                    );
                }
                if let Some(f) = finding.step.fill {
                    assert_eq!(f.digit, answer.values()[f.cell]);
                }
                hits[i] += 1;
            }
        }
    }
    // Only the three eliminators have positive initial examples in this corpus.
    for i in 1..=3 {
        assert!(hits[i] > 0, "{}", NEW[i]);
    }
    eprintln!("initial hits {NEW:?}: {hits:?}");
}

#[test]
fn rating_reports_full_house_and_independent_scales() {
    let mut s = corpus()[0].1.encode();
    s.replace_range(0..1, "0");
    let g = Grid::parse(&s).unwrap();
    let report = json!(techniques::assess(g).unwrap());
    assert_eq!(report["hardest"], "fullHouse");
    assert_eq!(report["hardestCount"], 1);
    assert_eq!(report["peak"], 100);
    assert_eq!(report["sum"], 100);
    assert_eq!(report["ep"], 100);
    assert_eq!(report["ed"], 100);
    assert_eq!(report["yzfSum"], 4);
    assert_eq!(report["hodokuSum"], 4);
    assert_eq!(report["hodokuSteps"], 1);

    let ratings = json!(techniques::android_ratings());
    for key in techniques::keys() {
        assert!(ratings[key]["hodokuBase"].as_u64().unwrap() > 0, "{key}");
    }
    assert_eq!(
        ratings["bruteForce"],
        json!({ "seWeight": 1200, "yzfBase": 1000, "hodokuBase": 10_000 })
    );
}

#[test]
fn studio_finders_validate_independently_on_public_starts() {
    // First-match replay rarely reaches the new keys on these puzzles.
    let keys: Vec<_> = STUDIO.iter().map(|&s| s.to_owned()).collect();
    let mut hits = std::collections::BTreeMap::new();
    for (puzzle, answer) in corpus() {
        let board = Board::new(puzzle);
        let all = techniques::search(&board, &keys, true).unwrap();
        for (f, next) in &all {
            assert!(f.step.proof.is_some());
            *hits.entry(f.technique).or_insert(0) += 1;
            for e in &f.step.eliminations {
                assert_ne!(answer.values()[e.cell], e.digit);
                assert_ne!(board.masks()[e.cell] & (1 << (e.digit - 1)), 0);
                assert_eq!(next.masks()[e.cell] & (1 << (e.digit - 1)), 0);
            }
        }
        if all.len() > 1 {
            let reversed: Vec<_> = keys.iter().rev().cloned().collect();
            let first = techniques::search(&board, &reversed, false).unwrap();
            assert_eq!(first[0].0.technique, all.last().unwrap().0.technique);
        }
    }
    assert_eq!(hits.get("extendedSubsetPrinciple"), Some(&28));
    assert_eq!(hits.get("fatRing"), Some(&15));
}
