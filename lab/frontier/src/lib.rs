//! Exact counting and uniform sampling of loops with a frontier method.
//!
//! A *loop* is one closed path through every open cell of a [`Board`] that moves
//! orthogonally, crosses no forbidden side and crosses every forced side: a
//! Hamiltonian cycle of the grid graph of open cells.

mod board;

pub use board::Board;
