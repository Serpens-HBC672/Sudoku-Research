//! Candidate snapshots from Sudoku Studio af01a1a7 Test-Examples.txt.
//! '+' marks entries made after the puzzle was set. Keep those separate
//! from givens, including when transposing the diagram.
use sudoku_core::{
    techniques::{self, Fact, Finding, Proof, ProofRole},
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
    // Public benchmark #6, first type 2 during the native replay.
    check(key, "type2", "01008067+9+8+5+67+9+1+23+40+700+34+58+1+72+100+84+9+6+6+3+5+4+298+1700+81+6+7+35+2500073+1+6+830+29+10+7+4+5+1070409+2+3:694 696", &[(0,2),(21,2)]);
    // The searcher's counterexample with a completely filled cross-column.
    let invalid=".+9.5+17...51.9+4.+7.....38.+59124+5+7+6+1+839.....+9.+5.96...+5.1773..54.......+93.75.+5.2+78...:411 611 413 417 353 853 173 873 883 687";
    assert!(find(key, &snapshot(invalid, false)).is_none());
}

#[test]
fn broken_loop_all_types_and_closed_paths() {
    let key = "brokenLoop";
    let one="+89.57....64.1...+8...1+8....9+16..8..23..8.+1.4..73..5..9.2....+59..+4....1.37....48.5.:117 418 219 619 523 537 744 446 654 754 656 466 667 669 772 678 179 679 199";
    for transpose in [false, true] {
        let b = snapshot(one, transpose);
        let s = find(key, &b).unwrap().step;
        verify_loop(&b, s.proof.as_ref().unwrap());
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
        let b = snapshot(input, tr);
        let s = find(key, &b).unwrap().step;
        assert_eq!(s.kind, Some(kind));
        assert_eq!(
            s.eliminations,
            actions
                .iter()
                .map(|&(cell, digit)| Fact { cell, digit })
                .collect::<Vec<_>>()
        );
        verify_loop(&b, s.proof.as_ref().unwrap());
    }
}

#[test]
fn reverse_bug_types_and_origins() {
    let key = "reverseBug";
    let original=".+7..4.+69.5+4+67+9.1...+8+91.6..48+2+4+519+367+93+74+6...1+6+15..7+4.+9.+986...4.7+6..8+49..+45.+9....6:816 828 329 538 577 579 283";
    check(key, "type1", original, &[(42, 2)]);
    check(key,"type2",".58...7..3.2.8.+56.+4+6+7+5+3918+2274+35+6+9+1+8..+5+9..37+6639.1.+2+4+5+5.+6+1.382.7.3.9.+65+1.21..+54..:416 919 856 794 999",&[(10,9),(62,9)]);
    check(key,"type3","...6+7+9.1...7813....91+4+2+5.+7.84+6+9+5213+7.1..8..54+75.1.+42.....2.17..1..54...6....9..21:817 819 671 882 393",&[(78,3),(78,8)]);
    check(key,"type4","+1.+6..5..4..+7...+56+15.+4+617.236+5+2+391..784+9+57+2+3163+7+146+8+2+9576.82.+1.9.1.+7.....4..1.....:812 222 922 325 926 386 486 887 888 392 892 396 897 898",&[(14,3)]);
    // Same solution and candidates, but r1c3=2 outside the middle
    // band must be swappable for the partial reverse rectangle.
    let entered = snapshot(&original.replacen("+7..", "+7+2.", 1), false);
    let clue = snapshot(&original.replacen("+7..", "+72.", 1), false);
    assert_eq!(entered.grid(), clue.grid());
    assert_eq!(entered.masks(), clue.masks());
    assert_eq!(
        find(key, &entered).unwrap().step.eliminations,
        [Fact { cell: 42, digit: 2 }]
    );
    assert!(find(key, &clue).is_none());
}

