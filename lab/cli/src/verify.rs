//! `lab verify`: checks a sample file from scratch.
//!
//! Nothing here trusts what `lab samples` wrote. Every puzzle is checked for
//! ids that are off its board before anything is looked up. Every sample's
//! solution is checked against the rules, its uniqueness is proved twice (by
//! the engine's search and, where the board has few enough loops, by listing
//! every loop of the board with the frontier table and testing each against
//! the clues), its tier is measured again, and its steps and small print are
//! compared with what the lab derives for the puzzle: the trace in named
//! techniques.

use lab_core::{Clue, Loop, Puzzle, SideId};
use lab_engine::{Mark, State, solve};
use lab_frontier::{Board, LoopTable, count_loops};
use lab_variants::{VariantId, clue_stats, rule_text};
use serde::Deserialize;
use serde_json::Value;

use crate::samples::describe;
use crate::steps::{steps, techniques_used};
use crate::study::RUNGS;

/// The largest number of loops `lab verify` lists by default: the open 8×8
/// board has 4,638,576.
pub const DEFAULT_ENUMERATION_LIMIT: u128 = 5_000_000;

#[derive(Debug, Deserialize)]
struct FileIn {
    version: u32,
    #[serde(default)]
    variants: Vec<VariantIn>,
    samples: Vec<SampleIn>,
}

#[derive(Debug, Deserialize)]
struct VariantIn {
    id: String,
    #[serde(default)]
    name: Value,
    #[serde(default)]
    rules: Value,
}

#[derive(Debug, Deserialize)]
struct SampleIn {
    id: String,
    variant: String,
    #[serde(default)]
    label: String,
    puzzle: Puzzle,
    solution: Vec<bool>,
    #[serde(default)]
    steps: Vec<Value>,
    #[serde(default)]
    meta: MetaIn,
}

#[derive(Debug, Default, Deserialize)]
struct MetaIn {
    tier: Option<String>,
    clues: Option<String>,
    techniques: Option<String>,
}

/// What `lab verify` found out about one sample.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Report {
    pub id: String,
    /// Reasons the sample is wrong. Empty for a good sample.
    pub problems: Vec<String>,
    /// What was established, for the log.
    pub notes: Vec<String>,
    /// True if the board has too many loops to list, so that only the engine
    /// proved uniqueness.
    pub enumeration_skipped: bool,
}

impl Report {
    pub fn ok(&self) -> bool {
        self.problems.is_empty()
    }
}

/// The clue kinds a variant's puzzles are made of.
fn clue_fits(variant: VariantId, clue: &Clue) -> bool {
    match clue {
        Clue::Wall { .. } => true,
        Clue::Post { .. } => variant == VariantId::Posts,
        Clue::OneWay { .. } | Clue::Arrow { .. } => variant == VariantId::OneWay,
        Clue::LineCount { .. } => variant == VariantId::Fords,
        Clue::Lake { .. } => variant == VariantId::Lakes,
        Clue::Count { .. } => false,
    }
}

/// Lists every loop of the puzzle's board (blocked cells, walls and arrow
/// sides) and counts those that satisfy all clues. `None` if the board has more
/// than `limit` loops; otherwise the number of loops listed, the number of
/// solutions among them and whether `solution` is one of them.
fn enumerate(puzzle: &Puzzle, solution: &Loop, limit: u128) -> Option<(u128, u128, bool)> {
    let board = Board::from_puzzle(puzzle);
    let loops = count_loops(&board);
    if loops > limit {
        return None;
    }
    let table = LoopTable::new(&board);
    let mut solutions = 0;
    let mut seen = false;
    for index in 0..loops {
        let lp = table.nth(index);
        if lp.satisfies_all(puzzle) {
            solutions += 1;
            seen |= lp.lines == solution.lines;
        }
    }
    Some((loops, solutions, seen))
}

/// The `[side, "line" | "cross"]` pairs of a stored step, or what is wrong
/// with them.
fn marks_of(step: &Value) -> Result<Vec<(SideId, bool)>, String> {
    let marks = step
        .get("marks")
        .and_then(Value::as_array)
        .ok_or("has no list of marks")?;
    marks
        .iter()
        .map(|mark| {
            let pair = mark.as_array().filter(|pair| pair.len() == 2);
            let side = pair.and_then(|pair| pair[0].as_u64());
            let name = pair.and_then(|pair| pair[1].as_str());
            match (side, name) {
                (Some(side), Some("line")) => Ok((side as SideId, true)),
                (Some(side), Some("cross")) => Ok((side as SideId, false)),
                (Some(_), Some(other)) => Err(format!("has the unknown mark {other:?}")),
                _ => Err(format!("has the malformed mark {mark}")),
            }
        })
        .collect()
}

