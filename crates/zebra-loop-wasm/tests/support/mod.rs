//! What `tests/data/wire.json` has to be: calls of the API with their results. The
//! example `wire` prints it, and the tests compare the file with it.

// The example and the test binaries use their own parts of this module.
#![allow(dead_code)]

use serde::Serialize;
use zebra_loop_core::{Board, Marks, Puzzle, SideId, Solution};
use zebra_loop_solver::exact::unique_solution;
use zebra_loop_solver::logic::{Boundary, Hint, LADDER, Reason, Step, Technique, all_steps, trace};
use zebra_loop_wasm::api::{self, Argument, SolveResult, from_json, to_json};

/// Size, seed and difficulty of the puzzles in the file: each difficulty on two sizes,
/// a size below those, none at all with the highest seed, and a difficulty that boards
/// of size 4 do not have.
const PUZZLES: [(usize, u64, Option<&str>); 13] = [
    (6, 1, Some("easy")),
    (6, 2, Some("medium")),
    (6, 3, Some("hard")),
    (6, 4, Some("expert")),
    (6, 5, Some("master")),
    (8, 1, Some("easy")),
    (8, 2, Some("medium")),
    (8, 3, Some("hard")),
    (8, 4, Some("expert")),
    (8, 5, Some("master")),
    (5, 9_007_199_254_740_993, Some("hard")),
    (7, u64::MAX, None),
    (4, 0, Some("medium")),
];

/// Boards on the way of the solver through a puzzle: the puzzle and the number of
/// steps taken. The hint is the next step. Together they show every technique of the
/// ladder, and every variant of what a reason is made of that a hint can have.
const POSITIONS: [(&str, usize); 21] = [
    // The easy techniques, one of them on an empty board.
    ("z1.5.AgAAAA.AAAAAAA.AIQhgGM", 0),
    ("z1.6.AAAAAAA.AAAAAIAAAAA.EAYwDAMYwA", 2),
    ("z1.5.IAAAAA.AAAAAAA.EIQAAGM", 6),
    ("z1.5.AAAgAA.AAAAAAA.GAQADAI", 5),
    ("z1.5.AAAgAA.AAAAAAA.GMAxCEA", 5),
    // Rows and columns, ways through a cell, ways into a part.
    ("z1.5.AAgAAA.AQAAAAA.AAAACEM", 5),
    ("z1.6.AAAAAAA.AQAAAAIAAAA.AMYAAGQAwA", 6),
    ("z1.6.AAAAAAA.AggAAAAAAAA.GAYxgAMQwA", 4),
    ("z1.5.AAAgAA.AAAAAAA.AMABiAA", 10),
    // Colours along a grid line, in either half.
    ("z1.5.AAAgAA.AAAAAAA.AIQACAA", 5),
    ("z1.5.-AAAAA.AAAAAAA.EIQADGA", 6),
    // Colours around an area, a rectangle or not.
    ("z1.6.AAAAAAA.AAAAAAAAAAA.AMYxjIAYAA", 8),
    ("z1.6.AAAAAAA.ABQAAAAAAAA.AMAxjGAAwA", 14),
    ("z1.7.AACAAAAAAA.AAAAAAAAAEAAAAA.IAgwDGAYwAA", 9),
    // Assumptions, by the number of rounds and the kind of conflict.
    ("z1.7.AAABggAAAA.AAAAAAAAAAAAAAA.GMACAAQYBjA", 23),
    ("z1.6.AAAAAAA.AQAQAAAAACA.AIYxgGAAwA", 21),
    ("z1.6.AAAAAAA.AAAAAAAAAEA.GAghgAAYAA", 11),
    ("z1.5.CEIQgA.AAAAAAA.GAYAAEI", 8),
    ("z1.6.AAAAAAA.AAAAAAAABAA.AIgBjAMAAA", 13),
    ("z1.6.AAAAAAA.AAAAAAAQAAA.GMQAAGMQgA", 13),
    // The solver is at its end here.
    (UNRATED, 10),
];

/// A puzzle with one solution that the techniques of the ladder do not reach.
const UNRATED: &str = "z1.5.AIAAAA.AAAAAAA.GIQAAAA";

/// The puzzles that are solved: one solution, two solutions, none, and one on which
/// the search is given up.
const SEARCHES: [&str; 4] = [
    UNRATED,
    "z1.4.AAA.AAAA.AAAAAA",
    "z1.4.AAA.AAAA.CAAAAA",
    "z1.10.AAAAAAAAAAAAAAAAAA.AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA.AAABAAAAAAAAAAAA",
];

/// One call: the name of the function, its arguments as a JSON object, and the JSON
/// text that it returns.
struct Call {
    function: &'static str,
    arguments: String,
    result: String,
}

#[derive(Serialize)]
struct GenerateArguments<'a> {
    n: usize,
    /// In decimal: a JSON number is not exact beyond 2^53 in JavaScript.
    seed: String,
    difficulty: Option<&'a str>,
}

#[derive(Serialize)]
struct HintArguments<'a> {
    puzzle: &'a Puzzle,
    solution: &'a Solution,
    board: &'a Marks,
}

#[derive(Serialize)]
struct PuzzleArguments<'a> {
    puzzle: &'a Puzzle,
}

#[derive(Serialize)]
struct NoArguments {}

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

