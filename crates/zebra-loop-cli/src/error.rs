//! What can go wrong, and the exit code of each case.

use std::fmt;
use std::io;
use std::path::PathBuf;

use zebra_loop_core::{ArtError, CompactError, MarkError};
use zebra_loop_generator::GenerateError;
use zebra_loop_solver::exact::{NotUnique, OutOfNodes};

/// Why a command did not do what it was asked for. The exit code 2 is not among
/// these: it is that of arguments which clap refuses.
#[derive(Debug)]
pub enum CliError {
    /// The input cannot be read. Without a path it is standard input.
    Read(Option<PathBuf>, io::Error),
    /// The input is no puzzle.
    Parse(ParseError),
    /// The generator has no puzzle.
    Generate(GenerateError),
    /// The marks do not fit the puzzle.
    Mark(MarkError),
    /// The output cannot be written.
    Write(io::Error),
    /// The puzzle has no solution, or more than one.
    NotUnique(NotUnique),
    /// The exact search was given up.
    OutOfNodes(OutOfNodes),
    /// The puzzle has one solution, and the techniques do not get there.
    BeyondTechniques,
}

/// Why a text is no puzzle.
#[derive(Debug)]
pub enum ParseError {
    /// It was read as art.
    Art(ArtError),
    /// It was read as the compact form.
    Compact(CompactError),
    /// It was read as JSON.
    Json(serde_json::Error),
}

impl CliError {
    /// The exit code of the program.
    pub fn exit_code(&self) -> u8 {
        match self {
            Self::Read(..)
            | Self::Parse(_)
            | Self::Generate(_)
            | Self::Mark(_)
            | Self::Write(_) => 1,
            Self::NotUnique(NotUnique::NoSolution) => 3,
            Self::NotUnique(NotUnique::SeveralSolutions) => 4,
            Self::OutOfNodes(_) => 5,
            Self::BeyondTechniques => 6,
        }
    }
}

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Read(Some(path), error) => write!(f, "cannot read {}: {error}", path.display()),
            Self::Read(None, error) => write!(f, "cannot read standard input: {error}"),
            Self::Parse(error) => write!(f, "failed to parse puzzle: {error}"),
            Self::Generate(error) => error.fmt(f),
            Self::Mark(error) => error.fmt(f),
            Self::Write(error) => write!(f, "cannot write the output: {error}"),
            Self::NotUnique(error) => error.fmt(f),
            Self::OutOfNodes(error) => {
                write!(f, "not decided whether there is one solution: {error}")
            }
            Self::BeyondTechniques => {
                f.write_str("the puzzle has one solution, but the techniques do not reach it")
            }
        }
    }
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Art(error) => error.fmt(f),
            Self::Compact(error) => error.fmt(f),
            Self::Json(error) => error.fmt(f),
        }
    }
}

/// Reading has an error of its own, so any other I/O error is one of writing.
impl From<io::Error> for CliError {
    fn from(error: io::Error) -> CliError {
        CliError::Write(error)
    }
}

impl From<ParseError> for CliError {
    fn from(error: ParseError) -> CliError {
        CliError::Parse(error)
    }
}
