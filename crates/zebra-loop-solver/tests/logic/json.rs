//! The serde forms, on the positions of `examples`.

use serde_json::{Value, json};
use zebra_loop_core::{Board, Mark, Solution};
use zebra_loop_solver::logic::{
    Area, Boundary, Conflict, Hint, LADDER, Outcome, hint, next_step, trace,
};

use crate::common::vertical;
use crate::examples::{
    AREA_COLOURS, DEEP_WHAT_IF, FULL_CELL, LINE_COLOURS, LINE_COUNT, NO_EARLY_LOOP, ROW_COUNT,
    TWO_OPEN_SIDES, TWO_WAYS_IN, WAYS_THROUGH, WHAT_IF,
};
use crate::picture::read;

/// The form of the next step on a position.
fn step(picture: &str) -> Value {
    let (puzzle, board) = read(picture);
    let step = next_step(&puzzle, &board).unwrap().expect("a step");
    serde_json::to_value(step).unwrap()
}

/// The step on the position of each technique.
fn steps() -> Vec<Value> {
    [
        FULL_CELL,
        TWO_OPEN_SIDES,
        NO_EARLY_LOOP,
        LINE_COUNT,
        ROW_COUNT,
        WAYS_THROUGH,
        TWO_WAYS_IN,
        LINE_COLOURS,
        AREA_COLOURS,
        WHAT_IF,
        DEEP_WHAT_IF,
    ]
    .map(step)
    .to_vec()
}

