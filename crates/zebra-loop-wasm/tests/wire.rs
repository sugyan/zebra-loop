//! The golden file of the wire format, `tests/data/wire.json`: it is what the code
//! gives, it shows everything that can cross, and the README quotes it.

mod support;

use std::collections::BTreeSet;

use serde_json::Value;
use zebra_loop_core::{Difficulty, Mark};
use zebra_loop_solver::logic::{
    Area, Boundary, Case, Colour, Conflict, Half, Hint, LADDER, MAX_DEEP_ROUNDS, Reason, Step,
};
use zebra_loop_wasm::api::SolveResult;

const FILE: &str = include_str!("data/wire.json");

/// If this fails, what crosses to JavaScript has changed. After a change that is meant,
/// write the file again with the example `wire`.
#[test]
fn the_file_is_what_the_code_gives() {
    let expected = support::wire();
    // Line by line first, for a message that can be read.
    for (line, expected) in FILE.lines().zip(expected.lines()) {
        assert_eq!(line, expected);
    }
    assert_eq!(FILE, expected);
}

/// Names the variants of an enum: a function gives the name of a value, a constant lists
/// all names. A variant without a name does not compile, and a name is in the list as
/// soon as it is given.
macro_rules! variants {
    ($all:ident, $name:ident, $type:ty { $($variant:pat => $id:literal),+ $(,)? }) => {
        const $all: &[&str] = &[$($id),+];
        fn $name(value: &$type) -> &'static str {
            match value { $($variant => $id),+ }
        }
    };
}

variants!(HINTS, hint_id, Hint {
    Hint::Solved => "solved",
    Hint::Mistakes { .. } => "mistakes",
    Hint::Step(_) => "step",
    Hint::Reveal { .. } => "reveal",
});
variants!(STATUSES, status_id, SolveResult {
    SolveResult::Unique { .. } => "unique",
    SolveResult::None => "none",
    SolveResult::Several => "several",
    SolveResult::Unknown => "unknown",
});
variants!(CASES, case_id, Case {
    Case::Reached => "reached",
    Case::NeedsAll => "needs-all",
});
variants!(OPTIONAL_CASES, optional_case_id, Option<Case> {
    Some(Case::Reached) => "reached",
    Some(Case::NeedsAll) => "needs-all",
    None => "null",
});
variants!(BOUNDARIES, boundary_id, Boundary {
    Boundary::Frame => "frame",
    Boundary::Crossed(_) => "a number",
});
variants!(HALVES, half_id, Half {
    Half::Before => "before",
    Half::After => "after",
});
variants!(COLOURS, colour_id, Colour {
    Colour::Dark => "dark",
    Colour::Light => "light",
});
variants!(AREAS, area_id, Area {
    Area::Rectangle { .. } => "rectangle",
    Area::Cells(_) => "cells",
});
variants!(CONFLICTS, conflict_id, Conflict {
    Conflict::TooManyLines { .. } => "too-many-lines",
    Conflict::TooFewSides { .. } => "too-few-sides",
    Conflict::CountExceeded { .. } => "count-exceeded",
    Conflict::CountOutOfReach { .. } => "count-out-of-reach",
    Conflict::EarlyLoop { .. } => "early-loop",
});
variants!(FLAGS, flag_id, bool {
    true => "true",
    false => "false",
});

/// The mark of a step or an assumption, never `Unknown`.
fn mark_id(mark: Mark) -> &'static str {
    match mark {
        Mark::Line => "line",
        Mark::Cross => "cross",
        Mark::Unknown => panic!("a step marks a side"),
    }
}

