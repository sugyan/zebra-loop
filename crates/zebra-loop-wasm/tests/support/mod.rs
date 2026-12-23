//! Puzzles and boards for the tests.

use zebra_loop_core::{Board, Marks, Puzzle};
use zebra_loop_solver::logic::trace;

pub fn puzzle(compact: &str) -> Puzzle {
    Puzzle::from_compact(compact).unwrap()
}

/// The marks after the first `steps` steps of the solver.
pub fn marks(puzzle: &Puzzle, steps: usize) -> Marks {
    let trace = trace(puzzle);
    assert!(steps <= trace.steps.len(), "{puzzle}");
    let mut board = Board::new(puzzle);
    for step in &trace.steps[..steps] {
        for &(side, mark) in &step.marks {
            board.set(side, mark).unwrap();
        }
    }
    board.marks()
}
