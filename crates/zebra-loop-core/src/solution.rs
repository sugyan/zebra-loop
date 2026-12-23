//! Solved boards.

use std::fmt;

use crate::grid::{CellId, Dir, Grid, Line, SideId, SizeError};
use crate::ids::{self, IdError};
use crate::puzzle::Puzzle;

/// One closed loop through every open cell of a board.
///
/// Every value of this type is such a loop: the constructors check it, and so
/// does deserializing.
///
/// `Display` and `FromStr` are the art form; [`Solution::over`] draws the loop
/// into the art of a puzzle.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(
        into = "crate::serde_forms::SolutionForm",
        try_from = "crate::serde_forms::Object<crate::serde_forms::SolutionForm>"
    )
)]
pub struct Solution {
    grid: Grid,
    /// Per cell.
    black: Vec<bool>,
    /// Per side: true if the loop crosses it.
    lines: Vec<bool>,
}

impl Solution {
    /// A solution from one flag per cell (true if black) and one flag per side
    /// (true if the loop crosses it).
    pub fn new(n: usize, black: Vec<bool>, lines: Vec<bool>) -> Result<Solution, SolutionError> {
        let grid = checked_grid(n)?;
        if black.len() != grid.n_cells() {
            return Err(SolutionError::BlackLength {
                expected: grid.n_cells(),
                found: black.len(),
            });
        }
        if lines.len() != grid.n_sides() {
            return Err(SolutionError::LinesLength {
                expected: grid.n_sides(),
                found: lines.len(),
            });
        }
        let mut degree = vec![0; grid.n_cells()];
        for side in ids::ids(&lines) {
            let (a, b) = grid.side_cells(side);
            if black[a] || black[b] {
                return Err(SolutionError::LineIntoBlack(side));
            }
            degree[a] += 1;
            degree[b] += 1;
        }
        for (cell, (&lines, &black)) in degree.iter().zip(&black).enumerate() {
            if !black && lines != 2 {
                return Err(SolutionError::LinesOfCell { cell, lines });
            }
        }
        let solution = Solution { grid, black, lines };
        let open = solution.n_open();
        if open == 0 {
            return Err(SolutionError::NoOpenCell);
        }
        // With two lines at every open cell the lines are closed loops; there is
        // only one if the first of them covers all open cells.
        let covered = solution.cycle().len();
        if covered != open {
            return Err(SolutionError::SeveralLoops { covered, open });
        }
        Ok(solution)
    }

    /// A solution from the ids of the sides that the loop crosses, in any order
    /// and without repetition. The cells that no line reaches are the black ones.
    /// This is the shape of the serde form.
    pub fn from_ids(n: usize, lines: &[SideId]) -> Result<Solution, SolutionError> {
        let grid = checked_grid(n)?;
        let lines = ids::flags(grid.n_sides(), lines).map_err(|error| match error {
            IdError::OutOfRange(side) => SolutionError::SideOffBoard(side),
            IdError::Twice(side) => SolutionError::SideTwice(side),
        })?;
        let mut black = vec![true; grid.n_cells()];
        for side in ids::ids(&lines) {
            let (a, b) = grid.side_cells(side);
            black[a] = false;
            black[b] = false;
        }
        Solution::new(n, black, lines)
    }

    /// A solution from one flag per cell (true if black) and the open cells in
    /// travel order, in either direction and from any start.
    pub fn from_cycle(
        n: usize,
        black: Vec<bool>,
        cycle: &[CellId],
    ) -> Result<Solution, SolutionError> {
        let grid = checked_grid(n)?;
        if let Err(error) = ids::flags(grid.n_cells(), cycle) {
            return Err(match error {
                IdError::OutOfRange(cell) => SolutionError::CellOffBoard(cell),
                IdError::Twice(cell) => SolutionError::CellTwice(cell),
            });
        }
        let mut lines = vec![false; grid.n_sides()];
        for (&a, &b) in cycle.iter().zip(cycle.iter().cycle().skip(1)) {
            let side = grid
                .side_between(a, b)
                .ok_or(SolutionError::NotNeighbours(a, b))?;
            lines[side] = true;
        }
        Solution::new(n, black, lines)
    }

