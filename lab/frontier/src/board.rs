//! Boards as the frontier method sees them.

use lab_core::{Clue, Grid, Puzzle, SideId};

/// A board whose loops can be counted: blocked cells and a three-way state per side.
///
/// A side is *free* (the loop may cross it), *forbidden* (the loop must not cross
/// it) or *forced* (the loop must cross it). A side that touches a blocked cell can
/// never be crossed, whatever `forbidden` says. A side that is forced but cannot be
/// crossed leaves the board without any loop.
///
/// Cells and sides are numbered as in [`lab_core::Grid`]. A board is well formed
/// if `n` is in `2..=lab_core::MAX_N`, `blocked` has one entry per cell and
/// `forbidden` and `forced` have one entry per side; the functions of this crate
/// panic on any other board.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Board {
    /// The board has `n` rows and `n` columns.
    pub n: usize,
    /// Per cell: true if the loop may not enter it.
    pub blocked: Vec<bool>,
    /// Per side: true if the loop must not cross it.
    pub forbidden: Vec<bool>,
    /// Per side: true if the loop must cross it.
    pub forced: Vec<bool>,
}

impl Board {
    /// A board without blocked cells, forbidden sides or forced sides.
    ///
    /// # Panics
    /// If `n` is not in `2..=lab_core::MAX_N`.
    pub fn open(n: usize) -> Board {
        let grid = Grid::new(n);
        Board::with_blocked(n, vec![false; grid.n_cells()])
    }

    /// A board with the given blocked cells and neither forbidden nor forced sides.
    ///
    /// # Panics
    /// If `n` is not in `2..=lab_core::MAX_N` or `blocked` does not have `n * n`
    /// entries.
    pub fn with_blocked(n: usize, blocked: Vec<bool>) -> Board {
        let grid = Grid::new(n);
        assert_eq!(
            blocked.len(),
            grid.n_cells(),
            "blocked must have n*n entries"
        );
        Board {
            n,
            blocked,
            forbidden: vec![false; grid.n_sides()],
            forced: vec![false; grid.n_sides()],
        }
    }

    /// The part of a puzzle that a frontier scan can enforce: its blocked cells,
    /// its `Wall` clues as forbidden sides and the sides of its `Arrow` clues as
    /// forced sides. The direction of an arrow and every other clue kind are
    /// ignored, so the loops of the board are a superset of the puzzle's solutions.
    ///
    /// An arrow that points off the board can never be satisfied. It has no side
    /// to force; instead one side of its cell becomes both forced and forbidden,
    /// which leaves the board without any loop.
    ///
    /// # Panics
    /// If the puzzle is malformed: a board size outside `2..=lab_core::MAX_N`, a
    /// `blocked` vector of the wrong length, or a wall or arrow that names a side
    /// or cell outside the board.
    pub fn from_puzzle(puzzle: &Puzzle) -> Board {
        let grid = Grid::new(puzzle.n);
        let mut board = Board::with_blocked(puzzle.n, puzzle.blocked.clone());
        for clue in &puzzle.clues {
            match clue {
                Clue::Wall { side } => {
                    assert!(*side < grid.n_sides(), "wall on side {side} of no board");
                    board.forbidden[*side] = true;
                }
                Clue::Arrow { cell, dir } => {
                    assert!(*cell < grid.n_cells(), "arrow in cell {cell} of no board");
                    match grid.cell_side(*cell, *dir) {
                        Some(side) => board.forced[side] = true,
                        None => {
                            // Every cell of a board of size two or more has a side.
                            let side = grid.cell_sides(*cell).into_iter().flatten().next();
                            let side = side.expect("a cell has at least two sides");
                            board.forced[side] = true;
                            board.forbidden[side] = true;
                        }
                    }
                }
                Clue::Post { .. }
                | Clue::OneWay { .. }
                | Clue::Count { .. }
                | Clue::LineCount { .. }
                | Clue::Lake { .. } => {}
            }
        }
        board
    }

    /// The grid of the board, which numbers its cells, sides and points.
    ///
    /// # Panics
    /// If `n` is not in `2..=lab_core::MAX_N`.
    pub fn grid(&self) -> Grid {
        Grid::new(self.n)
    }

    /// The number of cells the loop has to visit.
    pub fn n_open(&self) -> usize {
        self.blocked.iter().filter(|&&b| !b).count()
    }

    /// Whether the loop could cross `side` at all: both of its cells are open and
    /// it is not forbidden.
    pub(crate) fn side_is_usable(&self, side: SideId) -> bool {
        let (a, b) = self.grid().side_cells(side);
        !self.forbidden[side] && !self.blocked[a] && !self.blocked[b]
    }

    /// # Panics
    /// If the board size is not in `2..=lab_core::MAX_N` or a vector has the wrong
    /// length.
    pub(crate) fn assert_well_formed(&self) {
        let grid = Grid::new(self.n);
        assert_eq!(
            self.blocked.len(),
            grid.n_cells(),
            "blocked must have n*n entries"
        );
        assert_eq!(
            self.forbidden.len(),
            grid.n_sides(),
            "forbidden must have one entry per side"
        );
        assert_eq!(
            self.forced.len(),
            grid.n_sides(),
            "forced must have one entry per side"
        );
    }
}

#[cfg(test)]
mod tests {
    use lab_core::Dir;

    use super::*;

