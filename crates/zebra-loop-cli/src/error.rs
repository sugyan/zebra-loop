//! What can go wrong, and the exit code of each case.

use std::fmt;
use std::io;

use zebra_loop_generator::GenerateError;

/// Why a command did not do what it was asked for. The exit code 2 is not among
/// these: it is that of arguments which clap refuses.
#[derive(Debug)]
pub enum CliError {
    /// The generator has no puzzle.
    Generate(GenerateError),
    /// The output cannot be written.
    Write(io::Error),
}

impl CliError {
    /// The exit code of the program.
    pub fn exit_code(&self) -> u8 {
        match self {
            Self::Generate(_) | Self::Write(_) => 1,
        }
    }
}

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Generate(error) => error.fmt(f),
            Self::Write(error) => write!(f, "cannot write the output: {error}"),
        }
    }
}

impl From<io::Error> for CliError {
    fn from(error: io::Error) -> CliError {
        CliError::Write(error)
    }
}
