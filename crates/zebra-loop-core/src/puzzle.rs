//! Puzzles.

use std::fmt;

use crate::grid::{CellId, Grid, Line, MAX_N, SideId};
use crate::ids::{self, IdError};

/// A puzzle: a board with its black cells, walls and line counts.
///
/// Every value of this type is well formed: the size is supported, and every
/// count is even and at most `n`. Whether a loop fits the puzzle, and whether
/// only one does, is another matter.
///
/// `Display` and `FromStr` are the art form, [`Puzzle::to_compact`] and
/// [`Puzzle::from_compact`] the one-line form.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(
        into = "crate::serde_forms::PuzzleForm",
        try_from = "crate::serde_forms::PuzzleForm"
    )
)]
pub struct Puzzle {
    grid: Grid,
    /// Per cell.
    black: Vec<bool>,
    /// Per side.
    walls: Vec<bool>,
    /// Per grid line, in the order of [`Grid::lines`].
    counts: Vec<Option<u8>>,
}

impl Puzzle {
    /// A puzzle from one flag per cell (true if black), one flag per side (true
    /// if it carries a wall) and one optional count per grid line, in the order
    /// of [`Grid::lines`].
    ///
    /// A wall beside a black cell is allowed; it says nothing new.
    pub fn new(
        n: usize,
        black: Vec<bool>,
        walls: Vec<bool>,
        counts: Vec<Option<u8>>,
    ) -> Result<Puzzle, PuzzleError> {
        let grid = checked_grid(n)?;
        if black.len() != grid.n_cells() {
            return Err(PuzzleError::BlackLength {
                expected: grid.n_cells(),
                found: black.len(),
            });
        }
        if walls.len() != grid.n_sides() {
            return Err(PuzzleError::WallsLength {
                expected: grid.n_sides(),
                found: walls.len(),
            });
        }
        if counts.len() != grid.n_lines() {
            return Err(PuzzleError::CountsLength {
                expected: grid.n_lines(),
                found: counts.len(),
            });
        }
        for (line, &count) in grid.lines().zip(&counts) {
            if let Some(count) = count {
                check_count(n, line, count)?;
            }
        }
        Ok(Puzzle {
            grid,
            black,
            walls,
            counts,
        })
    }

    /// A puzzle from the ids of its black cells and walls, each in any order and
    /// without repetition, and the counts of the vertical and of the horizontal
    /// grid lines `1..n`. This is the shape of the serde form.
    pub fn from_ids(
        n: usize,
        black: &[CellId],
        walls: &[SideId],
        vertical: &[Option<u8>],
        horizontal: &[Option<u8>],
    ) -> Result<Puzzle, PuzzleError> {
        let grid = checked_grid(n)?;
        let black = ids::flags(grid.n_cells(), black).map_err(|error| match error {
            IdError::OutOfRange(cell) => PuzzleError::CellOffBoard(cell),
            IdError::Twice(cell) => PuzzleError::CellTwice(cell),
        })?;
        let walls = ids::flags(grid.n_sides(), walls).map_err(|error| match error {
            IdError::OutOfRange(side) => PuzzleError::SideOffBoard(side),
            IdError::Twice(side) => PuzzleError::SideTwice(side),
        })?;
        if vertical.len() != n - 1 {
            return Err(PuzzleError::VerticalLength {
                expected: n - 1,
                found: vertical.len(),
            });
        }
        if horizontal.len() != n - 1 {
            return Err(PuzzleError::HorizontalLength {
                expected: n - 1,
                found: horizontal.len(),
            });
        }
        Puzzle::new(n, black, walls, [vertical, horizontal].concat())
    }

    /// The board size.
    pub fn n(&self) -> usize {
        self.grid.n()
    }

    /// The ids of the board.
    pub fn grid(&self) -> Grid {
        self.grid
    }

    /// Whether `cell` is black: the loop never enters it.
    ///
    /// # Panics
    /// If the board has no such cell.
    pub fn is_black(&self, cell: CellId) -> bool {
        self.black[cell]
    }

    /// Whether `cell` is open: the loop passes through it.
    ///
    /// # Panics
    /// If the board has no such cell.
    pub fn is_open(&self, cell: CellId) -> bool {
        !self.black[cell]
    }