    #[test]
    fn open_boards_have_free_sides_only() {
        let board = Board::open(5);
        assert_eq!(board.n, 5);
        assert_eq!(board.blocked, vec![false; 25]);
        assert_eq!(board.forbidden, vec![false; 40]);
        assert_eq!(board.forced, vec![false; 40]);
        assert_eq!(board.n_open(), 25);
        assert_eq!(board.grid(), Grid::new(5));

        let mut blocked = vec![false; 9];
        blocked[4] = true;
        let board = Board::with_blocked(3, blocked.clone());
        assert_eq!(board.blocked, blocked);
        assert_eq!(board.n_open(), 8);
        assert!(board.forbidden.iter().chain(&board.forced).all(|&set| !set));
    }

    #[test]
    fn usable_sides_avoid_blocked_cells_and_forbidden_sides() {
        let mut board = Board::open(3);
        let grid = board.grid();
        board.blocked[grid.cell(1, 1)] = true;
        board.forbidden[grid.v_side(0, 0)] = true;
        let usable: Vec<SideId> = (0..grid.n_sides())
            .filter(|&side| board.side_is_usable(side))
            .collect();
        let expected = [
            grid.v_side(0, 1),
            grid.v_side(2, 0),
            grid.v_side(2, 1),
            grid.h_side(0, 0),
            grid.h_side(0, 2),
            grid.h_side(1, 0),
            grid.h_side(1, 2),
        ];
        assert_eq!(usable, expected);
    }

    #[test]
    fn walls_are_forbidden_and_arrows_are_forced() {
        let grid = Grid::new(4);
        let mut blocked = vec![false; 16];
        blocked[grid.cell(3, 0)] = true;
        blocked[grid.cell(3, 1)] = true;
        let mut puzzle = Puzzle::new(4, blocked.clone());
        puzzle.clues = vec![
            Clue::Wall {
                side: grid.v_side(1, 1),
            },
            Clue::Wall {
                side: grid.h_side(0, 3),
            },
            // East out of (0, 0): forward across its east side.
            Clue::Arrow {
                cell: grid.cell(0, 0),
                dir: Dir::E,
            },
            // North out of (2, 2): backward across the south side of (1, 2).
            Clue::Arrow {
                cell: grid.cell(2, 2),
                dir: Dir::N,
            },
            // West out of (1, 3): the same side as east out of (1, 2).
            Clue::Arrow {
                cell: grid.cell(1, 3),
                dir: Dir::W,
            },
            // Clue kinds the board cannot express.
            Clue::Post {
                point: grid.point(1, 1),
                n: 0,
            },
            Clue::OneWay {
                side: grid.v_side(2, 0),
                forward: true,
            },
            Clue::Count {
                sides: vec![grid.v_side(2, 1), grid.v_side(2, 2)],
                n: 0,
            },
            Clue::LineCount {
                vertical: false,
                index: 1,
                n: 4,
            },
            Clue::Lake {
                cells: vec![grid.cell(0, 2), grid.cell(0, 3)],
            },
        ];

        let board = Board::from_puzzle(&puzzle);
        assert_eq!(board.n, 4);
        assert_eq!(board.blocked, blocked);
        let set = |flags: &[bool]| -> Vec<SideId> {
            (0..flags.len()).filter(|&side| flags[side]).collect()
        };
        assert_eq!(
            set(&board.forbidden),
            [grid.v_side(1, 1), grid.h_side(0, 3)]
        );
        assert_eq!(
            set(&board.forced),
            [grid.v_side(0, 0), grid.v_side(1, 2), grid.h_side(1, 2)]
        );
    }

    #[test]
    fn a_puzzle_without_clues_is_a_board_with_blocked_cells() {
        let mut blocked = vec![false; 25];
        blocked[7] = true;
        let puzzle = Puzzle::new(5, blocked.clone());
        assert_eq!(Board::from_puzzle(&puzzle), Board::with_blocked(5, blocked));
    }

    #[test]
    fn an_arrow_off_the_board_is_a_contradiction() {
        let grid = Grid::new(4);
        for (cell, dir) in [
            (grid.cell(0, 0), Dir::N),
            (grid.cell(0, 0), Dir::W),
            (grid.cell(3, 3), Dir::E),
            (grid.cell(3, 1), Dir::S),
            (grid.cell(1, 0), Dir::W),
        ] {
            let mut puzzle = Puzzle::new(4, vec![false; 16]);
            puzzle.clues.push(Clue::Arrow { cell, dir });
            let board = Board::from_puzzle(&puzzle);
            let both: Vec<SideId> = (0..grid.n_sides())
                .filter(|&side| board.forced[side] && board.forbidden[side])
                .collect();
            assert_eq!(both.len(), 1, "{cell} {dir:?}");
            assert!(grid.cell_sides(cell).contains(&Some(both[0])));
            assert_eq!(board.forced.iter().filter(|&&f| f).count(), 1);
            assert_eq!(board.forbidden.iter().filter(|&&f| f).count(), 1);
        }
    }

    #[test]
    #[should_panic(expected = "blocked must have n*n entries")]
    fn the_blocked_vector_must_fit_the_board() {
        Board::with_blocked(4, vec![false; 15]);
    }

    #[test]
    #[should_panic(expected = "board size 17 is not in 2..=16")]
    fn the_board_size_is_limited() {
        Board::open(17);
    }

    #[test]
    #[should_panic(expected = "wall on side 24 of no board")]
    fn walls_must_name_a_side_of_the_board() {
        let mut puzzle = Puzzle::new(4, vec![false; 16]);
        puzzle.clues.push(Clue::Wall { side: 24 });
        Board::from_puzzle(&puzzle);
    }

    #[test]
    #[should_panic(expected = "arrow in cell 16 of no board")]
    fn arrows_must_name_a_cell_of_the_board() {
        let mut puzzle = Puzzle::new(4, vec![false; 16]);
        puzzle.clues.push(Clue::Arrow {
            cell: 16,
            dir: Dir::E,
        });
        Board::from_puzzle(&puzzle);
    }
}
