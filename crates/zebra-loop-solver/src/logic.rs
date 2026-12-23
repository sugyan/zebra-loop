//! The logic solver: solves a puzzle the way a person does, step by step, with
//! named techniques and the reason of every step.
//!
//! - [`trace`] and [`next_step`] give the steps. [`all_steps`] lists everything
//!   that one technique sees on a board.
//! - [`solvable`] answers "do the techniques up to this difficulty solve the
//!   puzzle?" without building steps, for a generator that asks it again and
//!   again.
//! - [`rating`] is the lowest difficulty that solves a puzzle.
//! - [`hint()`] is what to tell a player who is stuck.
//! - [`describe()`] says a step in plain English.
//!
//! # Model
//!
//! What the solver knows is the puzzle and the mark of every side, nothing else.
//! A technique is a function of the two that returns new marks. Every technique
//! is
//!
//! - *sound*: a mark it derives holds in every solution that agrees with the
//!   marks. If there is no such solution a technique may derive anything, and it
//!   reports a [`Contradiction`] where it notices;
//! - *monotone*: with more marks or more clues it derives everything it derived
//!   before, or finds it marked already. For `no-early-loop` and `ways-through`,
//!   which follow chains of lines, this holds together with the techniques above
//!   them on the ladder: a line that makes a chain longer leaves its old end cell
//!   with two lines, and `full-cell` and `two-open-sides` then say what the chain
//!   said before.
//!   `area-colours` leaves out a band of rows or columns once every grid line
//!   around it has a count, and `line-colours` says it instead. And a mark that
//!   `deep-what-if` refutes can become one that `what-if` refutes.
//!
//! So the marks that the techniques up to a difficulty reach do not depend on
//! the order in which they are applied. "The techniques up to `medium` solve this
//! puzzle" is well defined, and [`solvable`] can take shortcuts that [`trace`]
//! cannot.
//!
//! # The ladder
//!
//! [`LADDER`] is the one table that holds the techniques in order, with their ids
//! and difficulties. A trace always takes the first technique of the ladder that
//! has a step, and of its steps the one at the smallest place:
//!
//! | technique | places, smallest first |
//! |---|---|
//! | `full-cell`, `two-open-sides`, `ways-through` | cells, ascending |
//! | `no-early-loop` | sides, ascending |
//! | `line-count` | counted grid lines, in the order of [`Grid::lines`](zebra_loop_core::Grid::lines) |
//! | `row-count` | rows from the top, then columns from the left |
//! | `two-ways-in` | pairs of sides, by the lower one, then the higher one |
//! | `line-colours` | counted grid lines as for `line-count`, dark before light |
//! | `area-colours` | areas by their number of open cells; then rectangles by top row, left column, bottom row and right column; then cuts by their sides |
//! | `what-if`, `deep-what-if` | marks on open sides by the number of rounds that refute them, then by side, a line before a cross |
//!
//! What each technique derives is documented at the variants of [`Technique`],
//! and what a step tells about it at those of [`Reason`].

#[cfg(feature = "analysis-hooks")]
pub mod analysis_hooks;
#[cfg(feature = "analysis-hooks")]
pub mod bottleneck;
mod bulk;
mod cuts;
mod describe;
mod hint;
mod ladder;
#[cfg(feature = "serde")]
mod serde_forms;
mod solver;
mod step;
mod techniques;

pub use crate::engine::Contradiction;
pub use bulk::{rating, solvable};
pub use describe::describe;
pub use hint::{Hint, HintError, hint};
pub use ladder::{LADDER, Rung, Technique};
pub use solver::{all_steps, next_step, trace, trace_from};
pub use step::{
    Area, Boundary, Case, Colour, Conflict, Consequence, Crossings, Half, Outcome, Reason, Step,
    TechniqueCount, Trace,
};
pub use techniques::{MAX_DEEP_ROUNDS, MAX_ROUNDS};
