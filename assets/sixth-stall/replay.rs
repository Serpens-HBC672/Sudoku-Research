use sudoku_core::{check, count_solutions, techniques, Board, Check, Grid};
const P: &str = "100000900030007040005000002000006070000010000040308000900000005070800030002000100";
fn count(b: &Board) -> u32 {
    b.masks().iter().map(|m| m.count_ones()).sum()
}
fn replay(mut b: Board, keys: &[String], answer: &Grid) -> Board {
    assert_eq!(keys.len(), 76);
    assert!(!keys.iter().any(|k| k == "bruteForce"));
    let mut n = 0;
    while let Some((f, next)) = techniques::search(&b, keys, false)
        .unwrap()
        .into_iter()
        .next()
    {
        assert_eq!(b.givens(), next.givens());
        assert!(count(&next) < count(&b));
        for (i, &v) in next.grid().values().iter().enumerate() {
            let d = answer.values()[i];
            if v == 0 {
                assert_ne!(next.masks()[i] & (1 << (d - 1)), 0)
            } else {
                assert_eq!(v, d)
            }
        }
        n += 1;
        println!("{n} {} {}", f.technique, count(&next));
        b = next;
    }
    println!(
        "stop {n} steps, {} empty, {} candidates",
        b.grid().values().iter().filter(|&&d| d == 0).count(),
        count(&b)
    );
    b
}
fn main() {
    let g = Grid::parse(P).unwrap();
    let Check::Unique(answer) = check(&g).unwrap() else {
        panic!()
    };
    for (i, d) in P.char_indices().filter(|&(_, d)| d != '0') {
        let mut q = P.to_owned();
        q.replace_range(i..i + 1, "0");
        assert_eq!(
            count_solutions(&Grid::parse(&q).unwrap()).unwrap(),
            2,
            "{i} {d}"
        );
    }
    let (a, b) = techniques::android_catalog();
    for (label, list) in [("catalog", a), ("weight", b)] {
        let keys: Vec<_> = list.into_iter().map(str::to_owned).collect();
        let initial = Board::new(g);
        assert_eq!(count(&initial), 255);
        println!("{label}");
        let stall = replay(initial, &keys, &answer);
        assert_eq!(stall.grid(), &g);
        let cells: Vec<_> = include_str!("stall.txt").split_whitespace().collect();
        assert_eq!(cells.len(), 81);
        for (i, s) in cells.iter().enumerate() {
            let v = g.values()[i];
            let actual = if v != 0 {
                format!("={v}")
            } else {
                (1..=9)
                    .filter(|k| stall.masks()[i] & (1 << (k - 1)) != 0)
                    .map(|d| d.to_string())
                    .collect()
            };
            assert_eq!(&actual, s);
        }
        if label == "catalog" {
            let cuts = [
                (4, 4),
                (22, 4),
                (28, 2),
                (35, 1),
                (47, 1),
                (52, 2),
                (65, 6),
                (68, 9),
            ];
            if std::env::args().any(|arg| arg == "--subsets") {
                for size in 2..=8 {
                    let mut solved = 0;
                    let mut tried = 0;
                    for mask in (1u16..256).filter(|m| m.count_ones() == size) {
                        let mut trial = stall.clone();
                        for (bit, &(i, d)) in cuts.iter().enumerate() {
                            if mask & (1 << bit) != 0 {
                                trial = trial.candidate(i, d, true).unwrap();
                            }
                        }
                        tried += 1;
                        let mut n = 0;
                        while let Some((_, next)) = techniques::search(&trial, &keys, false)
                            .unwrap()
                            .into_iter()
                            .next()
                        {
                            assert!(count(&next) < count(&trial));
                            trial = next;
                            n += 1;
                        }
                        if trial.grid() == &answer {
                            solved += 1;
                            println!("mask {mask:08b} steps {n}");
                        }
                    }
                    println!("size {size} solved {solved}/{tried}");
                    if solved > 0 {
                        break;
                    }
                }
                return;
            }
            let mut combined = stall.clone();
            for (i, d) in cuts {
                println!("after deleting r{}c{}={d}", i / 9 + 1, i % 9 + 1);
                replay(stall.candidate(i, d, true).unwrap(), &keys, &answer);
                combined = combined.candidate(i, d, true).unwrap();
            }
            println!("after all eight");
            assert_eq!(replay(combined, &keys, &answer).grid(), &answer);
        }
    }
}
