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
