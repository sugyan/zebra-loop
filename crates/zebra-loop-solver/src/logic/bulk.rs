//! What the techniques up to a difficulty reach, without the steps.
//!
//! The techniques are sound and monotone, so the order in which they are applied
//! does not matter (see the [module documentation](super)). The engine propagates
//! the easy ones, which are its rules `CELL`, `LOOP` and `EXACT`, and
//! `ways-through`, which is what its rule `JUNCTION` adds to them. The others are
//! applied to the whole board at once whenever the engine has come to rest.

use zebra_loop_core::{Difficulty, Puzzle};

use super::ladder::{LADDER, Rung, Technique};
use super::techniques::apply;
use crate::engine::{Contradiction, Rules, State, propagate};

/// Whether the techniques up to and including those of difficulty `cap` solve
/// `puzzle`: true exactly if [`trace`](super::trace) solves it with a difficulty
/// of at most `cap`. No steps are built, which makes this much faster than a
/// trace.
///
/// A puzzle that is solved this way has exactly one solution.
pub fn solvable(puzzle: &Puzzle, cap: Difficulty) -> bool {
    let mut state = State::new(puzzle);
    close(&mut state, up_to(cap)).is_ok() && state.to_solution().is_some()
}

/// The lowest difficulty whose techniques, together with all easier ones, solve
/// `puzzle`; `None` if the whole ladder does not solve it. This is the
/// `difficulty` of the puzzle's [`trace`](super::trace).
pub fn rating(puzzle: &Puzzle) -> Option<Difficulty> {
    let mut state = State::new(puzzle);
    for difficulty in Difficulty::ALL {
        // What the easier techniques reached is where the harder ones go on.
        close(&mut state, up_to(difficulty)).ok()?;
        if state.to_solution().is_some() {
            return Some(difficulty);
        }
    }
    None
}

/// The techniques up to and including those of difficulty `cap`.
fn up_to(cap: Difficulty) -> &'static [Rung] {
    let ladder: &'static [Rung] = &LADDER;
    &ladder[..ladder.partition_point(|rung| rung.difficulty <= cap)]
}

/// Brings `state` to where none of `rungs` has a step. They are the start of the
/// ladder, with all of the easy techniques.
pub(super) fn close(state: &mut State, rungs: &[Rung]) -> Result<(), Contradiction> {
    let mut rules = Rules::BASIC;
    if rungs
        .iter()
        .any(|rung| rung.technique == Technique::WaysThrough)
    {
        rules |= Rules::JUNCTION;
    }
    loop {
        propagate(state, rules)?;
        if state.is_decided() {
            return Ok(());
        }
        // The cheaper techniques get to act first after every change.
        let mut progress = false;
        for rung in rungs {
            if apply(rung.technique, state)? {
                progress = true;
                break;
            }
        }
        if !progress {
            return Ok(());
        }
    }
}

#[cfg(test)]
mod tests {
    use zebra_loop_core::{Board, Mark, Marks};

    use super::*;
    use crate::logic::solver::marks_of;
    use crate::logic::trace;

    /// The marks that a trace has before each technique gets its first step: entry
    /// `k` is what the first `k` techniques reach.
    fn reached_step_by_step(puzzle: &Puzzle) -> Vec<Marks> {
        let mut board = Board::new(puzzle);
        let mut reached = Vec::new();
        for step in trace(puzzle).steps {
            while reached.len() <= step.technique.position() {
                reached.push(board.marks());
            }
            for (side, mark) in step.marks {
                assert_eq!(board.get(side), Mark::Unknown);
                board.set(side, mark).unwrap();
            }
        }
        reached.resize(LADDER.len() + 1, board.marks());
        reached
    }

    /// The puzzles of the data files all have a solution.
    #[test]
    fn a_closure_has_the_marks_of_a_trace() {
        let files = [
            include_str!("../../tests/data/logic.txt"),
            include_str!("../../tests/data/areas.txt"),
        ];
        let lines = files.into_iter().flat_map(str::lines);
        let mut grew = [0; LADDER.len() + 1];
        for line in lines.filter(|line| !line.starts_with('#')) {
            let puzzle = Puzzle::from_compact(line.split(' ').next().unwrap()).unwrap();
            let expected = reached_step_by_step(&puzzle);
            for count in up_to(Difficulty::Easy).len()..=LADDER.len() {
                let mut state = State::new(&puzzle);
                let closed = close(&mut state, &LADDER[..count]);
                assert_eq!(closed, Ok(()), "{count}\n{puzzle}");
                assert_eq!(marks_of(&state), expected[count], "{count}\n{puzzle}");
                grew[count] += usize::from(expected[count] != expected[count - 1]);
            }
        }
        // Every technique after the easy ones reaches more on one of them at least.
        assert!(grew[5..].iter().all(|&count| count > 0), "{grew:?}");
    }

    #[test]
    fn every_difficulty_has_a_part_of_the_ladder() {
        let counts = Difficulty::ALL.map(|cap| up_to(cap).len());
        assert_eq!(counts, [4, 7, 8, 10, 11]);
    }
}
