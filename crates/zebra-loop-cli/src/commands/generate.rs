//! `zebra-loop generate`.

use std::hash::{BuildHasher, RandomState};
use std::io::Write;

use serde::Serialize;
use zebra_loop_core::{Difficulty, Puzzle, Solution};
use zebra_loop_generator::{GENERATOR_VERSION, Params};

use super::write_json;
use crate::args::{BoardFormat, GenerateArgs};
use crate::error::CliError;
use crate::say;

/// The serde form of the generator's `Generated`, where the solution may be left
/// out, and after it the version of the generator.
#[derive(Serialize)]
struct GeneratedForm<'a> {
    puzzle: &'a Puzzle,
    #[serde(skip_serializing_if = "Option::is_none")]
    solution: Option<&'a Solution>,
    difficulty: Difficulty,
    exact: bool,
    attempts: u32,
    version: u32,
}

pub fn generate(args: &GenerateArgs, out: &mut impl Write) -> Result<(), CliError> {
    let seed = args.seed.unwrap_or_else(|| {
        let seed = random_seed();
        say(format_args!("seed: {seed}"));
        seed
    });
    let params = Params {
        terrain: args.terrain,
        ..Params::default()
    };
    let found = zebra_loop_generator::generate(args.n, seed, args.difficulty, &params)
        .map_err(CliError::Generate)?;
    match args.difficulty {
        Some(wanted) if !found.exact => say(format_args!(
            "difficulty: {} (no {wanted} puzzle in {} attempts)",
            found.difficulty, found.attempts
        )),
        _ => say(format_args!("difficulty: {}", found.difficulty)),
    }
    match args.format {
        BoardFormat::Art => writeln!(out, "{}", found.puzzle)?,
        BoardFormat::Compact => writeln!(out, "{}", found.puzzle.to_compact())?,
        BoardFormat::Json => {
            return write_json(
                out,
                &GeneratedForm {
                    puzzle: &found.puzzle,
                    solution: args.solution.then_some(&found.solution),
                    difficulty: found.difficulty,
                    exact: found.exact,
                    attempts: found.attempts,
                    version: GENERATOR_VERSION,
                },
            );
        }
    }
    if args.solution {
        writeln!(out, "\n{}", found.solution.over(&found.puzzle))?;
    }
    Ok(())
}

/// A seed from the random keys that the standard library draws for its hash maps.
fn random_seed() -> u64 {
    RandomState::new().hash_one(0)
}