    /// The board size.
    pub fn n(&self) -> usize {
        self.grid.n()
    }

    /// The ids of the board.
    pub fn grid(&self) -> Grid {
        self.grid
    }

    /// Whether `cell` is black: the loop does not enter it.
    ///
    /// # Panics
    /// If the board has no such cell.
    pub fn is_black(&self, cell: CellId) -> bool {
        self.black[cell]
    }

    /// The black cells, ascending.
    pub fn black_cells(&self) -> impl Iterator<Item = CellId> {
        ids::ids(&self.black)
    }

    /// One flag per cell, true if black, as the constructors of a solution and of a
    /// puzzle take them.
    pub fn black_flags(&self) -> &[bool] {
        &self.black
    }

    /// Number of open cells, which is also the number of sides crossed.
    pub fn n_open(&self) -> usize {
        self.black.iter().filter(|&&black| !black).count()
    }

    /// Whether the loop crosses `side`.
    ///
    /// # Panics
    /// If the board has no such side.
    pub fn has_line(&self, side: SideId) -> bool {
        self.lines[side]
    }

    /// The sides that the loop crosses, ascending.
    pub fn lines(&self) -> impl Iterator<Item = SideId> {
        ids::ids(&self.lines)
    }

    /// How many sides of `line` the loop crosses.
    ///
    /// # Panics
    /// If the board has no such line.
    pub fn crossings(&self, line: Line) -> u8 {
        self.grid
            .line_sides(line)
            .map(|side| u8::from(self.lines[side]))
            .sum()
    }

    /// Whether the loop solves `puzzle`: it was made for the same board, crosses
    /// no wall and meets every count.
    pub fn satisfies(&self, puzzle: &Puzzle) -> bool {
        self.is_on_board_of(puzzle)
            && puzzle.walls().all(|side| !self.lines[side])
            && puzzle
                .counts()
                .all(|(line, count)| self.crossings(line) == count)
    }

    /// Whether `puzzle` has the same size and the same black cells.
    pub(crate) fn is_on_board_of(&self, puzzle: &Puzzle) -> bool {
        self.grid == puzzle.grid() && self.black == puzzle.black_flags()
    }

    /// The open cells in travel order, clockwise from the first one in reading
    /// order.
    pub fn cycle(&self) -> Vec<CellId> {
        let Some(start) = self.black.iter().position(|&black| !black) else {
            return Vec::new();
        };
        // No cell above or to the left of `start` is open, so its two lines run
        // east and south, and going east first is going clockwise.
        let mut cycle = vec![start];
        let mut came_from = None;
        let mut cell = start;
        loop {
            let next = Dir::ALL.into_iter().find_map(|d| {
                let side = self.grid.cell_side(cell, d)?;
                let next = self.grid.neighbor(cell, d)?;
                (self.lines[side] && came_from != Some(next)).then_some(next)
            });
            match next {
                Some(next) if next != start => {
                    cycle.push(next);
                    came_from = Some(cell);
                    cell = next;
                }
                _ => return cycle,
            }
        }
    }

    /// Per point: whether it lies inside the loop. The points of the outer frame
    /// are outside, and the two end points of a side are on different sides of
    /// the loop exactly when the loop crosses it.
    pub fn inside(&self) -> Vec<bool> {
        let n = self.n();
        let mut inside = vec![false; self.grid.n_points()];
        for pc in 1..n {
            // Down the grid line from the frame: every crossed side changes over.
            let mut here = false;
            for pr in 1..n {
                here ^= self.lines[self.grid.v_side(pr - 1, pc - 1)];
                inside[self.grid.point(pr, pc)] = here;
            }
        }
        inside
    }
}