/// What the steps say, whatever their order and their reasons: every side the
/// clues leave open is marked once, as in the solution.
fn check_marks(sample: &SampleIn, solution: &Loop, problems: &mut Vec<String>) {
    let givens = State::new(&sample.puzzle);
    let n_sides = solution.lines.len();
    let mut seen = vec![false; n_sides];
    for (number, step) in sample.steps.iter().enumerate() {
        let marks = match marks_of(step) {
            Ok(marks) => marks,
            Err(why) => {
                problems.push(format!("step {number} {why}"));
                continue;
            }
        };
        if marks.is_empty() {
            problems.push(format!("step {number} marks nothing"));
        }
        for (side, line) in marks {
            if side >= n_sides {
                problems.push(format!(
                    "step {number} names side {side}, which is not on the board"
                ));
                continue;
            }
            if line != solution.lines[side] {
                problems.push(format!(
                    "step {number} contradicts the solution on side {side}"
                ));
            }
            if givens.mark(side) != Mark::Unknown {
                problems.push(format!(
                    "step {number} marks side {side}, which the clues already give"
                ));
            }
            if seen[side] {
                problems.push(format!("step {number} marks side {side} a second time"));
            }
            seen[side] = true;
        }
    }
    let open: Vec<SideId> = (0..n_sides)
        .filter(|&side| givens.mark(side) == Mark::Unknown && !seen[side])
        .collect();
    if !open.is_empty() {
        problems.push(format!(
            "the steps leave {} side(s) undecided, the first is side {}",
            open.len(),
            open[0]
        ));
    }
}

/// Measures the tier again: the rung of the ladder of named techniques that
/// the sample names solves the puzzle, and no rung below it does. Returns
/// whether the claim holds.
fn check_tier(
    tier_name: &str,
    puzzle: &Puzzle,
    problems: &mut Vec<String>,
    notes: &mut Vec<String>,
) -> bool {
    let Some(target) = RUNGS.iter().position(|rung| rung.id == tier_name) else {
        problems.push(format!("unknown tier {tier_name:?}"));
        return false;
    };
    if !lab_rate::solvable(puzzle, RUNGS[target].cap) {
        problems.push(format!("not solvable within its tier {tier_name}"));
        return false;
    }
    for easier in &RUNGS[..target] {
        if lab_rate::solvable(puzzle, easier.cap) {
            problems.push(format!(
                "claims tier {tier_name} but is solvable within {}",
                easier.id
            ));
            return false;
        }
    }
    notes.push(format!("tier {tier_name}"));
    true
}

/// Compares the stored steps and small print with what the lab derives for
/// the puzzle: the same marks in the same order, each with the same
/// technique, note and highlights.
fn check_derived(sample: &SampleIn, solution: &Loop, problems: &mut Vec<String>) {
    let (expected, trace) = steps(&sample.puzzle);
    let expected: Vec<Value> = expected
        .iter()
        .map(|step| serde_json::to_value(step).expect("a step is plain data"))
        .collect();
    if sample.steps.len() != expected.len() {
        problems.push(format!(
            "{} steps where the puzzle takes {}",
            sample.steps.len(),
            expected.len()
        ));
    } else if let Some(number) = (0..expected.len()).find(|&i| sample.steps[i] != expected[i]) {
        let what = if sample.steps[number].get("marks") != expected[number].get("marks") {
            "marks"
        } else if sample.steps[number].get("focus") != expected[number].get("focus") {
            "highlights"
        } else {
            "technique or note"
        };
        problems.push(format!(
            "step {number} is not the step the puzzle takes there: its {what} differ"
        ));
    }
    let used = techniques_used(&trace);
    match &sample.meta.techniques {
        Some(text) if *text == used => {}
        Some(text) => problems.push(format!(
            "meta says the techniques {text:?}, the puzzle takes {used:?}"
        )),
        None => problems.push("no techniques in meta".into()),
    }
    let clues = describe(&clue_stats(&sample.puzzle, solution));
    match &sample.meta.clues {
        Some(text) if *text == clues => {}
        Some(text) => problems.push(format!("meta says {text:?}, the clues are {clues:?}")),
        None => problems.push("no clues in meta".into()),
    }
}

