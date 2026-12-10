//! Exact counting and uniform sampling of loops with a frontier method.
//!
//! A *loop* is one closed path through every open cell of a [`Board`] that moves
//! orthogonally, crosses no forbidden side and crosses every forced side: a
//! Hamiltonian cycle of the grid graph of open cells.
//!
//! - [`count_loops`] counts the loops of a board exactly.
//!
//! # Method
//!
//! The cells are scanned in row-major order. A *frontier state* records which
//! sides between scanned and unscanned cells are crossed and how the paths drawn
//! so far pair them up; boards that agree on this state can be completed in the
//! same ways. Counting adds up, layer by layer, the number of ways to reach each
//! state.
//!
//! The number of states grows exponentially with the board size, but only with its
//! width, not with its area: sizes up to 12 are a matter of milliseconds, size 16
//! (the largest that [`lab_core::Grid`] supports) of seconds.
//!
//! # Determinism
//!
//! No result depends on the iteration order of a hash table or on the width of
//! `usize`.

mod board;
mod count;
mod frontier;

pub use board::Board;
pub use count::{ScanStats, count_loops, count_loops_with_stats};
