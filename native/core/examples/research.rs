//! Complete the standard logical replay with explicit, counted single-cell reveals.
use serde_json::json;
use sudoku_core::{techniques, Board, BruteForceSolver, Check, Grid};

fn main() {
    let keys: Vec<_> = techniques::keys()
        .filter(|&k| k != "bruteForce")
        .map(str::to_owned)
        .collect();
    let fallback = ["bruteForce".to_string()];
    let ratings = json!(techniques::android_ratings());
    for line in std::io::stdin().lines() {
        let line = line.unwrap();
        let (id, t) = line.split_once(' ').unwrap();
        let id: usize = id.parse().unwrap();
        let grid = Grid::parse(t).unwrap();
        let Check::Unique(answer) = BruteForceSolver::Tdoku.check(&grid).unwrap() else {
            panic!("not unique: {id}")
        };
        let mut board = Board::new(grid);
        let mut trace = Vec::new();
        let mut reveals = Vec::new();
        let start = std::time::Instant::now();
        while board.grid() != &answer {
            let (finding,next)=techniques::search(&board,&keys,false).unwrap().into_iter().next().unwrap_or_else(||{
 let (finding,next)=techniques::search(&board,&fallback,false).unwrap().into_iter().next().expect("no fallback");
 assert_eq!(finding.technique,"bruteForce");
 let empty:Vec<_>=(0..81).filter(|&i|board.grid().values()[i]==0).collect();
 let candidates:u32=empty.iter().map(|&i|board.masks()[i].count_ones()).sum();
 reveals.push(json!({"step":trace.len()+1,"grid":board.grid().encode(),"masks":board.masks().as_slice(),"remaining":empty.len(),"candidates":candidates}));
 (finding,next)
 });
            assert_eq!(next.givens(), &grid);
            assert!(next.grid() != board.grid() || next.masks() != board.masks());
            for (i, &d) in next.grid().values().iter().enumerate() {
                let a = answer.values()[i];
                if d == 0 {
                    assert_ne!(next.masks()[i] & (1 << (a - 1)), 0)
                } else {
                    assert_eq!(d, a)
                }
            }
            trace.push(finding.technique);
            assert!(trace.len() <= 729);
            board = next;
        }
        let us = start.elapsed().as_micros() as u64;
        let sum = |field: &str| {
            trace
                .iter()
                .map(|k| ratings[*k][field].as_u64().unwrap())
                .sum::<u64>()
        };
        let weight = |k: &str| ratings[k]["seWeight"].as_u64().unwrap();
        let peak = trace.iter().map(|k| weight(k)).max().unwrap_or(0);
        let logical = trace
            .iter()
            .filter(|&&k| k != "bruteForce")
            .map(|k| weight(k))
            .max()
            .unwrap_or(0);
        let count = trace.iter().filter(|&&k| k == "bruteForce").count();
        assert_eq!(count, reveals.len());
        assert_eq!(peak == 1200, count > 0);
        println!(
            "{}",
            json!({"id":id,"puzzle":t,"trace":trace,"reveals":reveals,"fallbacks":count,"us":us,"se":peak,"logical_se":logical,"se_sum":sum("seWeight"),"yzf":sum("yzfBase"),"hodoku":sum("hodokuBase")})
        );
    }
}