fn check_sample(sample: &SampleIn, declared: &[String], limit: u128) -> Report {
    let mut report = Report {
        id: sample.id.clone(),
        problems: Vec::new(),
        notes: Vec::new(),
        enumeration_skipped: false,
    };
    let problems = &mut report.problems;
    let notes = &mut report.notes;
    let puzzle = &sample.puzzle;

    if sample.id.is_empty() {
        problems.push("the sample has no id".into());
    }
    if !declared.contains(&sample.variant) {
        problems.push(format!(
            "its variant {:?} is not declared in the file",
            sample.variant
        ));
    }
    // Nothing is looked up on the board before the ids are known to be on it.
    if let Err(why) = puzzle.validate() {
        problems.push(format!("the puzzle is malformed: {why}"));
        return report;
    }
    let size = format!("{0}×{0}", puzzle.n);
    if !sample.label.starts_with(&size) {
        problems.push(format!(
            "the label {:?} does not start with the size {size}",
            sample.label
        ));
    }
    let variant: Option<VariantId> = sample.variant.parse().ok();
    match variant {
        Some(variant) => {
            if let Some(clue) = puzzle.clues.iter().find(|clue| !clue_fits(variant, clue)) {
                problems.push(format!(
                    "a clue does not belong to the variant {variant}: {clue:?}"
                ));
            }
        }
        None => problems.push(format!("unknown variant {:?}", sample.variant)),
    }

    let solution = match Loop::new(puzzle.n, puzzle.blocked.clone(), sample.solution.clone()) {
        Ok(lp) => lp,
        Err(why) => {
            problems.push(format!("the stored solution is not a loop: {why}"));
            return report;
        }
    };
    if !solution.satisfies_all(puzzle) {
        problems.push("the stored solution breaks a clue".into());
    }

    // First proof: the engine's search.
    let found = solve(puzzle, 2);
    match found.loops.len() {
        1 if found.loops[0].lines == solution.lines => {
            notes.push(format!("unique by search ({} nodes)", found.nodes));
        }
        1 => problems.push("the search finds one solution, but not the stored one".into()),
        0 => problems.push("the search finds no solution".into()),
        _ => problems.push("the search finds a second solution".into()),
    }

    // Second proof: every loop of the board, one by one.
    match enumerate(puzzle, &solution, limit) {
        Some((loops, 1, true)) => {
            notes.push(format!("unique among all {loops} loops of the board"))
        }
        Some((loops, count, seen)) => problems.push(format!(
            "{count} of the {loops} loops of the board satisfy the clues{}",
            if seen {
                ""
            } else {
                ", and the stored solution is not one of them"
            }
        )),
        None => {
            report.enumeration_skipped = true;
            notes.push("too many loops to list".into());
        }
    }

    check_marks(sample, &solution, problems);
    notes.push(format!("{} steps", sample.steps.len()));

    let tier_holds = match &sample.meta.tier {
        Some(tier) => check_tier(tier, puzzle, problems, notes),
        None => {
            problems.push("no tier in meta".into());
            false
        }
    };
    // The steps of a wrong puzzle are not worth a second complaint.
    if tier_holds && problems.is_empty() {
        check_derived(sample, &solution, problems);
    }
    report
}

/// The shape `lab samples` writes, where the generic reader would also take
/// a list for an object.
fn check_shape(doc: &Value) -> Result<(), String> {
    let file = doc.as_object().ok_or("the file is not an object")?;
    if let Some(variants) = file.get("variants") {
        let variants = variants.as_array().ok_or("variants is not a list")?;
        if let Some(i) = variants.iter().position(|v| !v.is_object()) {
            return Err(format!("variant {i} is not an object"));
        }
    }
    let samples = file
        .get("samples")
        .and_then(Value::as_array)
        .ok_or("the file has no list of samples")?;
    if samples.is_empty() {
        return Err("the file has no samples".into());
    }
    for (i, sample) in samples.iter().enumerate() {
        let sample = sample
            .as_object()
            .ok_or_else(|| format!("sample {i} is not an object"))?;
        for key in ["puzzle", "meta"] {
            if sample.get(key).is_some_and(|value| !value.is_object()) {
                return Err(format!("sample {i}: {key} is not an object"));
            }
        }
        if let Some(steps) = sample.get("steps") {
            let steps = steps
                .as_array()
                .ok_or_else(|| format!("sample {i}: steps is not a list"))?;
            if let Some(number) = steps.iter().position(|step| !step.is_object()) {
                return Err(format!("sample {i}: step {number} is not an object"));
            }
        }
    }
    Ok(())
}

