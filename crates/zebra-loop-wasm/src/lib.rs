#![doc = include_str!("../README.md")]

pub mod api;

use serde::de::DeserializeOwned;
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::{JsError, JsValue};
use zebra_loop_generator::SIZES;

use api::{Argument, from_json, to_json};

// The arguments come as they are and are checked here. For a parameter of the type
// `&str` the glue code would take the length of whatever it gets and read memory out of
// bounds, and for a `usize` it would cut a number down to 32 bits.

/// Makes a puzzle of size `n` (4 to 12) from a seed.
///
/// `difficulty` is `"easy"`, `"medium"`, `"hard"`, `"expert"` or `"master"`; without
/// one a puzzle of any difficulty will do. Returns the JSON text of
/// `{ puzzle, solution, difficulty, exact, attempts, version }`.
#[wasm_bindgen]
pub fn generate_puzzle(
    n: f64,
    seed: u64,
    #[wasm_bindgen(unchecked_optional_param_type = "string | null")] difficulty: JsValue,
) -> Result<String, JsError> {
    let n = board_size(n)?;
    let difficulty = match difficulty {
        none if none.is_undefined() || none.is_null() => None,
        name => match name.as_string() {
            Some(name) => Some(name),
            None => return Err(JsError::new("wrong difficulty: expected a string")),
        },
    };
    let difficulty = difficulty.as_deref();
    Ok(to_json(&api::generate_puzzle(n, seed, difficulty)?))
}

/// What helps a player who has marked `board`. Takes the JSON texts of a puzzle,
/// its solution and the marks; returns that of a hint, `{ kind, ... }`.
#[wasm_bindgen]
pub fn next_hint(
    #[wasm_bindgen(unchecked_param_type = "string")] puzzle: JsValue,
    #[wasm_bindgen(unchecked_param_type = "string")] solution: JsValue,
    #[wasm_bindgen(unchecked_param_type = "string")] board: JsValue,
) -> Result<String, JsError> {
    let puzzle = read(Argument::Puzzle, &puzzle)?;
    let solution = read(Argument::Solution, &solution)?;
    let board = read(Argument::Board, &board)?;
    Ok(to_json(&api::next_hint(&puzzle, &solution, &board)?))
}

/// Looks for the solution of a puzzle. Takes the JSON text of a puzzle; returns
/// that of `{ status: "unique", solution }`, or of `{ status }` with `"none"`,
/// `"several"`, or `"unknown"` if the search would take too long.
#[wasm_bindgen]
pub fn solve_puzzle(
    #[wasm_bindgen(unchecked_param_type = "string")] puzzle: JsValue,
) -> Result<String, JsError> {
    let puzzle = read(Argument::Puzzle, &puzzle)?;
    Ok(to_json(&api::solve_puzzle(&puzzle)))
}

/// Rates a puzzle. Takes the JSON text of a puzzle; returns that of
/// `{ difficulty }`, which is `null` if the techniques do not solve it.
#[wasm_bindgen]
pub fn rate_puzzle(
    #[wasm_bindgen(unchecked_param_type = "string")] puzzle: JsValue,
) -> Result<String, JsError> {
    let puzzle = read(Argument::Puzzle, &puzzle)?;
    Ok(to_json(&api::rate_puzzle(&puzzle)))
}

/// The version of the generator as JSON text, a number. The same size, seed and
/// difficulty give the same puzzle for as long as it stays the same.
#[wasm_bindgen]
pub fn generator_version() -> String {
    to_json(&api::generator_version())
}

/// Reads a structured argument, which has to be a string.
fn read<T: DeserializeOwned>(argument: Argument, value: &JsValue) -> Result<T, JsError> {
    let Some(text) = value.as_string() else {
        let message = format!("wrong {argument}: expected JSON text, the result of JSON.stringify");
        return Err(JsError::new(&message));
    };
    Ok(from_json(argument, &text)?)
}

/// The board size that a number of JavaScript stands for. What the generator does not
/// accept is an error in its words, whether it is an integer or not.
fn board_size(n: f64) -> Result<usize, JsError> {
    let size = SIZES.into_iter().find(|&size| size as f64 == n);
    size.ok_or_else(|| JsError::new(&wrong_size(n)))
}

/// The message of [`GenerateError::Size`](zebra_loop_generator::GenerateError::Size), which
/// holds an integer, for any number.
fn wrong_size(n: f64) -> String {
    let (first, last) = (SIZES.start(), SIZES.end());
    format!("no puzzle: board size {n} is not in {first}..={last}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wrong_size_has_the_words_of_the_generator() {
        for n in [0_u32, 3, 13, u32::MAX] {
            let error = api::generate_puzzle(n as usize, 1, None).unwrap_err();
            assert_eq!(wrong_size(f64::from(n)), error.to_string());
        }
    }
}
