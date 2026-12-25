use sudoku_core::{
    techniques::{self, Fact},
    Board, Grid,
};

#[test]
fn esp_first_hit_commits_both_removals() {
    let puzzle =
        "009000706050178000000030000008500000000000940230940010005000020000017000003000090";
    let key = ["extendedSubsetPrinciple".to_owned()];
    let b = Board::new(Grid::parse(puzzle).unwrap());
    let results = techniques::search(&b, &key, true).unwrap();
    assert_eq!(results.len(), 1);
    let (finding, next) = &results[0];
    let s = &finding.step;
    assert_eq!(s.pattern, [1, 9, 11, 16, 18, 19, 20]);
    assert_eq!(s.eliminations, [15, 17].map(|cell| Fact { cell, digit: 3 }));
    for f in &s.eliminations {
        assert_ne!(b.masks()[f.cell] & 4, 0);
        assert_eq!(next.masks()[f.cell] & 4, 0);
    }
    for (f, _) in techniques::search(next, &key, false).unwrap() {
        assert!(!f
            .step
            .eliminations
            .iter()
            .any(|e| s.eliminations.contains(e)));
    }
}

#[test]
fn unique_matrix_types_in_sequence() {
    let puzzle =
        "501309680000600090006005370040290067792186453683704029369017200210060705850430916";
    let key = ["uniqueMatrix".to_owned()];
    for transposed in [false, true] {
        let map = |i: usize| if transposed { i % 9 * 9 + i / 9 } else { i };
        let input: String = (0..81).map(|i| puzzle.as_bytes()[map(i)] as char).collect();
        let b = Board::new(Grid::parse(&input).unwrap());
        let first = techniques::search(&b, &key, false).unwrap();
        let (f, next) = &first[0];
        assert_eq!(f.step.kind, Some("type1"));
        assert_eq!(
            f.step.eliminations,
            [2, 7].map(|digit| Fact {
                cell: map(10),
                digit
            })
        );
        assert_eq!(f.step.proof.as_ref().unwrap().groups.len(), 2);
        let second = techniques::search(next, &key, false).unwrap();
        let s = &second[0].0.step;
        assert_eq!(s.kind, Some("type2"));
        assert_eq!(
            s.eliminations,
            [Fact {
                cell: map(15),
                digit: 1
            }]
        );
        assert_eq!(s.proof.as_ref().unwrap().groups.len(), 2);
    }
    assert_eq!(
        techniques::search(&Board::new(Grid::EMPTY), &key, false).unwrap_err(),
        sudoku_core::Error::Multiple
    );
}

#[test]
fn braid_lite_upstream_snapshot() {
    // Sudoku Studio af01a1a7 Test-Examples.txt, Braid Analysis Lite #2.
    let givens = Grid::parse(
        ".......61...91...8..28....7..3.8..2.7.5...4.3.6..3.7..5....89..8...93...24.......",
    )
    .unwrap();
    let current = Grid::parse(
        "9843...61.5791..48.128...97193.8.625725169483468.3.7195316.897.876.9315.249..1836",
    )
    .unwrap();
    let mut excluded = [0; 81];
    excluded[5] = 1 << 4;
    let board = Board::restore(givens, current, &excluded).unwrap();
    let results = techniques::search(&board, &["braidAnalysisLite".to_owned()], false).unwrap();
    let s = &results[0].0.step;
    assert_eq!(s.pattern, [4, 22, 32, 50, 66, 75]);
    assert_eq!(
        s.eliminations,
        [(4, 2), (50, 2), (66, 2), (4, 7), (32, 7), (75, 7)]
            .map(|(cell, digit)| Fact { cell, digit })
    );
}