    /// Number of open cells.
    pub fn n_open(&self) -> usize {
        self.black.iter().filter(|&&black| !black).count()
    }

    /// Whether `side` carries a wall.
    ///
    /// # Panics
    /// If the board has no such side.
    pub fn has_wall(&self, side: SideId) -> bool {
        self.walls[side]
    }

    /// Whether the loop could cross `side` at all: both of its cells are open and
    /// it carries no wall.
    ///
    /// # Panics
    /// If the board has no such side.
    pub fn side_is_open(&self, side: SideId) -> bool {
        let (a, b) = self.grid.side_cells(side);
        !self.walls[side] && !self.black[a] && !self.black[b]
    }

    /// The count of `line`, if it has one: how many of its sides the loop
    /// crosses.
    ///
    /// # Panics
    /// If the board has no such line.
    pub fn count(&self, line: Line) -> Option<u8> {
        self.counts[self.grid.line_position(line)]
    }

    /// The black cells, ascending.
    pub fn black_cells(&self) -> impl Iterator<Item = CellId> {
        ids::ids(&self.black)
    }

    /// The sides that carry a wall, ascending.
    pub fn walls(&self) -> impl Iterator<Item = SideId> {
        ids::ids(&self.walls)
    }

    /// The grid lines that have a count, with it, in the order of
    /// [`Grid::lines`].
    pub fn counts(&self) -> impl Iterator<Item = (Line, u8)> {
        self.grid
            .lines()
            .zip(&self.counts)
            .filter_map(|(line, &count)| Some((line, count?)))
    }

    /// Whether `black` marks the same cells as this puzzle's black ones.
    pub(crate) fn has_black_cells(&self, black: &[bool]) -> bool {
        self.black == black
    }
}

/// The grid of a size that may be out of range.
fn checked_grid(n: usize) -> Result<Grid, PuzzleError> {
    if (2..=MAX_N).contains(&n) {
        Ok(Grid::new(n))
    } else {
        Err(PuzzleError::Size(n))
    }
}

/// Checks that `count` can stand on `line` of a board of size `n`.
pub(crate) fn check_count(n: usize, line: Line, count: u8) -> Result<(), PuzzleError> {
    if usize::from(count) > n {
        Err(PuzzleError::CountTooLarge { line, count, n })
    } else if count % 2 != 0 {
        Err(PuzzleError::OddCount { line, count })
    } else {
        Ok(())
    }
}

/// Why something is not a puzzle.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PuzzleError {
    /// The board size is not in `2..=MAX_N`.
    Size(usize),
    /// There is not one black flag per cell.
    BlackLength { expected: usize, found: usize },
    /// There is not one wall flag per side.
    WallsLength { expected: usize, found: usize },
    /// There is not one entry per grid line.
    CountsLength { expected: usize, found: usize },
    /// There is not one entry per vertical grid line.
    VerticalLength { expected: usize, found: usize },
    /// There is not one entry per horizontal grid line.
    HorizontalLength { expected: usize, found: usize },
    /// The board has no such cell.
    CellOffBoard(CellId),
    /// The cell is listed more than once.
    CellTwice(CellId),
    /// The board has no such side.
    SideOffBoard(SideId),
    /// The side is listed more than once.
    SideTwice(SideId),
    /// A closed loop crosses a whole grid line an even number of times.
    OddCount { line: Line, count: u8 },
    /// A grid line has only `n` sides.
    CountTooLarge { line: Line, count: u8, n: usize },
}

