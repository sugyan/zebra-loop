//! `lab verify`: checks a sample file from scratch.
//!
//! Nothing here trusts what `lab samples` wrote. Every puzzle is checked for
//! ids that are off its board before anything is looked up. Every sample's
//! solution is checked against the rules, its uniqueness is proved twice (by
//! the engine's search and, where the board has few enough loops, by listing
//! every loop of the board with the frontier table and testing each against
//! the clues), its tier is measured again, and its steps, small print and
//! label are compared with what the lab derives for the puzzle: the trace in
//! named techniques. The texts of the declared variants are compared with the
//! lab's.
//!
//! The page reads a file sample by sample and shows whatever it can read, so
//! the verdict is given sample by sample as well. A sample that cannot be
//! read, in whole or in part, is a wrong sample with a report of its own,
//! named by its id or else by its place in the file, and the samples around
//! it are still checked. A sample also has to be written the way
//! `lab samples` writes it: a reader that takes a list for an object, or a
//! missing list for an empty one, would otherwise approve a puzzle that the
//! page shows differently or not at all. Only a text that is no sample file
//! of this version is turned away as a whole.

use lab_core::{Clue, Loop, Puzzle, SideId};
use lab_engine::{Mark, State, solve};
use lab_frontier::{Board, LoopTable, count_loops};
use lab_variants::{VariantId, When, clue_stats};
use serde::Deserialize;
use serde_json::{Map, Value};

use crate::samples::{Level, Tier, VERSION, VariantInfo, describe, label};
use crate::steps::{steps, techniques_used};
use crate::study::RUNGS;

/// The largest number of loops `lab verify` lists by default: the open 8×8
/// board has 4,638,576.
pub const DEFAULT_ENUMERATION_LIMIT: u128 = 5_000_000;

/// A declared variant, as far as it is there: what is missing is null.
struct VariantIn<'a> {
    id: &'a str,
    name: &'a Value,
    rules: &'a Value,
    tips: &'a Value,
}

/// A sample whose puzzle and solution could be read.
struct SampleIn<'a> {
    /// What names the sample in a complaint about another one.
    name: &'a str,
    /// Empty if the sample has none.
    variant: &'a str,
    label: &'a Value,
    puzzle: Puzzle,
    solution: Vec<bool>,
    steps: &'a [Value],
    meta: MetaIn<'a>,
}

/// The texts of the small print that are there.
#[derive(Default)]
struct MetaIn<'a> {
    tier: Option<&'a str>,
    clues: Option<&'a str>,
    techniques: Option<&'a str>,
}

/// Stands in for an entry that a sample or a variant does not have.
static NULL: Value = Value::Null;

/// What `lab verify` found out about one sample.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Report {
    /// The id of the sample. A sample without an id that can stand on a line
    /// of its own is named by its place in the file, counted from 0.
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
        .as_object()
        .ok_or("is not an object")?
        .get("marks")
        .and_then(Value::as_array)
        .ok_or("has no list of marks")?;
    marks
        .iter()
        .map(|mark| {
            let pair = mark.as_array().filter(|pair| pair.len() == 2);
            let side = pair.and_then(|pair| pair[0].as_u64());
            let name = pair.and_then(|pair| pair[1].as_str());
            let side = side.map(|side| usize::try_from(side).unwrap_or(usize::MAX));
            match (side, name) {
                (Some(side), Some("line")) => Ok((side, true)),
                (Some(side), Some("cross")) => Ok((side, false)),
                (Some(_), Some(other)) => Err(format!("has the unknown mark {other:?}")),
                _ => Err(format!("has the malformed mark {mark}")),
            }
        })
        .collect()
}

/// What the steps say, whatever their order and their reasons: every side the
/// clues leave open is marked once, as in the solution.
fn check_marks(sample: &SampleIn<'_>, solution: &Loop, problems: &mut Vec<String>) {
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

/// Measures the tier again: the tier that the sample names (a rung of the
/// ladder of named techniques, or the tier of colour counts on one side of
/// a numbered grid line) solves the puzzle, and no rung below it does.
/// Returns the tier if the claim holds.
fn check_tier(
    tier_name: &str,
    puzzle: &Puzzle,
    problems: &mut Vec<String>,
    notes: &mut Vec<String>,
) -> Option<Tier> {
    let Some(tier) = Tier::from_id(tier_name) else {
        problems.push(format!("unknown tier {tier_name:?}"));
        return None;
    };
    if !tier.solves(puzzle) {
        problems.push(format!("not solvable within its tier {tier_name}"));
        return None;
    }
    for easier in &RUNGS[..tier.below] {
        if lab_rate::solvable(puzzle, easier.cap) {
            problems.push(format!(
                "claims tier {tier_name} but is solvable within {}",
                easier.id
            ));
            return None;
        }
    }
    notes.push(format!("tier {tier_name}"));
    Some(tier)
}

/// The two languages of a text, with their names for a complaint.
const LANGUAGES: [(&str, &str); 2] = [("en", "English"), ("ja", "Japanese")];

/// The text of an entry in one language, if it has one that is not empty.
fn text_in<'a>(entry: &'a Value, key: &str) -> Option<&'a str> {
    entry
        .get(key)
        .and_then(Value::as_str)
        .filter(|text| !text.is_empty())
}

/// The label has a text in both languages, and each names the size of the
/// board first.
fn check_label(sample: &SampleIn<'_>, problems: &mut Vec<String>) {
    let size = format!("{0}×{0}", sample.puzzle.n);
    for (key, language) in LANGUAGES {
        match text_in(sample.label, key) {
            None => problems.push(format!("the label has no {language} text")),
            Some(text) if !text.starts_with(&size) => problems.push(format!(
                "the label {text:?} does not start with the size {size}"
            )),
            Some(_) => {}
        }
    }
}

/// The number of a sample in its label, if it has one: the whole number
/// after the word for `level` in the English label.
fn number_in(label: &Value, n: usize, level: Level) -> Option<usize> {
    let en = label.get("en")?.as_str()?;
    let rest = en.strip_prefix(&format!("{n}×{n} {} ", level.name().0))?;
    let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
    digits.parse().ok()
}

/// Compares the stored steps, small print and label with what the lab derives
/// for the puzzle: the same marks in the same order, each with the same
/// technique, kind, note and highlights (the clues a step rests on are among
/// them), and under the name the lab gives the step, which for a step at one
/// cell, or a count of colours on one side of a numbered grid line, is that
/// of its technique or that of the argument its note gives; the label of a
/// puzzle of this size and tier with this many blocked cells, numbered or
/// not. The steps are those of the trace with "colour-count" on the regions
/// of the tier.
fn check_derived(sample: &SampleIn<'_>, tier: Tier, solution: &Loop, problems: &mut Vec<String>) {
    let (expected, trace) = steps(&sample.puzzle, tier.areas);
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
        let differs = |key: &str| sample.steps[number].get(key) != expected[number].get(key);
        let what = if differs("marks") {
            "its marks differ"
        } else if differs("focus") {
            "its highlights differ"
        } else if differs("kind") {
            "its kind differs"
        } else {
            "its technique or note differ"
        };
        problems.push(format!(
            "step {number} is not the step the puzzle takes there: {what}"
        ));
    }
    // A text that is missing was a complaint when the sample was read.
    let used = techniques_used(&trace);
    if let Some(text) = sample.meta.techniques.filter(|&text| text != used) {
        problems.push(format!(
            "meta says the techniques {text:?}, the puzzle takes {used:?}"
        ));
    }
    let clues = describe(&clue_stats(&sample.puzzle, solution));
    if let Some(text) = sample.meta.clues.filter(|&text| text != clues) {
        problems.push(format!("meta says {text:?}, the clues are {clues:?}"));
    }
    // Two levels share the first tier, so a tier can have two labels.
    let holes = sample.puzzle.blocked.iter().filter(|&&b| b).count();
    let n = sample.puzzle.n;
    let fits = Level::ALL
        .into_iter()
        .filter(|level| level.tier() == tier)
        .flat_map(|level| {
            let numbers = [None, number_in(sample.label, n, level)];
            numbers.map(|number| label(n, level, number, holes))
        })
        .map(|expected| serde_json::to_value(expected).expect("a text"))
        .any(|expected| *sample.label == expected);
    if !fits {
        problems.push(format!(
            "the label {} is not the lab's for a puzzle of tier {} with {holes} blocked cells",
            sample.label, tier.id
        ));
    }
}

