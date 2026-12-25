//! Sparse candidate diagrams isolate the local premises. Real unique
//! puzzles and intermediate states are exercised in regression.rs.
use super::*;
use crate::check;

fn diagram(entries: &[(usize, &str)]) -> Board {
    let mut b = Board::new(Grid::EMPTY);
    b.masks.fill(0);
    for &(i, ds) in entries {
        b.masks[i] = ds.bytes().fold(0, |m, d| m | bit(d - b'0'));
    }
    b
}

fn check_case(key: &str, b: &Board, cell: usize, digit: u8) {
    let find = REGISTRY.iter().find(|t| t.key == key).unwrap().find;
    let s = find(b).unwrap_or_else(|| panic!("missing {key}"));
    assert!(!s.pattern.is_empty());
    assert!(
        s.eliminations.contains(&Fact { cell, digit }),
        "{key} {s:?}"
    );
    assert!(find(&diagram(&[])).is_none(), "{key}");
}

#[test]
fn arms_and_wings() {
    let b = diagram(&[(1, "1"), (9, "1"), (27, "1"), (30, "1"), (3, "1")]);
    check_case("emptyRectangle", &b, 3, 1);
    let b = diagram(&[(3, "12"), (27, "12"), (0, "123"), (1, "124"), (9, "125")]);
    check_case("eriPair", &b, 0, 1);
    let b = diagram(&[
        (0, "12"),
        (12, "12"),
        (18, "13"),
        (19, "14"),
        (21, "15"),
        (3, "26"),
    ]);
    check_case("wWing", &b, 3, 2);
    let b = diagram(&[(0, "12"), (3, "13"), (9, "23"), (12, "34")]);
    check_case("xyWing", &b, 12, 3);
    let b = diagram(&[(0, "123"), (3, "13"), (9, "23"), (1, "34")]);
    check_case("xyzWing", &b, 1, 3);
    let b = diagram(&[
        (0, "123"),
        (3, "13"),
        (9, "23"),
        (18, "34"),
        (21, "35"),
        (2, "14"),
    ]);
    check_case("xyzRing", &b, 2, 1);
    let b = diagram(&[(0, "12"), (1, "13"), (3, "24"), (9, "34"), (12, "45")]);
    check_case("wxyzWing", &b, 12, 4);
}

#[test]
fn deadly_patterns_and_odd_cycles() {
    let b = diagram(&[(0, "12"), (3, "12"), (30, "12"), (28, "12"), (10, "123")]);
    check_case("bivalueOddagon", &b, 10, 1);
    let b = diagram(&[(0, "12"), (3, "12"), (9, "12"), (12, "123")]);
    check_case("uniqueRectangle", &b, 12, 2);
    let b = diagram(&[
        (0, "12"),
        (3, "12"),
        (12, "12"),
        (15, "12"),
        (24, "12"),
        (18, "123"),
    ]);
    check_case("uniqueLoop", &b, 18, 2);
    let b = diagram(&[
        (0, "123"),
        (3, "123"),
        (6, "123"),
        (9, "123"),
        (12, "123"),
        (15, "1234"),
    ]);
    check_case("extendedRectangle", &b, 15, 2);
}

