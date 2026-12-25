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
