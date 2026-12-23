//! The `zebra-loop` command: generates, solves and rates puzzles, and gives hints.

mod args;
mod commands;
mod error;
mod input;
mod picture;

use std::io::{self, BufWriter, ErrorKind, Write};
use std::process::ExitCode;

use clap::Parser;

use args::{Cli, Command};
use error::CliError;

fn main() -> ExitCode {
    let cli = Cli::parse();
    let mut out = BufWriter::new(io::stdout().lock());
    let result = match &cli.command {
        Command::Generate(args) => commands::generate(args, &mut out),
        Command::Solve(args) => commands::solve(args, &mut out),
        Command::Rate(args) => commands::rate(args, &mut out),
        Command::Hint(args) => commands::hint(args, &mut out),
    };
    // What was printed before an error comes before its message.
    let flushed = out.flush().map_err(CliError::Write);
    match result.and(flushed) {
        Ok(()) => ExitCode::SUCCESS,
        // The reader has seen enough, as `head` has after some lines.
        Err(CliError::Write(error)) if error.kind() == ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::from(error.exit_code())
        }
    }
}
