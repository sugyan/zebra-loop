//! Boards made from puzzles: what the frontier method keeps of the clues.

use lab_core::{Clue, Dir, Grid, Loop, Puzzle, Rng64};
use lab_frontier::{Board, LoopTable, count_loops};

/// The loops of the open board of size `n`.
fn all_loops(n: usize) -> Vec<Loop> {
    let table = LoopTable::new(&Board::open(n));
    (0..table.count()).map(|index| table.nth(index)).collect()
}

#[test]
fn walls_and_arrow_sides_select_the_loops_of_the_board() {
    let n = 6;
    let grid = Grid::new(n);
    let loops = all_loops(n);
    let mut rng = Rng64::new(66);
    let mut seen_fewer_solutions = false;
    for _ in 0..40 {
        // Clues that hold on one loop: walls on sides it does not cross and
        // arrows along its direction of travel.
        let model = &loops[rng.index(loops.len())];
        let forward = model.forward();
        let mut puzzle = Puzzle::new(n, vec![false; n * n]);
        let mut walls = Vec::new();
        let mut arrow_sides = Vec::new();
        for _ in 0..1 + rng.index(4) {
            let side = rng.index(grid.n_sides());
            let (first, second) = grid.side_cells(side);
            let across = if grid.is_v_side(side) { Dir::E } else { Dir::S };
            match forward[side] {
                None => {
                    walls.push(side);
                    puzzle.clues.push(Clue::Wall { side });
                }
                Some(true) => {
                    arrow_sides.push(side);
                    puzzle.clues.push(Clue::Arrow {
                        cell: first,
                        dir: across,
                    });
                }
                Some(false) => {
                    arrow_sides.push(side);
                    puzzle.clues.push(Clue::Arrow {
                        cell: second,
                        dir: across.opposite(),
                    });
                }
            }
        }
        assert!(model.satisfies_all(&puzzle));

        let board = Board::from_puzzle(&puzzle);
        let on_board: Vec<&Loop> = loops
            .iter()
            .filter(|lp| walls.iter().all(|&side| !lp.lines[side]))
            .filter(|lp| arrow_sides.iter().all(|&side| lp.lines[side]))
            .collect();
        assert_eq!(count_loops(&board), on_board.len() as u128);
        let table = LoopTable::new(&board);
        assert_eq!(table.count(), on_board.len() as u128);
        for (index, lp) in on_board.iter().enumerate() {
            assert_eq!(&table.nth(index as u128), *lp);
        }

        // The board ignores the direction of the arrows, so its loops are a
        // superset of the solutions of the puzzle.
        let solutions = loops.iter().filter(|lp| lp.satisfies_all(&puzzle)).count();
        assert!(1 <= solutions && solutions <= on_board.len());
        seen_fewer_solutions |= solutions < on_board.len();
    }
    assert!(seen_fewer_solutions);
}

#[test]
fn an_arrow_into_a_blocked_cell_or_off_the_board_leaves_no_loop() {
    let grid = Grid::new(4);
    let mut blocked = vec![false; 16];
    blocked[grid.cell(0, 0)] = true;
    blocked[grid.cell(0, 1)] = true;
    let plain = Puzzle::new(4, blocked);
    assert_eq!(count_loops(&Board::from_puzzle(&plain)), 2);

    for (cell, dir) in [
        // Into a blocked cell, out of a blocked cell, off the board.
        (grid.cell(1, 0), Dir::N),
        (grid.cell(0, 1), Dir::E),
        (grid.cell(3, 3), Dir::S),
        (grid.cell(2, 0), Dir::W),
    ] {
        let mut puzzle = plain.clone();
        puzzle.clues.push(Clue::Arrow { cell, dir });
        let board = Board::from_puzzle(&puzzle);
        assert_eq!(count_loops(&board), 0, "{cell} {dir:?}");
        assert_eq!(LoopTable::new(&board).count(), 0, "{cell} {dir:?}");
    }
}

#[test]
fn a_wall_between_a_corner_and_its_neighbour_leaves_no_loop() {
    let grid = Grid::new(6);
    let mut puzzle = Puzzle::new(6, vec![false; 36]);
    puzzle.clues.push(Clue::Wall {
        side: grid.v_side(0, 0),
    });
    assert_eq!(count_loops(&Board::from_puzzle(&puzzle)), 0);
    // Away from the corners a wall only removes some loops.
    puzzle.clues[0] = Clue::Wall {
        side: grid.v_side(2, 2),
    };
    let count = count_loops(&Board::from_puzzle(&puzzle));
    assert!(0 < count && count < 1072, "{count}");
}