/// What the hints are asked for: the positions, a board with a wrong line and a wrong
/// cross, and one with the whole loop.
fn boards() -> Vec<(Puzzle, Solution, Marks)> {
    let mut boards: Vec<_> = POSITIONS
        .iter()
        .map(|&(compact, steps)| {
            let puzzle = puzzle(compact);
            let solution = unique_solution(&puzzle).unwrap();
            let marks = marks(&puzzle, steps);
            (puzzle, solution, marks)
        })
        .collect();
    let (puzzle, solution, _) = boards[0].clone();
    let lines: Vec<SideId> = solution.lines().collect();
    let missed = (0..puzzle.grid().n_sides())
        .find(|&side| puzzle.side_is_open(side) && !solution.has_line(side))
        .unwrap();
    let wrong = Marks {
        lines: vec![missed, lines[1]],
        crosses: vec![lines[0]],
    };
    let done = Marks {
        lines,
        crosses: Vec::new(),
    };
    boards.push((puzzle.clone(), solution.clone(), wrong));
    boards.push((puzzle, solution, done));
    boards
}

/// The hints in the file.
pub fn hints() -> Vec<Hint> {
    boards()
        .iter()
        .map(|(puzzle, solution, marks)| api::next_hint(puzzle, solution, marks).unwrap())
        .collect()
}

/// The answers of `solve_puzzle` in the file.
pub fn answers() -> Vec<SolveResult> {
    SEARCHES
        .iter()
        .map(|compact| api::solve_puzzle(&puzzle(compact)))
        .collect()
}

/// A step that a reader of the types has to know although no hint shows it: `row-count`
/// next to the frame. The cells of an outermost row have three sides at most. If
/// `full-cell` and `two-open-sides` have nothing to say about them, each one with open
/// sides has a single open side more than it needs, and the open ones among the sides
/// that lead to the next row are as many as these cells at most. So where the crossings
/// of that grid line are known and leave open sides in the row, the line has all its
/// lines and open sides besides, and `line-count` comes first.
pub fn other_steps() -> Vec<Step> {
    let puzzle = puzzle("z1.4.AAA.AAAA.AAAgAA");
    let along_the_frame = |step: &Step| {
        matches!(
            step.reason,
            Reason::RowCount {
                before: Boundary::Frame,
                ..
            }
        )
    };
    let steps = all_steps(&puzzle, &Board::new(&puzzle), Technique::RowCount).unwrap();
    steps.into_iter().filter(along_the_frame).take(1).collect()
}

/// Every call of the file. The arguments go through their JSON text on the way to the
/// API, as they do when JavaScript calls.
fn calls() -> Vec<Call> {
    let mut calls = Vec::new();
    for (n, seed, difficulty) in PUZZLES {
        calls.push(Call {
            function: "generate_puzzle",
            arguments: to_json(&GenerateArguments {
                n,
                seed: seed.to_string(),
                difficulty,
            }),
            result: to_json(&api::generate_puzzle(n, seed, difficulty).unwrap()),
        });
    }
    for (puzzle, solution, board) in &boards() {
        let hint = api::next_hint(
            &from_json(Argument::Puzzle, &to_json(puzzle)).unwrap(),
            &from_json(Argument::Solution, &to_json(solution)).unwrap(),
            &from_json(Argument::Board, &to_json(board)).unwrap(),
        );
        calls.push(Call {
            function: "next_hint",
            arguments: to_json(&HintArguments {
                puzzle,
                solution,
                board,
            }),
            result: to_json(&hint.unwrap()),
        });
    }
    for compact in SEARCHES {
        let puzzle = &puzzle(compact);
        let read = from_json(Argument::Puzzle, &to_json(puzzle)).unwrap();
        calls.push(Call {
            function: "solve_puzzle",
            arguments: to_json(&PuzzleArguments { puzzle }),
            result: to_json(&api::solve_puzzle(&read)),
        });
    }
    for compact in [POSITIONS[0].0, UNRATED] {
        let puzzle = &puzzle(compact);
        let read = from_json(Argument::Puzzle, &to_json(puzzle)).unwrap();
        calls.push(Call {
            function: "rate_puzzle",
            arguments: to_json(&PuzzleArguments { puzzle }),
            result: to_json(&api::rate_puzzle(&read)),
        });
    }
    calls.push(Call {
        function: "generator_version",
        arguments: to_json(&NoArguments {}),
        result: to_json(&api::generator_version()),
    });
    calls
}

/// The text of the file: the ladder, the calls, and the steps that no call shows, each
/// on a line of its own.
pub fn wire() -> String {
    let ladder = LADDER.map(|rung| {
        let (technique, difficulty) = (to_json(&rung.technique), to_json(&rung.difficulty));
        format!(r#"{{ "technique": {technique}, "difficulty": {difficulty} }}"#)
    });
    let calls: Vec<String> = calls()
        .into_iter()
        .map(|call| {
            let (function, arguments, result) = (call.function, call.arguments, call.result);
            format!(
                r#"{{ "function": "{function}", "arguments": {arguments}, "result": {result} }}"#
            )
        })
        .collect();
    let steps: Vec<String> = other_steps().iter().map(to_json).collect();
    let list = |items: &[String]| format!("[\n    {}\n  ]", items.join(",\n    "));
    format!(
        "{{\n  \"ladder\": {},\n  \"calls\": {},\n  \"steps\": {}\n}}\n",
        list(&ladder),
        list(&calls),
        list(&steps)
    )
}
