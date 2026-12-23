//! What the generator gives when no difficulty is asked for.

use std::io::Write;

use zebra_loop_core::Difficulty;
use zebra_loop_generator::Params;
use zebra_loop_solver::logic::LADDER;

use crate::Result;
use crate::puzzles::{Rated, rated, steps_per_technique};
use crate::stats::{five_numbers, median};

/// Sums over some puzzles.
pub struct Totals {
    /// How many puzzles have each difficulty, in the order of `Difficulty::ALL`.
    pub ratings: [usize; Difficulty::ALL.len()],
    pub walls: Vec<usize>,
    pub counts: Vec<usize>,
    /// The steps of each technique in all puzzles, in the order of the ladder.
    pub steps: [usize; LADDER.len()],
    /// The puzzles in which each technique has a step.
    pub puzzles: [usize; LADDER.len()],
}

impl Totals {
    pub fn of(puzzles: &[Rated]) -> Totals {
        let mut totals = Totals {
            ratings: Default::default(),
            walls: puzzles.iter().map(walls).collect(),
            counts: puzzles.iter().map(counts).collect(),
            steps: [0; LADDER.len()],
            puzzles: [0; LADDER.len()],
        };
        for puzzle in puzzles {
            totals.ratings[puzzle.found.difficulty as usize] += 1;
            for (at, steps) in steps_per_technique(&puzzle.trace).into_iter().enumerate() {
                totals.steps[at] += steps;
                totals.puzzles[at] += usize::from(steps > 0);
            }
        }
        totals
    }
}

fn walls(puzzle: &Rated) -> usize {
    puzzle.found.puzzle.walls().count()
}

fn counts(puzzle: &Rated) -> usize {
    puzzle.found.puzzle.counts().count()
}

pub fn batch_difficulty(out: &mut dyn Write, n: usize, seeds: u64, params: &Params) -> Result {
    let puzzles = rated(n, seeds, None, params)?;
    for puzzle in &puzzles {
        let steps = LADDER.iter().zip(steps_per_technique(&puzzle.trace));
        let used: Vec<&str> = steps
            .filter(|&(_, steps)| steps > 0)
            .map(|(rung, _)| rung.id)
            .collect();
        writeln!(
            out,
            "seed={:>3}  {:<6}  walls={:<2} counts={:<2}  {}",
            puzzle.seed,
            puzzle.found.difficulty,
            walls(puzzle),
            counts(puzzle),
            used.join(", ")
        )?;
    }
    let totals = Totals::of(&puzzles);
    writeln!(
        out,
        "\n=== Summary (n={n}, terrain={}, {seeds} seeds) ===",
        params.terrain
    )?;
    for (difficulty, count) in Difficulty::ALL.iter().zip(totals.ratings) {
        writeln!(out, "  {difficulty}: {count}")?;
    }
    writeln!(
        out,
        "  walls left (min, quartiles, max): {}",
        five_numbers(&totals.walls)
    )?;
    writeln!(
        out,
        "  counts left (min, quartiles, max): {}",
        five_numbers(&totals.counts)
    )?;
    writeln!(out, "\n=== Technique: puzzles in which it appears ===")?;
    write_counts(out, &totals.puzzles)?;
    writeln!(out, "\n=== Technique: total step count ===")?;
    write_counts(out, &totals.steps)
}

fn write_counts(out: &mut dyn Write, counts: &[usize; LADDER.len()]) -> Result {
    for (rung, count) in LADDER.iter().zip(counts) {
        writeln!(out, "  {}: {count}", rung.id)?;
    }
    Ok(())
}

/// One row per size: the ratings and what is left of the clues.
pub fn write_ratings(out: &mut dyn Write, batches: &[(usize, Totals)]) -> Result {
    let names = Difficulty::ALL.map(|difficulty| difficulty.as_str());
    writeln!(
        out,
        "| n | puzzles | {} | walls: median | counts: median |",
        names.join(" | ")
    )?;
    writeln!(out, "|---:|---:|{}---:|---:|", "---:|".repeat(names.len()))?;
    for (n, totals) in batches {
        writeln!(
            out,
            "| {n} | {} | {} | {} | {} |",
            totals.walls.len(),
            totals.ratings.map(|count| count.to_string()).join(" | "),
            median(&totals.walls),
            median(&totals.counts),
        )?;
    }
    Ok(())
}

/// One row per technique, one column per size.
pub fn write_usage(
    out: &mut dyn Write,
    batches: &[(usize, Totals)],
    pick: fn(&Totals) -> &[usize; LADDER.len()],
) -> Result {
    let sizes: Vec<String> = batches.iter().map(|(n, _)| format!("n={n}")).collect();
    writeln!(out, "| Technique | {} |", sizes.join(" | "))?;
    writeln!(out, "|---|{}", "---:|".repeat(sizes.len()))?;
    for (at, rung) in LADDER.iter().enumerate() {
        let cells = batches.iter().map(|(_, totals)| pick(totals)[at]);
        let cells: Vec<String> = cells.map(|count| count.to_string()).collect();
        writeln!(out, "| `{}` | {} |", rung.id, cells.join(" | "))?;
    }
    Ok(())
}
