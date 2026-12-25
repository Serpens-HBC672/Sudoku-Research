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
