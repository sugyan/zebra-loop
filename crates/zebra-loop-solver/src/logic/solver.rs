//! The solver that goes step by step.

use zebra_loop_core::{Board, Mark, Marks, Puzzle};

use super::ladder::{LADDER, Technique, Toolbox};
use super::step::{Outcome, Step, Trace};
use super::techniques::steps_of;
use crate::engine::{Contradiction, State};

/// Solves `puzzle` step by step, starting from the givens.
///
/// The trace repeats: take the first technique of the [`LADDER`] that has a step,
/// and of its steps the one at the smallest place (see the
/// [module documentation](super)); set its marks. It ends when every side is
/// marked, when no technique has a step, or when a technique finds that the
/// puzzle has no solution.
pub fn trace(puzzle: &Puzzle) -> Trace {
    trace_from(puzzle, &Board::new(puzzle))
}

/// Like [`trace`], but starting from the marks of `board`, which may be wrong.
///
/// # Panics
/// If `board` is not a board of `puzzle`: its size or its givens differ.
pub fn trace_from(puzzle: &Puzzle, board: &Board) -> Trace {
    trace_with(puzzle, board, Toolbox::ALL)
}

/// [`trace_from`] with the techniques of `toolbox`.
pub(super) fn trace_with(puzzle: &Puzzle, board: &Board, toolbox: Toolbox) -> Trace {
    // The state is never propagated. It keeps the tallies and the chains that
    // the techniques read.
    let mut state = State::with_board(puzzle, board);
    let mut steps = Vec::new();
    let outcome = loop {
        match first_step(&state, toolbox) {
            Err(Contradiction) => break Outcome::Contradiction,
            Ok(Some(step)) => {
                for &(side, mark) in &step.marks {
                    state.set(side, mark);
                }
                steps.push(step);
            }
            Ok(None) if !state.is_decided() => break Outcome::Stuck,
            Ok(None) if state.to_solution().is_some() => break Outcome::Solved,
            Ok(None) => break Outcome::Contradiction,
        }
    };
    Trace::new(steps, outcome, marks_of(&state))
}

/// The next step from the marks of `board`: the one that [`trace_from`] would
/// take first. `None` if no technique has a step, which is also the answer for a
/// solved board.
///
/// The marks may be wrong. Where a technique notices that no solution agrees with
/// them, before it or one above it on the ladder has a step, the answer is a
/// [`Contradiction`]. A step from a board with a wrong mark can be wrong as well.
///
/// # Panics
/// If `board` is not a board of `puzzle`: its size or its givens differ.
pub fn next_step(puzzle: &Puzzle, board: &Board) -> Result<Option<Step>, Contradiction> {
    first_step(&State::with_board(puzzle, board), Toolbox::ALL)
}

/// Every step that `technique` has on `board`, in the canonical order of its
/// places. A trace that comes to the technique takes the first one. Two steps can
/// prove the same mark.
///
/// A [`Contradiction`] if the technique notices at any place that no solution
/// agrees with the marks.
///
/// # Panics
/// If `board` is not a board of `puzzle`: its size or its givens differ.
pub fn all_steps(
    puzzle: &Puzzle,
    board: &Board,
    technique: Technique,
) -> Result<Vec<Step>, Contradiction> {
    let state = State::with_board(puzzle, board);
    let places = steps_of(technique, &state, Toolbox::ALL);
    places.filter_map(Result::transpose).collect()
}

/// The first step of the first technique of `toolbox` that has one.
fn first_step(state: &State, toolbox: Toolbox) -> Result<Option<Step>, Contradiction> {
    for rung in LADDER.iter().filter(|rung| toolbox.has(rung.technique)) {
        for step in steps_of(rung.technique, state, toolbox) {
            if let Some(step) = step? {
                return Ok(Some(step));
            }
        }
    }
    Ok(None)
}

/// The marks of a state without the givens.
pub(super) fn marks_of(state: &State) -> Marks {
    let puzzle = state.puzzle();
    let with = |wanted: Mark| {
        (0..state.grid().n_sides())
            .filter(|&side| state.mark(side) == wanted && puzzle.side_is_open(side))
            .collect()
    };
    Marks {
        lines: with(Mark::Line),
        crosses: with(Mark::Cross),
    }
}