#[test]
fn fins_intersections_and_chains() {
    let b = diagram(&[(0, "1"), (1, "1"), (3, "1"), (27, "1"), (30, "1"), (9, "1")]);
    check_case("finnedXWing", &b, 9, 1);
    let b = diagram(&[
        (0, "1"),
        (1, "1"),
        (3, "1"),
        (30, "1"),
        (33, "1"),
        (54, "1"),
        (60, "1"),
        (9, "1"),
    ]);
    check_case("finnedSwordfish", &b, 9, 1);
    let b = diagram(&[
        (0, "1"),
        (1, "1"),
        (3, "1"),
        (30, "1"),
        (33, "1"),
        (60, "1"),
        (61, "1"),
        (72, "1"),
        (79, "1"),
        (9, "1"),
    ]);
    check_case("finnedJellyfish", &b, 9, 1);
    let b = diagram(&[(0, "1234"), (1, "1234"), (3, "12"), (9, "34"), (4, "15")]);
    check_case("sueDeCoq", &b, 4, 1);
    let b = diagram(&[(0, "1234"), (3, "123"), (27, "123")]);
    check_case("fireworks", &b, 0, 4);
    let b = diagram(&[
        (0, "1"),
        (3, "1"),
        (30, "1"),
        (28, "1"),
        (10, "1"),
        (4, "1"),
        (13, "1"),
    ]);
    check_case("brokenWing", &b, 13, 1);
    let ring = broken(&b).unwrap().pattern;
    assert_eq!(ring, [0, 3, 30, 28, 10, 0, 4]);
    let b = diagram(&[(0, "1"), (3, "1"), (30, "1"), (28, "1"), (10, "1")]);
    check_case("xChain", &b, 10, 1);
    let b = diagram(&[(0, "12"), (3, "13"), (9, "23"), (12, "345")]);
    check_case("xyChain", &b, 12, 3);
}

#[test]
fn bug_requires_a_complete_bivalue_remainder() {
    let mut b = Board::new(Grid::EMPTY);
    for (i, m) in b.masks.iter_mut().enumerate() {
        let n = ((i / 9 * 3 + i / 27 + i % 9) % 9) as u8;
        *m = bit(n + 1) | bit((n + 1) % 9 + 1);
    }
    b.masks[0] |= bit(5);
    b.masks[1] |= bit(5);
    check_case("bugPlusN", &b, 4, 5);
    b.masks[80] = bit(9);
    assert!(bug(&b).is_none());
}

#[test]
fn almost_patterns_do_not_justify_deletions() {
    let mut b = diagram(&[(0, "123"), (3, "13"), (9, "23"), (12, "34")]);
    assert!(xyz(&b).is_none()); // victim cannot see pivot
    assert!(xyz_ring(&b).is_none()); // no external closing link
    b.masks[0] = bit(1) | bit(2);
    assert!(xy(&b).is_some());
    let b = diagram(&[(0, "12"), (3, "12"), (27, "12"), (30, "123")]);
    assert!(rectangle(&b).is_none()); // spans four boxes
    let b = diagram(&[(0, "1"), (3, "1"), (27, "1"), (30, "1"), (9, "1")]);
    assert!(finned::<2>(&b).is_none()); // plain fish, no fins
}

fn transpose(mut b: Board) -> Board {
    for r in 0..9 {
        for c in 0..r {
            b.masks.swap(9 * r + c, 9 * c + r);
        }
    }
    b
}

#[test]
fn ordinary_jellyfish_needs_exactly_four_covers_and_a_target() {
    let mut b = diagram(&[
        (0, "1"),
        (1, "1"),
        (10, "1"),
        (11, "1"),
        (20, "1"),
        (21, "1"),
        (27, "1"),
        (30, "1"),
        (36, "12"),
    ]);
    check_case("jellyfish", &b, 36, 1);
    check_case("jellyfish", &transpose(b.clone()), 4, 1);
    b.masks[4] = bit(1);
    assert!(fish::find::<4>(&b).is_none());
    b.masks[4] = 0;
    b.masks[36] = bit(2);
    assert!(fish::find::<4>(&b).is_none());
}

