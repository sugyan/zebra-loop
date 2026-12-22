//! `crates/zebra-loop-solver/tests/data/areas.txt`: what the colour count of
//! `lab-rate` marks on puzzles of walls, black cells and line counts.
//!
//! `tests/logic/lab.rs` beside the file describes its lines. The colour count is
//! taken on all of its regions, the mode `Areas::All`: every rectangle of cells and
//! one side of every cut of two or three sides. (The tinted regions that it looks at
//! besides are not in these puzzles.)

use lab_core::Puzzle;
use lab_engine::Mark;
use lab_rate::{Areas, Cap, Outcome, Technique, all_steps, trace_from};

use crate::logic::{cases, givens, marks_in_hex, regions};

/// The marks of every step of "colour-count" on the board as it is, set together.
fn once(puzzle: &Puzzle, start: &[Mark]) -> Vec<Mark> {
    let mut marks = start.to_vec();
    let steps = all_steps(puzzle, start, Technique::ColourCount).expect("there is a solution");
    for deduction in steps.iter().flat_map(|step| &step.marks) {
        marks[deduction.side] = deduction.mark;
    }
    marks
}

/// The marks that the techniques of `cap` reach.
fn reached(puzzle: &Puzzle, start: &[Mark], cap: Cap) -> Vec<Mark> {
    let trace = trace_from(puzzle, start, cap);
    assert_ne!(trace.outcome, Outcome::Contradiction, "there is a solution");
    trace.marks
}

/// The complete file.
pub fn file() -> String {
    let cases = cases(
        3,
        &[(4, 40), (5, 40), (6, 80), (8, 100), (10, 60)],
        Areas::All,
    );
    let mut file = format!(
        "\
# What the colour count of `lab-rate` marks on {} puzzles of walls, black cells and
# line counts. See `tests/logic/lab.rs` for the format. `lab/pins` writes this file:
# cargo run --release -p lab-pins --bin areas > crates/zebra-loop-solver/tests/data/areas.txt
",
        cases.len()
    );
    let basic = Cap::through(Technique::Count);
    for case in &cases {
        let puzzle = &case.puzzle;
        let start = case.start.clone().unwrap_or_else(|| givens(puzzle));
        let mut fields = case.fields();
        for marks in [
            once(puzzle, &start),
            reached(puzzle, &start, basic),
            reached(puzzle, &start, basic.with(Technique::ColourCount)),
            reached(puzzle, &start, regions()),
        ] {
            fields.push(marks_in_hex(&marks));
        }
        file += &fields.join(" ");
        file.push('\n');
    }
    file
}
