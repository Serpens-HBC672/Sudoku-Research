use super::*;

/// A house with exactly one unfilled cell. Ties follow row, column, box order.
pub(super) fn full_house(board: &Board) -> Option<Deduction> {
    for unit in 0..27 {
        let mut empty = cells(unit).into_iter().filter(|&i| board.grid.0[i] == 0);
        if let (Some(cell), None) = (empty.next(), empty.next()) {
            let mask = board.masks[cell];
            if mask.count_ones() == 1 {
                let mut s = Deduction::fill(cell, mask.trailing_zeros() as u8 + 1, Some(unit));
                s.pattern.push(cell);
                return Some(s);
            }
        }
    }
    None
}

pub(super) fn naked(board: &Board) -> Option<Deduction> {
    board
        .masks
        .iter()
        .enumerate()
        .find(|(_, m)| m.count_ones() == 1)
        .map(|(i, m)| Deduction::fill(i, m.trailing_zeros() as u8 + 1, None))
}

pub(super) fn hidden(board: &Board) -> Option<Deduction> {
    for unit in 0..27 {
        for d in 1..=9 {
            if let [i] = spots(board, unit, d).as_slice() {
                if board.masks[*i].count_ones() > 1 {
                    return Some(Deduction::fill(*i, d, Some(unit)));
                }
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hidden_single_skips_naked_single_and_keeps_searching() {
        let mut board = Board::new(Grid::EMPTY);
        board.masks[..9].fill(crate::board::ALL & !(bit(1) | bit(2)));
        board.masks[0] = bit(1);
        board.masks[1] = bit(2) | bit(3);

        let step = hidden(&board).unwrap();
        assert_eq!(step.unit, Some(0));
        assert_eq!(step.fill, Some(Fact { cell: 1, digit: 2 }));

        board.masks[2] |= bit(2);
        assert!(hidden(&board).is_none());
    }

    #[test]
    fn full_house_distinguishes_a_single_from_a_last_empty_cell() {
        for unit in [0, 9, 18] {
            let mut grid = Grid::EMPTY;
            let group = cells(unit);
            for (i, &cell) in group[..8].iter().enumerate() {
                grid.0[cell] = i as u8 + 1;
            }
            let board = Board::new(grid);
            let s = full_house(&board).unwrap();
            assert!(hidden(&board).is_none());
            assert_eq!(s.unit, Some(unit));
            assert_eq!(
                s.fill,
                Some(Fact {
                    cell: group[8],
                    digit: 9
                })
            );
            grid.0[group[7]] = 0;
            let b = Board::new(grid).candidate(group[8], 8, true).unwrap();
            assert!(naked(&b).is_some());
            assert!(full_house(&b).is_none());
        }
        let mut grid = Grid::EMPTY;
        grid.0[..9].copy_from_slice(&[1, 2, 3, 4, 5, 6, 7, 8, 0]);
        grid.0[9..18].copy_from_slice(&[4, 5, 6, 7, 8, 9, 1, 2, 0]);
        assert_eq!(full_house(&Board::new(grid)).unwrap().unit, Some(0));
    }
}
