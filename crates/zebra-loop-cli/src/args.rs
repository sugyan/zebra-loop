//! The arguments of the command line.

use clap::{Args, Parser, Subcommand, ValueEnum};
use zebra_loop_core::Difficulty;
use zebra_loop_generator::{GenerateError, SIZES, Terrain};

/// Zebra Loop puzzle generator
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
