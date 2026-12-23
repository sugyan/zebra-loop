//! What a player has marked.

use std::fmt;

use crate::grid::{Grid, SideId};
use crate::puzzle::Puzzle;
use crate::solution::Solution;

/// What a side of a [`Board`] is marked with.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "lowercase")
)]
pub enum Mark {
    /// Nothing yet.
    Unknown,
    /// The loop crosses the side.
    Line,
    /// The loop does not cross the side.
    Cross,
}

/// One mark per side of a puzzle.
///
/// The *givens*, the walls and the sides of black cells, are crosses from the
/// start and stay so.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Board {
    grid: Grid,
    /// Per side.
    given: Vec<bool>,
    /// Per side.
    marks: Vec<Mark>,
}

impl Board {
    /// The board of `puzzle` with nothing marked but the givens.
    pub fn new(puzzle: &Puzzle) -> Board {
        let grid = puzzle.grid();
        let given: Vec<bool> = (0..grid.n_sides())
            .map(|side| !puzzle.side_is_open(side))
            .collect();
        let marks = given
            .iter()
            .map(|&given| if given { Mark::Cross } else { Mark::Unknown })
            .collect();
        Board { grid, given, marks }
    }

    /// The board of `puzzle` with the marks of a player on it. A cross on a given
    /// is accepted and changes nothing.
    pub fn from_marks(puzzle: &Puzzle, marks: &Marks) -> Result<Board, MarkError> {
        let mut board = Board::new(puzzle);
        let mut seen = vec![false; board.marks.len()];
        let lines = marks.lines.iter().map(|&side| (side, Mark::Line));
        let crosses = marks.crosses.iter().map(|&side| (side, Mark::Cross));
        for (side, mark) in lines.chain(crosses) {
            board.set(side, mark)?;
            if std::mem::replace(&mut seen[side], true) {
                return Err(MarkError::MarkedTwice(side));
            }
        }
        Ok(board)
    }

    /// The marks of the player, without the givens.
    pub fn marks(&self) -> Marks {
        let with = |wanted: Mark| {
            (0..self.marks.len())
                .filter(|&side| self.marks[side] == wanted && !self.given[side])
                .collect()
        };
        Marks {
            lines: with(Mark::Line),
            crosses: with(Mark::Cross),
        }
    }

    /// The board size.
    pub fn n(&self) -> usize {
        self.grid.n()
    }

    /// The ids of the board.
    pub fn grid(&self) -> Grid {
        self.grid
    }

    /// Whether the puzzle itself rules `side` out: it carries a wall or belongs to
    /// a black cell.
    ///
    /// # Panics
    /// If the board has no such side.
    pub fn is_given(&self, side: SideId) -> bool {
        self.given[side]
    }

    /// The mark of `side`.
    ///
    /// # Panics
    /// If the board has no such side.
    pub fn get(&self, side: SideId) -> Mark {
        self.marks[side]
    }

    /// Marks `side`, or clears it with [`Mark::Unknown`]. A given stays a cross:
    /// any other mark on it is an error, and the board is left as it was.
    pub fn set(&mut self, side: SideId, mark: Mark) -> Result<(), MarkError> {
        match self.given.get(side) {
            None => Err(MarkError::SideOffBoard(side)),
            Some(true) if mark != Mark::Cross => Err(MarkError::Given(side)),
            Some(_) => {
                self.marks[side] = mark;
                Ok(())
            }
        }
    }

    /// Whether the lines of the board are those of `solution`, no more and no
    /// fewer. Crosses need not be marked.
    pub fn is_solved_by(&self, solution: &Solution) -> bool {
        self.grid == solution.grid()
            && self
                .marks
                .iter()
                .enumerate()
                .all(|(side, &mark)| (mark == Mark::Line) == solution.has_line(side))
    }
}

/// The marks of a player by themselves: the sides with a line and those with a
/// cross. This is the serde form of a [`Board`], which only makes sense together
/// with its puzzle; see [`Board::marks`] and [`Board::from_marks`].
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(from = "crate::serde_forms::Object<crate::serde_forms::MarksForm>")
)]
pub struct Marks {
    /// The sides marked with [`Mark::Line`], ascending when a board gives them.
    pub lines: Vec<SideId>,
    /// The sides marked with [`Mark::Cross`], in the same order.
    pub crosses: Vec<SideId>,
}

/// Why a mark cannot stand on a board.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarkError {
    /// The board has no such side.
    SideOffBoard(SideId),
    /// The side is a given and stays a cross.
    Given(SideId),
    /// The side is listed more than once.
    MarkedTwice(SideId),
}

impl fmt::Display for MarkError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SideOffBoard(side) => write!(f, "side {side} is not on the board"),
            Self::Given(side) => write!(
                f,
                "side {side} is a wall or belongs to a black cell and stays a cross"
            ),
            Self::MarkedTwice(side) => write!(f, "side {side} is marked twice"),
        }
    }
}

impl std::error::Error for MarkError {}

#[cfg(test)]
mod tests {
    use super::*;

    /// A 3×3 board with a black centre and a wall on side 11.
    fn puzzle() -> Puzzle {
        Puzzle::from_ids(3, &[4], &[11], &[None; 2], &[None; 2]).unwrap()
    }

    /// The sides of the centre of a 3×3 board, and the wall.
    const GIVEN: [SideId; 5] = [2, 3, 7, 10, 11];