/// Where something was seen, and what.
type Seen = BTreeSet<(&'static str, String)>;

fn look_at(step: &Step, seen: &mut Seen) {
    let mut see = |place, what: &str| seen.insert((place, what.to_owned()));
    see("technique", step.technique.id());
    for &(_, marked) in &step.marks {
        see("mark", mark_id(marked));
    }
    match &step.reason {
        Reason::FullCell { .. }
        | Reason::TwoOpenSides { .. }
        | Reason::NoEarlyLoop { .. }
        | Reason::WaysThrough { .. }
        | Reason::TwoWaysIn { .. } => {}
        Reason::LineCount { line, case, .. } => {
            see("line-count, vertical", flag_id(&line.vertical));
            see("line-count, case", case_id(case));
        }
        Reason::RowCount {
            column,
            before,
            after,
            case,
            ..
        } => {
            see("row-count, column", flag_id(column));
            see("row-count, before or after", boundary_id(before));
            see("row-count, before or after", boundary_id(after));
            see("row-count, case", case_id(case));
        }
        Reason::LineColours {
            half, colour, case, ..
        } => {
            see("line-colours, half", half_id(half));
            see("line-colours, colour", colour_id(colour));
            see("line-colours, case", case_id(case));
        }
        Reason::AreaColours {
            area,
            at_dark,
            at_light,
            ..
        } => {
            see("area-colours, area", area_id(area));
            see(
                "area-colours, case at dark",
                optional_case_id(&at_dark.case),
            );
            see(
                "area-colours, case at light",
                optional_case_id(&at_light.case),
            );
        }
        Reason::WhatIf {
            assumed,
            rounds,
            conflict,
            ..
        } => {
            see("what-if, assumed", mark_id(*assumed));
            see("what-if, rounds", &rounds.len().to_string());
            see("what-if, conflict", conflict_id(conflict));
            for consequence in rounds.iter().flatten() {
                see("what-if, mark", mark_id(consequence.mark));
                see("what-if, technique", consequence.technique.id());
            }
        }
    }
}

/// Everything that can cross has its example in the file, so that something new does
/// not get in without one.
#[test]
fn the_file_shows_everything_that_can_cross() {
    let mut seen = Seen::new();
    for answer in support::answers() {
        seen.insert(("status", status_id(&answer).to_owned()));
    }
    for hint in support::hints() {
        seen.insert(("hint", hint_id(&hint).to_owned()));
        if let Hint::Step(step) = hint {
            look_at(&step, &mut seen);
        }
    }
    for step in support::other_steps() {
        look_at(&step, &mut seen);
    }

    let techniques = LADDER.map(|rung| rung.id);
    let is_easy = |&&id: &&&str| {
        let rung = LADDER.iter().find(|rung| rung.id == id).unwrap();
        rung.difficulty == Difficulty::Easy
    };
    let easy: Vec<&str> = techniques.iter().filter(is_easy).copied().collect();
    let rounds: Vec<String> = (1..=MAX_DEEP_ROUNDS)
        .map(|rounds| rounds.to_string())
        .collect();
    let rounds: Vec<&str> = rounds.iter().map(String::as_str).collect();
    let marks: &[&str] = &["line", "cross"];
    let expected: [(&str, &[&str]); 19] = [
        ("status", STATUSES),
        ("hint", HINTS),
        ("technique", &techniques),
        ("mark", marks),
        ("line-count, vertical", FLAGS),
        ("line-count, case", CASES),
        ("row-count, column", FLAGS),
        ("row-count, before or after", BOUNDARIES),
        ("row-count, case", CASES),
        ("line-colours, half", HALVES),
        ("line-colours, colour", COLOURS),
        ("line-colours, case", CASES),
        ("area-colours, area", AREAS),
        ("area-colours, case at dark", OPTIONAL_CASES),
        ("area-colours, case at light", OPTIONAL_CASES),
        ("what-if, assumed", marks),
        ("what-if, rounds", &rounds),
        ("what-if, conflict", CONFLICTS),
        ("what-if, technique", &easy),
    ];
    for (place, all) in expected {
        for what in all {
            let entry = (place, (*what).to_owned());
            assert!(seen.contains(&entry), "no example of {place}: {what}");
        }
    }
}

/// The names that the test above goes by are those in the file.
#[test]
fn the_file_shows_every_function_and_difficulty() {
    let file: Value = serde_json::from_str(FILE).unwrap();
    let calls = file["calls"].as_array().unwrap();
    let results = |function: &str| {
        let calls = calls
            .iter()
            .filter(move |call| call["function"] == function);
        calls.map(|call| &call["result"]).collect::<Vec<_>>()
    };
    let values = |function: &str, field: &str| {
        let results = results(function).into_iter();
        let values = results.map(|result| result[field].as_str().unwrap_or("null").to_owned());
        values.collect::<BTreeSet<String>>()
    };
    let set = |names: &[&str]| names.iter().map(|&name| name.to_owned()).collect();

    let difficulties = Difficulty::ALL.map(Difficulty::as_str);
    for n in [6, 8] {
        let made: BTreeSet<&str> = results("generate_puzzle")
            .iter()
            .filter(|result| result["puzzle"]["n"] == n && result["exact"] == true)
            .map(|result| result["difficulty"].as_str().unwrap())
            .collect();
        assert_eq!(made, BTreeSet::from(difficulties), "size {n}");
    }
    let exact: BTreeSet<bool> = results("generate_puzzle")
        .iter()
        .map(|result| result["exact"].as_bool().unwrap())
        .collect();
    assert_eq!(exact, BTreeSet::from([false, true]));
    assert_eq!(values("next_hint", "kind"), set(HINTS));
    assert_eq!(values("solve_puzzle", "status"), set(STATUSES));
    assert_eq!(results("rate_puzzle").len(), 2);
    assert!(values("rate_puzzle", "difficulty").contains("null"));
    assert_eq!(results("generator_version").len(), 1);

    let ladder = file["ladder"].as_array().unwrap();
    assert_eq!(ladder.len(), LADDER.len());
    for (entry, rung) in ladder.iter().zip(LADDER) {
        assert_eq!(entry["technique"], rung.id);
        assert_eq!(entry["difficulty"], rung.difficulty.as_str());
    }
}

/// Whether `part` is `whole` or lies somewhere inside it.
fn contains(whole: &Value, part: &Value) -> bool {
    let inside = |value: &Value| contains(value, part);
    whole == part
        || match whole {
            Value::Array(items) => items.iter().any(inside),
            Value::Object(fields) => fields.values().any(inside),
            _ => false,
        }
}

/// The examples of the README are taken from the file: every item of its JSON blocks.
#[test]
fn the_readme_quotes_the_file() {
    let file: Value = serde_json::from_str(FILE).unwrap();
    let readme = include_str!("../README.md");
    let blocks = readme.split("```json\n").skip(1);
    let mut quoted = 0;
    for block in blocks {
        let (block, _) = block.split_once("```").unwrap();
        let items: Vec<Value> = serde_json::from_str(block).unwrap();
        for item in items {
            assert!(contains(&file, &item), "not in the file: {item}");
            quoted += 1;
        }
    }
    assert!(quoted > 20, "{quoted}");
}
