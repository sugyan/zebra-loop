#![doc = include_str!("../README.md")]

pub mod api;

use wasm_bindgen::JsError;
use wasm_bindgen::prelude::wasm_bindgen;

use api::{Argument, from_json, to_json};

/// Makes a puzzle of size `n` (4 to 12) from a seed.
///
/// `difficulty` is `"easy"`, `"medium"`, `"hard"`, `"expert"` or `"master"`; without
/// one a puzzle of any difficulty will do. Returns the JSON text of
/// `{ puzzle, solution, difficulty, exact, attempts, version }`.
#[wasm_bindgen]
pub fn generate_puzzle(n: usize, seed: u64, difficulty: Option<String>) -> Result<String, JsError> {
    Ok(to_json(&api::generate_puzzle(
        n,
        seed,
        difficulty.as_deref(),
    )?))
}

/// What helps a player who has marked `board`. Takes the JSON texts of a puzzle,
/// its solution and the marks; returns that of a hint, `{ kind, ... }`.
#[wasm_bindgen]
pub fn next_hint(puzzle: &str, solution: &str, board: &str) -> Result<String, JsError> {
    let puzzle = from_json(Argument::Puzzle, puzzle)?;
    let solution = from_json(Argument::Solution, solution)?;
    let board = from_json(Argument::Board, board)?;
    Ok(to_json(&api::next_hint(&puzzle, &solution, &board)?))
}

/// Looks for the solution of a puzzle. Takes the JSON text of a puzzle; returns
/// that of `{ status: "unique", solution }`, or of `{ status }` with `"none"`,
/// `"several"`, or `"unknown"` if the search would take too long.
#[wasm_bindgen]
pub fn solve_puzzle(puzzle: &str) -> Result<String, JsError> {
    let puzzle = from_json(Argument::Puzzle, puzzle)?;
    Ok(to_json(&api::solve_puzzle(&puzzle)))
}

/// Rates a puzzle. Takes the JSON text of a puzzle; returns that of
/// `{ difficulty }`, which is `null` if the techniques do not solve it.
#[wasm_bindgen]
pub fn rate_puzzle(puzzle: &str) -> Result<String, JsError> {
    let puzzle = from_json(Argument::Puzzle, puzzle)?;
    Ok(to_json(&api::rate_puzzle(&puzzle)))
}

/// The version of the generator as JSON text, a number. A seed gives the same
/// puzzle for as long as it stays the same.
#[wasm_bindgen]
pub fn generator_version() -> String {
    to_json(&api::generator_version())
}
