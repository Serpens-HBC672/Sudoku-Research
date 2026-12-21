//! One synchronous, stateless call. No native handle, borrowed pointer or JVM
//! reference survives the call. Android schedules this on a background dispatcher.
use jni::{
    objects::{JObject, JString},
    sys::jstring,
    JNIEnv,
};
use serde::Deserialize;
use serde_json::{json, Value};
use sudoku_core::{generate, techniques, Board, BruteForceSolver, Check, Difficulty, Error, Grid};

#[derive(Deserialize)]
struct Position {
    givens: String,
    grid: String,
    excluded: Vec<u16>,
    #[serde(default)]
    manual: Vec<u16>,
}
impl Position {
    fn board(&self) -> Result<Board, Error> {
        Board::restore(
            Grid::parse(&self.givens)?,
            Grid::parse(&self.grid)?,
            &self.excluded,
        )?
        .with_manual(&self.manual)
    }
}

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase")]
enum Command {
    Catalog,
    Custom {
        clues: usize,
        seed: u64,
    },
    Assess {
        grid: String,
        #[serde(default, rename = "allowBruteForce")]
        allow_brute_force: bool,
        #[serde(default)]
        solver: BruteForceSolver,
    },
    Generate {
        level: Difficulty,
        seed: u64,
    },
    Load {
        grid: String,
        draft: bool,
    },
    Restore {
        position: Position,
    },
    Enter {
        position: Position,
        cell: usize,
        digit: u8,
    },
    Candidate {
        position: Position,
        cell: usize,
        digit: u8,
        remove: bool,
    },
    Check {
        grid: String,
        #[serde(default)]
        solver: BruteForceSolver,
    },
    Hint {
        position: Position,
        order: Vec<String>,
        all: bool,
        #[serde(default)]
        solver: BruteForceSolver,
    },
}

fn execute(command: Command) -> Result<Value, Error> {
    let board = match command {
        Command::Catalog => {
            let (keys, advanced) = techniques::android_catalog();
            return Ok(
                json!({"keys":keys,"advanced":advanced,"ratings":techniques::android_ratings()}),
            );
        }
        Command::Custom { clues, seed } => Board::new(sudoku_core::custom(clues, seed)?),
        Command::Assess {
            grid,
            solver,
            allow_brute_force,
        } => {
            return match techniques::evaluate_with_fallback(
                Grid::parse(&grid)?,
                solver,
                allow_brute_force,
            )? {
                techniques::Evaluation::Rated(report) => Ok(json!({"assessment":report})),
                techniques::Evaluation::Multiple(differences) => {
                    Ok(json!({"error":"multiple","differences":differences}))
                }
            };
        }
        Command::Generate { level, seed } => Board::new(generate(level, seed)?),
        Command::Load { grid, draft } => {
            let grid = Grid::parse(&grid)?;
            if draft {
                Board::restore(Grid::EMPTY, grid, &[0; 81])?
            } else {
                Board::new(grid)
            }
        }
        Command::Restore { position } => position.board()?,
        Command::Enter {
            position,
            cell,
            digit,
        } => position.board()?.enter(cell, digit)?,
        Command::Candidate {
            position,
            cell,
            digit,
            remove,
        } => position.board()?.candidate(cell, digit, remove)?,
        Command::Check { grid, solver } => {
            let (result, diffs) = solver.inspect(&Grid::parse(&grid)?)?;
            return match result {
                Check::NoSolution => Err(Error::NoSolution),
                Check::Multiple => Ok(json!({"error":"multiple","differences":diffs})),
                Check::Unique(solution) => Ok(json!({"solution":solution.encode()})),
            };
        }
        Command::Hint {
            position,
            order,
            all,
            solver,
        } => {
            let suggestions =
                techniques::hint_with_solver(&position.board()?, &order, all, solver)?
                    .into_iter()
                    .map(|(finding, next)| json!({"finding":finding,"after":next.snapshot()}))
                    .collect::<Vec<_>>();
            return Ok(json!({"suggestions":suggestions}));
        }
    };
    Ok(json!({"board":board.snapshot()}))
}

fn dispatch(input: &str) -> String {
    let Ok(command) = serde_json::from_str(input) else {
        return r#"{"error":"badRequest"}"#.into();
    };
    execute(command)
        .unwrap_or_else(|error| json!({"error":error}))
        .to_string()
}

#[no_mangle]
pub extern "system" fn Java_io_github_serpenshbc672_engine_NativeBridge_exchange(
    mut env: JNIEnv,
    _receiver: JObject,
    request: JString,
) -> jstring {
    let Ok(input) = env.get_string(&request) else {
        return std::ptr::null_mut();
    };
    let input: String = input.into();
    let reply = std::panic::catch_unwind(|| dispatch(&input))
        .unwrap_or_else(|_| r#"{"error":"internal"}"#.into());
    env.new_string(reply)
        .map(JString::into_raw)
        .unwrap_or(std::ptr::null_mut())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn assessment_resumes_logic_after_opt_in_reveal() {
        // Benchmark 21 stalls with the full logical catalog.
        let grid =
            "100000002090400050006000700050903000000070000000850040700000600030009080002000001";
        let assess = |allow| {
            let request = json!({ "op": "assess", "grid": grid, "allowBruteForce": allow });
            let result: Value = serde_json::from_str(&dispatch(&request.to_string())).unwrap();
            result["assessment"].clone()
        };
        let partial = assess(false);
        assert_eq!(partial["solved"], false);
        assert_eq!(partial["bruteForceSteps"], 0);

        let complete = assess(true);
        assert_eq!(complete["solved"], true);
        assert_eq!(complete["hardest"], "bruteForce");
        assert!(complete["hardestLogical"].is_string());
        let brute = complete["bruteForceSteps"].as_u64().unwrap();
        assert!(brute > 0);
        let steps = complete["steps"].as_u64().unwrap();
        assert!(steps > partial["steps"].as_u64().unwrap() + brute);
        assert_eq!(complete["peak"], 1200);
        assert!(complete["sum"].as_u64().unwrap() > 1200 * brute);
        assert!(complete["yzfSum"].as_u64().unwrap() > 1000 * brute);
        assert!(complete["hodokuSum"].as_u64().unwrap() > 10000 * brute);
        assert_eq!(complete["hodokuSteps"], steps);
    }

    #[test]
    fn rejects_bad_requests() {
        for request in [
            "",
            "null",
            r#"{"op":"invalid"}"#,
            r#"{"op":"generate","level":"expert","seed":0}"#,
        ] {
            assert_eq!(dispatch(request), r#"{"error":"badRequest"}"#);
        }
    }
}