fn checked_grid(n: usize) -> Result<Grid, SolutionError> {
    Grid::try_new(n).map_err(|SizeError(n)| SolutionError::Size(n))
}

/// Why something is not one closed loop through every open cell.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SolutionError {
    /// The board size is not in `2..=MAX_N`.
    Size(usize),
    /// There is not one black flag per cell.
    BlackLength { expected: usize, found: usize },
    /// There is not one line flag per side.
    LinesLength { expected: usize, found: usize },
    /// The board has no such cell.
    CellOffBoard(CellId),
    /// The loop passes through the cell more than once.
    CellTwice(CellId),
    /// The board has no such side.
    SideOffBoard(SideId),
    /// The side is listed more than once.
    SideTwice(SideId),
    /// Two cells that follow each other on the loop are not neighbours.
    NotNeighbours(CellId, CellId),
    /// The side is crossed although one of its cells is black.
    LineIntoBlack(SideId),
    /// An open cell has other than two lines: the loop misses it, ends in it or
    /// branches in it.
    LinesOfCell { cell: CellId, lines: usize },
    /// Every cell is black.
    NoOpenCell,
    /// The lines form more than one loop; the first one passes through only
    /// `covered` of the `open` open cells.
    SeveralLoops { covered: usize, open: usize },
}

impl fmt::Display for SolutionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Size(n) => SizeError(*n).fmt(f),
            Self::BlackLength { expected, found } => {
                write!(f, "{found} black flags for {expected} cells")
            }
            Self::LinesLength { expected, found } => {
                write!(f, "{found} line flags for {expected} sides")
            }
            Self::CellOffBoard(cell) => write!(f, "cell {cell} is not on the board"),
            Self::CellTwice(cell) => write!(f, "cell {cell} is listed twice"),
            Self::SideOffBoard(side) => write!(f, "side {side} is not on the board"),
            Self::SideTwice(side) => write!(f, "side {side} is listed twice"),
            Self::NotNeighbours(a, b) => write!(f, "cells {a} and {b} are not neighbours"),
            Self::LineIntoBlack(side) => {
                write!(f, "the line across side {side} enters a black cell")
            }
            Self::LinesOfCell { cell, lines } => {
                write!(f, "cell {cell} has {lines} lines instead of 2")
            }
            Self::NoOpenCell => write!(f, "the board has no open cell"),
            Self::SeveralLoops { covered, open } => {
                write!(
                    f,
                    "more than one loop: the first one covers {covered} of {open} open cells"
                )
            }
        }
    }
}

impl std::error::Error for SolutionError {}

#[cfg(test)]
mod tests {
    use super::*;

    /// The 4×4 loop with a notch from below:
    /// ```text
    /// ┌──┐
    /// │┌┐│
    /// ││││
    /// └┘└┘
    /// ```
    const NOTCH: [CellId; 16] = [0, 1, 2, 3, 7, 11, 15, 14, 10, 6, 5, 9, 13, 12, 8, 4];

    fn notch() -> Solution {
        Solution::from_cycle(4, vec![false; 16], &NOTCH).unwrap()
    }

    /// Line flags with the sides between the listed pairs of cells set.
    fn lines(n: usize, pairs: &[(CellId, CellId)]) -> Vec<bool> {
        let g = Grid::new(n);
        let mut lines = vec![false; g.n_sides()];
        for &(a, b) in pairs {
            lines[g.side_between(a, b).unwrap()] = true;
        }
        lines
    }

    fn black(n: usize, cells: &[CellId]) -> Vec<bool> {
        (0..n * n).map(|cell| cells.contains(&cell)).collect()
    }

    #[test]
    fn the_smallest_loop() {
        let s = Solution::new(2, vec![false; 4], vec![true; 4]).unwrap();
        assert_eq!(s.cycle(), [0, 1, 3, 2]);
        assert_eq!(s.lines().collect::<Vec<_>>(), [0, 1, 2, 3]);
        let centre = s.grid().point(1, 1);
        assert!((0..9).all(|point| s.inside()[point] == (point == centre)));
    }

