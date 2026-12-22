//! The side-state engine: what is known about every side of a puzzle, and the
//! rules that derive more of it.
//!
//! Every side between two cells is `Unknown`, `Line` (the loop crosses it) or
//! `Cross` (it does not), see [`Mark`](zebra_loop_core::Mark). Two layers on top
//! of the marks carry the rest:
//!
//! - **Counters.** A line count says that exactly so many sides of its grid line
//!   are `Line`. A wall needs no counter: it is a `Cross` from the start.
//! - **Point labels.** Every grid point is inside or outside the loop, the points
//!   of the outer frame are outside, and a side is `Line` exactly when its two
//!   end points have different labels.
//!
//! [`State`] holds all of that for one puzzle, [`Rules`] are the rules, and
//! [`propagate()`] applies them. [`propagate_rounds`] does the same in counted
//! rounds.
//!
//! Everything is deterministic, and independent of the order in which cells,
//! counters and sides are visited.

mod propagate;
mod rules;
mod state;

pub use propagate::{Outcome, Sweep, propagate, propagate_rounds};
pub use rules::Rules;
pub use state::{Checkpoint, Contradiction, Counter, State};
