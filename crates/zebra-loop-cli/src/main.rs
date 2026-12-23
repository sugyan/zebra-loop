//! The `zebra-loop` command: generates, solves and rates puzzles, and gives hints.

mod args;
mod commands;
mod error;
mod input;
mod picture;

use std::fmt;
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
    let result = match (result, out.flush()) {
        (result, Ok(())) => result,
        // The outcome of a puzzle can be an error too. It stands if the reader has gone, but
        // who gets no output for another reason has to know.
        (Err(outcome), Err(error)) if error.kind() == ErrorKind::BrokenPipe => Err(outcome),
        (_, Err(error)) => Err(CliError::Write(error)),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        // The reader has seen enough, as `head` has after some lines.
        Err(CliError::Write(error)) if error.kind() == ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(error) => {
            say(format_args!("error: {error}"));
            ExitCode::from(error.exit_code())
        }
    }
}

/// Prints a line on standard error. If that fails there is nobody left to tell, and
/// the output and the exit code matter more: `eprintln!` would end the program.
fn say(line: fmt::Arguments<'_>) {
    let _ = writeln!(io::stderr(), "{line}");
}
