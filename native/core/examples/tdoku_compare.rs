//! Native timing driver: parsed 9×9 grids in, limit-two public classification out.
use std::{env, fs, hint::black_box, time::Instant};
use sudoku_core::{BruteForceSolver, Check, Grid};

fn main() {
    let args: Vec<_> = env::args().skip(1).collect();
    assert_eq!(args.len(), 4, "puzzles.txt start count repeats");
    let start: usize = args[1].parse().unwrap();
    let count: usize = args[2].parse().unwrap();
    let repeats: usize = args[3].parse().unwrap();
    let text = fs::read_to_string(&args[0]).unwrap();
    let grids: Vec<_> = text
        .lines()
        .skip(start)
        .take(count)
        .map(|s| Grid::parse(s).unwrap())
        .collect();
    assert!(grids.len() == count && count > 0 && repeats > 0);
    let mut checksum = 0usize;
    let now = Instant::now();
    for _ in 0..repeats {
        for grid in &grids {
            let result = BruteForceSolver::Tdoku.check(black_box(grid)).unwrap();
            checksum += match black_box(result) {
                Check::NoSolution => 0,
                Check::Unique(_) => 1,
                Check::Multiple => 2,
            };
        }
    }
    println!(
        "{} {} {:.9}",
        count,
        checksum,
        now.elapsed().as_secs_f64() * 1000.0 / repeats as f64
    );
}
