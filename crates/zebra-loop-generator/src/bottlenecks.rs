//! How hard a puzzle is inside its difficulty.

use std::ops::RangeInclusive;

use zebra_loop_core::{Difficulty, Puzzle};
use zebra_loop_solver::logic::trace;

/// The number of steps in the [`trace`] of `puzzle` that take a technique of the
/// puzzle's own difficulty. A trace always takes the easiest technique that has a
/// step, so each of them is a place where nothing easier was left to do. `None` if
/// the ladder does not solve the puzzle.
///
/// For an easy puzzle these are all its steps.
pub fn bottlenecks(puzzle: &Puzzle) -> Option<usize> {
    let trace = trace(puzzle);
    let difficulty = trace.difficulty?;
    Some(
        trace
            .steps
            .iter()
            .filter(|step| step.technique.difficulty() == difficulty)
            .count(),
    )
}

/// A band of [`bottlenecks`] that keeps the puzzles of one size and difficulty
/// closer together, for the `band` of [`Params`](crate::Params): its upper end is
/// twice its lower one. The README has the numbers behind it.
///
/// `None` where no band is proposed: for easy puzzles, whose bottlenecks are all
/// their steps and differ little; and for boards smaller than 6×6, which rarely have
/// more than one or two.
pub fn proposed_band(n: usize, difficulty: Difficulty) -> Option<RangeInclusive<usize>> {
    match (difficulty, n) {
        (_, ..=5) => None,
        (Difficulty::Easy, _) => None,
        (Difficulty::Medium, _) => Some(2..=4),
        (Difficulty::Hard, ..=8) => Some(2..=4),
        (Difficulty::Hard, 9..=10) => Some(3..=6),
        (Difficulty::Hard, _) => Some(4..=8),
        (Difficulty::Expert | Difficulty::Master, ..=10) => Some(2..=4),
        (Difficulty::Expert | Difficulty::Master, _) => Some(3..=6),
    }
}
