//! The serde forms of puzzles and solutions, as they travel between programs.
//! Reading one goes through the constructor that takes ids, with its checks. The
//! other types derive their forms where they are defined.

use serde::{Deserialize, Serialize};

use crate::grid::{CellId, Line, SideId};
use crate::puzzle::{Puzzle, PuzzleError};
use crate::solution::{Solution, SolutionError};

#[derive(Serialize, Deserialize)]
#[serde(rename = "Puzzle")]
pub(crate) struct PuzzleForm {
    n: usize,
    /// Ascending when written.
    black: Vec<CellId>,
    /// Ascending when written.
    walls: Vec<SideId>,
    /// Of the vertical lines `1..n`.
    vertical: Vec<Option<u8>>,
    /// Of the horizontal lines `1..n`.
    horizontal: Vec<Option<u8>>,
}

impl From<Puzzle> for PuzzleForm {
    fn from(puzzle: Puzzle) -> PuzzleForm {
        let counts = |vertical| {
            (1..puzzle.n())
                .map(|index| puzzle.count(Line { vertical, index }))
                .collect()
        };
        PuzzleForm {
            n: puzzle.n(),
            black: puzzle.black_cells().collect(),
            walls: puzzle.walls().collect(),
            vertical: counts(true),
            horizontal: counts(false),
        }
    }
}

impl TryFrom<PuzzleForm> for Puzzle {
    type Error = PuzzleError;

    fn try_from(form: PuzzleForm) -> Result<Puzzle, PuzzleError> {
        Puzzle::from_ids(
            form.n,
            &form.black,
            &form.walls,
            &form.vertical,
            &form.horizontal,
        )
    }
}

#[derive(Serialize, Deserialize)]
#[serde(rename = "Solution")]
pub(crate) struct SolutionForm {
    n: usize,
    /// The sides that the loop crosses, ascending when written.
    lines: Vec<SideId>,
}

impl From<Solution> for SolutionForm {
    fn from(solution: Solution) -> SolutionForm {
        SolutionForm {
            n: solution.n(),
            lines: solution.lines().collect(),
        }
    }
}

impl TryFrom<SolutionForm> for Solution {
    type Error = SolutionError;

    fn try_from(form: SolutionForm) -> Result<Solution, SolutionError> {
        Solution::from_ids(form.n, &form.lines)
    }
}