/// Compares the name and the rule sentences of the declared variants with the
/// lab's texts. A variant with an arrow among its samples has the sentence
/// about arrows.
fn check_variants(variants: &[VariantIn], samples: &[SampleIn]) -> Vec<String> {
    let mut problems = Vec::new();
    for (i, info) in variants.iter().enumerate() {
        if variants[..i].iter().any(|earlier| earlier.id == info.id) {
            problems.push(format!("the variant {:?} is declared twice", info.id));
        }
        let Ok(variant) = info.id.parse::<VariantId>() else {
            problems.push(format!("the declared variant {:?} is unknown", info.id));
            continue;
        };
        let has_arrows = samples.iter().any(|sample| {
            sample.variant == info.id
                && sample
                    .puzzle
                    .clues
                    .iter()
                    .any(|clue| matches!(clue, Clue::Arrow { .. }))
        });
        let text = rule_text(variant, has_arrows);
        let name = serde_json::json!({"en": text.name_en, "ja": text.name_ja});
        let rules = serde_json::json!({"en": text.rules_en, "ja": text.rules_ja});
        if info.name != name {
            problems.push(format!(
                "the name of the variant {variant} is not the lab's"
            ));
        }
        if info.rules != rules {
            problems.push(format!(
                "the rules of the variant {variant} are not the lab's"
            ));
        }
    }
    problems
}

/// What `lab verify` found out about a sample file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Verdict {
    /// One report per sample, in file order.
    pub samples: Vec<Report>,
    /// What is wrong with the file apart from its samples: the declared
    /// variants and their texts.
    pub problems: Vec<String>,
}

impl Verdict {
    pub fn ok(&self) -> bool {
        self.problems.is_empty() && self.samples.iter().all(Report::ok)
    }
}