impl fmt::Display for PuzzleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Size(n) => write!(f, "board size {n} is not in 2..={MAX_N}"),
            Self::BlackLength { expected, found } => {
                write!(f, "{found} black flags for {expected} cells")
            }
            Self::WallsLength { expected, found } => {
                write!(f, "{found} wall flags for {expected} sides")
            }
            Self::CountsLength { expected, found } => {
                write!(f, "{found} counts for {expected} grid lines")
            }
            Self::VerticalLength { expected, found } => {
                write!(f, "{found} vertical counts for {expected} vertical lines")
            }
            Self::HorizontalLength { expected, found } => {
                write!(
                    f,
                    "{found} horizontal counts for {expected} horizontal lines"
                )
            }
            Self::CellOffBoard(cell) => write!(f, "cell {cell} is not on the board"),
            Self::CellTwice(cell) => write!(f, "cell {cell} is listed twice"),
            Self::SideOffBoard(side) => write!(f, "side {side} is not on the board"),
            Self::SideTwice(side) => write!(f, "side {side} is listed twice"),
            Self::OddCount { line, count } => {
                write!(f, "the count {count} of {line} is odd")
            }
            Self::CountTooLarge { line, count, n } => {
                write!(f, "the count {count} of {line} is larger than {n}")
            }
        }
    }
}

impl std::error::Error for PuzzleError {}

#[cfg(test)]
mod tests {
    use super::*;

    const V1: Line = Line {
        vertical: true,
        index: 1,
    };
    const H2: Line = Line {
        vertical: false,
        index: 2,
    };

    /// A 3×3 board with a black centre, one wall and two counts.
    fn sample() -> Puzzle {
        let mut black = vec![false; 9];
        black[4] = true;
        let mut walls = vec![false; 12];
        walls[11] = true;
        Puzzle::new(3, black, walls, vec![Some(2), None, None, Some(0)]).unwrap()
    }

    #[test]
    fn accessors() {
        let p = sample();
        assert_eq!((p.n(), p.grid(), p.n_open()), (3, Grid::new(3), 8));
        assert!(p.is_black(4) && !p.is_open(4));
        assert!(!p.is_black(3) && p.is_open(3));
        assert_eq!(p.black_cells().collect::<Vec<_>>(), [4]);
        assert_eq!(p.walls().collect::<Vec<_>>(), [11]);
        assert_eq!(p.counts().collect::<Vec<_>>(), [(V1, 2), (H2, 0)]);
        for line in p.grid().lines() {
            let expected = match line {
                V1 => Some(2),
                H2 => Some(0),
                _ => None,
            };
            assert_eq!(p.count(line), expected, "{line}");
        }
        for side in 0..12 {
            assert_eq!(p.has_wall(side), side == 11);
            let (a, b) = p.grid().side_cells(side);
            assert_eq!(p.side_is_open(side), side != 11 && a != 4 && b != 4);
        }
    }

    #[test]
    fn ids_and_flags_give_the_same_puzzle() {
        let p = Puzzle::from_ids(3, &[4], &[11], &[Some(2), None], &[None, Some(0)]);
        assert_eq!(p, Ok(sample()));
        // The order of the ids does not matter.
        let sorted = Puzzle::from_ids(3, &[1, 5], &[2, 9], &[None; 2], &[None; 2]);
        let mixed = Puzzle::from_ids(3, &[5, 1], &[9, 2], &[None; 2], &[None; 2]);
        assert_eq!(sorted, mixed);
    }

    #[test]
    fn a_wall_beside_a_black_cell_is_allowed() {
        let side = Grid::new(3).v_side(1, 0);
        let p = Puzzle::from_ids(3, &[4], &[side], &[None; 2], &[None; 2]).unwrap();
        assert!(p.has_wall(side) && !p.side_is_open(side));
    }

    #[test]
    fn sizes_out_of_range_are_refused() {
        for n in [0, 1, 17, usize::MAX] {
            let error = Err(PuzzleError::Size(n));
            assert_eq!(Puzzle::new(n, vec![], vec![], vec![]), error);
            assert_eq!(Puzzle::from_ids(n, &[], &[], &[], &[]), error);
        }
        for n in [2, 16] {
            let counts = vec![None; n - 1];
            assert!(Puzzle::from_ids(n, &[], &[], &counts, &counts).is_ok());
        }
    }

