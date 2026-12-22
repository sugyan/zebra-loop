//! What to tell a player who is stuck.

use std::fmt;

use zebra_loop_core::{Board, Mark, Puzzle, SideId, Solution};

use super::solver::next_step;
use super::step::Step;

/// The answer to a player who asks for help, see [`hint`].
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize),
    serde(tag = "kind", rename_all = "kebab-case")
)]
pub enum Hint {
    /// The lines on the board are the solution.
    Solved,
    /// Some marks are wrong.
    Mistakes {
        /// The sides with a wrong mark, ascending: a line where the loop does not
        /// cross, or a cross where it does.
        sides: Vec<SideId>,
    },
    /// The next step from the marks on the board.
    Step(Step),
    /// No technique has a step from here, so this is a piece of the solution.
    Reveal {
        /// The lowest side on which a line is missing.
        side: SideId,
        /// Its mark: a line.
        #[cfg_attr(feature = "serde", serde(serialize_with = "super::serde_forms::mark"))]
        mark: Mark,
    },
}

/// Why there is no hint: what was handed in does not belong together.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HintError {
    /// The solution does not solve the puzzle.
    NotTheSolution,
    /// The board is not one of the puzzle: its size or its givens differ.
    NotTheBoard,
}

impl fmt::Display for HintError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NotTheSolution => "the solution does not solve the puzzle",
            Self::NotTheBoard => "the board belongs to another puzzle",
        })
    }
}

impl std::error::Error for HintError {}

/// What helps a player who has the marks of `board` on `puzzle`: that the loop is
/// complete; or else which marks are wrong; or else the next step of
/// [`next_step`]; or else a line of the solution.
///
/// `solution` is what the marks are held against. Nothing is searched for, so a
/// hint takes no longer than a step. If the puzzle has several solutions, the
/// hints lead to this one.
pub fn hint(puzzle: &Puzzle, solution: &Solution, board: &Board) -> Result<Hint, HintError> {
    if !solution.satisfies(puzzle) {
        return Err(HintError::NotTheSolution);
    }
    let sides = 0..puzzle.grid().n_sides();
    if board.grid() != puzzle.grid()
        || sides
            .clone()
            .any(|side| board.is_given(side) == puzzle.side_is_open(side))
    {
        return Err(HintError::NotTheBoard);
    }
    if board.is_solved_by(solution) {
        return Ok(Hint::Solved);
    }
    let is_wrong = |&side: &SideId| match board.get(side) {
        Mark::Unknown => false,
        Mark::Line => !solution.has_line(side),
        Mark::Cross => solution.has_line(side),
    };
    let wrong: Vec<SideId> = sides.filter(is_wrong).collect();
    if !wrong.is_empty() {
        return Ok(Hint::Mistakes { sides: wrong });
    }
    // The solution agrees with the marks, so there is no contradiction.
    if let Ok(Some(step)) = next_step(puzzle, board) {
        return Ok(Hint::Step(step));
    }
    let missing = solution
        .lines()
        .find(|&side| board.get(side) != Mark::Line)
        .expect("a board with every line of the solution and no other is solved");
    Ok(Hint::Reveal {
        side: missing,
        mark: Mark::Line,
    })
}