#[test]
fn almost_sets_saturate_both_flanks_in_either_orientation() {
    fn verify<const N: u32>(mut b: Board, outside: usize, extra: u8) {
        for (board, line) in [(&b, 0), (&transpose(b.clone()), 9)] {
            let s = almost::<N>(board).unwrap();
            assert_eq!((s.unit, s.target), (Some(18), Some(line)));
            let pos = |i: usize| if line == 0 { i } else { i % 9 * 9 + i / 9 };
            assert_eq!(s.eliminations.len(), 2);
            assert!(s.eliminations.contains(&Fact {
                cell: pos(outside),
                digit: 1
            }));
            assert!(s.eliminations.contains(&Fact {
                cell: pos(3),
                digit: extra
            }));
        }
        // One more position on the hidden side destroys the lower bound.
        b.masks[5] = bit(1) | bit(6);
        assert!(almost::<N>(&b).is_none());
        b.masks[5] = 0;
        // One more digit on the naked side destroys the upper bound.
        b.masks[9] |= bit(6);
        assert!(almost::<N>(&b).is_none());
    }
    verify::<2>(
        diagram(&[(0, "14"), (1, "25"), (9, "12"), (10, "134"), (3, "123")]),
        10,
        3,
    );
    verify::<3>(
        diagram(&[
            (0, "14"),
            (1, "25"),
            (9, "12"),
            (10, "23"),
            (11, "145"),
            (3, "124"),
            (4, "23"),
        ]),
        11,
        4,
    );
}

#[test]
fn bug_one_requires_global_parity_and_exactly_one_extra() {
    // Independently generated by removing digits from public solution #1.
    let g = Grid::parse(
        "316075002485293671972160300753681429649732010128050763831047206264010037597326184",
    )
    .unwrap();
    let mut b = Board::new(g);
    let Check::Unique(answer) = check(&g).unwrap() else {
        panic!()
    };
    assert_eq!(answer.values()[66], 9);
    assert_eq!(bug_one(&b).unwrap().fill, Some(Fact { cell: 66, digit: 9 }));
    assert!(bug(&b).is_none());
    let original = b.masks[7];
    // Keep every house of the pivot unchanged, corrupt a distant pair.
    assert_eq!(PEER[66] & at(7), 0);
    b.masks[7] = bit(1) | bit(4);
    assert!(bug_one(&b).is_none());
    b.masks[7] = original | bit(1);
    assert!(bug_one(&b).is_none());
    b.masks[7] = original;
    b.masks[66] &= !bit(9);
    assert!(bug_one(&b).is_none());
}

#[test]
fn avoidable_rectangle_geometry_and_two_roofs() {
    let b = Board::new(Grid::EMPTY)
        .enter(0, 1)
        .unwrap()
        .enter(3, 2)
        .unwrap();
    assert!(avoidable(&b.enter(36, 2).unwrap()).is_none()); // four boxes
    assert!(avoidable(&b.enter(9, 3).unwrap()).is_none()); // not reversed
    let one = b.enter(9, 2).unwrap();
    assert_eq!(avoidable(&one).unwrap().kind, Some("type1"));
    assert!(avoidable(&one.candidate(12, 1, true).unwrap()).is_none());
    let mut two = b;
    two.masks[9] = bit(2) | bit(3);
    two.masks[12] = bit(1) | bit(3);
    let s = avoidable(&two).unwrap();
    assert_eq!(s.kind, Some("type2"));
    assert!(s.eliminations.contains(&Fact { cell: 16, digit: 3 }));
    assert!(s
        .eliminations
        .iter()
        .all(|f| f.cell / 9 == 1 && f.digit == 3));
    two.masks[12] |= bit(4);
    assert!(avoidable(&two).is_none());
}

#[test]
fn esp_allows_xyz_overlap_but_requires_a_single_shared_digit() {
    let mut b = diagram(&[(0, "123"), (3, "13"), (9, "23"), (1, "34"), (80, "89")]);
    for find in [esp, xyz] {
        assert_eq!(find(&b).unwrap().eliminations, facts(at(1), 3));
    }
    b.masks[3] |= bit(2);
    assert!(esp(&b).is_none());
}

