//! Candidate snapshots from Sudoku Studio af01a1a7 Test-Examples.txt.
//! '+' marks entries made after the puzzle was set. Keep those separate
//! from givens, including when transposing the diagram.
use sudoku_core::{
    techniques::{self, Fact, Finding},
    Board, Grid,
};

fn index(cell: usize, transpose: bool) -> usize {
    if transpose {
        cell % 9 * 9 + cell / 9
    } else {
        cell
    }
}

fn snapshot(text: &str, transpose: bool) -> Board {
    let (puzzle, removed) = text.split_once(':').unwrap_or((text, ""));
    let mut givens = [b'0'; 81];
    let mut current = givens;
    let mut added = false;
    let mut count = 0;
    for ch in puzzle.bytes() {
        if ch == b'+' {
            added = true;
            continue;
        }
        let cell = index(count, transpose);
        current[cell] = ch;
        if !added {
            givens[cell] = ch;
        }
        count += 1;
        added = false;
    }
    assert_eq!(count, 81);
    let mut excluded = [0; 81];
    for token in removed.split_whitespace() {
        let drc = token.parse::<usize>().unwrap();
        let cell = (drc / 10 % 10 - 1) * 9 + drc % 10 - 1;
        excluded[index(cell, transpose)] |= 1 << (drc / 100 - 1);
    }
    let parse = |bytes: &[u8]| Grid::parse(std::str::from_utf8(bytes).unwrap()).unwrap();
    Board::restore(parse(&givens), parse(&current), &excluded).unwrap()
}

fn find(key: &str, b: &Board) -> Option<Finding> {
    techniques::search(b, &[key.to_owned()], false)
        .unwrap()
        .into_iter()
        .next()
        .map(|(f, _)| f)
}

fn check(key: &str, kind: &str, text: &str, actions: &[(usize, u8)]) {
    for transpose in [false, true] {
        let b = snapshot(text, transpose);
        let s = find(key, &b).unwrap().step;
        assert_eq!(s.kind, Some(kind), "{s:?}");
        assert!(!s.proof.as_ref().unwrap().groups.is_empty());
        assert_eq!(s.eliminations.len(), actions.len());
        for &(cell, digit) in actions {
            assert!(
                s.eliminations.contains(&Fact {
                    cell: index(cell, transpose),
                    digit
                }),
                "{s:?}"
            );
        }
    }
}

#[test]
fn qiu_case_one() {
    let key = "qiuDeadlyPattern";
    check(key,"type1","12...+4+35..731.5..+4+4...23..1...8..41.+8+145.2..3...4.+158.....17.+49.913+48..+574..+5.+13.:715 632 833 341 641 543 643 645 955 661 663 665 271 671 672 673 299",&[(55,3),(55,5)]);
    check(key,"type3","1.2..+6348.4....5+76.6....+9122.6..4....3.6......1..5.+6......+61..9.+2.93.76.6....2..5:324 824 825 925 348 368",&[(21,5),(21,7),(22,7)]);
    check(key,"type4","83+59+71+6+4+27.4+63+28+5..+2+6.5....4+5.+2+869+1...2.1.5.+8.+815+9...4....4......9.2.4+86+2+4+81+69+735:139 939 171 172 376",&[(54,3),(63,3)]);
    check(key,"locked",".....+2+185..591..23.12.+5+3.7.3+8.52+1.46.....93+1.+14..3..5...12........1.....6.83.5.+9+1:613 713 913 931 751 652 752 259 677 783 983 687",&[(63,2),(64,2)]);
    // The searcher's counterexample with a completely filled cross-column.
    let invalid=".+9.5+17...51.9+4.+7.....38.+59124+5+7+6+1+839.....+9.+5.96...+5.1773..54.......+93.75.+5.2+78...:411 611 413 417 353 853 173 873 883 687";
    assert!(find(key, &snapshot(invalid, false)).is_none());
}

#[test]
fn broken_loop_all_types_and_closed_paths() {
    let key = "brokenLoop";
    let one="+89.57....64.1...+8...1+8....9+16..8..23..8.+1.4..73..5..9.2....+59..+4....1.37....48.5.:117 418 219 619 523 537 744 446 654 754 656 466 667 669 772 678 179 679 199";
    for transpose in [false, true] {
        let s = find(key, &snapshot(one, transpose)).unwrap().step;
        assert_eq!(s.kind, Some("type1"));
        assert_eq!(
            s.fill,
            Some(Fact {
                cell: index(25, transpose),
                digit: 6
            })
        );
        assert!(s.eliminations.is_empty());
    }
    // A different first loop can be found after transposing.
    let two="4+268+1+5+39+7+3+712+6+9+4+5+8+9+5+8.3.+126.+1+4.8.9..237+1+96+584.8+9....7+18+6.+9.17..192.+7....+7+4.6...+1+9:344 346 464 265 296";
    let four="6+9..18725..+5+2.+9..+88..75+6..9.5.+894+13..8......2.1..72.8.5..98...3..+8....+9.9...23851:421 322 432 351 353 453 753 554 457 657 658 463 364 467 667 772 473 673 773 481 781 482 782 484 684 186 689 693";
    for (input, tr, kind, actions) in [
        (two, false, "type2", &[(70, 3), (71, 3)][..]),
        (two, true, "type3", &[(70, 3)][..]),
        (four, false, "type4", &[(9, 7), (20, 2)][..]),
        (four, true, "type3", &[(7, 3)][..]),
    ] {
        let s = find(key, &snapshot(input, tr)).unwrap().step;
        assert_eq!(s.kind, Some(kind));
        assert_eq!(
            s.eliminations,
            actions
                .iter()
                .map(|&(cell, digit)| Fact { cell, digit })
                .collect::<Vec<_>>()
        );
        let proof = s.proof.unwrap();
        let path = &proof.paths[0];
        assert_eq!(path.links.len() % 2, 1);
        assert_eq!(path.nodes.len(), path.links.len() + 1);
        let first = &path.nodes[0];
        let last = path.nodes.last().unwrap();
        assert_eq!((&first.cells, first.digit), (&last.cells, last.digit));
    }
}
