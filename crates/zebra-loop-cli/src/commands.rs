//! What the commands do. Each one writes its answer to `out`; notes about it go to
//! standard error.

mod generate;
mod hint;
mod rate;
mod solve;

use std::io::{self, Write};

use serde::Serialize;
use zebra_loop_core::{Marks, Puzzle, Solution};
use zebra_loop_solver::exact::{NotUnique, unique_solution_within};
use zebra_loop_solver::logic::{Outcome, Step, Trace, describe};

use crate::error::CliError;

pub use generate::generate;
pub use hint::hint;
pub use rate::rate;
pub use solve::solve;

/// The solution of `puzzle`, if the exact search finds within `limit` nodes that
/// there is one and no other. 0 is no limit.
fn only_solution(puzzle: &Puzzle, limit: u64) -> Result<Solution, CliError> {
    let max_nodes = if limit == 0 { u64::MAX } else { limit };
    unique_solution_within(puzzle, max_nodes)
        .map_err(CliError::OutOfNodes)?
        .map_err(CliError::NotUnique)
}

/// An error if the trace did not solve the puzzle. The exact search tells whether
/// that is because the puzzle does not have exactly one solution.
fn check_outcome(puzzle: &Puzzle, trace: &Trace, limit: u64) -> Result<(), CliError> {
    match trace.outcome {
        Outcome::Solved => Ok(()),
        Outcome::Contradiction => Err(CliError::NotUnique(NotUnique::NoSolution)),
        Outcome::Stuck => {
            only_solution(puzzle, limit)?;
            Err(CliError::BeyondTechniques)
        }
    }
}

/// The technique of a step and why it holds.
fn sentence(step: &Step, puzzle: &Puzzle) -> String {
    format!("[{}] {}", step.technique, describe(step, puzzle))
}

/// How a trace ended: the difficulty, or that there is none.
fn difficulty_line(trace: &Trace) -> String {
    let steps = trace.steps.len();
    let s = if steps == 1 { "" } else { "s" };
    match (trace.difficulty, trace.outcome) {
        (Some(difficulty), _) => format!("difficulty: {difficulty} ({steps} step{s})"),
        (None, Outcome::Contradiction) => {
            format!("not solvable by the techniques (contradiction after {steps} step{s})")
        }
        (None, _) => format!("not solvable by the techniques (stuck after {steps} step{s})"),
    }
}

/// Marks as the options of `hint` that put them on the board.
fn as_options(marks: &Marks) -> String {
    let options = [("--lines", &marks.lines), ("--crosses", &marks.crosses)];
    let given = options.iter().filter(|(_, sides)| !sides.is_empty());
    let texts: Vec<String> = given
        .map(|(option, sides)| format!("{option} {}", list(sides.iter())))
        .collect();
    texts.join(" ")
}

/// Side ids separated by commas, as `--lines` and `--crosses` take them.
fn list(sides: impl Iterator<Item = impl ToString>) -> String {
    let ids: Vec<String> = sides.map(|side| side.to_string()).collect();
    ids.join(",")
}

fn write_json(out: &mut impl Write, value: &impl Serialize) -> Result<(), CliError> {
    serde_json::to_writer(&mut *out, value).map_err(io::Error::from)?;
    writeln!(out)?;
    Ok(())
}
