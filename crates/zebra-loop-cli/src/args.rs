//! The arguments of the command line.

use std::path::PathBuf;

use clap::{Args, Parser, Subcommand, ValueEnum};
use zebra_loop_core::{Difficulty, SideId};
use zebra_loop_generator::{GenerateError, SIZES, Terrain};

/// How many nodes the exact search visits if `--limit` does not say otherwise.
pub const DEFAULT_LIMIT: u64 = 20_000;

/// Zebra Loop puzzle generator and solver
#[derive(Parser)]
#[command(name = "zebra-loop")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    /// Generate a puzzle
    Generate(GenerateArgs),
    /// Solve a puzzle
    Solve(SolveArgs),
    /// Rate a puzzle by the techniques it takes
    Rate(RateArgs),
    /// Give a hint for a puzzle with some marks on it
    Hint(HintArgs),
}

#[derive(Args)]
pub struct GenerateArgs {
    /// Board size (4-12)
    #[arg(short, value_name = "SIZE", default_value = "8", value_parser = parse_size)]
    pub n: usize,

    /// Seed of the puzzle (random if omitted)
    #[arg(long)]
    pub seed: Option<u64>,

    /// Difficulty: easy, medium, hard, expert or master (any if omitted)
    #[arg(long, value_name = "LEVEL")]
    pub difficulty: Option<Difficulty>,

    /// Black cells: auto, open, scattered-K or rocks-K for K black cells
    #[arg(long, default_value = "auto", value_parser = parse_terrain)]
    pub terrain: Terrain,

    /// How to print the puzzle
    #[arg(long, value_enum, default_value_t = BoardFormat::Art)]
    pub format: BoardFormat,

    /// Print the solution too
    #[arg(long)]
    pub solution: bool,
}

#[derive(Args)]
pub struct SolveArgs {
    /// Puzzle file (reads standard input if omitted)
    pub file: Option<PathBuf>,

    /// Solve step by step with the techniques of a person, and say why each step holds
    #[arg(long)]
    pub logic: bool,

    /// How to print the solution; `compact` is the ids of the sides that the loop crosses
    #[arg(long, value_enum, default_value_t = BoardFormat::Art)]
    pub format: BoardFormat,

    /// Nodes after which the exact search gives up (0 for no limit)
    #[arg(long, value_name = "NODES", default_value_t = DEFAULT_LIMIT)]
    pub limit: u64,
}

#[derive(Args)]
pub struct RateArgs {
    /// Puzzle file (reads standard input if omitted)
    pub file: Option<PathBuf>,

    /// How to print the rating
    #[arg(long, value_enum, default_value_t = TextFormat::Text)]
    pub format: TextFormat,
}

#[derive(Args)]
pub struct HintArgs {
    /// Puzzle file (reads standard input if omitted)
    pub file: Option<PathBuf>,

    /// Ids of the sides marked with a line, separated by commas
    #[arg(long, value_name = "SIDES", value_delimiter = ',')]
    pub lines: Vec<SideId>,

    /// Ids of the sides marked with a cross, separated by commas
    #[arg(long, value_name = "SIDES", value_delimiter = ',')]
    pub crosses: Vec<SideId>,

    /// How to print the hint
    #[arg(long, value_enum, default_value_t = TextFormat::Text)]
    pub format: TextFormat,
}

/// How a board is printed.
#[derive(Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum BoardFormat {
    /// Drawn with characters
    Art,
    /// On one line
    Compact,
    /// As a JSON value
    Json,
}

/// How an answer without a board is printed.
#[derive(Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum TextFormat {
    /// In words
    Text,
    /// As a JSON value
    Json,
}

fn parse_size(text: &str) -> Result<usize, String> {
    let n = text.parse().map_err(|_| "expected a number".to_string())?;
    if SIZES.contains(&n) {
        Ok(n)
    } else {
        Err(GenerateError::Size(n).to_string())
    }
}

/// Reads what `Terrain` displays.
fn parse_terrain(text: &str) -> Result<Terrain, String> {
    let terrain = match text.split_once('-') {
        None if text == "auto" => Some(Terrain::Auto),
        None if text == "open" => Some(Terrain::Open),
        Some(("scattered", k)) => k.parse().ok().map(Terrain::Scattered),
        Some(("rocks", k)) => k.parse().ok().map(Terrain::Rocks),
        _ => None,
    };
    terrain.ok_or_else(|| {
        "expected a terrain: `auto`, `open`, `scattered-K` or `rocks-K` with a number K".to_string()
    })
}
