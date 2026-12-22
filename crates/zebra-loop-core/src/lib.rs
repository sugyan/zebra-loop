//! Shared types of Zebra Loop: the ids of a board, puzzles and solutions.

mod grid;
mod ids;
mod puzzle;
mod rng;
mod solution;

pub use grid::{CellId, Dir, Grid, Line, MAX_N, PointId, SideId};
pub use puzzle::{Puzzle, PuzzleError};
pub use rng::{Rng64, sub_seed};
pub use solution::{Solution, SolutionError};