    #[test]
    fn wrong_lengths_are_refused() {
        let new = |black, walls, counts| {
            Puzzle::new(
                3,
                vec![false; black],
                vec![false; walls],
                vec![None; counts],
            )
        };
        assert!(new(9, 12, 4).is_ok());
        for found in [8, 10] {
            let expected = 9;
            assert_eq!(
                new(found, 12, 4),
                Err(PuzzleError::BlackLength { expected, found })
            );
        }
        for found in [11, 13] {
            let expected = 12;
            assert_eq!(
                new(9, found, 4),
                Err(PuzzleError::WallsLength { expected, found })
            );
        }
        for found in [3, 5] {
            let expected = 4;
            assert_eq!(
                new(9, 12, found),
                Err(PuzzleError::CountsLength { expected, found })
            );
        }
        // Four counts in all, but not two and two.
        let expected = 2;
        assert_eq!(
            Puzzle::from_ids(3, &[], &[], &[None; 3], &[None; 1]),
            Err(PuzzleError::VerticalLength { expected, found: 3 })
        );
        assert_eq!(
            Puzzle::from_ids(3, &[], &[], &[None; 2], &[None; 1]),
            Err(PuzzleError::HorizontalLength { expected, found: 1 })
        );
    }

    #[test]
    fn ids_off_the_board_and_repeated_ids_are_refused() {
        let from = |black: &[CellId], walls: &[SideId]| {
            Puzzle::from_ids(3, black, walls, &[None; 2], &[None; 2])
        };
        assert!(from(&[8], &[11]).is_ok());
        assert_eq!(from(&[9], &[]), Err(PuzzleError::CellOffBoard(9)));
        assert_eq!(from(&[2, 0, 2], &[]), Err(PuzzleError::CellTwice(2)));
        assert_eq!(from(&[], &[12]), Err(PuzzleError::SideOffBoard(12)));
        assert_eq!(from(&[], &[5, 5]), Err(PuzzleError::SideTwice(5)));
    }

    #[test]
    fn counts_no_loop_can_have_are_refused() {
        let with = |line: Line, count| {
            let mut counts = vec![None; 6];
            counts[Grid::new(4).line_position(line)] = Some(count);
            Puzzle::new(4, vec![false; 16], vec![false; 24], counts)
        };
        for line in [V1, H2] {
            for count in [0, 2, 4] {
                assert_eq!(with(line, count).unwrap().count(line), Some(count));
            }
            for count in [1, 3] {
                assert_eq!(
                    with(line, count),
                    Err(PuzzleError::OddCount { line, count })
                );
            }
            for count in [5, 6, 255] {
                let n = 4;
                assert_eq!(
                    with(line, count),
                    Err(PuzzleError::CountTooLarge { line, count, n })
                );
            }
        }
    }

    #[test]
    fn errors_say_what_is_wrong() {
        let (expected, found) = (4, 5);
        let count = 5;
        for (error, message) in [
            (PuzzleError::Size(17), "board size 17 is not in 2..=16"),
            (
                PuzzleError::BlackLength { expected, found },
                "5 black flags for 4 cells",
            ),
            (
                PuzzleError::WallsLength { expected, found },
                "5 wall flags for 4 sides",
            ),
            (
                PuzzleError::CountsLength { expected, found },
                "5 counts for 4 grid lines",
            ),
            (
                PuzzleError::VerticalLength { expected, found },
                "5 vertical counts for 4 vertical lines",
            ),
            (
                PuzzleError::HorizontalLength { expected, found },
                "5 horizontal counts for 4 horizontal lines",
            ),
            (PuzzleError::CellOffBoard(9), "cell 9 is not on the board"),
            (PuzzleError::CellTwice(3), "cell 3 is listed twice"),
            (PuzzleError::SideOffBoard(12), "side 12 is not on the board"),
            (PuzzleError::SideTwice(3), "side 3 is listed twice"),
            (
                PuzzleError::OddCount { line: H2, count },
                "the count 5 of horizontal line 2 is odd",
            ),
            (
                PuzzleError::CountTooLarge {
                    line: V1,
                    count,
                    n: 4,
                },
                "the count 5 of vertical line 1 is larger than 4",
            ),
        ] {
            assert_eq!(error.to_string(), message);
        }
    }

    #[test]
    #[should_panic(expected = "vertical line 3 is not on a board of size 3")]
    fn asking_for_the_count_of_no_line_panics() {
        sample().count(Line {
            vertical: true,
            index: 3,
        });
    }
}
