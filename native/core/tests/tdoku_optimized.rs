//! Black-box checks: a different exact-cover solver certifies uniqueness.
//! The historical C++ solver and its discovery order are not correctness oracles.
use sudoku_core::{BruteForceSolver, Check, Error, Grid};

const CORPUS: &str = include_str!("../../../benchmarks/tdoku-rust-optimization/puzzles-1000.txt");

fn assert_valid(puzzle: &Grid, answer: &Grid) {
    let cells = answer.values();
    for (i, &v) in cells.iter().enumerate() {
        assert!((1..=9).contains(&v));
        assert!(puzzle.values()[i] == 0 || puzzle.values()[i] == v);
    }
    for unit in 0..9 {
        let (mut row, mut col, mut block) = (0u16, 0u16, 0u16);
        for p in 0..9 {
            row |= 1 << cells[unit * 9 + p];
            col |= 1 << cells[p * 9 + unit];
            block |= 1 << cells[(unit / 3 * 3 + p / 3) * 9 + unit % 3 * 3 + p % 3];
        }
        assert_eq!((row, col, block), (1022, 1022, 1022));
    }
}

#[test]
fn corpus_has_one_valid_givens_preserving_solution_per_grid() {
    let mut count = 0;
    for line in CORPUS.lines() {
        let puzzle = Grid::parse(line).unwrap();
        let (result, witnesses) = BruteForceSolver::Tdoku.inspect(&puzzle).unwrap();
        assert!(witnesses.is_empty());
        let Check::Unique(answer) = result else {
            panic!("not unique: {line}");
        };
        assert_valid(&puzzle, &answer);
        assert_eq!(
            BruteForceSolver::Dlx.check(&puzzle),
            Ok(Check::Unique(answer))
        );
        count += 1;
    }
    assert_eq!(count, 1000);
}

#[test]
fn invalid_inputs_and_infeasible_board_do_not_gain_solutions() {
    let conflict = Grid::parse(&("11".to_string() + &".".repeat(79))).unwrap();
    assert_eq!(
        BruteForceSolver::Tdoku.check(&conflict),
        Err(Error::Conflict)
    );
    // r1c9 must contain 9, but its column already holds 9.
    let impossible = Grid::parse(&("12345678.........9".to_string() + &".".repeat(63))).unwrap();
    assert_eq!(
        BruteForceSolver::Tdoku.inspect(&impossible),
        Ok((Check::NoSolution, vec![]))
    );
    assert_eq!(
        BruteForceSolver::Dlx.check(&impossible),
        Ok(Check::NoSolution)
    );
}

#[test]
fn two_witnesses_preserve_the_public_difference_indices() {
    let puzzle = Grid::parse(CORPUS.lines().next().unwrap()).unwrap();
    let Check::Unique(answer) = BruteForceSolver::Dlx.check(&puzzle).unwrap() else {
        panic!()
    };
    let mut masked = answer.encode().into_bytes();
    let mut expected = Vec::new();
    for (i, v) in masked.iter_mut().enumerate() {
        if *v == b'1' || *v == b'2' {
            *v = b'.';
            expected.push(i);
        }
    }
    // Use exactly one alternating component of the two-digit pattern,
    // fixing independent components to avoid relying on witness order.
    let mut component = vec![expected[0]];
    let mut at = 0;
    while at < component.len() {
        let i = component[at];
        at += 1;
        for &j in &expected {
            let peers =
                i / 9 == j / 9 || i % 9 == j % 9 || (i / 27 == j / 27 && i % 9 / 3 == j % 9 / 3);
            if peers && !component.contains(&j) {
                component.push(j);
            }
        }
    }
    component.sort_unstable();
    for &i in &expected {
        if !component.contains(&i) {
            masked[i] = b'0' + answer.values()[i];
        }
    }
    let g = Grid::parse(std::str::from_utf8(&masked).unwrap()).unwrap();
    assert_eq!(
        BruteForceSolver::Tdoku.inspect(&g),
        Ok((Check::Multiple, component))
    );
    assert_eq!(
        BruteForceSolver::Tdoku.check(&Grid::EMPTY),
        Ok(Check::Multiple)
    );
}
