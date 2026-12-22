//! Shared types of Zebra Loop: the ids of a board, puzzles and solutions.

mod grid;
mod rng;

pub use grid::{CellId, Dir, Grid, Line, MAX_N, PointId, SideId};
pub use rng::{Rng64, sub_seed};