// Reconstruct every constraint from the board without trusting the
// searcher's adjacency table or the candidate list in the cover.
fn verify_loop(b: &Board, proof: &Proof) {
    let path = &proof.paths[0];
    assert_eq!(path.links.len() % 2, 1);
    assert_eq!(path.nodes.len(), path.links.len() + 1);
    let first = &path.nodes[0];
    let last = path.nodes.last().unwrap();
    assert_eq!((&first.cells, first.digit), (&last.cells, last.digit));
    let guards = proof
        .groups
        .iter()
        .find(|g| matches!(g.role, ProofRole::Guardian))
        .unwrap();
    let mut covers = proof
        .groups
        .iter()
        .filter(|g| matches!(g.role, ProofRole::Cover));
    for edge in path.nodes.windows(2) {
        let endpoints = [&edge[0], &edge[1]].map(|n| Fact {
            cell: n.cells[0],
            digit: n.digit,
        });
        let [a, c] = endpoints;
        let mut candidates: Vec<Fact> = if a.cell == c.cell {
            (1..=9)
                .map(|digit| Fact {
                    cell: a.cell,
                    digit,
                })
                .collect()
        } else {
            assert_eq!(a.digit, c.digit);
            let house = covers.next().unwrap().houses[0];
            (0..81)
                .filter(|i| [i / 9, 9 + i % 9, 18 + i / 27 * 3 + i % 9 / 3].contains(&house))
                .map(|cell| Fact {
                    cell,
                    digit: a.digit,
                })
                .collect()
        };
        candidates.retain(|f| {
            b.masks()[f.cell] & (1 << (f.digit - 1)) != 0 && !guards.candidates.contains(f)
        });
        assert_eq!(candidates.len(), 2);
        assert!(a != c && candidates.contains(&a) && candidates.contains(&c));
    }
    assert!(covers.next().is_none());
}

// kyoyama-kazusa/Sudoku #824. Swap only the digits, keeping the cell order.
#[test]
fn xz_keeps_the_solution_digit_after_relabeling() {
    check("tripletOddagon","xz","0000000010000023400+46013502000+470035000089400004500000012600050403100620650000100:511 711 811 911 712 812 912 915 616 716 816 721 821 921 925 665 668 779 879 979 794 894 994 799 899 999",&[(4,5),(5,5),(9,5),(11,5)]);
}

// #825. The public finder returns an earlier Type 4 in each orientation.
#[test]
fn broken_loop_row_column_snapshot() {
    let input="..5+9+74..3..4..579.73+9..+8.45+4.+6.+5+31.+9..+1.49+3..39+8.6145..1+75.28.+4.42.+86...8.3+4.+7...:212 218 618 621 124 224 125 229 629 234 744 258 259 297 697 198";
    for (tr, cell, digit) in [(false, 0, 2), (true, 10, 6)] {
        let b = snapshot(input, tr);
        let s = find("brokenLoop", &b).unwrap().step;
        assert_eq!(s.kind, Some("type4"));
        assert_eq!(s.eliminations, [Fact { cell, digit }]);
        verify_loop(&b, s.proof.as_ref().unwrap());
    }
}

// #826. Second Fat Ring example, with two distinct elimination digits.
#[test]
fn fat_ring_keeps_both_eliminations() {
    check("fatRing","fatRing","5....3..66.+3...2.8...16.37......6....97.4.68...+68......38.72.+6.4+65...+7.27..6..+8.3:112 212 412 213 414 914 915 524 526 428 545 147 148 448 548 948 549 151 554 565 566 167 168 468 568 968 569 179 579 185 985 596",&[(46,2),(31,9)]);
}

// #827. Restoring 8 at r6c7 changes a one-corner Type 1 to Type 2.
#[test]
fn qiu_shared_extra_at_both_corners() {
    let restored="5....4+762..+4...5+9.....6.41.2.+7.5..34..6+48+32+7.43..7...9.72.9..+4...1.+4....84.3.+6..7:321 126 331 942 144 677 379 879 687 588 389 889";
    check(
        "qiuDeadlyPattern",
        "type1",
        &format!("{restored} 867"),
        &[(33, 1), (33, 6)],
    );
    check(
        "qiuDeadlyPattern",
        "type2",
        restored,
        &[(52, 8), (60, 8), (69, 8)],
    );
}