    #[test]
    fn accessors() {
        let s = notch();
        assert_eq!((s.n(), s.grid(), s.n_open()), (4, Grid::new(4), 16));
        assert_eq!(s.lines().count(), 16);
        assert!(s.lines().all(|side| s.has_line(side)));
        let g = s.grid();
        assert!(s.has_line(g.v_side(0, 0)) && !s.has_line(g.v_side(1, 0)));
        let crossings: Vec<u8> = g.lines().map(|line| s.crossings(line)).collect();
        assert_eq!(crossings, [2, 2, 2, 2, 4, 4]);
    }

    #[test]
    fn a_cycle_runs_clockwise_from_the_first_open_cell() {
        assert_eq!(notch().cycle(), NOTCH);
        // Other starts and the other direction give the same loop.
        let mut other = NOTCH;
        other.rotate_left(5);
        other.reverse();
        assert_eq!(
            Solution::from_cycle(4, vec![false; 16], &other),
            Ok(notch())
        );
        // The first cell of the board is black here.
        let cycle = [1, 2, 5, 8, 7, 6, 3, 4];
        let s = Solution::from_cycle(3, black(3, &[0]), &cycle).unwrap();
        assert_eq!(s.cycle(), cycle);
        assert!(s.is_black(0) && !s.is_black(1));
        assert_eq!(s.black_cells().collect::<Vec<_>>(), [0]);
        assert_eq!(s.black_flags(), black(3, &[0]));
    }

    #[test]
    fn the_points_inside_a_loop() {
        let s = notch();
        let inside = s.inside();
        let expected = [(1, 1), (2, 1), (3, 1), (1, 2), (1, 3), (2, 3), (3, 3)];
        for point in 0..s.grid().n_points() {
            let rc = s.grid().point_rc(point);
            assert_eq!(inside[point], expected.contains(&rc), "point {rc:?}");
        }
    }

    #[test]
    fn a_black_centre() {
        let cycle = [0, 1, 2, 5, 8, 7, 6, 3];
        let s = Solution::from_cycle(3, black(3, &[4]), &cycle).unwrap();
        assert_eq!((s.n_open(), s.cycle()), (8, cycle.to_vec()));
        // The four corners of the black cell are inside.
        assert_eq!(s.inside().iter().filter(|&&inside| inside).count(), 4);
        let ids: Vec<SideId> = s.lines().collect();
        assert_eq!(Solution::from_ids(3, &ids), Ok(s));
    }

    #[test]
    fn two_loops_are_refused() {
        let rings =
            |ring: [CellId; 4]| [(0, 1), (1, 3), (3, 2), (2, 0)].map(|(a, b)| (ring[a], ring[b]));
        let pairs = [[0, 1, 4, 5], [2, 3, 6, 7], [8, 9, 12, 13], [10, 11, 14, 15]].map(rings);
        assert_eq!(
            Solution::new(4, vec![false; 16], lines(4, &pairs.concat())),
            Err(SolutionError::SeveralLoops {
                covered: 4,
                open: 16
            })
        );
    }

    #[test]
    fn a_cell_left_out_is_refused() {
        let ring = lines(3, &[(0, 1), (1, 4), (4, 3), (3, 0)]);
        assert_eq!(
            Solution::new(3, black(3, &[5, 6, 7, 8]), ring.clone()),
            Err(SolutionError::LinesOfCell { cell: 2, lines: 0 })
        );
        // With the missed cells black it is a loop.
        assert!(Solution::new(3, black(3, &[2, 5, 6, 7, 8]), ring).is_ok());
    }

    #[test]
    fn a_branch_and_an_open_end_are_refused() {
        let all = vec![true; 12];
        assert_eq!(
            Solution::new(3, vec![false; 9], all),
            Err(SolutionError::LinesOfCell { cell: 1, lines: 3 })
        );
        let open = lines(2, &[(0, 1), (1, 3), (3, 2)]);
        assert_eq!(
            Solution::new(2, vec![false; 4], open),
            Err(SolutionError::LinesOfCell { cell: 0, lines: 1 })
        );
    }

