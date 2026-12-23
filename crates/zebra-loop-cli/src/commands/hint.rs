//! `zebra-loop hint`.

use std::io::Write;

use zebra_loop_core::{Board, Mark, Marks};
use zebra_loop_solver::logic::{self, Hint};

use super::{as_options, only_solution, sentence, write_json};
use crate::args::{DEFAULT_LIMIT, HintArgs, TextFormat};
use crate::error::CliError;
use crate::input::read_puzzle;
use crate::picture::side_name;

pub fn hint(args: &HintArgs, out: &mut impl Write) -> Result<(), CliError> {
    let puzzle = read_puzzle(args.file.as_deref())?;
    let marks = Marks {
        lines: args.lines.clone(),
        crosses: args.crosses.clone(),
    };
    let board = Board::from_marks(&puzzle, &marks).map_err(CliError::Mark)?;
    let solution = only_solution(&puzzle, DEFAULT_LIMIT)?;
    let hint = logic::hint(&puzzle, &solution, &board)
        .expect("the solution and the board are those of the puzzle");
    if args.format == TextFormat::Json {
        return write_json(out, &hint);
    }
    let grid = puzzle.grid();
    match &hint {
        Hint::Solved => writeln!(out, "The loop is complete.")?,
        Hint::Mistakes { sides } => {
            for &side in sides {
                let mark = match board.get(side) {
                    Mark::Line => "line",
                    _ => "cross",
                };
                writeln!(
                    out,
                    "The {mark} {} is wrong (side {side}).",
                    side_name(grid, side)
                )?;
            }
        }
        Hint::Step(step) => {
            writeln!(out, "{}", sentence(step, &puzzle))?;
            let with = |wanted| {
                let marks = step.marks.iter().filter(move |(_, mark)| *mark == wanted);
                marks.map(|&(side, _)| side).collect()
            };
            let marks = Marks {
                lines: with(Mark::Line),
                crosses: with(Mark::Cross),
            };
            writeln!(out, "{}", as_options(&marks))?;
        }
        Hint::Reveal { side, .. } => {
            writeln!(
                out,
                "No technique has a step here, but the solution has a line {}.",
                side_name(grid, *side)
            )?;
            let marks = Marks {
                lines: vec![*side],
                crosses: Vec::new(),
            };
            writeln!(out, "{}", as_options(&marks))?;
        }
    }
    Ok(())
}
