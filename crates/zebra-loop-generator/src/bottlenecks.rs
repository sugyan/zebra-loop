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
///
/// This is the number that the `band` of [`Params`](crate::Params) is about. It is not
/// that of `BottleneckProfile::bottlenecks` in the crate `zebra-loop-solver`, which is
/// there with the feature `analysis-hooks`: that one counts rounds, in each of which all
/// steps that are there at the same time are taken at once. So it is never more than
/// this one, and often less: four such steps, all of them there at once, are one round.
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
/// twice its lower one. It is about the steps that [`bottlenecks`] counts, not about the
/// solver's rounds. The README has the numbers behind it.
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