#[test]
fn one_step_of_each_technique() {
    let expected = [
        json!({
            "technique": "full-cell",
            "marks": [[13, "cross"], [17, "cross"]],
            "reason": { "kind": "full-cell", "cell": 5 },
        }),
        json!({
            "technique": "two-open-sides",
            "marks": [[0, "line"], [12, "line"]],
            "reason": { "kind": "two-open-sides", "cell": 0 },
        }),
        json!({
            "technique": "no-early-loop",
            "marks": [[3, "cross"]],
            "reason": {
                "kind": "no-early-loop",
                "side": 3,
                "ends": [4, 5],
                "chain": [4, 0, 1, 5],
            },
        }),
        json!({
            "technique": "line-count",
            "marks": [[3, "cross"], [6, "cross"]],
            "reason": {
                "kind": "line-count",
                "line": { "vertical": true, "index": 1 },
                "count": 2,
                "drawn": 2,
                "open": 2,
                "case": "reached",
            },
        }),
        json!({
            "technique": "row-count",
            "marks": [[11, "line"], [12, "line"], [13, "line"], [14, "line"]],
            "reason": {
                "kind": "row-count",
                "column": false,
                "index": 2,
                "cells": 6,
                "before": 2,
                "after": 2,
                "joins": 4,
                "drawn": 0,
                "open": 4,
                "case": "needs-all",
            },
        }),
        json!({
            "technique": "ways-through",
            "marks": [[17, "line"]],
            "reason": {
                "kind": "ways-through",
                "cell": 9,
                "side": 17,
                "ends": [8, 13],
                "chain": [8, 12, 13],
            },
        }),
        json!({
            "technique": "two-ways-in",
            "marks": [[28, "line"], [47, "line"]],
            "reason": {
                "kind": "two-ways-in",
                "sides": [28, 47],
                "part": [22, 23, 28, 29, 34, 35],
            },
        }),
        json!({
            "technique": "line-colours",
            "marks": [[1, "line"]],
            "reason": {
                "kind": "line-colours",
                "line": { "vertical": true, "index": 2 },
                "count": 2,
                "half": "before",
                "dark": 4,
                "light": 4,
                "colour": "light",
                "need": 1,
                "drawn": 0,
                "open": 1,
                "case": "needs-all",
            },
        }),
        json!({
            "technique": "area-colours",
            "marks": [[42, "line"]],
            "reason": {
                "kind": "area-colours",
                "area": { "rectangle": { "top": 3, "left": 0, "bottom": 5, "right": 1 } },
                "dark": 3,
                "light": 3,
                "at_dark": { "need": 1, "drawn": 0, "open": 3, "case": null },
                "at_light": { "need": 1, "drawn": 0, "open": 1, "case": "needs-all" },
            },
        }),
        json!({
            "technique": "what-if",
            "marks": [[46, "cross"]],
            "reason": {
                "kind": "what-if",
                "side": 46,
                "assumed": "line",
                "rounds": [
                    [
                        { "side": 18, "mark": "cross", "technique": "full-cell" },
                        { "side": 19, "mark": "cross", "technique": "full-cell" },
                    ],
                    [
                        { "side": 47, "mark": "line", "technique": "two-open-sides" },
                        { "side": 51, "mark": "line", "technique": "two-open-sides" },
                        { "side": 53, "mark": "line", "technique": "two-open-sides" },
                    ],
                ],
                "conflict": {
                    "kind": "count-exceeded",
                    "line": { "vertical": false, "index": 4 },
                    "count": 4,
                    "drawn": 5,
                },
            },
        }),
        json!({
            "technique": "deep-what-if",
            "marks": [[37, "line"]],
            "reason": {
                "kind": "what-if",
                "side": 37,
                "assumed": "cross",
                "rounds": [
                    [
                        { "side": 5, "mark": "line", "technique": "two-open-sides" },
                        { "side": 6, "mark": "line", "technique": "two-open-sides" },
                        { "side": 10, "mark": "line", "technique": "two-open-sides" },
                        { "side": 43, "mark": "line", "technique": "two-open-sides" },
                    ],
                    [
                        { "side": 32, "mark": "cross", "technique": "no-early-loop" },
                        { "side": 36, "mark": "cross", "technique": "full-cell" },
                    ],
                    [
                        { "side": 2, "mark": "line", "technique": "two-open-sides" },
                        { "side": 7, "mark": "line", "technique": "two-open-sides" },
                        { "side": 42, "mark": "line", "technique": "two-open-sides" },
                    ],
                ],
                "conflict": { "kind": "early-loop", "cells": [0, 1, 2, 3, 9, 8, 7, 6] },
            },
        }),
    ];
    let steps = steps();
    assert_eq!(steps, expected);
    assert_eq!(steps.len(), LADDER.len());
    for (step, rung) in steps.iter().zip(&LADDER) {
        assert_eq!(step["technique"], rung.id);
        // The two what-ifs have one shape of reason.
        let kind = match rung.id {
            "deep-what-if" => "what-if",
            id => id,
        };
        assert_eq!(step["reason"]["kind"], kind);
    }
}

#[test]
fn a_boundary_is_a_number_or_the_frame() {
    let forms = [Boundary::Frame, Boundary::Crossed(4)].map(|b| serde_json::to_value(b).unwrap());
    assert_eq!(forms, [json!("frame"), json!(4)]);
}

#[test]
fn a_part_of_the_board_is_a_list_of_cells() {
    let form = serde_json::to_value(Area::Cells(vec![0, 1, 4])).unwrap();
    assert_eq!(form, json!({ "cells": [0, 1, 4] }));
}

/// Every kind of conflict.
fn conflicts() -> Vec<Value> {
    let line = vertical(3);
    [
        Conflict::TooManyLines { cell: 7, lines: 3 },
        Conflict::TooFewSides { cell: 7, left: 1 },
        Conflict::CountExceeded {
            line,
            count: 4,
            drawn: 5,
        },
        Conflict::CountOutOfReach {
            line,
            count: 4,
            drawn: 1,
            open: 2,
        },
        Conflict::EarlyLoop {
            cells: vec![0, 1, 5, 4],
        },
    ]
    .map(|conflict| serde_json::to_value(conflict).unwrap())
    .to_vec()
}