/// Checks a sample that could be read: the report gets what is wrong with it
/// and what was established.
fn check_sample(sample: &SampleIn<'_>, declared: &[&str], limit: u128, report: &mut Report) {
    let problems = &mut report.problems;
    let notes = &mut report.notes;
    let puzzle = &sample.puzzle;

    if !sample.variant.is_empty() && !declared.contains(&sample.variant) {
        problems.push(format!(
            "its variant {:?} is not declared in the file",
            sample.variant
        ));
    }
    // Nothing is looked up on the board before the ids are known to be on it.
    if let Err(why) = puzzle.validate() {
        problems.push(format!("the puzzle is malformed: {why}"));
        return;
    }
    if let Some((first, second)) = repeated_clue(&puzzle.clues) {
        problems.push(format!("clue {second} repeats clue {first}"));
    }
    check_label(sample, problems);
    let variant: Option<VariantId> = sample.variant.parse().ok();
    match variant {
        Some(variant) => {
            if let Some(clue) = puzzle.clues.iter().find(|clue| !clue_fits(variant, clue)) {
                problems.push(format!(
                    "a clue does not belong to the variant {variant}: {clue:?}"
                ));
            }
        }
        None if sample.variant.is_empty() => {}
        None => problems.push(format!("unknown variant {:?}", sample.variant)),
    }

    let solution = match Loop::new(puzzle.n, puzzle.blocked.clone(), sample.solution.clone()) {
        Ok(lp) => lp,
        Err(why) => {
            problems.push(format!("the stored solution is not a loop: {why}"));
            return;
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

    // A sample without a tier was a complaint when it was read. The steps of
    // a wrong puzzle are not worth a second complaint.
    if let Some(tier) = sample.meta.tier {
        match check_tier(tier, puzzle, problems, notes) {
            Some(tier) if problems.is_empty() => {
                check_derived(sample, tier, &solution, problems);
            }
            _ => {}
        }
    }
}

/// The first clue that is in the list a second time, with the place of the
/// first: `lab samples` writes every clue once.
fn repeated_clue(clues: &[Clue]) -> Option<(usize, usize)> {
    (0..clues.len()).find_map(|second| {
        let first = clues[..second]
            .iter()
            .position(|clue| *clue == clues[second])?;
        Some((first, second))
    })
}

/// Whether an id can stand on a line of the log: lower-case letters, digits
/// and hyphens, as `lab samples` writes it.
fn is_plain(id: &str) -> bool {
    let plain = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-';
    !id.is_empty() && id.chars().all(plain)
}

/// The name of the sample in place `index` of the file for the log and for
/// complaints: its id, or its place where the id is missing or would not
/// stand on a line of its own.
fn name_of(sample: &Value, index: usize) -> String {
    match sample.get("id") {
        Some(Value::String(id)) if is_plain(id) => id.clone(),
        Some(Value::String(id)) if !id.is_empty() => format!("sample {index} ({id:?})"),
        _ => format!("sample {index}"),
    }
}

/// The text of an entry of the small print, or a complaint that it is
/// missing or no text.
fn text_of<'a>(
    meta: &'a Map<String, Value>,
    key: &str,
    problems: &mut Vec<String>,
) -> Option<&'a str> {
    match meta.get(key) {
        Some(Value::String(text)) => Some(text),
        None | Some(Value::Null) => {
            problems.push(format!("no {key} in meta"));
            None
        }
        Some(other) => {
            problems.push(format!("meta has {other} for {key}, which is not a text"));
            None
        }
    }
}

/// The id of a sample is its variant, a hyphen and a tag.
fn check_id(fields: &Map<String, Value>, variant: &str, problems: &mut Vec<String>) {
    match fields.get("id") {
        Some(Value::String(id)) if id.is_empty() => problems.push("the sample has no id".into()),
        Some(Value::String(id)) if !is_plain(id) => problems.push(format!(
            "the id {id:?} is not made of lower-case letters, digits and hyphens"
        )),
        Some(Value::String(id)) => {
            let tag = id
                .strip_prefix(variant)
                .and_then(|rest| rest.strip_prefix('-'));
            if !variant.is_empty() && tag.is_none_or(str::is_empty) {
                problems.push(format!(
                    "the id {id:?} is not its variant {variant:?}, a hyphen and a tag"
                ));
            }
        }
        None | Some(Value::Null) => problems.push("the sample has no id".into()),
        Some(other) => problems.push(format!("the id is not a text: {other}")),
    }
}

/// What the reader says is wrong, on one line of the log: it may quote a
/// text of the file, line breaks and all.
fn reason(why: &serde_json::Error) -> String {
    let breaks = |c: char| c.is_control() || c == '\u{2028}' || c == '\u{2029}';
    let on_the_line = |c: char| if breaks(c) { ' ' } else { c };
    why.to_string().chars().map(on_the_line).collect()
}

/// Reads the puzzle of a sample. It has to be written as `lab samples`
/// writes it: the reader would also take a clue as a list of its values, or
/// with entries that are not its own.
fn read_puzzle(stored: Option<&Value>, problems: &mut Vec<String>) -> Option<Puzzle> {
    let Some(stored) = stored else {
        problems.push("the sample has no puzzle".into());
        return None;
    };
    if !stored.is_object() {
        problems.push("the puzzle is not an object".into());
        return None;
    }
    let puzzle: Puzzle = match Puzzle::deserialize(stored) {
        Ok(puzzle) => puzzle,
        Err(why) => {
            problems.push(format!("the puzzle cannot be read: {}", reason(&why)));
            return None;
        }
    };
    let written = serde_json::to_value(&puzzle).expect("a puzzle is plain data");
    if *stored != written {
        let clue = stored["clues"]
            .as_array()
            .zip(written["clues"].as_array())
            .and_then(|(stored, written)| stored.iter().zip(written).find(|(a, b)| a != b));
        problems.push(match clue {
            Some((stored, written)) => {
                format!("the clue {stored} is not written as lab samples writes it: {written}")
            }
            None => "the puzzle has entries that lab samples does not write".into(),
        });
    }
    Some(puzzle)
}

/// Reads the small print of a sample: the tier, the clues and the techniques
/// as texts and the number of the board, and nothing else, because the page
/// shows every entry.
fn read_meta<'a>(stored: Option<&'a Value>, problems: &mut Vec<String>) -> MetaIn<'a> {
    let Some(fields) = stored.and_then(Value::as_object) else {
        problems.push(match stored {
            None => "the sample has no meta".into(),
            Some(_) => "meta is not an object".to_string(),
        });
        return MetaIn::default();
    };
    let known = ["tier", "clues", "techniques", "board"];
    for key in fields.keys().filter(|key| !known.contains(&key.as_str())) {
        problems.push(format!(
            "meta has the entry {key:?}, which is not the lab's"
        ));
    }
    if fields.get("board").and_then(Value::as_u64).is_none() {
        problems.push("no board number in meta".into());
    }
    MetaIn {
        tier: text_of(fields, "tier", problems),
        clues: text_of(fields, "clues", problems),
        techniques: text_of(fields, "techniques", problems),
    }
}

