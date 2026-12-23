//! What JavaScript can ask, in plain Rust.
//!
//! The functions take and return values of the library crates and the results
//! defined here. [`from_json`] and [`to_json`] are the way between a value and its
//! text. The exported functions of the crate put the three together. Before that they
//! check what only they see: that a number of JavaScript is a board size as it stands, and
//! that a difficulty and the JSON texts are strings.

use std::fmt;

use serde::Serialize;
use serde::de::DeserializeOwned;
use zebra_loop_core::{Board, Difficulty, DifficultyError, MarkError, Marks, Puzzle, Solution};
use zebra_loop_generator::{GENERATOR_VERSION, GenerateError, Params, generate};
use zebra_loop_solver::exact::{NotUnique, OutOfNodes, unique_solution_within};
use zebra_loop_solver::logic::{Hint, HintError, hint, rating};

/// The number of nodes after which [`solve_puzzle`] gives up.
///
/// It bounds the work, so that a puzzle has the same answer everywhere, and with it the
/// time, though loosely: the slowest boards that were found take about a second in
/// WebAssembly at size 10 and some seconds at size 16. And it leaves room for the
/// puzzles that people play: of 12 500 generated ones none took more than 1515 nodes.
/// The README of the crate has the measurements.
pub const MAX_NODES: u64 = 5_000;

/// A puzzle with its solution, the answer of [`generate_puzzle`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct GenerateResult {
    /// The puzzle.
    pub puzzle: Puzzle,
    /// Its only solution.
    pub solution: Solution,
    /// The lowest difficulty whose techniques solve the puzzle.
    pub difficulty: Difficulty,
    /// Whether that is the difficulty that was asked for. Always true when none
    /// was asked for.
    pub exact: bool,
    /// How many boards were tried.
    pub attempts: u32,
    /// The [`GENERATOR_VERSION`]: the same arguments give the same puzzle for as
    /// long as it stays the same.
    pub version: u32,
}

/// How many solutions a puzzle has, the answer of [`solve_puzzle`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "status", rename_all = "kebab-case")]
pub enum SolveResult {
    /// Exactly one.
    Unique {
        /// The solution.
        solution: Solution,
    },
    /// None.
    None,
    /// More than one.
    Several,
    /// The search was given up after [`MAX_NODES`] nodes.
    Unknown,
}

/// How difficult a puzzle is, the answer of [`rate_puzzle`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct RateResult {
    /// The lowest difficulty whose techniques solve the puzzle, `None` if those of
    /// the whole ladder do not.
    pub difficulty: Option<Difficulty>,
}

/// Makes a puzzle of size `n` from a seed, with the default parameters of the
/// generator. `difficulty` is the name of a [`Difficulty`]; without one a puzzle of
/// any difficulty will do.
pub fn generate_puzzle(
    n: usize,
    seed: u64,
    difficulty: Option<&str>,
) -> Result<GenerateResult, ApiError> {
    let difficulty = difficulty
        .map(|name| {
            name.parse()
                .map_err(|error| ApiError::Difficulty(name.to_owned(), error))
        })
        .transpose()?;
    let found = generate(n, seed, difficulty, &Params::default()).map_err(ApiError::Generate)?;
    Ok(GenerateResult {
        puzzle: found.puzzle,
        solution: found.solution,
        difficulty: found.difficulty,
        exact: found.exact,
        attempts: found.attempts,
        version: GENERATOR_VERSION,
    })
}

/// What helps a player who has the marks of `board` on `puzzle`, see
/// [`hint`](zebra_loop_solver::logic::hint()).
pub fn next_hint(puzzle: &Puzzle, solution: &Solution, board: &Marks) -> Result<Hint, ApiError> {
    let board = Board::from_marks(puzzle, board).map_err(ApiError::Board)?;
    hint(puzzle, solution, &board).map_err(ApiError::Hint)
}

/// The solution of a puzzle that comes without one, or whether it has none or
/// several. The search is given up after [`MAX_NODES`] nodes.
pub fn solve_puzzle(puzzle: &Puzzle) -> SolveResult {
    match unique_solution_within(puzzle, MAX_NODES) {
        Ok(Ok(solution)) => SolveResult::Unique { solution },
        Ok(Err(NotUnique::NoSolution)) => SolveResult::None,
        Ok(Err(NotUnique::SeveralSolutions)) => SolveResult::Several,
        Err(OutOfNodes(_)) => SolveResult::Unknown,
    }
}

/// The difficulty of a puzzle.
pub fn rate_puzzle(puzzle: &Puzzle) -> RateResult {
    RateResult {
        difficulty: rating(puzzle),
    }
}

/// The version of the generator, which goes up whenever a seed would give another
/// puzzle.
pub fn generator_version() -> u32 {
    GENERATOR_VERSION
}

/// Reads a structured argument from its JSON text.
pub fn from_json<T: DeserializeOwned>(argument: Argument, text: &str) -> Result<T, ApiError> {
    serde_json::from_str(text).map_err(|error| ApiError::Json(argument, error))
}

/// The JSON text of a result, without white space.
pub fn to_json<T: Serialize>(result: &T) -> String {
    serde_json::to_string(result).expect("the results have no map and nothing else that can fail")
}

/// An argument that travels as JSON text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Argument {
    /// A [`Puzzle`].
    Puzzle,
    /// A [`Solution`].
    Solution,
    /// The [`Marks`] of a board.
    Board,
}

impl fmt::Display for Argument {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Puzzle => "puzzle",
            Self::Solution => "solution",
            Self::Board => "board",
        })
    }
}

/// Why a question has no answer.
#[derive(Debug)]
pub enum ApiError {
    /// The generator does not make such a puzzle: its boards have other sizes.
    Generate(GenerateError),
    /// This text is not the name of a difficulty.
    Difficulty(String, DifficultyError),
    /// The text of an argument is not JSON, or not that of a value of its kind.
    Json(Argument, serde_json::Error),
    /// The marks cannot stand on a board of the puzzle.
    Board(MarkError),
    /// The solver gives no hint: the solution is not that of the puzzle.
    Hint(HintError),
}

impl fmt::Display for ApiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Generate(error) => write!(f, "no puzzle: {error}"),
            Self::Difficulty(name, error) => write!(f, "unknown difficulty {name:?}: {error}"),
            Self::Json(argument, error) => write!(f, "wrong {argument}: {error}"),
            Self::Board(error) => write!(f, "wrong board: {error}"),
            Self::Hint(error) => write!(f, "no hint: {error}"),
        }
    }
}

impl std::error::Error for ApiError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(match self {
            Self::Generate(error) => error,
            Self::Difficulty(_, error) => error,
            Self::Json(_, error) => error,
            Self::Board(error) => error,
            Self::Hint(error) => error,
        })
    }
}
