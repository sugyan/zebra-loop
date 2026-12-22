//! What the techniques up to a difficulty reach, without the steps.
//!
//! The techniques are sound and monotone, so the order in which they are applied
//! does not matter (see the [module documentation](super)). The engine propagates
//! the easy ones, which are its rules `CELL`, `LOOP` and `EXACT`, and
//! `ways-through`, which is what its rule `JUNCTION` adds to them. The others are
//! applied to the whole board at once whenever the engine has come to rest.

use zebra_loop_core::{Difficulty, Puzzle};

use super::ladder::LADDER;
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
    close(&mut state, cap).is_ok() && state.to_solution().is_some()
}

/// The lowest difficulty whose techniques, together with all easier ones, solve
/// `puzzle`; `None` if the whole ladder does not solve it. This is the
/// `difficulty` of the puzzle's [`trace`](super::trace).
pub fn rating(puzzle: &Puzzle) -> Option<Difficulty> {
    let mut state = State::new(puzzle);
    for difficulty in Difficulty::ALL {
        // What the easier techniques reached is where the harder ones go on.
        close(&mut state, difficulty).ok()?;
        if state.to_solution().is_some() {
            return Some(difficulty);
        }
    }
    None
}

/// Brings `state` to where no technique up to `cap` has a step.
fn close(state: &mut State, cap: Difficulty) -> Result<(), Contradiction> {
    let rules = if cap == Difficulty::Easy {
        Rules::BASIC
    } else {
        Rules::BASIC | Rules::JUNCTION
    };
    loop {
        propagate(state, rules)?;
        if state.is_decided() {
            return Ok(());
        }
        // The cheaper techniques get to act first after every change.
        let mut progress = false;
        for rung in LADDER.iter().take_while(|rung| rung.difficulty <= cap) {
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