/// Reads a sample and says what is wrong with the way it is written. `None`
/// if there is no puzzle or no solution to check.
fn read_sample<'a>(
    stored: &'a Value,
    name: &'a str,
    problems: &mut Vec<String>,
) -> Option<SampleIn<'a>> {
    let Some(fields) = stored.as_object() else {
        problems.push("the sample is not an object".into());
        return None;
    };
    let variant = match fields.get("variant") {
        Some(Value::String(variant)) if !variant.is_empty() => variant.as_str(),
        Some(Value::String(_)) | Some(Value::Null) | None => {
            problems.push("the sample has no variant".into());
            ""
        }
        Some(other) => {
            problems.push(format!("the variant is not a text: {other}"));
            ""
        }
    };
    check_id(fields, variant, problems);
    let puzzle = read_puzzle(fields.get("puzzle"), problems);
    let solution = match fields.get("solution") {
        None => {
            problems.push("the sample has no solution".into());
            None
        }
        Some(stored) => Vec::<bool>::deserialize(stored)
            .map_err(|why| {
                problems.push(format!("the solution cannot be read: {}", reason(&why)));
            })
            .ok(),
    };
    let steps = match fields.get("steps") {
        None => {
            problems.push("the sample has no steps".into());
            &[]
        }
        Some(Value::Array(steps)) => steps.as_slice(),
        Some(_) => {
            problems.push("the steps are not a list".into());
            &[]
        }
    };
    let meta = read_meta(fields.get("meta"), problems);
    Some(SampleIn {
        name,
        variant,
        label: fields.get("label").unwrap_or(&NULL),
        puzzle: puzzle?,
        solution: solution?,
        steps,
        meta,
    })
}

/// Reads the declared variants. One that is no object or has no id is a
/// complaint and declares nothing.
fn read_variants<'a>(stored: Option<&'a Value>, problems: &mut Vec<String>) -> Vec<VariantIn<'a>> {
    let entries = match stored {
        None => return Vec::new(),
        Some(Value::Array(entries)) => entries,
        Some(_) => {
            problems.push("the variants are not a list".into());
            return Vec::new();
        }
    };
    let mut variants = Vec::new();
    for (number, entry) in entries.iter().enumerate() {
        let Some(fields) = entry.as_object() else {
            problems.push(format!("variant {number} is not an object"));
            continue;
        };
        let Some(id) = fields.get("id").and_then(Value::as_str) else {
            problems.push(format!("variant {number} has no id"));
            continue;
        };
        let entry = |key: &str| fields.get(key).unwrap_or(&NULL);
        variants.push(VariantIn {
            id,
            name: entry("name"),
            rules: entry("rules"),
            tips: entry("tips"),
        });
    }
    variants
}

/// The shape of the rules or the tips of a variant (`what` says which, in the
/// singular): a list of entries, each with a text in both languages.
fn check_texts(entries: &Value, what: &str, id: &str, problems: &mut Vec<String>) {
    let Some(entries) = entries.as_array() else {
        problems.push(format!("the {what}s of the variant {id:?} are not a list"));
        return;
    };
    for (number, entry) in entries.iter().enumerate() {
        for (key, language) in LANGUAGES {
            if text_in(entry, key).is_none() {
                problems.push(format!(
                    "{what} {number} of the variant {id:?} has no {language} text"
                ));
            }
        }
    }
}

/// A rule or a tip (`what` says which) may name the condition under which it
/// is shown: one of [`When`].
fn check_conditions(entries: &Value, what: &str, id: &str, problems: &mut Vec<String>) {
    let known = |when: &Value| When::ALL.iter().any(|condition| when == condition.id());
    for (number, entry) in entries.as_array().into_iter().flatten().enumerate() {
        if let Some(when) = entry.get("when").filter(|&when| !known(when)) {
            problems.push(format!(
                "{what} {number} of the variant {id:?} has the unknown condition {when}"
            ));
        }
    }
}

