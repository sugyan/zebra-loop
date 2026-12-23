//! Traces that have to do without some of the techniques, for the measurements of
//! `zebra-loop-analysis`. Only with the feature `analysis-hooks`.

use zebra_loop_core::{Board, Puzzle};

use super::ladder::{Technique, Toolbox};
use super::solver::trace_with;
use super::step::Trace;

/// The [`trace`](super::trace) of `puzzle` when the techniques of `disabled` are
/// switched off. With none of them it is `trace(puzzle)`.
///
/// A technique that is switched off takes no step. An easy one is not used in the
/// rounds of `what-if` and `deep-what-if` either; what is a conflict there stays the
/// same. Without `what-if`, `deep-what-if` also refutes the marks that take at most
/// [`MAX_ROUNDS`](super::MAX_ROUNDS) rounds, which it leaves to `what-if` otherwise:
/// who can go four rounds can go two. `area-colours` on the other hand goes on leaving
/// out the bands about which `line-colours` knows more than it does.
///
/// So the marks at the end are among those of `trace(puzzle)`. Switching off
/// further techniques never adds one, as long as the four easy ones are on: the
/// techniques that follow chains need `full-cell` and `two-open-sides` before them
/// to be monotone (see the [module documentation](super)).
pub fn trace_without(puzzle: &Puzzle, disabled: &[Technique]) -> Trace {
    trace_with(puzzle, &Board::new(puzzle), Toolbox::without(disabled))
}