#[test]
fn braid_lite_requires_paths_and_an_unsupported_digit() {
    let mut b = diagram(&[
        (0, "123"),
        (1, "4"),
        (12, "14"),
        (13, "23"),
        (24, "1234"),
        (25, "23"),
        (3, "1234"),
        (4, "1234"),
        (15, "1234"),
        (16, "1234"),
        (18, "1234"),
        (19, "1234"),
    ]);
    let s = braid_lite(&b).unwrap();
    assert_eq!(s.eliminations, facts(at(0) | at(12) | at(24), 1));
    assert_eq!(s.proof.unwrap().groups.len(), 6);
    check_case("braidAnalysisLite", &transpose(b.clone()), 28, 1);
    b.masks[21] = bit(1);
    assert!(braid_lite(&b).is_none());
    b.masks[21] = 0;
    b.masks[13] |= bit(4);
    b.masks[25] |= bit(4);
    assert!(braid_lite(&b).is_none());
}

#[test]
fn ring_box_cover_and_reductions() {
    // r4c4 lies in both covering lines and sees both non-pivot 3s.
    let mut b = diagram(&[
        (0, "12"),
        (3, "13"),
        (27, "23"),
        (30, "34"),
        (31, "35"),
        (39, "36"),
        (2, "14"),
    ]);
    let s = fat_ring(&b).unwrap();
    assert_eq!(s.kind, Some("fitRing"));
    assert_eq!(
        s.eliminations,
        [Fact { cell: 2, digit: 1 }, Fact { cell: 30, digit: 3 }]
    );
    check_case("fatRing", &transpose(b.clone()), 30, 3);
    b.masks[40] = bit(3);
    assert!(fat_ring(&b).is_none());
    b.masks[40] = 0;
    b.masks[0] |= bit(3);
    assert!(fat_ring(&b).is_none());
    assert_eq!(xyz_ring(&b).unwrap().kind, Some("grouped"));
    b.masks[30] = 0;
    assert_eq!(xyz_ring(&b).unwrap().kind, Some("complete"));
}

#[test]
fn unique_matrix_shared_house_requires_the_complete_lock() {
    let mut b = diagram(&[
        (0, "12345"),
        (3, "12346"),
        (6, "1234"),
        (9, "1234"),
        (12, "1234"),
        (15, "1234"),
        (18, "1234"),
        (21, "1234"),
        (24, "1234"),
        (1, "56"),
        (2, "157"),
    ]);
    let s = unique_matrix(&b).unwrap();
    assert_eq!(s.kind, Some("type3"));
    assert_eq!(s.eliminations, facts(at(2), 5));
    check_case("uniqueMatrix", &transpose(b.clone()), 18, 5);
    b.masks[1] |= bit(7);
    assert!(unique_matrix(&b).is_none());
    b.masks[1] = bit(3) | bit(4) | bit(7);
    b.masks[2] = bit(3) | bit(4) | bit(8);
    let s = unique_matrix(&b).unwrap();
    assert_eq!(s.kind, Some("type4"));
    assert_eq!(
        s.eliminations,
        remove(&b, at(0) | at(3) | at(6), bit(3) | bit(4))
    );
    check_case("uniqueMatrix", &transpose(b.clone()), 27, 4);
    b.masks[2] |= bit(1);
    assert!(unique_matrix(&b).is_none());
}

#[test]
fn fireworks_quadruple_locks_corners_and_pivot_boxes() {
    let mut b = diagram(&[
        (0, "125"),
        (30, "346"),
        (3, "12347"),
        (27, "12348"),
        (1, "12"),
        (9, "12"),
        (31, "34"),
        (39, "34"),
        (10, "159"),
        (40, "349"),
    ]);
    let find = |b: &Board| intersections::quadruple(b, places(b, 511));
    let s = find(&b).unwrap();
    assert_eq!(s.kind, Some("quadruple"));
    assert_eq!(s.proof.unwrap().groups.len(), 4);
    assert_eq!(
        s.eliminations,
        [(0, 5), (30, 6), (3, 7), (27, 8), (10, 1), (40, 3), (40, 4)]
            .map(|(cell, digit)| Fact { cell, digit })
    );
    assert_eq!(find(&transpose(b.clone())).unwrap().eliminations.len(), 7);
    // Give the top row an alternative for every digit
    // in the third stack. Neither diagonal can now lock both pairs.
    b.masks[6] = 511;
    assert!(find(&b).is_none());
}
