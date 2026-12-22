//! What the examples share.
#![allow(dead_code)] // Each example uses its own part.

use zebra_loop_core::{Board, Puzzle};
use zebra_loop_solver::logic::{Technique, all_steps, trace};

/// A step of a trace that takes a technique of the puzzle's own difficulty.
pub struct Bottleneck {
    pub technique: Technique,
    /// How many places of the technique have a step at that moment.
    pub places: usize,
}

/// The way of the logic solver through a puzzle.
pub struct Way {
    /// The number of steps of each technique, in the order of the ladder.
    pub steps: Vec<usize>,
    pub bottlenecks: Vec<Bottleneck>,
}

/// Follows the trace of a puzzle that the ladder solves.
pub fn way_through(puzzle: &Puzzle) -> Way {
    let trace = trace(puzzle);
    let difficulty = trace.difficulty.expect("the ladder solves the puzzle");
    let mut board = Board::new(puzzle);
    let mut bottlenecks = Vec::new();
    for step in &trace.steps {
        if step.technique.difficulty() == difficulty {
            let places = all_steps(puzzle, &board, step.technique)
                .expect("the puzzle has a solution")
                .len();
            bottlenecks.push(Bottleneck {
                technique: step.technique,
                places,
            });
        }
        for &(side, mark) in &step.marks {
            board.set(side, mark).expect("steps mark open sides");
        }
    }
    Way {
        steps: trace.counts.iter().map(|count| count.steps).collect(),
        bottlenecks,
    }
}
