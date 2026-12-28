// Standalone probe against sudoku-core. Only the starting exclusions vary.
use sudoku_core::{techniques, Board, Grid};
fn main() {
    let grid = Grid::parse(
        "980760500004000070000003009600009000030080000007200050020000010005000407000100205",
    )
    .unwrap();
    let keys: Vec<_> = techniques::keys()
        .filter(|&k| k != "bruteForce")
        .map(str::to_owned)
        .collect();
    let deletions = [
        (9, 2, 9),
        (4, 5, 3),
        (4, 8, 8),
        (5, 6, 6),
        (5, 7, 6),
        (7, 1, 3),
        (7, 5, 3),
        (7, 6, 6),
        (9, 5, 3),
    ];
    for count in [0, 1, 9] {
        let mut excluded = [0u16; 81];
        for &(r, c, d) in &deletions[..count] {
            excluded[(r - 1) * 9 + c - 1] |= 1 << (d - 1);
        }
        let mut board = Board::restore(grid, grid, &excluded).unwrap();
        let mut steps = Vec::new();
        while let Some((finding, next)) = techniques::search(&board, &keys, false)
            .unwrap()
            .into_iter()
            .next()
        {
            steps.push(finding.technique);
            assert!(steps.len() <= 729);
            board = next;
        }
        println!(
            "excluded={count} empty={} candidates={} steps={} first={:?}",
            board.grid().values().iter().filter(|&&d| d == 0).count(),
            board.masks().iter().map(|x| x.count_ones()).sum::<u32>(),
            steps.len(),
            steps.first()
        );
    }
}
