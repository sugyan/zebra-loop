#![doc = include_str!("../README.md")]

mod art;
mod board;
mod compact;
mod difficulty;
mod grid;
mod ids;
mod puzzle;
mod rng;
#[cfg(feature = "serde")]
mod serde_forms;
mod solution;

pub use art::{ArtError, Expected};
pub use board::{Board, Mark, MarkError, Marks};
pub use compact::{CompactError, CompactField};
pub use difficulty::{Difficulty, DifficultyError};
pub use grid::{CellId, Dir, Grid, Line, MAX_N, PointId, SideId, SizeError};
pub use puzzle::{Puzzle, PuzzleError};
pub use rng::{Rng64, sub_seed};
pub use solution::{Solution, SolutionError};
