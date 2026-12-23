//! Why there is no puzzle.

use std::fmt;

use crate::generate::SIZES;
use crate::terrain::Terrain;

/// Why [`generate`](crate::generate()) has no puzzle to return.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GenerateError {
    /// The board size is not in [`SIZES`].
    Size(usize),
    /// `max_attempts` is 0.
    NoAttempts,
    /// No board of size `n` with so many black cells has a loop: their number is
    /// not even on a board of even size or not odd on one of odd size, or fewer
    /// than four cells stay open.
    BlackCells {
        /// The board size.
        n: usize,
        /// The number of black cells asked for.
        black: usize,
    },
    /// None of the sets of black cells that were drawn for the first board leaves a loop
    /// possible: the board is too crowded for this terrain. It can take long to find that
    /// out, half a minute on a 12×12 board with 34 scattered cells. If a later attempt
    /// finds no board, this is no error: the call returns the best puzzle of those before.
    NoLoop {
        /// The board size.
        n: usize,
        /// The terrain, never [`Terrain::Auto`].
        terrain: Terrain,
    },
}

impl fmt::Display for GenerateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Size(n) => write!(
                f,
                "board size {n} is not in {}..={}",
                SIZES.start(),
                SIZES.end()
            ),
            Self::NoAttempts => write!(f, "at least one attempt is needed"),
            Self::BlackCells { n, black } => {
                let parity = if n % 2 == 0 { "even" } else { "odd" };
                write!(
                    f,
                    "a board of size {n} cannot have {black} black cells: \
                     it takes an {parity} number up to {}",
                    n * n - 4
                )
            }
            Self::NoLoop { n, terrain } => write!(
                f,
                "no board of size {n} with the terrain {terrain} and a loop was found"
            ),
        }
    }
}

impl std::error::Error for GenerateError {}
