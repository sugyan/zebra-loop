#![doc = include_str!("../README.md")]

mod bottlenecks;
mod clues;
mod error;
mod generate;
mod terrain;

pub use bottlenecks::{bottlenecks, proposed_band};
pub use clues::{full_clues, thin};
pub use error::GenerateError;
pub use generate::{Generated, Params, SIZES, generate};
pub use terrain::{Terrain, TerrainError};

/// Bumped whenever a seed would give another puzzle than before.
pub const GENERATOR_VERSION: u32 = 1;
