//! `lab verify`: checks a sample file from scratch.
//!
//! Nothing here trusts what `lab samples` wrote. Every sample's solution is
//! checked against the rules, its uniqueness is proved twice (by the engine's
//! search and, where the board has few enough loops, by listing every loop of
//! the board with the frontier table and testing each against the clues), its
//! steps are replayed, and its tier is measured again.

use lab_core::{Clue, Loop, Puzzle, SideId};
use lab_engine::{Mark, State, solve};
use lab_frontier::{Board, LoopTable, count_loops};
use lab_variants::{Tier, VariantId};
use serde::Deserialize;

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
}

#[derive(Debug, Deserialize)]
struct SampleIn {
    id: String,
    variant: String,
    puzzle: Puzzle,
    solution: Vec<bool>,
    #[serde(default)]
    steps: Vec<StepIn>,
    #[serde(default)]
    meta: MetaIn,
}

#[derive(Debug, Deserialize)]
struct StepIn {
    marks: Vec<(SideId, String)>,
}

#[derive(Debug, Default, Deserialize)]
struct MetaIn {
    tier: Option<String>,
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

fn check_steps(sample: &SampleIn, solution: &Loop, problems: &mut Vec<String>) -> usize {
    let givens = State::new(&sample.puzzle);
    let n_sides = solution.lines.len();
    let mut seen = vec![false; n_sides];
    for (number, step) in sample.steps.iter().enumerate() {
        for (side, mark) in &step.marks {
            let side = *side;
            if side >= n_sides {
                problems.push(format!(
                    "step {number} names side {side}, which is not on the board"
                ));
                continue;
            }
            let line = match mark.as_str() {
                "line" => true,
                "cross" => false,
                other => {
                    problems.push(format!("step {number} has the unknown mark {other:?}"));
                    continue;
                }
            };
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
    sample.steps.len()
}

fn check_tier(
    variant: VariantId,
    tier_name: &str,
    puzzle: &Puzzle,
    problems: &mut Vec<String>,
    notes: &mut Vec<String>,
) {
    let Some(target) = Tier::ALL.iter().position(|t| t.id() == tier_name) else {
        problems.push(format!("unknown tier {tier_name:?}"));
        return;
    };
    if !(Tier::ALL[target].cap(variant))(puzzle) {
        problems.push(format!("not solvable within its tier {tier_name}"));
        return;
    }
    for easier in &Tier::ALL[..target] {
        if (easier.cap(variant))(puzzle) {
            problems.push(format!(
                "claims tier {tier_name} but is solvable within {}",
                easier.id()
            ));
            return;
        }
    }
    notes.push(format!("tier {tier_name}"));
}

fn check_sample(sample: &SampleIn, declared: &[String], limit: u128) -> Report {
    let mut problems = Vec::new();
    let mut notes = Vec::new();
    let mut enumeration_skipped = false;
    let puzzle = &sample.puzzle;

    if !declared.is_empty() && !declared.contains(&sample.variant) {
        problems.push(format!(
            "its variant {:?} is not declared in the file",
            sample.variant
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

    let solution = if puzzle.blocked.len() != puzzle.n * puzzle.n {
        Err("the puzzle's blocked cells do not fit its size".to_string())
    } else {
        Loop::new(puzzle.n, puzzle.blocked.clone(), sample.solution.clone())
    };
    let solution = match solution {
        Ok(lp) => lp,
        Err(why) => {
            problems.push(format!("the stored solution is not a loop: {why}"));
            return Report {
                id: sample.id.clone(),
                problems,
                notes,
                enumeration_skipped,
            };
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
            enumeration_skipped = true;
            notes.push("too many loops to list".into());
        }
    }

    let n_steps = check_steps(sample, &solution, &mut problems);
    notes.push(format!("{n_steps} steps"));

    match (&sample.meta.tier, variant) {
        (Some(tier), Some(variant)) => check_tier(variant, tier, puzzle, &mut problems, &mut notes),
        (None, _) => problems.push("no tier in meta".into()),
        (Some(_), None) => {}
    }

    Report {
        id: sample.id.clone(),
        problems,
        notes,
        enumeration_skipped,
    }
}

/// Checks every sample of a sample file. `Err` if the text is not a sample
/// file at all.
pub fn verify(json: &str, limit: u128) -> Result<Vec<Report>, String> {
    let file: FileIn = serde_json::from_str(json).map_err(|e| format!("not a sample file: {e}"))?;
    if file.version != 1 {
        return Err(format!("unknown sample file version {}", file.version));
    }
    let declared: Vec<String> = file.variants.into_iter().map(|v| v.id).collect();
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
    }
    Ok(reports)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::samples::{Entry, Search, sample_file};

    fn small_file() -> serde_json::Value {
        let plan = [
            Entry {
                n: 6,
                holes: 0,
                tier: Tier::Easy,
                tag: "6-easy",
                label: "6×6 Easy",
                tutorial: true,
            },
            Entry {
                n: 6,
                holes: 2,
                tier: Tier::Medium,
                tag: "6-medium",
                label: "6×6 Medium",
                tutorial: false,
            },
        ];
        let search = Search {
            seed: 5,
            boards: 40,
            attempts: 3,
            candidates: 3,
        };
        let (file, missing) = sample_file(&VariantId::ALL, &plan, &search);
        assert!(missing.is_empty(), "{missing:?}");
        serde_json::to_value(&file).expect("a document")
    }

    fn problems_of(doc: &serde_json::Value) -> Vec<String> {
        let reports = verify(&doc.to_string(), DEFAULT_ENUMERATION_LIMIT).expect("a sample file");
        reports.into_iter().flat_map(|r| r.problems).collect()
    }

    #[test]
    fn generated_samples_pass_and_are_listed_completely() {
        let doc = small_file();
        let reports = verify(&doc.to_string(), DEFAULT_ENUMERATION_LIMIT).expect("a sample file");
        assert_eq!(reports.len(), 10);
        for report in &reports {
            assert!(report.ok(), "{}: {:?}", report.id, report.problems);
            assert!(!report.enumeration_skipped, "{}", report.id);
        }
    }

    #[test]
    fn a_low_limit_skips_the_enumeration_without_failing() {
        let doc = small_file();
        let reports = verify(&doc.to_string(), 0).expect("a sample file");
        assert!(reports.iter().all(|r| r.ok() && r.enumeration_skipped));
    }

    #[test]
    fn damage_is_found() {
        let good = small_file();
        assert!(problems_of(&good).is_empty());

        // A solution with one side flipped is no loop.
        let mut doc = good.clone();
        let first = doc["samples"][0]["solution"][0].as_bool().expect("a flag");
        doc["samples"][0]["solution"][0] = (!first).into();
        assert!(problems_of(&doc).iter().any(|p| p.contains("not a loop")));

        // Without its clues a puzzle has many solutions.
        let mut doc = good.clone();
        doc["samples"][2]["puzzle"]["clues"] = serde_json::json!([]);
        let problems = problems_of(&doc);
        assert!(
            problems.iter().any(|p| p.contains("second solution")),
            "{problems:?}"
        );
        assert!(
            problems
                .iter()
                .any(|p| p.contains("loops of the board satisfy")),
            "{problems:?}"
        );

        // A step that says the opposite.
        let mut doc = good.clone();
        let mark = doc["samples"][1]["steps"][0]["marks"][0][1]
            .as_str()
            .expect("a mark")
            .to_string();
        doc["samples"][1]["steps"][0]["marks"][0][1] =
            (if mark == "line" { "cross" } else { "line" }).into();
        assert!(
            problems_of(&doc)
                .iter()
                .any(|p| p.contains("contradicts the solution"))
        );

        // A missing step leaves a side open.
        let mut doc = good.clone();
        doc["samples"][1]["steps"]
            .as_array_mut()
            .expect("steps")
            .pop();
        assert!(problems_of(&doc).iter().any(|p| p.contains("undecided")));

        // A wrong tier, in both directions.
        let mut doc = good.clone();
        doc["samples"][1]["meta"]["tier"] = "easy".into();
        assert!(
            problems_of(&doc)
                .iter()
                .any(|p| p.contains("not solvable within"))
        );
        let mut doc = good.clone();
        doc["samples"][0]["meta"]["tier"] = "hard".into();
        assert!(
            problems_of(&doc)
                .iter()
                .any(|p| p.contains("but is solvable within"))
        );

        // A clue of another variant, and an id used twice.
        let mut doc = good.clone();
        doc["samples"][0]["variant"] = "lakes".into();
        doc["samples"][0]["puzzle"]["clues"]
            .as_array_mut()
            .expect("clues")
            .push(serde_json::json!({"kind": "post", "point": 8, "n": 2}));
        doc["samples"][1]["id"] = doc["samples"][0]["id"].clone();
        let problems = problems_of(&doc);
        assert!(
            problems.iter().any(|p| p.contains("does not belong")),
            "{problems:?}"
        );
        assert!(
            problems.iter().any(|p| p.contains("used twice")),
            "{problems:?}"
        );

        assert!(verify("{}", 0).is_err());
        assert!(verify(r#"{"version": 2, "samples": []}"#, 0).is_err());
    }
}
