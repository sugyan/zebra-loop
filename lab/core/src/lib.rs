//! Shared vocabulary of the rule lab.
//!
//! See `lab/README.md` for the id conventions (cells, sides, points) and for what
//! "crossed", "inside" and "forward" mean.

mod clue;
mod grid;
mod rng;
mod solved;

pub use clue::{Clue, Directed, Exact, Puzzle, lake_sides};
pub use grid::{CellId, Dir, Grid, MAX_N, PointId, SideId};
pub use rng::{Rng64, splitmix64, sub_seed};
pub use solved::Loop;
