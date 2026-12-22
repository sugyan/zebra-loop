//! What the test files share.
#![allow(dead_code)] // Each test file uses its own part.

use zebra_loop_core::Difficulty;
use zebra_loop_generator::{Generated, Params, Terrain, generate};

/// `generate` with arguments that are valid.
pub fn generated(
    n: usize,
    seed: u64,
    difficulty: Option<Difficulty>,
    params: &Params,
) -> Generated {
    generate(n, seed, difficulty, params).expect("the arguments are valid")
}

/// The default parameters with a terrain and a number of attempts.
pub fn params(terrain: Terrain, max_attempts: u32) -> Params {
    Params {
        terrain,
        max_attempts,
        ..Params::default()
    }
}

/// One terrain of every kind, with black cells that fit the parity of `n`.
pub fn terrains(n: usize) -> [Terrain; 4] {
    let few = if n % 2 == 0 { 2 } else { 3 };
    [
        Terrain::Auto,
        Terrain::Open,
        Terrain::Scattered(few + 2 * (n / 8)),
        Terrain::Rocks(few + 2 * (n / 6)),
    ]
}
