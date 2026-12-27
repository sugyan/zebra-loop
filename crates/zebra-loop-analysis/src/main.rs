//! Measurements of the generator and of the logic solver of Zebra Loop.
//!
//! These commands are for the people who work on the two: they say how often a
//! difficulty comes up, which techniques carry it and how the hard steps are spread over
//! a puzzle. `report` writes the tables of `docs/logic-solver-analysis.md`.
//!
//! Every command works on the seeds 0, 1, 2 and so on, or on those it is given. The same
//! arguments print the same bytes, except for the times that `terrains`, `cost` and
//! `bands` take.

mod args;
mod batch;
mod bottlenecks;
mod cost;
mod explain;
mod makeup;
mod necessity;
mod puzzles;
mod report;
mod spread;
mod stats;
mod symmetry;
mod terrains;
mod texture;
mod variety;
mod yields;

use std::error::Error;
use std::fmt;
use std::io::{self, BufWriter, Write};
use std::process::ExitCode;

use clap::{Args, Parser, Subcommand};
use zebra_loop_core::Difficulty;
use zebra_loop_generator::{Params, SIZES, Terrain};
use zebra_loop_solver::logic::Technique;

use cost::Filter;
use puzzles::Rated;

type Result<T = (), E = Box<dyn Error>> = std::result::Result<T, E>;

#[derive(Parser)]
#[command(
    name = "zebra-loop-analysis",
    about = "Measurements of the Zebra Loop generator and logic solver"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

/// How puzzles are made, where a command makes them for a difficulty.
#[derive(Args)]
struct Making {
    /// Black cells: auto, open, scattered-K or rocks-K
    #[arg(short, long, default_value = "auto")]
    terrain: Terrain,

    /// Boards to try at most for each seed
    #[arg(short, long, default_value_t = 100, value_parser = clap::value_parser!(u32).range(1..))]
    max_attempts: u32,
}

impl Making {
    fn params(&self) -> Params {
        Params {
            terrain: self.terrain,
            max_attempts: self.max_attempts,
            band: None,
        }
    }
}

/// One puzzle, as `generate` of the generator makes it.
#[derive(Args)]
struct One {
    /// Board size (4 to 12)
    #[arg(short, long, default_value_t = 8, value_parser = size)]
    n: usize,

    /// Seed of the puzzle
    #[arg(long)]
    seed: u64,

    /// Difficulty asked for; any if omitted
    #[arg(short, long)]
    difficulty: Option<Difficulty>,

    #[command(flatten)]
    making: Making,
}

impl One {
    fn make(&self) -> Result<Rated> {
        let params = self.making.params();
        Ok(Rated::new(self.n, self.seed, self.difficulty, &params)?)
    }
}

/// Many puzzles of one size and difficulty.
#[derive(Args)]
struct Many {
    /// Board size (4 to 12)
    #[arg(short, long, value_parser = size)]
    n: usize,

    /// Difficulty asked for
    #[arg(short, long)]
    difficulty: Difficulty,

    /// Number of seeds (0..samples)
    #[arg(short, long, default_value_t = 100, value_parser = count())]
    samples: u64,

    #[command(flatten)]
    making: Making,
}

/// Several sizes with the automatic terrain and every difficulty.
#[derive(Args)]
struct Sizes {
    /// Board sizes (4 to 12), separated by commas
    #[arg(short, long, value_delimiter = ',', required = true, value_parser = size)]
    n: Vec<usize>,

    /// Number of seeds (0..seeds)
    #[arg(short, long, default_value_t = 100, value_parser = count())]
    seeds: u64,
}

#[derive(Subcommand)]
enum Command {
    /// Make puzzles without asking for a difficulty, and summarize their ratings, what is
    /// left of their clues and the steps of each technique
    BatchDifficulty {
        /// Board size (4 to 12)
        #[arg(short, long, value_parser = size)]
        n: usize,

        /// Number of seeds (0..seeds)
        #[arg(short, long, default_value_t = 100, value_parser = count())]
        seeds: u64,

        /// Black cells: auto, open, scattered-K or rocks-K
        #[arg(short, long, default_value = "auto")]
        terrain: Terrain,
    },

