//! Intermediate positions from the public 79e2c86 replay. Apply the
//! original moves to the givens so that later fills never become clues.
use super::*;

type Moves = &'static [(usize, u8)];

fn position(n: usize) -> (Board, Grid) {
    let (givens, answer) = corpus()[n - 1];
    let (fills, removals): (Moves, Moves) = match n {
        22 => (&[], &[(62, 3)]),
        23 => (&[(74, 5)], &[]),
        24 => (&[(65, 1)], &[(57, 9), (59, 9), (75, 9), (77, 9)]),
        25 => (&[], &[(3, 3), (45, 6)]),
        27 => (&[], &[(6, 3)]),
        28 => (&[], &[(5, 7), (30, 5), (41, 4), (48, 5), (63, 9), (77, 5)]),
        29 => (&[], &[(2, 8), (42, 4), (44, 4), (45, 4), (48, 2), (52, 5)]),
        38 => (&[], &[(41, 4), (69, 9)]),
        39 => (&[], &[(0, 5), (61, 9), (77, 3)]),
        41 => (&[], &[(12, 2)]),
        42 => (&[(40, 5)], &[(28, 2), (28, 4)]),
        43 => (
            &[],
            &[
                (0, 4),
                (9, 4),
                (14, 5),
                (18, 4),
                (23, 5),
                (26, 4),
                (35, 3),
                (62, 2),
                (62, 5),
                (71, 2),
                (71, 5),
                (78, 3),
                (79, 2),
            ],
        ),
        44 => (&[(17, 2)], &[]),
        56 => (
            &[],
            &[
                (34, 1),
                (34, 3),
                (35, 2),
                (35, 4),
                (43, 1),
                (43, 3),
                (44, 2),
                (52, 1),
                (52, 3),
            ],
        ),
        _ => panic!("missing public case {n}"),
    };
    let mut b = Board::new(givens);
    for &(i, d) in fills {
        b = b.enter(i, d).unwrap();
    }
    for &(i, d) in removals {
        b = b.candidate(i, d, true).unwrap();
    }
    (b, answer)
}

fn check_deletion(n: usize, key: &str, kind: &str, cell: usize, digit: u8, count: usize) {
    let (b, answer) = position(n);
    let (finding, next) = techniques::search(&b, &[key.to_owned()], false)
        .unwrap()
        .pop()
        .unwrap_or_else(|| panic!("missing {key} on case {n}"));
    let step = finding.step;
    assert_eq!(step.kind, Some(kind));
    assert!(step
        .eliminations
        .contains(&techniques::Fact { cell, digit }));
    assert_eq!(step.eliminations.len(), count);
    // Independent MRV oracle, outside the finder. Forget every intermediate
    // restriction and test just the original givens plus the rejected fact.
    let original = Board::new(*b.givens());
    for f in step.eliminations {
        let forced = original.enter(f.cell, f.digit).unwrap();
        assert_eq!(count_solutions(forced.grid()), Ok(0), "case {n} {f:?}");
        assert_ne!(answer.values()[f.cell], f.digit);
        assert_ne!(b.masks()[f.cell] & (1 << (f.digit - 1)), 0);
        assert_eq!(next.masks()[f.cell] & (1 << (f.digit - 1)), 0);
    }
}

#[test]
fn forcing_reaches_old_stalls_and_distinguishes_grouped_proofs() {
    for (n, cell, digit) in [
        (24, 68, 2),
        (25, 6, 9),
        (27, 42, 2),
        (28, 32, 1),
        (29, 28, 7),
        (38, 38, 5),
    ] {
        let kind = if n == 27 {
            "dynamicChain"
        } else {
            "groupedDynamicChain"
        };
        check_deletion(n, "dynamicChain", kind, cell, digit, 1);
        check_deletion(n, "gBraid", "gBraid", cell, digit, 1);
    }
}

#[test]
fn rectangular_msls_reaches_late_projections() {
    check_deletion(23, "msls", "msls", 12, 1, 17);
    check_deletion(44, "msls", "msls", 34, 1, 22);
}

#[test]
fn linked_and_twin_exocets_keep_distinct_evidence() {
    for (n, cell, digit, count) in [
        (22, 6, 7, 1),
        (39, 63, 1, 1),
        (41, 65, 1, 16),
        (42, 28, 1, 30),
    ] {
        check_deletion(n, "juniorExocet", "juniorExocetLinked", cell, digit, count);
    }
    check_deletion(43, "juniorExocet", "doubleJuniorExocet", 5, 1, 54);
}

#[test]
fn oddagon_arms_agree_after_partial_candidate_removal() {
    check_deletion(56, "complexAic", "tripletOddagonForceChain", 40, 1, 1);
}
