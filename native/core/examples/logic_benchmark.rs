//! Print one JSON line per public puzzle, including the exact final candidate
//! state for comparing a stall with a different engine. No interactive hint.
#[path = "../tests/support/mod.rs"]
mod support;

use serde_json::json;
use sudoku_core::techniques;

fn main() {
    let keys: Vec<_> = techniques::keys()
        .filter(|&k| k != "bruteForce")
        .map(str::to_owned)
        .collect();
    let mut stalled = vec![];
    let mut total = 0;
    let cases = support::corpus();
    for (index, &(puzzle, answer)) in cases.iter().enumerate() {
        let id = index + 1;
        let (board, trace) = support::replay(puzzle, answer, &keys);
        let remaining = board.grid().values().iter().filter(|&&v| v == 0).count();
        if remaining > 0 {
            stalled.push(id);
        }
        total += trace.len();
        println!(
            "{}",
            json!({
                "id":id,"givens":puzzle.encode(),"grid":board.grid().encode(),
                "masks":board.masks().as_slice(),"remaining":remaining,
                "steps":trace.len(),"trace":trace
            })
        );
    }
    eprintln!(
        "{} techniques, {}/{} solved, {total} verified steps, stalled: {stalled:?}",
        keys.len(),
        cases.len() - stalled.len(),
        cases.len()
    );
}
