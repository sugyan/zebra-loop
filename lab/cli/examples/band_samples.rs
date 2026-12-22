//! Line-count puzzles of a tier of colour counts on numbered bands, for the
//! sample page.
//!
//! The tier is that of the example `band_tier`: the local techniques,
//! "two-ways-in" and "colour-count" on bands whose bounding grid lines all
//! carry a line count. Each puzzle needs exactly this tier (the local
//! techniques do not solve it), and its steps are the trace of the tier in
//! that mode, so every colour-count step of its hints is on a numbered band.
//!
//! | id | board | colour-count steps |
//! |---|---|---|
//! | `fords-8-band-1` | 8×8 | exactly one, on a band at the frame at most three rows or columns wide |
//! | `fords-8-band-2` | 8×8 | two or three, one of them between two lines |
//! | `fords-8-band-3` | 8×8 with two black cells | the same |
//! | `fords-10-band` | 10×10 | two to four |
//!
//! Every puzzle is the first one that fits, in the order of the boards of
//! its own stream of the seed of `lab samples`. The file has the format of
//! `lab samples`, written with its own code (compiled into this example);
//! the tier of the small print is `numbered-bands`, which `lab verify` does
//! not know. The example checks each sample as `lab verify` does: one
//! solution by the engine's search, steps that replay to it, every mark of a
//! step on its side of the solution, and the tier.
//!
//! ```sh
//! cargo run --release -p lab-cli --example band_samples -- band-samples.json
//! ```

/// The modules of `lab` that write and explain a sample. Each refers to
/// the others from the root of the crate, hence the imports below.
#[path = "../src"]
mod lab {
    #![allow(dead_code)]
    pub mod boards;
    pub mod notes;
    pub mod samples;
    pub mod steps;
    pub mod study;
}

use lab_core::{Clue, Loop, Puzzle};
use lab_engine::{Mark, State, solve};
use lab_rate::{
    Areas, Cap as RateCap, EASY, Step, SubKind, Technique, Trace, solvable_in, trace_in,
};
use lab_variants::{Cap, Options, VariantId, clue_stats, thin_to};

use lab::{boards, notes, samples, steps, study};

use boards::{board, sample_board_seed, thin_seed};
use samples::{Meta, Sample, SampleFile, VERSION, VariantInfo, describe};
use steps::{Text, steps_of, techniques_used};

/// The seed of `lab samples`, and the boards tried per sample.
const SEED: u64 = 1;
const BOARDS: u64 = 400;

const TIER: &str = "numbered-bands";
const AREAS: Areas = Areas::NumberedBands;
const LOCAL: RateCap = RateCap::through(Technique::BlockPatterns);
const BAND_CAP: RateCap = LOCAL
    .with(Technique::TwoWaysIn)
    .with(Technique::ColourCount);

/// A step of "colour-count" on a band.
#[derive(Clone, Copy, Debug)]
struct BandStep {
    /// The band touches the frame: one grid line bounds it.
    frame: bool,
    /// Rows or columns.
    width: usize,
}

/// The band of a colour-count step on a band: whether its grid lines are
/// vertical (a band of columns), and its first and last row or column.
fn band_of(puzzle: &Puzzle, step: &Step) -> (bool, usize, usize) {
    let grid = puzzle.grid();
    let vertical = grid.is_v_side(step.focus.sides[0]);
    let across = |&cell: &usize| {
        let (r, c) = grid.cell_rc(cell);
        if vertical { c } else { r }
    };
    let first = step.focus.cells.iter().map(across).min().expect("cells");
    let last = step.focus.cells.iter().map(across).max().expect("cells");
    (vertical, first, last)
}

/// The grid lines on the board that bound the band of a step.
fn band_lines(puzzle: &Puzzle, step: &Step) -> (bool, Vec<usize>) {
    let (vertical, first, last) = band_of(puzzle, step);
    let lines = [first, last + 1]
        .into_iter()
        .filter(|&line| line > 0 && line < puzzle.n)
        .collect();
    (vertical, lines)
}

