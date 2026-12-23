//! `zebra-loop rate`.

mod common;

use common::{PUZZLE, beyond_techniques, open, puzzle, run, stuck_without_solution};
use serde_json::{Value, json};
use zebra_loop_core::Puzzle;
use zebra_loop_solver::logic::{LADDER, trace};

/// The table that belongs to the trace of `puzzle`.
fn table(puzzle: &Puzzle) -> Vec<[String; 3]> {
    let trace = trace(puzzle);
    let rows = LADDER.iter().map(|rung| {
        let steps = trace.steps_of(rung.technique);
        [
            rung.id.to_string(),
            rung.difficulty.to_string(),
            steps.to_string(),
        ]
    });
    let head = ["technique", "difficulty", "steps"].map(String::from);
    std::iter::once(head).chain(rows).collect()
}

/// The cells of a printed table. All its lines are of one width.
fn read_table(text: &str) -> Vec<[String; 3]> {
    let width = text.lines().next().unwrap().len();
    text.lines()
        .map(|line| {
            assert_eq!(line.len(), width, "{line}");
            let cells: Vec<String> = line.split_whitespace().map(String::from).collect();
            cells.try_into().unwrap()
        })
        .collect()
}

#[test]
fn the_steps_of_each_technique_are_counted() {
    let rated = run(&["rate"], PUZZLE);
    assert_eq!(rated.stderr, "");
    let rated = rated.ok();
    let (first, rest) = rated.split_once("\n\n").unwrap();
    assert_eq!(first, "difficulty: hard (27 steps)");
    assert_eq!(read_table(rest), table(&puzzle()));
    assert_eq!(
        run(&["rate", "puzzle.txt", "--format", "text"], "").ok(),
        rated
    );
}

#[test]
fn the_rating_is_printed_as_json() {
    let value: Value =
        serde_json::from_str(&run(&["rate", "--format", "json"], PUZZLE).ok()).unwrap();
    let counts = serde_json::to_value(trace(&puzzle()).counts).unwrap();
    assert_eq!(value, json!({ "difficulty": "hard", "counts": counts }));
}

#[test]
fn a_puzzle_that_the_techniques_do_not_solve_has_no_difficulty() {
    for (puzzle, end, code, message) in [
        (
            beyond_techniques(),
            "stuck",
            6,
            "the puzzle has one solution, but the techniques do not reach it",
        ),
        (open(4), "stuck", 4, "the puzzle has more than one solution"),
        (
            stuck_without_solution(),
            "stuck",
            3,
            "the puzzle has no solution",
        ),
        (open(5), "contradiction", 3, "the puzzle has no solution"),
    ] {
        let text = puzzle.to_string();
        let rated = run(&["rate"], &text);
        assert_eq!(
            (rated.code, rated.stderr),
            (code, format!("error: {message}\n"))
        );
        let (first, rest) = rated.stdout.split_once("\n\n").unwrap();
        let steps = trace(&puzzle).steps.len();
        let expected = format!("not solvable by the techniques ({end} after {steps} steps)");
        assert_eq!(first, expected);
        assert_eq!(read_table(rest), table(&puzzle));

        let rated = run(&["rate", "--format", "json"], &text);
        assert_eq!(rated.code, code);
        let value: Value = serde_json::from_str(&rated.stdout).unwrap();
        assert_eq!(value["difficulty"], Value::Null);
    }
}