    #[test]
    fn a_new_board_has_the_givens_crossed() {
        let board = Board::new(&puzzle());
        assert_eq!((board.n(), board.grid()), (3, Grid::new(3)));
        for side in 0..12 {
            let given = GIVEN.contains(&side);
            assert_eq!(board.is_given(side), given, "side {side}");
            let mark = if given { Mark::Cross } else { Mark::Unknown };
            assert_eq!(board.get(side), mark, "side {side}");
        }
        assert_eq!(board.marks(), Marks::default());
    }

    #[test]
    fn marks_are_set_and_cleared() {
        let mut board = Board::new(&puzzle());
        for mark in [Mark::Line, Mark::Cross, Mark::Unknown] {
            assert_eq!(board.set(0, mark), Ok(()));
            assert_eq!(board.get(0), mark);
        }
        assert_eq!(board, Board::new(&puzzle()));
    }

    #[test]
    fn givens_stay_crosses() {
        let mut board = Board::new(&puzzle());
        for side in GIVEN {
            for mark in [Mark::Line, Mark::Unknown] {
                assert_eq!(board.set(side, mark), Err(MarkError::Given(side)));
            }
            assert_eq!(board.set(side, Mark::Cross), Ok(()));
        }
        assert_eq!(board, Board::new(&puzzle()));
        assert_eq!(board.set(12, Mark::Line), Err(MarkError::SideOffBoard(12)));
    }

    #[test]
    fn marks_round_trip_without_the_givens() {
        let puzzle = puzzle();
        let mut board = Board::new(&puzzle);
        board.set(8, Mark::Line).unwrap();
        board.set(0, Mark::Line).unwrap();
        board.set(1, Mark::Cross).unwrap();
        let marks = board.marks();
        assert_eq!(
            (&marks.lines[..], &marks.crosses[..]),
            (&[0, 8][..], &[1][..])
        );
        assert_eq!(Board::from_marks(&puzzle, &marks), Ok(board));
    }

    #[test]
    fn marks_that_do_not_fit_are_refused() {
        let from = |lines: &[SideId], crosses: &[SideId]| {
            Board::from_marks(
                &puzzle(),
                &Marks {
                    lines: lines.to_vec(),
                    crosses: crosses.to_vec(),
                },
            )
        };
        assert_eq!(from(&[12], &[]), Err(MarkError::SideOffBoard(12)));
        assert_eq!(from(&[], &[12]), Err(MarkError::SideOffBoard(12)));
        assert_eq!(from(&[7], &[]), Err(MarkError::Given(7)));
        assert_eq!(from(&[0, 0], &[]), Err(MarkError::MarkedTwice(0)));
        assert_eq!(from(&[0], &[0]), Err(MarkError::MarkedTwice(0)));
        assert_eq!(from(&[], &[7]), Ok(Board::new(&puzzle())));
    }

    #[test]
    fn errors_name_the_side() {
        for (error, message) in [
            (MarkError::SideOffBoard(12), "side 12 is not on the board"),
            (
                MarkError::Given(3),
                "side 3 is a wall or belongs to a black cell and stays a cross",
            ),
            (MarkError::MarkedTwice(0), "side 0 is marked twice"),
        ] {
            assert_eq!(error.to_string(), message);
        }
    }

    #[test]
    fn a_board_is_solved_by_its_lines_alone() {
        let puzzle = Puzzle::from_ids(3, &[4], &[], &[None; 2], &[None; 2]).unwrap();
        let solution = Solution::from_ids(3, &[0, 1, 4, 5, 6, 8, 9, 11]).unwrap();
        let mut board = Board::new(&puzzle);
        assert!(!board.is_solved_by(&solution));
        for side in solution.lines() {
            assert!(!board.is_solved_by(&solution));
            board.set(side, Mark::Line).unwrap();
        }
        assert!(board.is_solved_by(&solution));
        board.set(0, Mark::Cross).unwrap();
        assert!(!board.is_solved_by(&solution));

        // One line too many.
        let blank = Puzzle::from_ids(3, &[], &[], &[None; 2], &[None; 2]).unwrap();
        let mut board = Board::new(&blank);
        for side in solution.lines() {
            board.set(side, Mark::Line).unwrap();
        }
        assert!(board.is_solved_by(&solution));
        board.set(2, Mark::Line).unwrap();
        assert!(!board.is_solved_by(&solution));
    }

    #[test]
    fn a_board_is_not_solved_by_a_loop_of_another_size() {
        let open = |n: usize| {
            let none = vec![None; n - 1];
            Board::new(&Puzzle::from_ids(n, &[], &[], &none, &none).unwrap())
        };
        // The sides 0 to 3 are all sides of a 2×2 board, and the top row of a 5×5
        // board, where the ring along the frame crosses them too.
        let square = Solution::from_ids(2, &[0, 1, 2, 3]).unwrap();
        let cycle = [0, 1, 2, 3, 4, 9, 14, 19, 24, 23, 22, 21, 20, 15, 10, 5];
        let black = (0..25).map(|cell| !cycle.contains(&cell)).collect();
        let ring = Solution::from_cycle(5, black, &cycle).unwrap();
        let (mut small, mut large) = (open(2), open(5));
        for side in 0..4 {
            assert!(square.has_line(side) && ring.has_line(side));
            small.set(side, Mark::Line).unwrap();
            large.set(side, Mark::Line).unwrap();
        }
        assert!(small.is_solved_by(&square));
        assert!(!small.is_solved_by(&ring));
        assert!(!large.is_solved_by(&square));
    }
}