fn band_step(puzzle: &Puzzle, step: &Step) -> BandStep {
    let (_, first, last) = band_of(puzzle, step);
    BandStep {
        frame: first == 0 || last + 1 == puzzle.n,
        width: last - first + 1,
    }
}

/// One sample to find.
struct Entry {
    tag: &'static str,
    n: usize,
    holes: usize,
    /// Tells the boards of the samples apart; the plan of `lab samples` uses
    /// the streams below 20.
    stream: u64,
    label: (&'static str, &'static str),
    /// What the colour-count steps of the trace must be like.
    fits: fn(&[BandStep]) -> bool,
}

const ENTRIES: [Entry; 4] = [
    Entry {
        tag: "8-band-1",
        n: 8,
        holes: 0,
        stream: 20,
        label: ("8×8 Bands 1", "8×8 帯で数える 1"),
        fits: |steps| matches!(steps, [one] if one.frame && one.width <= 3),
    },
    Entry {
        tag: "8-band-2",
        n: 8,
        holes: 0,
        stream: 21,
        label: ("8×8 Bands 2", "8×8 帯で数える 2"),
        fits: |steps| (2..=3).contains(&steps.len()) && steps.iter().any(|step| !step.frame),
    },
    Entry {
        tag: "8-band-3",
        n: 8,
        holes: 2,
        stream: 22,
        label: ("8×8 Bands 3, 2 black cells", "8×8 帯で数える 3・黒マス2個"),
        fits: |steps| (2..=3).contains(&steps.len()) && steps.iter().any(|step| !step.frame),
    },
    Entry {
        tag: "10-band",
        n: 10,
        holes: 0,
        stream: 23,
        label: ("10×10 Bands", "10×10 帯で数える"),
        fits: |steps| (2..=4).contains(&steps.len()),
    },
];

/// The caps of the tiers below and of the tier, for [`thin_to`].
fn caps<'a>() -> Vec<Cap<'a>> {
    vec![
        Box::new(|p: &Puzzle| solvable_in(p, EASY.cap, Areas::All)),
        Box::new(|p: &Puzzle| solvable_in(p, LOCAL, Areas::All)),
        Box::new(|p: &Puzzle| solvable_in(p, BAND_CAP, AREAS)),
    ]
}

/// The colour-count steps of a trace.
fn colour_counts(trace: &Trace) -> impl Iterator<Item = &Step> {
    trace
        .steps
        .iter()
        .filter(|step| step.technique == Technique::ColourCount)
}

/// The first puzzle of the entry, with its solution, its trace and the
/// index and seed of its board.
fn find(entry: &Entry, taken: &[Vec<bool>]) -> Option<(Puzzle, Loop, Trace, u64, u64)> {
    let mut caps = caps();
    for index in 0..BOARDS {
        let seed = sample_board_seed(
            SEED,
            VariantId::Fords,
            entry.stream,
            entry.n,
            entry.holes,
            index,
        );
        let lp = board(seed, entry.n, entry.holes)?;
        if taken.contains(&lp.lines) {
            continue;
        }
        let made = thin_to(
            VariantId::Fords,
            &lp,
            &Options::default(),
            &mut caps,
            2,
            thin_seed(seed, VariantId::Fords, 2),
            4,
        );
        if !made.exact {
            continue;
        }
        let trace = trace_in(&made.puzzle, BAND_CAP, AREAS);
        let steps: Vec<BandStep> = colour_counts(&trace)
            .map(|step| band_step(&made.puzzle, step))
            .collect();
        if (entry.fits)(&steps) {
            return Some((made.puzzle, lp, trace, index, seed));
        }
    }
    None
}

