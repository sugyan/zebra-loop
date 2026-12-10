//! Side-state engine: propagation, generic solution search, technique-agnostic tiers.
//!
//! The engine works on puzzles built from every [`lab_core::Clue`] kind. A
//! solution is a [`lab_core::Loop`] that satisfies every clue;
//! [`lab_core::Loop::satisfies_all`] is the reference the engine agrees with.
//!
//! # Two layers
//!
//! Every side between two cells is [`Mark::Unknown`], [`Mark::Line`] (the loop
//! crosses it) or [`Mark::Cross`] (it does not). All clue kinds are carried by
//! two layers on top of the marks:
//!
//! - **Exact counters.** [`lab_core::Clue::exact`] turns walls, posts, counts,
//!   line counts, lakes (two counters) and the must-cross part of arrows into
//!   "exactly `n` of these sides are `Line`".
//! - **Point labels.** Every grid point is inside or outside the loop, the
//!   points of the outer frame are outside, and a side is `Line` exactly when
//!   its two end points have different labels. The loop is read clockwise, so
//!   the direction of a crossing follows from which end point is inside; that
//!   is how the direction requirements of [`lab_core::Clue::directed`] (one-way
//!   sides, arrows) are expressed.
//!
//! # Parts
//!
//! - [`State`]: marks with a trail (checkpoint and rollback), per-cell
//!   tallies, path ends, counter tallies, point labels as a parity union-find
//!   with an anchored frame class, and the direction requirements.
//! - [`Rules`] and [`propagate`]: ten independently switchable sound rules,
//!   nine of them in the presets [`Rules::BASIC`], [`Rules::FLOW`] and
//!   [`Rules::ALL`]. [`propagate_rounds`] exposes the synchronous rounds that
//!   depth measurements are based on.
//! - [`solve`], [`is_unique`], [`solve_random`]: exact depth-first search.
//! - [`agnostic`]: difficulty tiers by the depth of the what-ifs a puzzle
//!   needs, [`agnostic::trace`] and the fast [`agnostic::solvable_within`].
//!
//! Everything is deterministic: no hash maps, no randomness except through an
//! explicit [`lab_core::Rng64`], and no result that depends on the width of
//! `usize`.

pub mod agnostic;
mod propagate;
mod rules;
mod solve;
mod state;

pub use propagate::{Outcome, Sweep, propagate, propagate_rounds};
pub use rules::Rules;
pub use solve::{PATIENCE, Solutions, is_unique, solve, solve_random};
pub use state::{Checkpoint, Contradiction, Counter, Mark, Requirement, State};

/// Compiles the example of the README as a doctest.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeExample;