#[test]
fn the_conflicts() {
    let line = json!({ "vertical": true, "index": 3 });
    let expected = [
        json!({ "kind": "too-many-lines", "cell": 7, "lines": 3 }),
        json!({ "kind": "too-few-sides", "cell": 7, "left": 1 }),
        json!({ "kind": "count-exceeded", "line": line, "count": 4, "drawn": 5 }),
        json!({ "kind": "count-out-of-reach", "line": line, "count": 4, "drawn": 1, "open": 2 }),
        json!({ "kind": "early-loop", "cells": [0, 1, 5, 4] }),
    ];
    assert_eq!(conflicts(), expected);
}

#[test]
fn a_technique_is_its_id() {
    for rung in &LADDER {
        assert_eq!(serde_json::to_value(rung.technique).unwrap(), rung.id);
    }
}

#[test]
fn a_trace_and_its_outcomes() {
    // Four corners.
    let (puzzle, _) = read(
        "
  +---+---+
  | .   . |
  +   +   +
  | .   . |
  +---+---+",
    );
    let form = serde_json::to_value(trace(&puzzle)).unwrap();
    let counts: Vec<Value> = LADDER
        .iter()
        .map(|rung| {
            let steps = if rung.id == "two-open-sides" { 3 } else { 0 };
            json!({ "technique": rung.id, "steps": steps })
        })
        .collect();
    let corner = |cell: usize, marks: Value| {
        json!({
            "technique": "two-open-sides",
            "marks": marks,
            "reason": { "kind": "two-open-sides", "cell": cell },
        })
    };
    let expected = json!({
        "steps": [
            corner(0, json!([[0, "line"], [2, "line"]])),
            corner(1, json!([[3, "line"]])),
            corner(2, json!([[1, "line"]])),
        ],
        "outcome": "solved",
        "solved": true,
        "difficulty": "easy",
        "counts": counts,
        "marks": { "lines": [0, 1, 2, 3], "crosses": [] },
    });
    assert_eq!(form, expected);

    let forms = [Outcome::Stuck, Outcome::Contradiction].map(|o| serde_json::to_value(o).unwrap());
    assert_eq!(forms, [json!("stuck"), json!("contradiction")]);
}

/// The four kinds of hints, on a ring of eight cells around a black one.
fn hints() -> Vec<Value> {
    let (puzzle, board) = read(
        "
  +---+---+---+
  | .   .   . |
  +   +   +   +
  | .   #   . |
  +   +   +   +
  | .   .   . |
  +---+---+---+",
    );
    let solution = Solution::from_ids(3, &[0, 1, 4, 5, 6, 8, 9, 11]).unwrap();
    let mut wrong = board.clone();
    wrong.set(8, Mark::Cross).unwrap();
    wrong.set(1, Mark::Cross).unwrap();
    let mut solved = board.clone();
    for side in solution.lines() {
        solved.set(side, Mark::Line).unwrap();
    }
    let on = |board: &Board| hint(&puzzle, &solution, board).unwrap();
    let reveal = Hint::Reveal {
        side: 4,
        mark: Mark::Line,
    };
    [on(&solved), on(&wrong), on(&board), reveal]
        .map(|hint| serde_json::to_value(hint).unwrap())
        .to_vec()
}

#[test]
fn the_four_hints() {
    let expected = [
        json!({ "kind": "solved" }),
        json!({ "kind": "mistakes", "sides": [1, 8] }),
        json!({
            "kind": "step",
            "technique": "two-open-sides",
            "marks": [[0, "line"], [6, "line"]],
            "reason": { "kind": "two-open-sides", "cell": 0 },
        }),
        json!({ "kind": "reveal", "side": 4, "mark": "line" }),
    ];
    assert_eq!(hints(), expected);
}

/// The blocks of JSON in the README show the forms of the tests above.
#[test]
fn the_readme_shows_the_forms_as_they_are() {
    let readme = include_str!("../../README.md");
    let blocks: Vec<Vec<Value>> = readme
        .split("```json\n")
        .skip(1)
        .map(|rest| rest.split("```").next().unwrap())
        .map(|block| serde_json::from_str(block).unwrap())
        .collect();
    assert_eq!(blocks, [steps(), conflicts(), hints()]);
}
