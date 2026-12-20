//! Shared by the regression suite and the command-line logical replay.
use sudoku_core::{techniques, Board, Grid};

pub fn corpus() -> Vec<(Grid, Grid)> {
    let mut corpus = vec![];
    for block in include_str!("../../../../fixtures/benchmark.txt")
        .split("\n#")
        .skip(1)
    {
        assert_eq!(
            block.lines().next().unwrap().parse::<usize>().unwrap(),
            corpus.len() + 1
        );
        let digits: String = block
            .lines()
            .filter(|l| l.len() == 9 && l.bytes().all(|b| b.is_ascii_digit()))
            .collect();
        assert_eq!(digits.len(), 162);
        corpus.push((
            Grid::parse(&digits[..81]).unwrap(),
            Grid::parse(&digits[81..]).unwrap(),
        ));
    }
    assert_eq!(corpus.len(), 57);
    corpus
}

pub fn replay(grid: Grid, answer: Grid, keys: &[String]) -> (Board, Vec<&'static str>) {
    assert!(!keys.iter().any(|key| key == "bruteForce"));
    let mut board = Board::new(grid);
    let mut trace = Vec::new();
    while board.grid() != &answer {
        let Some((finding, next)) = techniques::search(&board, keys, false)
            .unwrap()
            .into_iter()
            .next()
        else {
            break;
        };
        assert!(keys.iter().any(|k| k == finding.technique));
        assert_eq!(next.givens(), &grid);
        assert!(board.grid() != next.grid() || board.masks() != next.masks());
        for (i, &d) in next.grid().values().iter().enumerate() {
            if d == 0 {
                assert_ne!(next.masks()[i] & (1 << (answer.values()[i] - 1)), 0);
            } else {
                assert_eq!(d, answer.values()[i]);
            }
        }
        trace.push(finding.technique);
        assert!(trace.len() <= 729);
        board = next;
    }
    (board, trace)
}
