//! How much the puzzles of one difficulty differ.

use std::io::Write;

use zebra_loop_core::{Difficulty, Grid, Line, Puzzle, SideId};
use zebra_loop_generator::{Params, bottlenecks};
use zebra_loop_solver::logic::LADDER;

use crate::Result;
use crate::puzzles::{Way, exact, rated};
use crate::stats::{five_numbers, mean, median, percentile, share};

/// The puzzle with rows and columns exchanged. It is as hard for a person.
fn transposed(puzzle: &Puzzle) -> Puzzle {
    let grid: Grid = puzzle.grid();
    let turn = |cell| {
        let (r, c) = grid.cell_rc(cell);
        grid.cell(c, r)
    };
    let black = (0..grid.n_cells()).map(|cell| puzzle.is_black(turn(cell)));
    let wall = |side: SideId| {
        let (a, b) = grid.side_cells(side);
        let side = grid.side_between(turn(a), turn(b));
        puzzle.has_wall(side.expect("neighbours stay neighbours"))
    };
    let count = |line: Line| {
        puzzle.count(Line {
            vertical: !line.vertical,
            ..line
        })
    };
    Puzzle::new(
        grid.n(),
        black.collect(),
        (0..grid.n_sides()).map(wall).collect(),
        grid.lines().map(count).collect(),
    )
    .expect("the clues are those of a puzzle")
}

pub fn spread(out: &mut dyn Write, sizes: &[usize], seeds: u64) -> Result {
    writeln!(
        out,
        "Exact puzzles of the automatic terrain, {seeds} seeds\n"
    )?;
    writeln!(
        out,
        "| n | Difficulty | bottlenecks: min, quartiles, max | places: quartiles | one place, % \
         | steps: min, quartiles, max | same transposed, % | mean difference |"
    )?;
    writeln!(out, "|---:|---|---|---|---:|---|---:|---:|")?;
    let mut rows = Vec::new();
    for &n in sizes {
        for difficulty in Difficulty::ALL {
            let puzzles = exact(rated(n, seeds, Some(difficulty), &Params::default())?);
            if puzzles.is_empty() {
                writeln!(out, "| {n} | {difficulty} | no exact puzzle |")?;
                continue;
            }
            let ways: Vec<Way> = puzzles
                .iter()
                .map(|p| Way::along(&p.found.puzzle, &p.trace))
                .collect();
            let numbers: Vec<usize> = ways.iter().map(|way| way.places.len()).collect();
            let steps: Vec<usize> = ways.iter().map(|way| way.steps.iter().sum()).collect();
            let places: Vec<usize> = ways.iter().flat_map(|way| way.places.clone()).collect();
            let differences: Vec<usize> = puzzles
                .iter()
                .zip(&numbers)
                .map(|(puzzle, &number)| {
                    let turned = bottlenecks(&transposed(&puzzle.found.puzzle));
                    turned.expect("the ladder solves it").abs_diff(number)
                })
                .collect();
            writeln!(
                out,
                "| {n} | {difficulty} | {} | {} {} {} | {} | {} | {} | {:.1} |",
                five_numbers(&numbers),
                percentile(&places, 25),
                median(&places),
                percentile(&places, 75),
                share(&places, |&places| places == 1),
                five_numbers(&steps),
                share(&differences, |&difference| difference == 0),
                mean(differences.iter().copied()),
            )?;
            let per_technique = (0..LADDER.len()).map(|position| {
                let steps = ways.iter().map(|way| way.steps[position]);
                format!("{:.1}", mean(steps))
            });
            rows.push(format!(
                "| {n} | {difficulty} | {} |",
                per_technique.collect::<Vec<_>>().join(" | ")
            ));
        }
    }
    writeln!(out, "\nSteps of each technique, means\n")?;
    writeln!(
        out,
        "| n | Difficulty | {} |",
        LADDER.map(|rung| rung.id).join(" | ")
    )?;
    writeln!(out, "|---:|---|{}", "---:|".repeat(LADDER.len()))?;
    for row in rows {
        writeln!(out, "{row}")?;
    }
    writeln!(out)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use zebra_loop_solver::logic::bottleneck::{Sweep, compute_bottlenecks};

    use super::*;

    #[test]
    fn a_transposed_puzzle_is_the_same_twice_over() {
        let puzzles = rated(7, 4, None, &Params::default()).unwrap();
        for puzzle in puzzles.iter().map(|puzzle| &puzzle.found.puzzle) {
            let turned = transposed(puzzle);
            assert_ne!(&turned, puzzle);
            assert_eq!(&transposed(&turned), puzzle);
            assert_eq!(turned.n_open(), puzzle.n_open());
        }
    }

    /// The rounds of a puzzle do not depend on where the solver looks first. The top steps
    /// of its trace do.
    #[test]
    fn exchanging_rows_and_columns_changes_steps_but_not_rounds() {
        let mut other_steps = 0;
        for difficulty in Difficulty::ALL.into_iter().skip(1) {
            let puzzles = rated(8, 12, Some(difficulty), &Params::default()).unwrap();
            for puzzle in exact(puzzles) {
                let turned = transposed(&puzzle.found.puzzle);
                let rounds = |puzzle| {
                    let profile = compute_bottlenecks(puzzle, Sweep::AtOnce).unwrap();
                    let cascades = profile.rounds.iter().map(|round| round.cascade);
                    cascades.collect::<Vec<_>>()
                };
                assert_eq!(rounds(&turned), rounds(&puzzle.found.puzzle));
                other_steps += usize::from(bottlenecks(&turned) != Some(puzzle.top_steps()));
            }
        }
        assert!(other_steps > 5, "{other_steps}");
    }
}
