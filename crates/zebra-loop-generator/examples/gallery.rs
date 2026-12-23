//! Puzzles to look at.
//!
//! ```text
//! cargo run --release -p zebra-loop-generator --example gallery -- 8 hard rocks-4 0 6
//! ```
//!
//! The arguments are the size, the difficulty, the terrain (`auto`, `open`,
//! `scattered-K` or `rocks-K`), the first seed and the number of puzzles. Prints each
//! puzzle beside its solution, with its compact form, its difficulty, the steps of
//! each technique in its trace, and its bottlenecks: for every step that takes a
//! technique of the puzzle's own difficulty, at how many places of the board that
//! technique had a step.

use std::error::Error;

use zebra_loop_core::{Board, Difficulty, Puzzle, Solution};
use zebra_loop_generator::{Params, Terrain, generate};
use zebra_loop_solver::logic::{LADDER, Technique, all_steps, trace};

/// A step of a trace that takes a technique of the puzzle's own difficulty.
struct Bottleneck {
    technique: Technique,
    /// How many places of the technique have a step at that moment.
    places: usize,
}

/// The way of the logic solver through a puzzle.
struct Way {
    /// The number of steps of each technique, in the order of the ladder.
    steps: Vec<usize>,
    bottlenecks: Vec<Bottleneck>,
}

/// Follows the trace of a puzzle that the ladder solves.
fn way_through(puzzle: &Puzzle) -> Way {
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

fn terrain(name: &str) -> Option<Terrain> {
    match name.split_once('-') {
        None if name == "auto" => Some(Terrain::Auto),
        None if name == "open" => Some(Terrain::Open),
        Some(("scattered", k)) => k.parse().ok().map(Terrain::Scattered),
        Some(("rocks", k)) => k.parse().ok().map(Terrain::Rocks),
        _ => None,
    }
}

/// The puzzle on the left, the solution in it on the right.
fn side_by_side(puzzle: &Puzzle, solution: &Solution) -> String {
    let (left, right) = (puzzle.to_string(), solution.over(puzzle).to_string());
    let width = left.lines().map(|line| line.chars().count()).max();
    let width = width.unwrap_or(0) + 4;
    let rows = left.lines().zip(right.lines());
    rows.map(|(left, right)| format!("{left:<width$}{right}\n"))
        .collect()
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [n, difficulty, name, first, count] = &args[..] else {
        return Err("usage: gallery SIZE DIFFICULTY TERRAIN FIRST_SEED COUNT".into());
    };
    let (n, first, count): (usize, u64, u64) = (n.parse()?, first.parse()?, count.parse()?);
    let difficulty: Difficulty = difficulty.parse()?;
    let params = Params {
        terrain: terrain(name).ok_or("expected auto, open, scattered-K or rocks-K")?,
        ..Params::default()
    };
    for seed in first..first.saturating_add(count) {
        let found = generate(n, seed, Some(difficulty), &params)?;
        let missed = if found.exact { "" } else { " (missed)" };
        println!(
            "{n}x{n} {difficulty}{missed}, {name}, seed {seed}, attempts {}",
            found.attempts
        );
        println!("{}", found.puzzle.to_compact());
        let way = way_through(&found.puzzle);
        let steps = LADDER
            .iter()
            .zip(&way.steps)
            .filter(|&(_, &steps)| steps > 0);
        let steps: Vec<String> = steps
            .map(|(rung, steps)| format!("{} {steps}", rung.id))
            .collect();
        println!("rating: {}", found.difficulty);
        println!("steps: {}", steps.join(", "));
        // All steps of an easy puzzle are bottlenecks.
        if found.difficulty == Difficulty::Easy {
            println!("bottlenecks: all {} steps", way.bottlenecks.len());
        } else {
            let one = |b: &Bottleneck| format!("{} ({})", b.technique, b.places);
            let list: Vec<String> = way.bottlenecks.iter().map(one).collect();
            println!("bottlenecks: {}: {}", list.len(), list.join(", "));
        }
        println!("\n{}", side_by_side(&found.puzzle, &found.solution));
    }
    Ok(())
}