/// Checks a sample file and every sample in it. `Err` if the text is not a
/// sample file at all.
pub fn verify(json: &str, limit: u128) -> Result<Verdict, String> {
    let doc: Value = serde_json::from_str(json).map_err(|e| format!("not a sample file: {e}"))?;
    check_shape(&doc).map_err(|why| format!("not a sample file: {why}"))?;
    let file: FileIn =
        serde_json::from_value(doc).map_err(|e| format!("not a sample file: {e}"))?;
    if file.version != 1 {
        return Err(format!("unknown sample file version {}", file.version));
    }
    let declared: Vec<String> = file.variants.iter().map(|v| v.id.clone()).collect();
    let mut reports: Vec<Report> = file
        .samples
        .iter()
        .map(|sample| check_sample(sample, &declared, limit))
        .collect();
    for i in 0..reports.len() {
        if reports[..i].iter().any(|r| r.id == reports[i].id) {
            let id = reports[i].id.clone();
            reports[i]
                .problems
                .push(format!("the id {id:?} is used twice"));
        }
        // Two samples with one solution give each other away.
        let (this, earlier) = (&file.samples[i], &file.samples[..i]);
        if let Some(same) = earlier.iter().find(|other| {
            other.puzzle.n == this.puzzle.n
                && other.puzzle.blocked == this.puzzle.blocked
                && other.solution == this.solution
        }) {
            reports[i]
                .problems
                .push(format!("has the board and the solution of {:?}", same.id));
        }
    }
    Ok(Verdict {
        samples: reports,
        problems: check_variants(&file.variants, &file.samples),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::samples::{Entry, Search, sample_file};

    fn file_of(variants: &[VariantId], plan: &[Entry]) -> Value {
        let search = Search {
            seed: 5,
            boards: 40,
            attempts: 3,
            candidates: 3,
        };
        let (file, missing) = sample_file(variants, plan, &search);
        assert!(missing.is_empty(), "{missing:?}");
        serde_json::to_value(&file).expect("a document")
    }

    /// An easy and a medium puzzle of every variant.
    fn small_file() -> Value {
        let plan = [
            Entry {
                n: 6,
                holes: 0,
                rung: 0,
                tag: "6-easy",
                label: "6×6 Easy",
                stream: 0,
            },
            Entry {
                n: 6,
                holes: 2,
                rung: 1,
                tag: "6-medium",
                label: "6×6 Medium",
                stream: 1,
            },
        ];
        file_of(&VariantId::ALL, &plan)
    }

    /// Puzzles that need a what-if, of the variants that have them on a
    /// small board.
    fn expert_file() -> Value {
        let plan = [Entry {
            n: 6,
            holes: 0,
            rung: 3,
            tag: "6-expert",
            label: "6×6 Expert",
            stream: 0,
        }];
        file_of(&[VariantId::Posts, VariantId::Fords], &plan)
    }

    /// Every complaint about the document, about its samples first.
    fn problems_of(doc: &Value) -> Vec<String> {
        let verdict = verify(&doc.to_string(), DEFAULT_ENUMERATION_LIMIT).expect("a sample file");
        assert_eq!(
            verdict.ok(),
            verdict.problems.is_empty() && verdict.samples.iter().all(Report::ok)
        );
        verdict
            .samples
            .into_iter()
            .flat_map(|r| r.problems)
            .chain(verdict.problems)
            .collect()
    }

    #[track_caller]
    fn assert_complains(doc: &Value, about: &str) {
        let problems = problems_of(doc);
        assert!(
            problems.iter().any(|p| p.contains(about)),
            "no complaint about {about:?} in {problems:?}"
        );
    }

    #[test]
    fn generated_samples_pass_and_are_listed_completely() {
        let doc = small_file();
        let verdict = verify(&doc.to_string(), DEFAULT_ENUMERATION_LIMIT).expect("a sample file");
        assert!(verdict.ok(), "{verdict:?}");
        assert_eq!(verdict.samples.len(), 10);
        for report in &verdict.samples {
            assert!(report.ok(), "{}: {:?}", report.id, report.problems);
            assert!(!report.enumeration_skipped, "{}", report.id);
        }
    }

    #[test]
    fn a_low_limit_skips_the_enumeration_without_failing() {
        let doc = small_file();
        let verdict = verify(&doc.to_string(), 0).expect("a sample file");
        assert!(verdict.ok());
        assert!(verdict.samples.iter().all(|r| r.enumeration_skipped));
    }

    #[test]
    fn damage_is_found() {
        let good = small_file();
        assert!(problems_of(&good).is_empty());

        // A solution with one side flipped is no loop.
        let mut doc = good.clone();
        let first = doc["samples"][0]["solution"][0].as_bool().expect("a flag");
        doc["samples"][0]["solution"][0] = (!first).into();
        assert_complains(&doc, "not a loop");

        // Without its clues a puzzle has many solutions.
        let mut doc = good.clone();
        doc["samples"][2]["puzzle"]["clues"] = serde_json::json!([]);
        assert_complains(&doc, "second solution");
        assert_complains(&doc, "loops of the board satisfy");

        // A step that says the opposite.
        let mut doc = good.clone();
        let mark = doc["samples"][1]["steps"][0]["marks"][0][1]
            .as_str()
            .expect("a mark")
            .to_string();
        doc["samples"][1]["steps"][0]["marks"][0][1] =
            (if mark == "line" { "cross" } else { "line" }).into();
        assert_complains(&doc, "contradicts the solution");

        // A missing step leaves a side open.
        let mut doc = good.clone();
        doc["samples"][1]["steps"]
            .as_array_mut()
            .expect("steps")
            .pop();
        assert_complains(&doc, "undecided");

        // A wrong tier, in both directions, and a tier of another scale.
        let mut doc = good.clone();
        doc["samples"][1]["meta"]["tier"] = "basic".into();
        assert_complains(&doc, "not solvable within");
        let mut doc = good.clone();
        doc["samples"][0]["meta"]["tier"] = "regions".into();
        assert_complains(&doc, "but is solvable within basic");
        let mut doc = good.clone();
        doc["samples"][0]["meta"]["tier"] = "easy".into();
        assert_complains(&doc, "unknown tier \"easy\"");

        // A clue of another variant, and an id used twice.
        let mut doc = good.clone();
        doc["samples"][0]["variant"] = "lakes".into();
        doc["samples"][0]["puzzle"]["clues"]
            .as_array_mut()
            .expect("clues")
            .push(serde_json::json!({"kind": "post", "point": 8, "n": 2}));
        doc["samples"][1]["id"] = doc["samples"][0]["id"].clone();
        assert_complains(&doc, "does not belong");
        assert_complains(&doc, "used twice");

        assert!(verify("{}", 0).is_err());
        assert!(verify(r#"{"version": 2, "samples": []}"#, 0).is_err());
    }

    #[test]
    fn ids_off_the_board_are_reported_and_not_followed() {
        let good = small_file();
        let off_board = [
            serde_json::json!({"kind": "wall", "side": 60}),
            serde_json::json!({"kind": "post", "point": 49, "n": 0}),
            // In a build without overflow checks this point would be read as
            // a side elsewhere on the board.
            serde_json::json!({"kind": "post", "point": 53, "n": 0}),
            serde_json::json!({"kind": "one-way", "side": 77, "forward": true}),
            serde_json::json!({"kind": "arrow", "cell": 36, "dir": "N"}),
            serde_json::json!({"kind": "line-count", "vertical": true, "index": 0, "n": 2}),
            serde_json::json!({"kind": "line-count", "vertical": false, "index": 6, "n": 2}),
            serde_json::json!({"kind": "lake", "cells": [35, 36]}),
            serde_json::json!({"kind": "count", "sides": [1, 60], "n": 1}),
        ];
        for clue in off_board {
            let mut doc = good.clone();
            doc["samples"][0]["puzzle"]["clues"]
                .as_array_mut()
                .expect("clues")
                .push(clue.clone());
            let problems = problems_of(&doc);
            assert_eq!(problems.len(), 1, "{clue}: {problems:?}");
            assert!(
                problems[0].starts_with("the puzzle is malformed: clue"),
                "{clue}: {problems:?}"
            );
        }
        // Sizes without a board, with as many blocked flags as they ask for.
        for n in [0usize, 1, 17] {
            let mut doc = good.clone();
            doc["samples"][0]["puzzle"]["n"] = n.into();
            doc["samples"][0]["puzzle"]["blocked"] = vec![false; n * n].into();
            assert_complains(&doc, "the puzzle is malformed: board size");
        }
        let mut doc = good.clone();
        doc["samples"][0]["puzzle"]["blocked"]
            .as_array_mut()
            .expect("flags")
            .pop();
        assert_complains(&doc, "the puzzle is malformed: 35 blocked flags");
        // The other samples are still looked at.
        let verdict = verify(&doc.to_string(), 0).expect("a sample file");
        assert_eq!(verdict.samples.iter().filter(|r| r.ok()).count(), 9);
    }

    #[test]
    fn steps_are_the_ones_the_puzzle_takes_in_their_order() {
        let good = expert_file();
        assert!(problems_of(&good).is_empty());
        // An expert puzzle has a what-if among its steps.
        let is_what_if = |step: &Value| {
            step["id"]
                .as_str()
                .is_some_and(|id| id.starts_with("what-if"))
        };
        let index = 1;
        let steps = good["samples"][index]["steps"]
            .as_array()
            .expect("steps")
            .clone();
        let with_steps = |steps: Vec<Value>| {
            let mut doc = good.clone();
            doc["samples"][index]["steps"] = steps.into();
            doc
        };

        let mut reversed = steps.clone();
        reversed.reverse();
        assert_complains(&with_steps(reversed), "is not the step the puzzle takes");

        let mut swapped = steps.clone();
        swapped.swap(0, 1);
        assert_complains(&with_steps(swapped), "step 0 is not the step");

        // All marks in one step.
        let all: Vec<Value> = steps
            .iter()
            .flat_map(|step| step["marks"].as_array().expect("marks").clone())
            .collect();
        let mut merged = steps[0].clone();
        merged["marks"] = all.into();
        assert_complains(&with_steps(vec![merged]), "1 steps where the puzzle takes");

        // A what-if passed off as a step of the first technique, with its
        // name or with its id; a step that highlights something else.
        let what_if = steps
            .iter()
            .position(is_what_if)
            .expect("the sample has a what-if");
        assert!(!is_what_if(&steps[0]));
        for key in ["technique", "id", "note"] {
            let mut relabelled = steps.clone();
            relabelled[what_if][key] = steps[0][key].clone();
            assert_complains(&with_steps(relabelled), "technique or note differ");
        }
        let mut moved = steps.clone();
        moved[what_if]["focus"]["sides"] = serde_json::json!([]);
        assert_complains(&with_steps(moved), "its highlights differ");

        // A step that marks nothing.
        let mut padded = steps.clone();
        let mut empty = steps[0].clone();
        empty["marks"] = serde_json::json!([]);
        padded.insert(0, empty);
        let doc = with_steps(padded);
        assert_complains(&doc, "step 0 marks nothing");

        // The small print is derived from the puzzle, too.
        let mut doc = good.clone();
        doc["samples"][index]["meta"]["techniques"] = "basic".into();
        assert_complains(&doc, "meta says the techniques \"basic\"");
        let mut doc = good.clone();
        doc["samples"][index]["meta"]
            .as_object_mut()
            .expect("meta")
            .remove("techniques");
        assert_complains(&doc, "no techniques in meta");
        let mut doc = good.clone();
        doc["samples"][index]["meta"]["clues"] = "no clues".into();
        assert_complains(&doc, "meta says \"no clues\"");
        let mut doc = good.clone();
        doc["samples"][index]["label"] = "16×16 Easy".into();
        assert_complains(&doc, "does not start with the size 6×6");
    }

    #[test]
    fn the_file_has_to_look_like_what_lab_samples_writes() {
        let good = small_file();
        let refused = |doc: &Value| verify(&doc.to_string(), 0).is_err();

        // Lists where objects belong.
        let mut doc = good.clone();
        let sample = doc["samples"][0].clone();
        doc["samples"][0] = serde_json::json!([
            sample["id"],
            sample["variant"],
            sample["label"],
            sample["puzzle"],
            sample["solution"],
            sample["steps"],
            sample["meta"]
        ]);
        assert!(refused(&doc));
        let mut doc = good.clone();
        let puzzle = doc["samples"][0]["puzzle"].clone();
        doc["samples"][0]["puzzle"] =
            serde_json::json!([puzzle["n"], puzzle["blocked"], puzzle["clues"]]);
        assert!(refused(&doc));
        let mut doc = good.clone();
        doc["samples"][0]["meta"] = serde_json::json!(["easy"]);
        assert!(refused(&doc));
        let mut doc = good.clone();
        let marks = doc["samples"][0]["steps"][0]["marks"].clone();
        doc["samples"][0]["steps"][0] = serde_json::json!([marks]);
        assert!(refused(&doc));
        assert!(refused(&serde_json::json!([1, [], good["samples"]])));

        // No samples at all.
        let mut doc = good.clone();
        doc["samples"] = serde_json::json!([]);
        assert!(refused(&doc));

        // An empty id; an undeclared variant, also where nothing is declared.
        let mut doc = good.clone();
        doc["samples"][3]["id"] = "".into();
        assert_complains(&doc, "the sample has no id");
        let mut doc = good.clone();
        doc["variants"] = serde_json::json!([]);
        assert_complains(&doc, "is not declared in the file");
        let mut doc = good.clone();
        doc.as_object_mut().expect("a file").remove("variants");
        assert_complains(&doc, "is not declared in the file");

        // Texts of another variant, a variant declared twice, an unknown one.
        let mut doc = good.clone();
        let (first, second) = (doc["variants"][1].clone(), doc["variants"][3].clone());
        doc["variants"][1]["rules"] = second["rules"].clone();
        doc["variants"][3]["name"] = first["name"].clone();
        assert_complains(&doc, "the rules of the variant posts are not the lab's");
        assert_complains(&doc, "the name of the variant fords is not the lab's");
        let mut doc = good.clone();
        let again = doc["variants"][0].clone();
        doc["variants"]
            .as_array_mut()
            .expect("variants")
            .push(again);
        assert_complains(&doc, "is declared twice");
        let mut doc = good.clone();
        doc["variants"][0]["id"] = "rivers".into();
        assert_complains(&doc, "the declared variant \"rivers\" is unknown");
    }

    #[test]
    fn two_samples_with_one_solution_give_each_other_away() {
        let good = small_file();
        let mut doc = good.clone();
        let mut copy = doc["samples"][0].clone();
        copy["id"] = "a-copy".into();
        doc["samples"].as_array_mut().expect("samples").push(copy);
        let verdict = verify(&doc.to_string(), 0).expect("a sample file");
        let last = verdict.samples.last().expect("the copy");
        assert_eq!(last.problems.len(), 1, "{:?}", last.problems);
        assert!(last.problems[0].starts_with("has the board and the solution of"));
        assert!(verdict.samples[..10].iter().all(Report::ok));
    }
}