/// Checks a sample as `lab verify` does, with the tier of this example;
/// returns what is wrong.
fn check(sample: &Sample, trace: &Trace) -> Vec<String> {
    let mut problems = Vec::new();
    let puzzle = &sample.puzzle;
    let solution = Loop::new(puzzle.n, puzzle.blocked.clone(), sample.solution.clone())
        .expect("the solution is a loop");
    if !solution.satisfies_all(puzzle) {
        problems.push("the solution breaks a clue".to_string());
    }
    let found = solve(puzzle, 2);
    if found.loops.len() != 1 || found.loops[0].lines != sample.solution {
        problems.push(format!("{} solutions by search", found.loops.len()));
    }
    // The steps replayed from the givens: every mark on an open side and on
    // the side of the solution, and in the end every side decided.
    let state = State::new(puzzle);
    let mut marks: Vec<Mark> = (0..puzzle.grid().n_sides())
        .map(|side| state.mark(side))
        .collect();
    for (number, step) in sample.steps.iter().enumerate() {
        for &(side, mark) in &step.marks {
            if marks[side] != Mark::Unknown {
                problems.push(format!("step {number} marks the decided side {side}"));
            }
            let line = mark == "line";
            if line != sample.solution[side] {
                problems.push(format!(
                    "step {number} disagrees with the solution at {side}"
                ));
            }
            marks[side] = if line { Mark::Line } else { Mark::Cross };
        }
    }
    let decided = marks
        .iter()
        .zip(&sample.solution)
        .all(|(&mark, &line)| mark == if line { Mark::Line } else { Mark::Cross });
    if !decided {
        problems.push("the steps do not end in the solution".to_string());
    }
    if !solvable_in(puzzle, BAND_CAP, AREAS) || solvable_in(puzzle, LOCAL, Areas::All) {
        problems.push(format!("the puzzle is not of exactly the tier {TIER}"));
    }
    // Every colour-count step is on a band whose grid lines carry counts.
    for step in colour_counts(trace) {
        let (vertical, lines) = band_lines(puzzle, step);
        let counted = lines.iter().all(|&line| {
            puzzle.clues.iter().any(|clue| {
                matches!(*clue, Clue::LineCount { vertical: v, index, .. } if v == vertical && index == line)
            })
        });
        if step.kind != Some(SubKind::Band) || !counted {
            problems.push(format!(
                "a colour-count step is not on a numbered band: {step:?}"
            ));
        }
    }
    problems
}

fn main() {
    let path = std::env::args().nth(1);
    let mut samples = Vec::new();
    let mut taken: Vec<Vec<bool>> = Vec::new();
    let mut failed = false;
    for entry in &ENTRIES {
        let Some((puzzle, lp, trace, index, seed)) = find(entry, &taken) else {
            eprintln!("fords-{}: no puzzle on {BOARDS} boards", entry.tag);
            failed = true;
            continue;
        };
        let sample = Sample {
            id: format!("fords-{}", entry.tag),
            variant: VariantId::Fords.id(),
            label: Text {
                en: entry.label.0.into(),
                ja: entry.label.1.into(),
            },
            meta: Meta {
                tier: TIER,
                clues: describe(&clue_stats(&puzzle, &lp)),
                techniques: techniques_used(&trace),
                board: index,
            },
            solution: lp.lines.clone(),
            steps: steps_of(&puzzle, &trace),
            puzzle,
        };
        let problems = check(&sample, &trace);
        let kinds: Vec<String> = colour_counts(&trace)
            .map(|step| {
                let band = band_step(&sample.puzzle, step);
                let place = if band.frame { "frame" } else { "between" };
                let numbers = if step.focus.clues.is_empty() {
                    "colours alone"
                } else {
                    "with the numbers"
                };
                format!("{place}, width {}, {numbers}", band.width)
            })
            .collect();
        println!(
            "{}: board {index} (seed {seed}), {}; {} steps ({}); colour counts: {}; {}",
            sample.id,
            sample.meta.clues,
            sample.steps.len(),
            sample.meta.techniques,
            kinds.join("; "),
            if problems.is_empty() {
                "checked".to_string()
            } else {
                failed = true;
                problems.join("; ")
            }
        );
        taken.push(sample.solution.clone());
        samples.push(sample);
    }
    let file = SampleFile {
        version: VERSION,
        variants: vec![VariantInfo::of(VariantId::Fords)],
        samples,
    };
    let mut json = serde_json::to_string(&file).expect("a sample file is plain data");
    json.push('\n');
    match path {
        Some(path) => std::fs::write(&path, json).expect("the file can be written"),
        None => print!("{json}"),
    }
    if failed {
        std::process::exit(1);
    }
}
