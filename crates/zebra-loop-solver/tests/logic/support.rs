//! Small helpers on boards.

use zebra_loop_core::{Board, Mark, Solution};

use crate::common::mark_in;

/// Whether every mark of `board` holds in `lp`.
pub fn agrees(board: &Board, lp: &Solution) -> bool {
    (0..board.grid().n_sides()).all(|side| {
        let mark = board.get(side);
        mark == Mark::Unknown || mark == mark_in(lp, side)
    })
}