/// Checks the declared variants: the shape of their rules and tips, and that
/// name, rules and tips are the lab's texts for the variant. Tips that are
/// left out are no tips, as the page reads them.
fn check_variants(variants: &[VariantIn<'_>], problems: &mut Vec<String>) {
    let no_tips = Value::Array(Vec::new());
    for (i, info) in variants.iter().enumerate() {
        if variants[..i].iter().any(|earlier| earlier.id == info.id) {
            problems.push(format!("the variant {:?} is declared twice", info.id));
        }
        let tips = if info.tips.is_null() {
            &no_tips
        } else {
            info.tips
        };
        for (entries, what) in [(info.rules, "rule"), (tips, "tip")] {
            check_texts(entries, what, info.id, problems);
            check_conditions(entries, what, info.id, problems);
        }
        let Ok(variant) = info.id.parse::<VariantId>() else {
            problems.push(format!("the declared variant {:?} is unknown", info.id));
            continue;
        };
        let lab = serde_json::to_value(VariantInfo::of(variant)).expect("texts are plain data");
        if *info.name != lab["name"] {
            problems.push(format!(
                "the name of the variant {variant} is not the lab's"
            ));
        }
        if *info.rules != lab["rules"] {
            problems.push(format!(
                "the rules of the variant {variant} are not the lab's"
            ));
        }
        if *tips != lab["tips"] {
            problems.push(format!(
                "the tips of the variant {variant} are not the lab's"
            ));
        }
    }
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
/// sample file at all (no object with a list of samples in it) or one of
/// another version. A file of version 1 has its rules and labels in an older
/// shape and with the texts of then, so every variant and every sample in it
/// would be wrong: it is turned away as a whole. Whatever else is wrong is
/// in the verdict.
pub fn verify(json: &str, limit: u128) -> Result<Verdict, String> {
    let doc: Value = serde_json::from_str(json).map_err(|e| format!("not a sample file: {e}"))?;
    let file = doc
        .as_object()
        .ok_or("not a sample file: the file is not an object")?;
    let version = file
        .get("version")
        .ok_or("not a sample file: the file has no version")?;
    match version.as_u64() {
        Some(version) if version == u64::from(VERSION) => {}
        Some(1) => {
            return Err(
                "a sample file of version 1, which has rules and labels in an older shape: \
                 write it again with lab samples"
                    .into(),
            );
        }
        Some(other) => return Err(format!("unknown sample file version {other}")),
        None => {
            return Err(format!(
                "not a sample file: the version {version} is not a whole number"
            ));
        }
    }
    let stored = file
        .get("samples")
        .and_then(Value::as_array)
        .filter(|samples| !samples.is_empty())
        .ok_or("not a sample file: the file has no list of samples")?;

    let mut problems = Vec::new();
    let variants = read_variants(file.get("variants"), &mut problems);
    check_variants(&variants, &mut problems);
    let declared: Vec<&str> = variants.iter().map(|variant| variant.id).collect();

    let names: Vec<String> = stored
        .iter()
        .enumerate()
        .map(|(index, sample)| name_of(sample, index))
        .collect();
    let mut reports = Vec::new();
    let mut samples: Vec<Option<SampleIn<'_>>> = Vec::new();
    for (i, value) in stored.iter().enumerate() {
        let mut report = Report {
            id: names[i].clone(),
            problems: Vec::new(),
            notes: Vec::new(),
            enumeration_skipped: false,
        };
        let sample = read_sample(value, &names[i], &mut report.problems);
        if let Some(sample) = &sample {
            check_sample(sample, &declared, limit, &mut report);
        }
        let id = value.get("id").and_then(Value::as_str);
        if let Some(id) = id.filter(|id| !id.is_empty()) {
            let same = |other: &Value| other.get("id").and_then(Value::as_str) == Some(id);
            if stored[..i].iter().any(same) {
                report.problems.push(format!("the id {id:?} is used twice"));
            }
        }
        // Two samples with one solution give each other away.
        if let Some(this) = &sample {
            let same = samples.iter().flatten().find(|other| {
                other.puzzle.n == this.puzzle.n
                    && other.puzzle.blocked == this.puzzle.blocked
                    && other.solution == this.solution
            });
            if let Some(same) = same {
                report
                    .problems
                    .push(format!("has the board and the solution of {}", same.name));
            }
        }
        reports.push(report);
        samples.push(sample);
    }
    Ok(Verdict {
        samples: reports,
        problems,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::samples::{Entry, LINE_PLAN, Search, sample_file};
    use serde_json::json;

    fn file_of(variants: &[VariantId], plan: &[Entry]) -> Value {
        let search = Search {
            seed: 5,
            boards: 40,
            attempts: 3,
            candidates: 3,
        };
        let (file, missing) = sample_file(variants, plan, &[], &search);
        assert!(missing.is_empty(), "{missing:?}");
        serde_json::to_value(&file).expect("a document")
    }

    /// An easy and a medium puzzle of every variant.
    fn small_file() -> Value {
        let plan = [
            Entry {
                n: 6,
                holes: 0,
                level: Level::Easy,
                tag: "6-easy",
                stream: 0,
            },
            Entry {
                n: 6,
                holes: 2,
                level: Level::Medium,
                tag: "6-medium",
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
            level: Level::Expert,
            tag: "6-expert",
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

        // A variant that the lab does not have, declared or not.
        let mut doc = good.clone();
        doc["samples"][0]["variant"] = "rivers".into();
        doc["samples"][0]["id"] = "rivers-6-easy".into();
        assert_eq!(
            problems_of(&doc),
            [
                "its variant \"rivers\" is not declared in the file",
                "unknown variant \"rivers\""
            ]
        );
        doc["variants"][0]["id"] = "rivers".into();
        assert_complains(&doc, "unknown variant \"rivers\"");

        // No tier at all.
        let mut doc = good.clone();
        doc["samples"][1]["meta"]
            .as_object_mut()
            .expect("meta")
            .remove("tier");
        assert_eq!(problems_of(&doc), ["no tier in meta"]);
    }

    /// The fairly hard sample of line counts with black cells, alone in its
    /// file.
    fn fairly_hard_file() -> Value {
        let lines = &LINE_PLAN[2..3];
        let (file, missing) = sample_file(&[VariantId::Fords], &[], lines, &Search::default());
        assert!(missing.is_empty(), "{missing:?}");
        serde_json::to_value(&file).expect("a document")
    }

    #[test]
    fn a_fairly_hard_sample_is_checked_in_the_mode_of_its_tier() {
        let good = fairly_hard_file();
        let sample = &good["samples"][0];
        assert_eq!(sample["id"], "fords-8-fairly-hard-3");
        assert_eq!(sample["meta"]["tier"], "lines");
        let verdict = verify(&good.to_string(), 0).expect("a sample file");
        assert!(verdict.ok(), "{verdict:?}");
        assert!(verdict.samples[0].notes.contains(&"tier lines".to_string()));

        // The steps of the trace with colour counts anywhere, or on every
        // band between numbered grid lines, are not its steps, nor is a
        // step on one side of a grid line under the name of the technique.
        let puzzle: Puzzle = serde_json::from_value(sample["puzzle"].clone()).expect("a puzzle");
        for areas in [lab_rate::Areas::All, lab_rate::Areas::NumberedBands] {
            let (other, _) = steps(&puzzle, areas);
            let other = serde_json::to_value(other).expect("steps");
            assert_ne!(other, sample["steps"], "{areas:?}");
            let mut doc = good.clone();
            doc["samples"][0]["steps"] = other;
            assert_complains(&doc, "is not the step the puzzle takes");
        }
        let count = sample["steps"]
            .as_array()
            .expect("steps")
            .iter()
            .position(|step| step["id"] == "colour-count")
            .expect("a count of colours");
        assert_eq!(
            sample["steps"][count]["technique"],
            json!({"en": "Colours along a line", "ja": "格子線の色分け"})
        );
        let mut doc = good.clone();
        doc["samples"][0]["steps"][count]["technique"] =
            json!({"en": "Colour count", "ja": "市松の数え上げ"});
        assert_complains(&doc, "technique or note differ");

        // The label of its level, with a number or without, the same in
        // both languages, and with its black cells.
        assert_eq!(
            sample["label"],
            json!({"en": "8×8 Fairly hard 3, 2 black cells", "ja": "8×8 ややむずかしい 3・黒マス2個"})
        );
        let with_label = |label: Value| {
            let mut doc = good.clone();
            doc["samples"][0]["label"] = label;
            doc
        };
        for fine in [
            json!({"en": "8×8 Fairly hard, 2 black cells", "ja": "8×8 ややむずかしい・黒マス2個"}),
            json!({"en": "8×8 Fairly hard 1, 2 black cells", "ja": "8×8 ややむずかしい 1・黒マス2個"}),
        ] {
            assert!(problems_of(&with_label(fine.clone())).is_empty(), "{fine}");
        }
        let not_the_labs = "is not the lab's for a puzzle of tier lines with 2 blocked cells";
        for wrong in [
            json!({"en": "8×8 Hard 3, 2 black cells", "ja": "8×8 むずかしい 3・黒マス2個"}),
            json!({"en": "8×8 Medium, 2 black cells", "ja": "8×8 ふつう・黒マス2個"}),
            json!({"en": "8×8 Fairly hard 3, 2 black cells", "ja": "8×8 ややむずかしい 2・黒マス2個"}),
            json!({"en": "8×8 Fairly hard 3, 2 black cells", "ja": "8×8 むずかしい 3・黒マス2個"}),
            json!({"en": "8×8 Fairly hard 3", "ja": "8×8 ややむずかしい 3"}),
            json!({"en": "8×8 Fairly hard 03, 2 black cells", "ja": "8×8 ややむずかしい 03・黒マス2個"}),
        ] {
            assert_complains(&with_label(wrong), not_the_labs);
        }

        // Its tier: no other name will do, and the tier of lines is no
        // tier for a puzzle that a lower rung solves or that it does not.
        let with_tier = |doc: &Value, index: usize, tier: &str| {
            let mut doc = doc.clone();
            doc["samples"][index]["meta"]["tier"] = tier.into();
            doc
        };
        assert_complains(
            &with_tier(&good, 0, "numbered-bands"),
            "unknown tier \"numbered-bands\"",
        );
        assert_complains(
            &with_tier(&good, 0, "local"),
            "not solvable within its tier local",
        );
        // The rung of the regions solves it too, but its label and its steps
        // are not of that rung.
        assert_complains(&with_tier(&good, 0, "regions"), "of tier regions");
        let small = small_file();
        assert_eq!(small["samples"][7]["id"], "fords-6-medium");
        assert_complains(
            &with_tier(&small, 7, "lines"),
            "claims tier lines but is solvable within local",
        );
        let expert = expert_file();
        assert_eq!(expert["samples"][1]["id"], "fords-6-expert");
        assert_complains(
            &with_tier(&expert, 1, "lines"),
            "not solvable within its tier lines",
        );
    }

    #[test]
    fn a_file_of_another_version_is_turned_away() {
        let good = small_file();
        assert_eq!(good["version"], 2);
        let refusal = |doc: &Value| verify(&doc.to_string(), 0).expect_err("not checked");

        // The file as version 1 had it: the rules as one list per language,
        // no tips, a label in English only.
        let mut old = good.clone();
        old["version"] = 1.into();
        for variant in old["variants"].as_array_mut().expect("variants") {
            let rules = variant["rules"].as_array().expect("entries").clone();
            let list = |key: &str| -> Vec<Value> { rules.iter().map(|r| r[key].clone()).collect() };
            variant["rules"] = json!({"en": list("en"), "ja": list("ja")});
            variant.as_object_mut().expect("a variant").remove("tips");
        }
        for sample in old["samples"].as_array_mut().expect("samples") {
            sample["label"] = sample["label"]["en"].clone();
        }
        let why = refusal(&old);
        assert!(
            why.contains("version 1") && why.contains("lab samples"),
            "{why}"
        );
        // Under the number 2 the same file is taken apart.
        old["version"] = 2.into();
        assert_complains(&old, "the label has no English text");
        assert_complains(&old, "the label has no Japanese text");
        assert_complains(&old, "the rules of the variant \"lakes\" are not a list");
        assert_complains(&old, "the tips of the variant oneway are not the lab's");

        // Any other number, or none.
        let mut doc = good.clone();
        doc["version"] = 3.into();
        assert_eq!(refusal(&doc), "unknown sample file version 3");
        doc["version"] = "2".into();
        assert!(refusal(&doc).starts_with("not a sample file"));
        doc.as_object_mut().expect("a file").remove("version");
        assert!(refusal(&doc).contains("version"));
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

        // A count that is said to be of another kind or of none, and one
        // that rests on another clue or on none.
        let count = steps
            .iter()
            .position(|step| step["id"] == "count")
            .expect("the sample has a count");
        assert_eq!(steps[count]["kind"], "line-count");
        assert!(steps[what_if].get("kind").is_none());
        let mut renamed = steps.clone();
        renamed[count]["kind"] = "post".into();
        assert_complains(&with_steps(renamed), "its kind differs");
        let mut unnamed = steps.clone();
        unnamed[count]
            .as_object_mut()
            .expect("a step")
            .remove("kind");
        assert_complains(&with_steps(unnamed), "its kind differs");
        let mut named = steps.clone();
        named[what_if]["kind"] = "post".into();
        assert_complains(&with_steps(named), "its kind differs");
        let clue = steps[count]["focus"]["clues"][0]
            .as_u64()
            .expect("a count rests on its clue");
        let mut other = steps.clone();
        other[count]["focus"]["clues"] = serde_json::json!([clue + 1]);
        assert_complains(&with_steps(other), "its highlights differ");
        let mut none = steps.clone();
        none[count]["focus"]["clues"] = serde_json::json!([]);
        assert_complains(&with_steps(none), "its highlights differ");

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
    }

    #[test]
    fn a_step_goes_by_the_name_the_lab_gives_it() {
        let good = small_file();
        let index = 5;
        assert_eq!(good["samples"][index]["id"], "oneway-6-medium");
        let steps = good["samples"][index]["steps"]
            .as_array()
            .expect("steps")
            .clone();
        let with_name = |step: usize, name: &Value| {
            let mut doc = good.clone();
            doc["samples"][index]["steps"][step]["technique"] = name.clone();
            doc
        };
        let differs = "technique or note differ";

        // The step of "cell-patterns" is the argument of the first tip and
        // goes by its name, under the id of its technique. Under the name
        // of the technique it is not the step the lab writes.
        let door = steps
            .iter()
            .position(|step| step["id"] == "cell-patterns")
            .expect("the sample has a step at one cell");
        let door_name = json!({"en": "One way in, one way out", "ja": "入口と出口は1つずつ"});
        assert_eq!(steps[door]["technique"], door_name);
        let ladder_name = json!({"en": "Cell patterns", "ja": "マスのパターン"});
        assert_complains(&with_name(door, &ladder_name), differs);
        // One name in each language is no name either.
        let mixed = json!({"en": door_name["en"], "ja": ladder_name["ja"]});
        assert_complains(&with_name(door, &mixed), differs);

        // No step of another technique goes by the name of the argument.
        let block = steps
            .iter()
            .position(|step| step["id"] == "block-patterns")
            .expect("the sample has a step at a block");
        assert_eq!(steps[block]["technique"]["en"], "Block patterns");
        assert_complains(&with_name(block, &door_name), differs);
        assert_complains(&with_name(block, &ladder_name), differs);
    }

    #[test]
    fn a_label_names_the_puzzle_in_both_languages() {
        let good = small_file();
        let with_label = |index: usize, label: Value| {
            let mut doc = good.clone();
            doc["samples"][index]["label"] = label;
            doc
        };
        assert_eq!(
            good["samples"][0]["label"],
            json!({"en": "6×6 Easy", "ja": "6×6 やさしい"})
        );

        // A text in each language, also where the label is plain text as in
        // version 1.
        let doc = with_label(0, json!({"en": "6×6 Easy", "ja": ""}));
        assert_eq!(problems_of(&doc), ["the label has no Japanese text"]);
        let doc = with_label(0, json!({"ja": "6×6 やさしい"}));
        assert_eq!(problems_of(&doc), ["the label has no English text"]);
        let doc = with_label(0, "6×6 Easy".into());
        assert_complains(&doc, "the label has no English text");
        assert_complains(&doc, "the label has no Japanese text");
        let mut doc = good.clone();
        doc["samples"][0]
            .as_object_mut()
            .expect("a sample")
            .remove("label");
        assert_complains(&doc, "the label has no Japanese text");

        // The size comes first.
        let doc = with_label(0, json!({"en": "16×16 Easy", "ja": "6×6 やさしい"}));
        assert_complains(
            &doc,
            "the label \"16×16 Easy\" does not start with the size 6×6",
        );
        let doc = with_label(0, json!({"en": "6×6 Easy", "ja": "やさしい 6×6"}));
        assert_complains(
            &doc,
            "the label \"やさしい 6×6\" does not start with the size 6×6",
        );

        // The words are those of the puzzle's tier, the same in both
        // languages, and the black cells are counted.
        let not_the_labs = "is not the lab's for a puzzle of tier";
        let doc = with_label(0, json!({"en": "6×6 Hard", "ja": "6×6 むずかしい"}));
        assert_complains(&doc, "of tier basic with 0 blocked cells");
        let doc = with_label(0, json!({"en": "6×6 Easy", "ja": "6×6 ふつう"}));
        assert_complains(&doc, not_the_labs);
        let doc = with_label(
            0,
            json!({"en": "6×6 Easy, 2 black cells", "ja": "6×6 やさしい・黒マス2個"}),
        );
        assert_complains(&doc, not_the_labs);
        assert_eq!(
            good["samples"][1]["label"],
            json!({"en": "6×6 Medium, 2 black cells", "ja": "6×6 ふつう・黒マス2個"})
        );
        let doc = with_label(1, json!({"en": "6×6 Medium", "ja": "6×6 ふつう"}));
        assert_complains(&doc, "of tier local with 2 blocked cells");
        // A puzzle of the first tier may be a tutorial or an easy one, but
        // not one in English and the other in Japanese.
        let doc = with_label(0, json!({"en": "6×6 Tutorial", "ja": "6×6 チュートリアル"}));
        assert!(problems_of(&doc).is_empty());
        let doc = with_label(0, json!({"en": "6×6 Tutorial", "ja": "6×6 やさしい"}));
        assert_complains(&doc, not_the_labs);
    }

    #[test]
    fn rules_and_tips_are_entries_with_both_texts() {
        let good = small_file();
        let ids: Vec<&str> = good["variants"]
            .as_array()
            .expect("variants")
            .iter()
            .map(|variant| variant["id"].as_str().expect("an id"))
            .collect();
        assert_eq!(ids, ["walls", "posts", "oneway", "fords", "lakes"]);
        let (walls, posts, oneway) = (0, 1, 2);

        // A rule without one of its texts.
        let mut doc = good.clone();
        doc["variants"][posts]["rules"][3]["ja"] = "".into();
        assert_complains(&doc, "rule 3 of the variant \"posts\" has no Japanese text");
        assert_complains(&doc, "the rules of the variant posts are not the lab's");
        let mut doc = good.clone();
        doc["variants"][posts]["rules"][3]
            .as_object_mut()
            .expect("a rule")
            .remove("en");
        assert_complains(&doc, "rule 3 of the variant \"posts\" has no English text");
        let mut doc = good.clone();
        doc["variants"][walls]["rules"][0] = "Draw one closed loop.".into();
        assert_complains(&doc, "rule 0 of the variant \"walls\" has no English text");
        assert_complains(&doc, "rule 0 of the variant \"walls\" has no Japanese text");

        // A condition that is none of the four, also where it is not a word.
        let mut doc = good.clone();
        doc["variants"][walls]["rules"][2]["when"] = "night".into();
        assert_complains(
            &doc,
            "rule 2 of the variant \"walls\" has the unknown condition \"night\"",
        );
        doc["variants"][walls]["rules"][2]["when"] = 7.into();
        assert_complains(
            &doc,
            "rule 2 of the variant \"walls\" has the unknown condition 7",
        );
        // A known condition on the wrong sentence, or a condition left out,
        // makes the rules other than the lab's.
        let not_the_labs = ["the rules of the variant walls are not the lab's"];
        let mut doc = good.clone();
        doc["variants"][walls]["rules"][2]["when"] = "arrows".into();
        assert_eq!(problems_of(&doc), not_the_labs);
        let mut doc = good.clone();
        doc["variants"][walls]["rules"][0]
            .as_object_mut()
            .expect("a rule")
            .remove("when");
        assert_eq!(problems_of(&doc), not_the_labs);
        // The rules as version 1 had them, and no rules at all.
        let mut doc = good.clone();
        doc["variants"][walls]["rules"] = json!({"en": ["A sentence."], "ja": ["一文。"]});
        assert_complains(&doc, "the rules of the variant \"walls\" are not a list");
        let mut doc = good.clone();
        doc["variants"][walls]
            .as_object_mut()
            .expect("a variant")
            .remove("rules");
        assert_complains(&doc, "the rules of the variant \"walls\" are not a list");

        // Tips have both texts, too.
        assert_eq!(
            good["variants"][oneway]["tips"].as_array().map(Vec::len),
            Some(4)
        );
        let mut doc = good.clone();
        doc["variants"][oneway]["tips"][0]["en"] = "".into();
        assert_complains(&doc, "tip 0 of the variant \"oneway\" has no English text");
        let mut doc = good.clone();
        doc["variants"][oneway]["tips"] = "none".into();
        assert_complains(&doc, "the tips of the variant \"oneway\" are not a list");
        // A tip may have a condition as a rule may, and of the same four:
        // the tip of corner numbers beside a wall has one.
        let beside_a_wall = good["variants"][posts]["tips"]
            .as_array()
            .expect("tips")
            .iter()
            .position(|tip| {
                tip["en"]
                    .as_str()
                    .is_some_and(|en| en.contains("beside a wall"))
            })
            .expect("the tip beside a wall");
        assert_eq!(beside_a_wall, 2);
        assert_eq!(
            good["variants"][posts]["tips"][beside_a_wall]["when"],
            "walls"
        );
        let mut doc = good.clone();
        doc["variants"][posts]["tips"][beside_a_wall]["when"] = "night".into();
        assert_complains(
            &doc,
            "tip 2 of the variant \"posts\" has the unknown condition \"night\"",
        );
        doc["variants"][posts]["tips"][beside_a_wall]["when"] = json!(["walls"]);
        assert_complains(
            &doc,
            "tip 2 of the variant \"posts\" has the unknown condition [\"walls\"]",
        );
        // A known condition on the wrong tip, or a condition left out, makes
        // the tips other than the lab's.
        let not_the_labs = ["the tips of the variant posts are not the lab's"];
        let mut doc = good.clone();
        assert!(doc["variants"][posts]["tips"][0].get("when").is_none());
        doc["variants"][posts]["tips"][0]["when"] = "walls".into();
        assert_eq!(problems_of(&doc), not_the_labs);
        let mut doc = good.clone();
        doc["variants"][posts]["tips"][beside_a_wall]
            .as_object_mut()
            .expect("a tip")
            .remove("when");
        assert_eq!(problems_of(&doc), not_the_labs);
        // The lab's tips have to be there, and no others.
        let mut doc = good.clone();
        doc["variants"][oneway]
            .as_object_mut()
            .expect("a variant")
            .remove("tips");
        assert_eq!(
            problems_of(&doc),
            ["the tips of the variant oneway are not the lab's"]
        );
        let mut doc = good.clone();
        doc["variants"][walls]["tips"] = json!([{"en": "A tip of its own.", "ja": "独自のコツ。"}]);
        assert_eq!(
            problems_of(&doc),
            ["the tips of the variant walls are not the lab's"]
        );
    }

    #[test]
    fn a_text_that_is_no_sample_file_is_turned_away() {
        let good = small_file();
        let refusal = |text: &str| verify(text, 0).expect_err("not checked");
        let no_file = "not a sample file";
        assert!(refusal("").starts_with(no_file));
        assert!(refusal("{\"version\": 2,").starts_with(no_file));
        assert!(refusal("null").starts_with(no_file));
        assert!(refusal("{}").starts_with(no_file));
        // The entries of the file as a list.
        let list = json!([2, good["variants"], good["samples"]]);
        assert!(refusal(&list.to_string()).starts_with(no_file));
        // No samples at all, or something else under their name.
        for samples in [json!([]), json!({}), json!(null), json!("none")] {
            let mut doc = good.clone();
            doc["samples"] = samples;
            assert_eq!(
                refusal(&doc.to_string()),
                "not a sample file: the file has no list of samples"
            );
        }
        let mut doc = good.clone();
        doc.as_object_mut().expect("a file").remove("samples");
        assert!(refusal(&doc.to_string()).starts_with(no_file));
    }

    #[test]
    fn the_declared_variants_are_the_labs() {
        let good = small_file();

        // An undeclared variant, also where nothing is declared.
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

        // What is no declaration declares nothing: the samples of the variant
        // are wrong with it, and the rest of the file is still checked.
        let verdict_of = |doc: &Value| verify(&doc.to_string(), 0).expect("a sample file");
        let mut doc = good.clone();
        let walls = doc["variants"][0].clone();
        doc["variants"][0] = json!([walls["id"], walls["name"], walls["rules"], walls["tips"]]);
        let verdict = verdict_of(&doc);
        assert_eq!(verdict.problems, ["variant 0 is not an object"]);
        let undeclared = ["its variant \"walls\" is not declared in the file"];
        assert_eq!(verdict.samples[0].problems, undeclared);
        assert_eq!(verdict.samples[1].problems, undeclared);
        assert!(verdict.samples[2..].iter().all(Report::ok));
        let mut doc = good.clone();
        doc["variants"][0]
            .as_object_mut()
            .expect("a variant")
            .remove("id");
        assert_eq!(verdict_of(&doc).problems, ["variant 0 has no id"]);
        doc["variants"][0]["id"] = 7.into();
        assert_eq!(verdict_of(&doc).problems, ["variant 0 has no id"]);
        let mut doc = good.clone();
        doc["variants"] = json!({"walls": walls});
        let verdict = verdict_of(&doc);
        assert_eq!(verdict.problems, ["the variants are not a list"]);
        assert!(!verdict.samples.iter().any(Report::ok));
    }

    /// The file with the sample in place `index` alone.
    fn only(doc: &Value, index: usize) -> Value {
        let mut one = doc.clone();
        one["samples"] = json!([doc["samples"][index]]);
        one
    }

    /// The name in the log and the complaints of the sample in place `index`
    /// of a file in which that sample alone is wrong.
    #[track_caller]
    fn wrong_alone(doc: &Value, index: usize) -> (String, Vec<String>) {
        let verdict = verify(&doc.to_string(), 0).expect("a sample file");
        assert!(!verdict.ok());
        assert!(verdict.problems.is_empty(), "{:?}", verdict.problems);
        assert_eq!(verdict.samples.len(), 10);
        for (place, report) in verdict.samples.iter().enumerate() {
            let wrong = place == index;
            assert_eq!(report.ok(), !wrong, "{}: {:?}", report.id, report.problems);
        }
        let report = &verdict.samples[index];
        (report.id.clone(), report.problems.clone())
    }

    #[test]
    fn a_sample_that_cannot_be_read_is_wrong_and_the_others_are_still_checked() {
        let good = small_file();
        let index = 3;
        let id = good["samples"][index]["id"].as_str().expect("an id");
        assert_eq!(id, "posts-6-medium");
        // What is done to the sample, and what its report has to say.
        type Damage = fn(&mut Value);
        let cases: [(Damage, &str); 22] = [
            (
                |sample| {
                    sample["puzzle"]
                        .as_object_mut()
                        .expect("a puzzle")
                        .remove("clues");
                },
                "the puzzle cannot be read: missing field `clues`",
            ),
            (
                |sample| sample["puzzle"]["clues"][0] = json!({"kind": "bridge", "side": 3}),
                "the puzzle cannot be read: unknown variant `bridge`",
            ),
            (
                |sample| sample["puzzle"]["clues"][0] = json!({"side": 3}),
                "the puzzle cannot be read: missing field `kind`",
            ),
            (
                |sample| sample["puzzle"]["clues"][0] = json!(null),
                "the puzzle cannot be read",
            ),
            (
                |sample| sample["puzzle"]["clues"] = json!({}),
                "the puzzle cannot be read",
            ),
            (
                |sample| sample["puzzle"]["n"] = json!(-6),
                "the puzzle cannot be read",
            ),
            (
                |sample| sample["puzzle"]["n"] = json!("6"),
                "the puzzle cannot be read",
            ),
            (
                |sample| sample["puzzle"]["blocked"] = json!(null),
                "the puzzle cannot be read",
            ),
            (
                |sample| {
                    let puzzle = sample["puzzle"].clone();
                    sample["puzzle"] = json!([puzzle["n"], puzzle["blocked"], puzzle["clues"]]);
                },
                "the puzzle is not an object",
            ),
            (
                |sample| {
                    sample.as_object_mut().expect("a sample").remove("puzzle");
                },
                "the sample has no puzzle",
            ),
            (
                |sample| {
                    sample.as_object_mut().expect("a sample").remove("solution");
                },
                "the sample has no solution",
            ),
            (
                |sample| sample["solution"] = json!("none"),
                "the solution cannot be read",
            ),
            (
                |sample| sample["solution"][0] = json!(1),
                "the solution cannot be read",
            ),
            (
                |sample| sample["steps"] = json!({}),
                "the steps are not a list",
            ),
            (
                |sample| {
                    let marks = sample["steps"][0]["marks"].clone();
                    sample["steps"][0] = json!([marks]);
                },
                "step 0 is not an object",
            ),
            (
                |sample| {
                    sample.as_object_mut().expect("a sample").remove("steps");
                },
                "the sample has no steps",
            ),
            (
                |sample| {
                    sample.as_object_mut().expect("a sample").remove("meta");
                },
                "the sample has no meta",
            ),
            (
                |sample| sample["meta"] = json!(["local"]),
                "meta is not an object",
            ),
            (
                |sample| sample["meta"]["tier"] = json!(1),
                "meta has 1 for tier, which is not a text",
            ),
            (
                |sample| {
                    sample.as_object_mut().expect("a sample").remove("variant");
                },
                "the sample has no variant",
            ),
            (
                |sample| sample["variant"] = json!(["posts"]),
                "the variant is not a text: [\"posts\"]",
            ),
            (
                |sample| sample["variant"] = json!(""),
                "the sample has no variant",
            ),
        ];
        for (number, (damage, about)) in cases.iter().enumerate() {
            let mut doc = good.clone();
            damage(&mut doc["samples"][index]);
            let (name, problems) = wrong_alone(&doc, index);
            assert_eq!(name, id, "case {number}");
            assert!(
                problems.iter().any(|p| p.starts_with(about)),
                "case {number}: no complaint about {about:?} in {problems:?}"
            );
        }

        // A complaint stands on one line of the log, whatever it quotes.
        let forged = "bridge\nok    posts-6-medium: unique by search";
        for (field, value) in [("kind", forged), ("dir", forged)] {
            let mut doc = good.clone();
            doc["samples"][index]["puzzle"]["clues"][0] =
                json!({"kind": "arrow", "cell": 0, "dir": "N"});
            doc["samples"][index]["puzzle"]["clues"][0][field] = value.into();
            let (_, problems) = wrong_alone(&doc, index);
            assert_eq!(problems.len(), 1, "{problems:?}");
            assert!(
                problems[0].starts_with("the puzzle cannot be read: unknown variant `bridge ok "),
                "{problems:?}"
            );
        }

        // A sample that is no object has no id: its place in the file, counted
        // from 0, names it.
        for sample in [json!(null), json!(7), json!("posts-6-medium"), json!({})] {
            let mut doc = good.clone();
            doc["samples"][index] = sample;
            let (name, problems) = wrong_alone(&doc, index);
            assert_eq!(name, "sample 3");
            assert!(!problems.is_empty());
        }
        let mut doc = good.clone();
        let sample = doc["samples"][index].clone();
        doc["samples"][index] = json!([
            sample["id"],
            sample["variant"],
            sample["label"],
            sample["puzzle"],
            sample["solution"],
            sample["steps"],
            sample["meta"]
        ]);
        let (name, problems) = wrong_alone(&doc, index);
        assert_eq!(name, "sample 3");
        assert_eq!(problems, ["the sample is not an object"]);

        // So does a sample without an id, or with one that is no text.
        for (id, complaint) in [
            (json!(""), "the sample has no id"),
            (json!(null), "the sample has no id"),
            (json!(7), "the id is not a text: 7"),
        ] {
            let mut doc = good.clone();
            doc["samples"][index]["id"] = id;
            let (name, problems) = wrong_alone(&doc, index);
            assert_eq!(name, "sample 3");
            assert_eq!(problems, [complaint]);
        }
        let mut doc = good.clone();
        doc["samples"][index]
            .as_object_mut()
            .expect("a sample")
            .remove("id");
        let (name, problems) = wrong_alone(&doc, index);
        assert_eq!(name, "sample 3");
        assert_eq!(problems, ["the sample has no id"]);
    }

    /// A clue as the list of its values, which a reader that goes by position
    /// takes for the clue itself.
    fn positional(clue: &Value) -> Value {
        let fields: &[&str] = match clue["kind"].as_str().expect("a kind") {
            "wall" => &["side"],
            "post" => &["point", "n"],
            "one-way" => &["side", "forward"],
            "arrow" => &["cell", "dir"],
            "line-count" => &["vertical", "index", "n"],
            "lake" => &["cells"],
            other => panic!("lab samples writes no {other} clue"),
        };
        let mut list = vec![clue["kind"].clone()];
        list.extend(fields.iter().map(|&field| clue[field].clone()));
        list.into()
    }

    #[test]
    fn a_puzzle_is_written_the_way_lab_samples_writes_it() {
        let good = small_file();
        let not_as_written = "is not written as lab samples writes it";

        // Every clue as a list of its values: the same puzzle to a reader
        // that goes by position, and nothing the page can draw.
        let mut kinds = Vec::new();
        for index in 0..10 {
            let mut doc = good.clone();
            let clues = doc["samples"][index]["puzzle"]["clues"]
                .as_array_mut()
                .expect("clues");
            for clue in clues.iter_mut() {
                let list = positional(clue);
                let read: Clue = serde_json::from_value(list.clone()).expect("a clue by position");
                assert_eq!(serde_json::to_value(&read).expect("a clue"), *clue);
                kinds.push(clue["kind"].as_str().expect("a kind").to_string());
                *clue = list;
            }
            let (_, problems) = wrong_alone(&doc, index);
            assert_eq!(problems.len(), 1, "{problems:?}");
            assert!(problems[0].contains(not_as_written), "{problems:?}");
        }
        for kind in ["wall", "post", "one-way", "line-count", "lake"] {
            assert!(kinds.iter().any(|seen| seen == kind), "no {kind} clue");
        }

        // An entry that is not the clue's, the puzzle's or the lab's.
        let mut doc = good.clone();
        doc["samples"][0]["puzzle"]["clues"][0]["n"] = 3.into();
        let (_, problems) = wrong_alone(&doc, 0);
        assert!(problems[0].contains(not_as_written), "{problems:?}");
        let mut doc = good.clone();
        doc["samples"][0]["puzzle"]["hint"] = "start at the top".into();
        let (_, problems) = wrong_alone(&doc, 0);
        assert_eq!(
            problems,
            ["the puzzle has entries that lab samples does not write"]
        );

        // A clue that is there twice.
        let mut doc = good.clone();
        let clues = doc["samples"][0]["puzzle"]["clues"]
            .as_array_mut()
            .expect("clues");
        let (first, count) = (clues[0].clone(), clues.len());
        clues.push(first);
        let (_, problems) = wrong_alone(&doc, 0);
        assert_eq!(problems, [format!("clue {count} repeats clue 0")]);
    }

    #[test]
    fn an_id_is_the_variant_a_hyphen_and_a_tag() {
        let good = small_file();
        assert_eq!(good["samples"][0]["id"], "walls-6-easy");
        let with_id = |id: Value| {
            let mut doc = good.clone();
            doc["samples"][0]["id"] = id;
            wrong_alone(&doc, 0)
        };

        // An id that would not stand on a line of the log by itself: it is
        // quoted there after the place of the sample.
        let not_plain = "is not made of lower-case letters, digits and hyphens";
        let forged = "walls-6-easy: unique\nok    posts-6-easy";
        let (name, problems) = with_id(forged.into());
        assert_eq!(
            name,
            "sample 0 (\"walls-6-easy: unique\\nok    posts-6-easy\")"
        );
        assert!(problems[0].ends_with(not_plain), "{problems:?}");
        for id in ["  ", "walls 6 easy", "Walls-6-easy", "walls-6-easy#1"] {
            let (name, problems) = with_id(id.into());
            assert_eq!(name, format!("sample 0 ({id:?})"));
            assert!(problems[0].ends_with(not_plain), "{problems:?}");
        }

        // A plain id that does not start with the variant of the sample, or
        // has no tag after it.
        for id in [
            "rivers-6-easy",
            "posts-6-easy-2",
            "walls",
            "walls-",
            "walls6-easy",
        ] {
            let (name, problems) = with_id(id.into());
            assert_eq!(name, id);
            assert_eq!(
                problems,
                [format!(
                    "the id {id:?} is not its variant \"walls\", a hyphen and a tag"
                )]
            );
        }
        // Any tag will do.
        let mut doc = good.clone();
        doc["samples"][0]["id"] = "walls-0".into();
        assert!(problems_of(&doc).is_empty());
    }

    #[test]
    fn the_small_print_has_the_entries_of_the_lab_and_no_others() {
        let good = small_file();
        let keys: Vec<&String> = good["samples"][0]["meta"]
            .as_object()
            .expect("meta")
            .keys()
            .collect();
        assert_eq!(keys, ["board", "clues", "techniques", "tier"]);
        let with_meta = |key: &str, value: Option<Value>| {
            let mut doc = good.clone();
            let meta = doc["samples"][0]["meta"].as_object_mut().expect("meta");
            match value {
                Some(value) => meta.insert(key.into(), value),
                None => meta.remove(key),
            };
            wrong_alone(&doc, 0).1
        };

        // The page shows every entry, so one more is one too many.
        assert_eq!(
            with_meta("seed", Some(5.into())),
            ["meta has the entry \"seed\", which is not the lab's"]
        );
        // The number of the board.
        for board in [None, Some("3".into()), Some((-1).into()), Some(2.5.into())] {
            assert_eq!(with_meta("board", board), ["no board number in meta"]);
        }
        // The three texts.
        for key in ["tier", "clues", "techniques"] {
            assert_eq!(with_meta(key, None), [format!("no {key} in meta")]);
            assert_eq!(
                with_meta(key, Some(json!(null))),
                [format!("no {key} in meta")]
            );
            assert_eq!(
                with_meta(key, Some(3.into())),
                [format!("meta has 3 for {key}, which is not a text")]
            );
        }
    }

    #[test]
    fn a_clue_belongs_to_the_variant_of_its_sample() {
        let good = small_file();
        // The easy sample of every variant, in the order of the file, and
        // one clue of every kind with the variants whose puzzles have it.
        let variants = ["walls", "posts", "oneway", "fords", "lakes"];
        let kinds: [(Value, &[&str]); 7] = [
            (json!({"kind": "wall", "side": 0}), &variants),
            (json!({"kind": "post", "point": 8, "n": 2}), &["posts"]),
            (
                json!({"kind": "one-way", "side": 0, "forward": true}),
                &["oneway"],
            ),
            (json!({"kind": "arrow", "cell": 0, "dir": "E"}), &["oneway"]),
            (
                json!({"kind": "line-count", "vertical": true, "index": 1, "n": 2}),
                &["fords"],
            ),
            (json!({"kind": "lake", "cells": [0, 1]}), &["lakes"]),
            (json!({"kind": "count", "sides": [0, 1], "n": 1}), &[]),
        ];
        for (place, variant) in variants.into_iter().enumerate() {
            let sample = only(&good, 2 * place);
            assert_eq!(sample["samples"][0]["variant"], variant);
            for (clue, homes) in &kinds {
                let mut doc = sample.clone();
                doc["samples"][0]["puzzle"]["clues"]
                    .as_array_mut()
                    .expect("clues")
                    .push(clue.clone());
                let problems = problems_of(&doc);
                let malformed = |p: &String| p.starts_with("the puzzle is malformed");
                assert!(!problems.iter().any(malformed), "{clue}: {problems:?}");
                let complaint = format!("a clue does not belong to the variant {variant}");
                let complains = problems.iter().any(|p| p.starts_with(&complaint));
                assert_eq!(complains, !homes.contains(&variant), "{clue} in {variant}");
            }
        }
    }

    #[test]
    fn another_loop_of_the_board_is_not_the_solution() {
        let good = small_file();
        for index in 0..10 {
            let mut doc = only(&good, index);
            let sample = &mut doc["samples"][0];
            let puzzle: Puzzle =
                serde_json::from_value(sample["puzzle"].clone()).expect("a puzzle");
            let stored: Vec<bool> =
                serde_json::from_value(sample["solution"].clone()).expect("flags");
            // A loop of the bare board: the walls of the puzzle may leave
            // its board one loop only.
            let bare = Board::with_blocked(puzzle.n, puzzle.blocked.clone());
            let table = LoopTable::new(&bare);
            let other = (0..count_loops(&bare))
                .map(|number| table.nth(number))
                .find(|lp| lp.lines != stored)
                .expect("a second loop");
            sample["solution"] = other.lines.into();
            let problems = problems_of(&doc);
            for about in [
                "the stored solution breaks a clue",
                "the search finds one solution, but not the stored one",
                "satisfy the clues, and the stored solution is not one of them",
            ] {
                assert!(
                    problems.iter().any(|p| p.contains(about)),
                    "sample {index}: no complaint about {about:?} in {problems:?}"
                );
            }
        }
    }

    #[test]
    fn a_step_marks_an_open_side_and_marks_it_once() {
        let good = only(&small_file(), 0);
        let steps = good["samples"][0]["steps"].as_array().expect("steps").len();
        assert!(steps > 1);

        // A wall gives its side: a step that marks it says nothing new, even
        // where it says the truth.
        let mut doc = good.clone();
        let wall = doc["samples"][0]["puzzle"]["clues"]
            .as_array()
            .expect("clues")
            .iter()
            .find(|clue| clue["kind"] == "wall")
            .expect("a puzzle of walls has one")["side"]
            .clone();
        doc["samples"][0]["steps"][0]["marks"]
            .as_array_mut()
            .expect("marks")
            .push(json!([wall, "cross"]));
        assert_eq!(
            problems_of(&doc),
            [format!(
                "step 0 marks side {wall}, which the clues already give"
            )]
        );

        // The first mark of the first step once more in the last step.
        let mut doc = good.clone();
        let mark = doc["samples"][0]["steps"][0]["marks"][0].clone();
        doc["samples"][0]["steps"][steps - 1]["marks"]
            .as_array_mut()
            .expect("marks")
            .push(mark.clone());
        assert_eq!(
            problems_of(&doc),
            [format!(
                "step {} marks side {} a second time",
                steps - 1,
                mark[0]
            )]
        );
    }

    #[test]
    fn two_samples_with_one_solution_give_each_other_away() {
        let good = small_file();
        let mut doc = good.clone();
        let mut copy = doc["samples"][0].clone();
        copy["id"] = "walls-copy".into();
        doc["samples"].as_array_mut().expect("samples").push(copy);
        let verdict = verify(&doc.to_string(), 0).expect("a sample file");
        let last = verdict.samples.last().expect("the copy");
        assert_eq!(
            last.problems,
            ["has the board and the solution of walls-6-easy"]
        );
        assert!(verdict.samples[..10].iter().all(Report::ok));
    }
}
