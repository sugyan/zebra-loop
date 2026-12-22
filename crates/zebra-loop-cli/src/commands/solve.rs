//! `zebra-loop solve`.

use std::io::Write;

use zebra_loop_core::{Board, Puzzle, Solution};
use zebra_loop_solver::logic::trace;

use super::{
    as_options, check_outcome, difficulty_line, list, only_solution, sentence, write_json,
};
use crate::args::{BoardFormat, SolveArgs};
use crate::error::CliError;
use crate::input::read_puzzle;
use crate::picture::board_art;

pub fn solve(args: &SolveArgs, out: &mut impl Write) -> Result<(), CliError> {
    let puzzle = read_puzzle(args.file.as_deref())?;
    if args.logic {
        return solve_by_logic(&puzzle, args, out);
    }
    let solution = only_solution(&puzzle, args.limit)?;
    match args.format {
        BoardFormat::Art => writeln!(out, "{}", solution.over(&puzzle))?,
        BoardFormat::Compact => writeln!(out, "{}", list(solution.lines()))?,
        BoardFormat::Json => write_json(out, &solution)?,
    }
    Ok(())
}

fn solve_by_logic(puzzle: &Puzzle, args: &SolveArgs, out: &mut impl Write) -> Result<(), CliError> {
    let trace = trace(puzzle);
    if args.format == BoardFormat::Json {
        write_json(out, &trace)?;
        return check_outcome(puzzle, &trace, args.limit);
    }
    let width = trace.steps.len().to_string().len();
    for (index, step) in trace.steps.iter().enumerate() {
        writeln!(out, "{:>width$}. {}", index + 1, sentence(step, puzzle))?;
    }
    if !trace.steps.is_empty() {
        writeln!(out)?;
    }
    match (args.format, trace.solved) {
        (BoardFormat::Compact, true) => writeln!(out, "{}", list(trace.marks.lines.iter()))?,
        (BoardFormat::Compact, false) => writeln!(out, "{}", as_options(&trace.marks))?,
        (_, true) => {
            let solution = Solution::from_ids(puzzle.n(), &trace.marks.lines)
                .expect("the lines of a solved trace are a loop");
            writeln!(out, "{}", solution.over(puzzle))?;
        }
        (_, false) => {
            let board = Board::from_marks(puzzle, &trace.marks)
                .expect("a trace marks open sides of its puzzle, each once");
            writeln!(out, "{}", board_art(puzzle, &board))?;
        }
    }
    writeln!(out, "\n{}", difficulty_line(&trace))?;
    check_outcome(puzzle, &trace, args.limit)
}