    #[test]
    fn a_line_into_a_black_cell_is_refused() {
        assert_eq!(
            Solution::new(2, black(2, &[3]), vec![true; 4]),
            Err(SolutionError::LineIntoBlack(1))
        );
    }

    #[test]
    fn a_board_without_open_cells_has_no_loop() {
        let error = Err(SolutionError::NoOpenCell);
        assert_eq!(Solution::new(2, vec![true; 4], vec![false; 4]), error);
        assert_eq!(Solution::from_ids(2, &[]), error);
        assert_eq!(Solution::from_cycle(2, vec![true; 4], &[]), error);
    }

    #[test]
    fn malformed_input_is_refused() {
        for n in [0, 1, 17] {
            let error = Err(SolutionError::Size(n));
            assert_eq!(Solution::new(n, vec![], vec![]), error);
            assert_eq!(Solution::from_ids(n, &[]), error);
            assert_eq!(Solution::from_cycle(n, vec![], &[]), error);
        }
        let expected = 4;
        for found in [3, 5] {
            assert_eq!(
                Solution::new(2, vec![false; found], vec![true; 4]),
                Err(SolutionError::BlackLength { expected, found })
            );
            assert_eq!(
                Solution::new(2, vec![false; 4], vec![true; found]),
                Err(SolutionError::LinesLength { expected, found })
            );
        }
        assert_eq!(
            Solution::from_ids(2, &[0, 1, 2, 4]),
            Err(SolutionError::SideOffBoard(4))
        );
        assert_eq!(
            Solution::from_ids(2, &[0, 1, 1, 2]),
            Err(SolutionError::SideTwice(1))
        );
        let from_cycle = |cycle: &[CellId]| Solution::from_cycle(2, vec![false; 4], cycle);
        assert_eq!(
            from_cycle(&[0, 1, 4, 2]),
            Err(SolutionError::CellOffBoard(4))
        );
        assert_eq!(
            from_cycle(&[0, 1, 3, 2, 0, 1, 3, 2]),
            Err(SolutionError::CellTwice(0))
        );
        assert_eq!(
            from_cycle(&[0, 3, 1, 2]),
            Err(SolutionError::NotNeighbours(0, 3))
        );
        // The last cell has to lead back to the first.
        assert_eq!(
            from_cycle(&[1, 0, 2]),
            Err(SolutionError::NotNeighbours(2, 1))
        );
    }

    #[test]
    fn errors_say_what_is_wrong() {
        let (expected, found) = (4, 5);
        for (error, message) in [
            (SolutionError::Size(17), "board size 17 is not in 2..=16"),
            (
                SolutionError::BlackLength { expected, found },
                "5 black flags for 4 cells",
            ),
            (
                SolutionError::LinesLength { expected, found },
                "5 line flags for 4 sides",
            ),
            (SolutionError::CellOffBoard(4), "cell 4 is not on the board"),
            (SolutionError::CellTwice(0), "cell 0 is listed twice"),
            (SolutionError::SideOffBoard(4), "side 4 is not on the board"),
            (SolutionError::SideTwice(1), "side 1 is listed twice"),
            (
                SolutionError::NotNeighbours(0, 3),
                "cells 0 and 3 are not neighbours",
            ),
            (
                SolutionError::LineIntoBlack(1),
                "the line across side 1 enters a black cell",
            ),
            (
                SolutionError::LinesOfCell { cell: 2, lines: 3 },
                "cell 2 has 3 lines instead of 2",
            ),
            (SolutionError::NoOpenCell, "the board has no open cell"),
            (
                SolutionError::SeveralLoops {
                    covered: 4,
                    open: 16,
                },
                "more than one loop: the first one covers 4 of 16 open cells",
            ),
        ] {
            assert_eq!(error.to_string(), message);
        }
    }
}