    /// Measure how often a difficulty is reached, and in how many attempts
    TargetYield {
        #[command(flatten)]
        many: Many,
    },

    /// Solve puzzles of a difficulty again with some techniques switched off
    ///
    /// For each puzzle: whether its trace has a step of one of them, and whether it is
    /// still solved, with a harder technique, or not at all. An easy technique that works
    /// inside the rounds of a what-if only does not count as used, but it is missing there
    /// too. Without what-if, deep-what-if also refutes what takes few rounds.
    TechniqueNecessity {
        #[command(flatten)]
        many: Many,

        /// Techniques to switch off, separated by commas, as in `area-colours,what-if`
        #[arg(long, value_delimiter = ',', required = true, value_parser = args::technique)]
        disable: Vec<Technique>,
    },

    /// Print one puzzle with every step of its trace
    Explain {
        #[command(flatten)]
        one: One,

        /// Techniques to switch off, separated by commas
        #[arg(long, value_delimiter = ',', value_parser = args::technique)]
        disable: Vec<Technique>,
    },

    /// Print the difficulty texture of one puzzle: how its hardest steps are spread
    Texture {
        #[command(flatten)]
        one: One,
    },

    /// List the textures of many puzzles, and the grindiest and smoothest of them
    TextureScan {
        #[command(flatten)]
        many: Many,

        /// How many puzzles to list at each end
        #[arg(long, default_value_t = 5)]
        top: usize,

        /// Print the tables of docs/logic-solver-analysis.md instead
        #[arg(long)]
        markdown: bool,

        /// Also list the puzzle of this seed by itself
        #[arg(long)]
        reference: Option<u64>,
    },

    /// Print the bottleneck count of some puzzles: how many rounds of their hardest
    /// techniques they take when everything that these see is done at once
    Bottleneck {
        /// Board size (4 to 12)
        #[arg(short, long, default_value_t = 8, value_parser = size)]
        n: usize,

        /// Difficulty asked for; any if omitted
        #[arg(short, long)]
        difficulty: Option<Difficulty>,

        #[command(flatten)]
        making: Making,

        /// Seeds of the puzzles
        #[arg(required = true)]
        seeds: Vec<u64>,
    },

    /// Compare terrains for one size and difficulty: open, and scattered cells and rocks
    /// up to a sixth of the board, with 20 attempts at most
    Terrains {
        /// Board size (4 to 12)
        #[arg(short, long, value_parser = size)]
        n: usize,

        /// Difficulty asked for
        #[arg(short, long)]
        difficulty: Difficulty,

        /// Number of seeds (0..seeds)
        #[arg(short, long, default_value_t = 100, value_parser = count())]
        seeds: u64,
    },

    /// Measure what calls of the generator cost
    Cost {
        #[command(flatten)]
        sizes: Sizes,
    },

    /// Measure how much the puzzles of one difficulty differ
    Spread {
        #[command(flatten)]
        sizes: Sizes,
    },

    /// Measure what the seeds of one size share: the same solution at several
    /// difficulties, and the same puzzle, turned and mirrored copies too, or the same
    /// solution from different seeds
    Variety {
        #[command(flatten)]
        sizes: Sizes,
    },

    /// Measure what it costs to keep only puzzles with some number of bottlenecks
    Bands {
        #[command(flatten)]
        sizes: Sizes,

        /// What to keep, separated by commas: `band` for the proposed band of top-tier
        /// steps, `steps` for two of them or more, `rounds` for a bottleneck count of two
        /// or more
        #[arg(short, long, value_delimiter = ',', value_enum, default_value = "band")]
        filter: Vec<Filter>,
    },

    /// Print the generated part of docs/logic-solver-analysis.md
    Report {
        /// Board sizes (4 to 12), separated by commas
        #[arg(short, long, value_delimiter = ',', default_value = "6,8,10,12", value_parser = size)]
        n: Vec<usize>,

        /// Number of seeds for each size, difficulty and terrain
        #[arg(short, long, default_value_t = 300, value_parser = count())]
        samples: u64,

        /// The same for sizes above 10
        #[arg(short, long, default_value_t = 100, value_parser = count())]
        large_samples: u64,

        /// Boards to try at most for each seed
        #[arg(short, long, default_value_t = 100, value_parser = clap::value_parser!(u32).range(1..))]
        max_attempts: u32,
    },
}

