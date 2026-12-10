//! Exact counting and uniform sampling of loops with a frontier method.
//!
//! A *loop* is one closed path through every open cell of a [`Board`] that moves
//! orthogonally, crosses no forbidden side and crosses every forced side: a
//! Hamiltonian cycle of the grid graph of open cells.
//!
//! - [`count_loops`] counts the loops of a board exactly.
//! - [`LoopTable`] lists them: [`LoopTable::nth`] returns the loop at a given
//!   position of a fixed canonical order, [`LoopTable::rank`] finds the position of
//!   a loop and [`LoopTable::sample`] draws loops with exactly equal probability.
//! - [`sample_blocked`] and [`sample_board`] draw random blocked cells and random
//!   solved boards.
//!
//! ```
//! use lab_core::Rng64;
//! use lab_frontier::{Board, LoopTable, count_loops};
//!
//! let board = Board::open(6);
//! assert_eq!(count_loops(&board), 1072);
//!
//! let table = LoopTable::new(&board);
//! let mut rng = Rng64::new(1);
//! let lp = table.sample(&mut rng).expect("the board has loops");
//! assert_eq!(lp.validate(), Ok(()));
//! assert_eq!(table.nth(table.rank(&lp).unwrap()), lp);
//! ```
//!
//! # Method
//!
//! The cells are scanned in row-major order. A *frontier state* records which
//! sides between scanned and unscanned cells are crossed and how the paths drawn
//! so far pair them up; boards that agree on this state can be completed in the
//! same ways. Counting adds up, layer by layer, the number of ways to reach each
//! state. A table works backwards from the closed loop instead: for every state it
//! keeps where the two possible moves lead and how many loops take the first one,
//! which is what choosing the `index`-th loop needs.
//!
//! The number of states grows exponentially with the board size, but only with its
//! width, not with its area: sizes up to 12 are a matter of milliseconds, size 16
//! (the largest that [`lab_core::Grid`] supports) of seconds for counting and of
//! gigabytes for a table.
//!
//! # Determinism
//!
//! Everything random takes a [`lab_core::Rng64`]. No result depends on the
//! iteration order of a hash table or on the width of `usize`.

mod board;
mod count;
mod frontier;
mod sample;
mod table;

pub use board::Board;
pub use count::{ScanStats, count_loops, count_loops_with_stats};
pub use sample::{sample_blocked, sample_board};
pub use table::LoopTable;

/// Compiles the example of the README as a doctest.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct Readme;
