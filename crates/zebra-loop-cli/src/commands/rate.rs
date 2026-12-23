//! `zebra-loop rate`.

use std::io::Write;

use serde::Serialize;
use zebra_loop_core::Difficulty;
use zebra_loop_solver::logic::{TechniqueCount, trace};

use super::{check_outcome, difficulty_line, write_json};
use crate::args::{DEFAULT_LIMIT, RateArgs, TextFormat};
use crate::error::CliError;
use crate::input::read_puzzle;

/// What `rate` prints as JSON: two fields of the solver's `Trace`.
#[derive(Serialize)]
struct RatingForm<'a> {
    difficulty: Option<Difficulty>,
    counts: &'a [TechniqueCount],
}

pub fn rate(args: &RateArgs, out: &mut impl Write) -> Result<(), CliError> {
    let puzzle = read_puzzle(args.file.as_deref())?;
    let trace = trace(&puzzle);
    match args.format {
        TextFormat::Json => write_json(
            out,
            &RatingForm {
                difficulty: trace.difficulty,
                counts: &trace.counts,
            },
        )?,
        TextFormat::Text => {
            writeln!(out, "{}\n", difficulty_line(&trace))?;
            writeln!(out, "{:<16}{:<12}{:>5}", "technique", "difficulty", "steps")?;
            for &TechniqueCount { technique, steps } in &trace.counts {
                let difficulty = technique.difficulty();
                writeln!(out, "{technique:<16}{difficulty:<12}{steps:>5}")?;
            }
        }
    }
    check_outcome(&puzzle, &trace, DEFAULT_LIMIT)
}