/// A board size that the generator takes.
fn size(text: &str) -> Result<usize, String> {
    let n = text.parse().map_err(|_| "not a number".to_string())?;
    if SIZES.contains(&n) {
        Ok(n)
    } else {
        Err(format!("not in {}..={}", SIZES.start(), SIZES.end()))
    }
}

/// A number of seeds, at least one.
fn count() -> clap::builder::RangedU64ValueParser {
    clap::value_parser!(u64).range(1..)
}

fn run(command: Command, out: &mut dyn Write) -> Result {
    match command {
        Command::BatchDifficulty { n, seeds, terrain } => {
            let params = Params {
                terrain,
                ..Params::default()
            };
            batch::batch_difficulty(out, n, seeds, &params)
        }
        Command::TargetYield { many } => yields::target_yield(
            out,
            many.n,
            many.difficulty,
            many.samples,
            &many.making.params(),
        ),
        Command::TechniqueNecessity { many, disable } => necessity::technique_necessity(
            out,
            many.n,
            many.difficulty,
            many.samples,
            &many.making.params(),
            &disable,
        ),
        Command::Explain { one, disable } => explain::explain(out, &one.make()?, &disable),
        Command::Texture { one } => texture::show(out, &one.make()?),
        Command::TextureScan {
            many,
            top,
            markdown,
            reference,
        } => texture::scan(
            out,
            &texture::Scan {
                n: many.n,
                difficulty: many.difficulty,
                params: many.making.params(),
                samples: many.samples,
                top,
                markdown,
                reference,
            },
        ),
        Command::Bottleneck {
            n,
            difficulty,
            making,
            seeds,
        } => {
            let params = making.params();
            let puzzles = seeds.into_iter();
            let puzzles = puzzles.map(|seed| Rated::new(n, seed, difficulty, &params));
            bottlenecks::show(out, n, &puzzles.collect::<Result<Vec<_>, _>>()?)
        }
        Command::Terrains {
            n,
            difficulty,
            seeds,
        } => terrains::terrains(out, n, difficulty, seeds),
        Command::Cost { sizes } => cost::cost(out, &sizes.n, sizes.seeds),
        Command::Spread { sizes } => spread::spread(out, &sizes.n, sizes.seeds),
        Command::Variety { sizes } => variety::variety(out, &sizes.n, sizes.seeds),
        Command::Bands { sizes, filter } => cost::bands(out, &sizes.n, sizes.seeds, &filter),
        Command::Report {
            n,
            samples,
            large_samples,
            max_attempts,
        } => report::report(
            out,
            &report::Plan {
                sizes: n,
                samples,
                large_samples,
                max_attempts,
            },
        ),
    }
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let mut out = BufWriter::new(io::stdout().lock());
    let done = run(cli.command, &mut out).and_then(|()| Ok(out.flush()?));
    match done {
        Ok(()) => ExitCode::SUCCESS,
        // Whoever read the output has seen enough.
        Err(error) if is_broken_pipe(error.as_ref()) => ExitCode::SUCCESS,
        Err(error) => {
            say(format_args!("error: {error}"));
            ExitCode::FAILURE
        }
    }
}

/// Prints a line on standard error. If that fails there is nobody left to tell, and what
/// was measured matters more: `eprintln!` would end the program, and the output of many
/// minutes would be lost.
fn say(line: fmt::Arguments<'_>) {
    let _ = writeln!(io::stderr(), "{line}");
}

fn is_broken_pipe(error: &(dyn Error + 'static)) -> bool {
    let error = error.downcast_ref::<io::Error>();
    error.is_some_and(|error| error.kind() == io::ErrorKind::BrokenPipe)
}

#[cfg(test)]
mod tests {
    use clap::CommandFactory;

    use super::*;

    #[test]
    fn the_command_line_is_consistent() {
        Cli::command().debug_assert();
    }
}
