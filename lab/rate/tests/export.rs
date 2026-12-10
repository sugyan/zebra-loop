//! The serialized form of traces, steps and the ladder, as an exporter
//! writes it.

mod common;

use common::{Family, sample, thinned};
use lab_core::{Clue, Puzzle, Rng64};
use lab_rate::{Cap, LADDER, MEDIUM, PRESETS, Technique, solvable, trace};
use serde_json::{Value, json};

#[test]
fn a_trace_serializes_with_kebab_case_ids() {
    // A 4x4 board with a lake of two cells.
    let mut puzzle = Puzzle::new(4, vec![false; 16]);
    puzzle.clues.push(Clue::Lake { cells: vec![5, 9] });
    let trace = trace(&puzzle, Technique::WhatIfDeep);
    let value = serde_json::to_value(&trace).expect("a trace serializes");

    let first = &value["steps"][0];
    assert_eq!(
        *first,
        json!({
            "technique": "two-exits",
            "marks": [[0, "line"], [12, "line"]],
            "focus": { "cells": [0], "points": [], "sides": [], "clues": [] },
        })
    );
    let steps = value["steps"].as_array().expect("a list of steps");
    assert_eq!(steps.len(), trace.steps.len());
    let lake = steps
        .iter()
        .find(|step| step["technique"] == "count")
        .expect("the lake joins its two cells");
    assert_eq!(lake["kind"], "lake-interior");
    assert_eq!(lake["marks"], json!([[17, "line"]]));
    assert_eq!(lake["focus"]["clues"], json!([0]));
    for (step, json) in trace.steps.iter().zip(steps) {
        assert_eq!(json["technique"], step.technique.id());
        assert_eq!(json.get("kind").is_some(), step.kind.is_some());
        assert_eq!(json.get("depth").is_some(), step.depth.is_some());
    }

    let outcome = if trace.solved { "solved" } else { "stuck" };
    assert_eq!(value["outcome"], outcome);
    assert_eq!(value["solved"], trace.solved);
    assert_eq!(
        value["highest"],
        trace.highest.map_or(Value::Null, |t| json!(t.id()))
    );
    let counts = value["counts"].as_array().expect("a list of counts");
    assert_eq!(counts.len(), LADDER.len());
    assert_eq!(counts[1]["technique"], "two-exits");
    assert_eq!(counts[1]["steps"], trace.steps_of(Technique::TwoExits));
    let lines = value["marks"]["lines"].as_array().expect("a list of sides");
    let crosses = value["marks"]["crosses"].as_array().expect("a list");
    assert!(lines.contains(&json!(0)) && lines.contains(&json!(17)));
    assert!(lines.len() + crosses.len() <= 24);
}

#[test]
fn what_if_steps_carry_their_depth() {
    // With the basic techniques and what-ifs only, some thinned puzzles need
    // a what-if.
    let cap = Cap::through(Technique::Count)
        .with(Technique::WhatIf1)
        .with(Technique::WhatIf2);
    let mut rng = Rng64::new(77);
    let mut what_ifs = 0;
    for _ in 0..30 {
        let lp = sample(6, 0, &mut rng);
        let puzzle = thinned(&lp, Family::Walls, &mut rng, |puzzle| solvable(puzzle, cap));
        let trace = trace(&puzzle, cap);
        assert!(trace.solved);
        let value = serde_json::to_value(&trace).expect("a trace serializes");
        for (step, json) in trace.steps.iter().zip(value["steps"].as_array().unwrap()) {
            match step.depth {
                Some(depth) => {
                    assert_eq!(json["depth"], depth);
                    let id = if depth <= 1 { "what-if-1" } else { "what-if-2" };
                    assert_eq!(json["technique"], id);
                    assert_eq!(json["focus"]["sides"], json!([step.marks[0].side]));
                    what_ifs += 1;
                }
                None => assert!(json.get("depth").is_none()),
            }
        }
    }
    assert!(what_ifs > 0, "no puzzle of the sample needs a what-if");
}

#[test]
fn the_ladder_and_the_presets_serialize() {
    let ladder = serde_json::to_value(LADDER).expect("the ladder serializes");
    let ids: Vec<&str> = ladder
        .as_array()
        .expect("a list of entries")
        .iter()
        .map(|entry| entry["id"].as_str().expect("an id"))
        .collect();
    let expected: Vec<&str> = LADDER.iter().map(|entry| entry.id).collect();
    assert_eq!(ids, expected);
    assert_eq!(ladder[0]["technique"], "full-cell");
    assert_eq!(ladder[0]["tier"], "basic");
    assert_eq!(ladder[13]["technique"], "what-if-1");
    assert_eq!(ladder[13]["tier"], "what-if");
    for entry in ladder.as_array().unwrap() {
        for text in ["name", "explanation"] {
            assert!(entry[text]["en"].is_string() && entry[text]["ja"].is_string());
        }
    }

    let presets = serde_json::to_value(PRESETS).expect("the presets serialize");
    assert_eq!(presets[1]["id"], "medium");
    let cap: Vec<&str> = MEDIUM.cap.techniques().map(Technique::id).collect();
    assert_eq!(presets[1]["cap"], json!(cap));
    assert_eq!(
        serde_json::to_value(Cap::through(Technique::TwoExits)).unwrap(),
        json!(["full-cell", "two-exits"])
    );
}
