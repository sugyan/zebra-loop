//! Solver steps for the Hint button of the sample page.
//!
//! The steps are the trace of `lab_rate` with its whole ladder: always the
//! cheapest named technique that has a step, with "colour-count" on the
//! regions of the sample's tier. Each step carries the id of its
//! technique, the name it goes by and a sentence that explains it (see
//! [`crate::notes`] for both), the kind of place it was applied at, and what
//! to highlight.

use lab_core::{CellId, PointId, Puzzle, SideId};
use lab_engine::{Mark, State};
use lab_rate::{Areas, SubKind, Trace};
use serde::Serialize;

use crate::notes::{Shown, shown_with};

/// A text in the two languages of the sample page.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Text {
    pub en: String,
    pub ja: String,
}

impl From<lab_rate::Text> for Text {
    fn from(text: lab_rate::Text) -> Text {
        Text {
            en: text.en.into(),
            ja: text.ja.into(),
        }
    }
}

/// What the page highlights while a step is shown.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Focus {
    pub cells: Vec<CellId>,
    pub points: Vec<PointId>,
    pub sides: Vec<SideId>,
    /// The clues the step rests on, as indices into the clues of the puzzle.
    pub clues: Vec<usize>,
}

/// One step of a sample's trace, in the shape the sample page reads.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Step {
    /// The id of the technique on the ladder of `lab_rate`.
    pub id: &'static str,
    /// The name the step goes by: that of its technique, or of the argument
    /// its sentence gives where that has a name of its own.
    pub technique: Text,
    /// The kind of place the step was applied at, for the techniques that
    /// have kinds; left out for the others.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<SubKind>,
    /// `[side, "line" | "cross"]` pairs.
    pub marks: Vec<(SideId, &'static str)>,
    pub note: Text,
    pub focus: Focus,
}

fn mark_name(mark: Mark) -> &'static str {
    match mark {
        Mark::Line => "line",
        Mark::Cross => "cross",
        Mark::Unknown => unreachable!("a step proves decided marks"),
    }
}

/// A step in the shape of the page. `board` holds the marks the step is
/// taken on.
fn step_of(board: &State, step: &lab_rate::Step) -> Step {
    let Shown { technique, note } = shown_with(board, step);
    Step {
        id: step.technique.id(),
        technique,
        kind: step.kind,
        marks: step
            .marks
            .iter()
            .map(|deduction| (deduction.side, mark_name(deduction.mark)))
            .collect(),
        note,
        focus: Focus {
            cells: step.focus.cells.clone(),
            points: step.focus.points.clone(),
            sides: step.focus.sides.clone(),
            clues: step.focus.clues.clone(),
        },
    }
}

/// The steps that solve `puzzle` with named techniques, always the cheapest
/// one that has a step, with "colour-count" on the regions of `areas`, and
/// the trace they come from. The steps decide every side exactly when the
/// trace is solved, which it is for every puzzle that a rung of the ladder
/// solves, and in a mode for every puzzle that a cap solves in that mode.
pub fn steps(puzzle: &Puzzle, areas: Areas) -> (Vec<Step>, Trace) {
    let trace = lab_rate::trace_in(puzzle, lab_rate::Cap::FULL, areas);
    (steps_of(puzzle, &trace), trace)
}

/// The steps of a trace of `puzzle` in the shape of the page.
pub fn steps_of(puzzle: &Puzzle, trace: &Trace) -> Vec<Step> {
    // The sentence of a step is written for the marks it is taken on.
    let mut board = State::new(puzzle);
    let mut steps = Vec::with_capacity(trace.steps.len());
    for step in &trace.steps {
        steps.push(step_of(&board, step));
        for deduction in &step.marks {
            board.set(deduction.side, deduction.mark);
        }
    }
    steps
}

/// The techniques above the basic rung that a trace uses, as in
/// "junction 3, colour-count 1"; "basic" if there is none.
pub fn techniques_used(trace: &Trace) -> String {
    let basic = lab_rate::EASY.cap;
    let parts: Vec<String> = trace
        .counts
        .iter()
        .filter(|count| count.steps > 0 && !basic.contains(count.technique))
        .map(|count| format!("{} {}", count.technique.id(), count.steps))
        .collect();
    if parts.is_empty() {
        "basic".into()
    } else {
        parts.join(", ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::notes::{door_name, line_name};
    use crate::study::Scale;
    use lab_core::{Loop, Rng64, sub_seed};
    use lab_engine::State;
    use lab_frontier::sample_board;
    use lab_rate::{Cap, LADDER, Technique, all_steps, next_step};
    use lab_variants::{Options, Thinned, VariantId, thin_to};

    /// A puzzle of the variant in place `i` that aims at the rung `target`
    /// of the ladder, with its solution.
    fn puzzle_of(i: usize, variant: VariantId, target: usize) -> (Loop, Thinned) {
        // The what-if rungs are rare on the smallest boards.
        let n = if target < 3 { 6 } else { 8 };
        let seed = sub_seed(42, (i * 10 + target) as u64);
        let lp = sample_board(n, 0, &mut Rng64::new(seed)).expect("a board");
        let mut caps = Scale::Named.caps(variant);
        let options = Options::default();
        let made = thin_to(variant, &lp, &options, &mut caps, target, seed, 4);
        (lp, made)
    }

    #[test]
    fn steps_decide_every_side_as_in_the_solution() {
        let mut what_ifs = 0;
        let mut focused = 0;
        for (i, variant) in VariantId::ALL.into_iter().enumerate() {
            for target in 0..5usize {
                let (lp, made) = puzzle_of(i, variant, target);
                let (steps, trace) = steps(&made.puzzle, Areas::All);
                assert!(trace.solved, "{variant} {target}");
                assert_eq!(steps.len(), trace.steps.len());
                let givens = State::new(&made.puzzle);
                let grid = lp.grid();
                let mut seen = vec![false; lp.lines.len()];
                for step in &steps {
                    assert!(!step.marks.is_empty());
                    for &(side, mark) in &step.marks {
                        assert_eq!(mark == "line", lp.lines[side], "{variant}: side {side}");
                        assert_eq!(givens.mark(side), Mark::Unknown, "{variant}: a given");
                        assert!(!seen[side], "{variant}: side {side} twice");
                        seen[side] = true;
                    }
                    let technique = Technique::from_id(step.id).expect("a technique of the ladder");
                    // A step goes by the name of its technique; one at a
                    // single cell may go by the name of the door argument,
                    // and a count of colours on one side of a numbered grid
                    // line goes by the name of that.
                    let door =
                        technique == Technique::CellPatterns && step.technique == door_name();
                    let line = technique == Technique::ColourCount
                        && step.kind == Some(SubKind::Band)
                        && step.focus.clues.len() == 1
                        && step.technique == line_name();
                    assert!(step.technique == technique.name().into() || door || line);
                    assert!(!step.note.en.is_empty() && !step.note.ja.is_empty());
                    assert!(step.focus.cells.iter().all(|&c| c < grid.n_cells()));
                    assert!(step.focus.points.iter().all(|&p| p < grid.n_points()));
                    assert!(step.focus.sides.iter().all(|&s| s < grid.n_sides()));
                    let n_clues = made.puzzle.clues.len();
                    assert!(step.focus.clues.iter().all(|&clue| clue < n_clues));
                    let empty = step.focus == Focus::default();
                    focused += usize::from(!empty);
                    if technique.what_if_depth().is_some() {
                        what_ifs += 1;
                        assert!(step.note.en.starts_with("Suppose the marked side"));
                        assert_eq!(step.focus.sides, [step.marks[0].0]);
                    }
                }
                for (side, &decided) in seen.iter().enumerate() {
                    assert_eq!(
                        decided,
                        givens.mark(side) == Mark::Unknown,
                        "{variant}: side {side} is left open"
                    );
                }
                // The small print names what is above the basic rung.
                let used = techniques_used(&trace);
                assert_eq!(
                    used == "basic",
                    made.tier == 0,
                    "{variant} {target}: {used}"
                );
            }
        }
        assert!(what_ifs > 0, "no what-if among the steps");
        assert!(focused > 0, "no step has anything to highlight");
    }

    #[test]
    fn a_step_at_one_cell_is_named_after_its_sentence() {
        // A step of "cell-patterns" whose sentence is "one way in, one way
        // out" goes by that name, one that tries every way through its cell
        // by the name of the technique, and no other step by either.
        let mut doors = 0;
        for (i, variant) in VariantId::ALL.into_iter().enumerate() {
            for target in 0..5usize {
                let (_, made) = puzzle_of(i, variant, target);
                let (steps, _) = steps(&made.puzzle, Areas::All);
                for step in &steps {
                    let door = step.technique == door_name();
                    if step.id != "cell-patterns" {
                        assert!(!door, "{variant} {target}: {}", step.id);
                        continue;
                    }
                    let tries = step.note.en.starts_with("Try every way to give this cell");
                    assert_eq!(door, !tries, "{variant} {target}: {}", step.note.en);
                    if tries {
                        assert_eq!(step.technique, Technique::CellPatterns.name().into());
                    }
                    doors += usize::from(door);
                }
            }
        }
        assert!(doors > 0, "no step is the door argument");
    }

    #[test]
    fn every_step_is_the_cheapest_one_there_is_where_it_stands() {
        // The steps are played again on marks kept here: what a step says is
        // looked up from the clues and the marks of the steps before it.
        let basic = lab_rate::EASY.cap;
        for (i, variant) in VariantId::ALL.into_iter().enumerate() {
            for target in 0..5usize {
                let (_, made) = puzzle_of(i, variant, target);
                let puzzle = &made.puzzle;
                let (steps, trace) = steps(puzzle, Areas::All);
                let givens = State::new(puzzle);
                let sides = puzzle.grid().n_sides();
                let mut marks: Vec<Mark> = (0..sides).map(|side| givens.mark(side)).collect();
                for (number, step) in steps.iter().enumerate() {
                    let here = format!("{variant} {target}, step {number} ({})", step.id);
                    // No technique below it on the ladder has a step here.
                    let place = LADDER
                        .iter()
                        .position(|entry| entry.id == step.id)
                        .expect("a technique of the ladder");
                    for entry in &LADDER[..place] {
                        let cheaper = all_steps(puzzle, &marks, entry.technique).expect("no clash");
                        assert!(cheaper.is_empty(), "{here}: {} comes first", entry.id);
                    }
                    // It is the step a solver gets here that knows nothing
                    // of the steps before but their marks.
                    let next = next_step(puzzle, &marks, Cap::FULL)
                        .expect("no clash")
                        .expect("a step");
                    assert_eq!(next.technique.id(), step.id, "{here}");
                    let proved: Vec<(SideId, &str)> = next
                        .marks
                        .iter()
                        .map(|deduction| {
                            let line = deduction.mark == Mark::Line;
                            (deduction.side, if line { "line" } else { "cross" })
                        })
                        .collect();
                    assert_eq!(step.marks, proved, "{here}");
                    assert_eq!(step.kind, next.kind, "{here}");
                    assert_eq!(step.focus.cells, next.focus.cells, "{here}");
                    assert_eq!(step.focus.points, next.focus.points, "{here}");
                    assert_eq!(step.focus.sides, next.focus.sides, "{here}");
                    assert_eq!(step.focus.clues, next.focus.clues, "{here}");
                    for &(side, mark) in &step.marks {
                        assert_eq!(marks[side], Mark::Unknown, "{here}");
                        marks[side] = if mark == "line" {
                            Mark::Line
                        } else {
                            Mark::Cross
                        };
                    }
                }
                // Nothing is left to do.
                assert_eq!(next_step(puzzle, &marks, Cap::FULL), Ok(None));
                assert!(marks.iter().all(|&mark| mark != Mark::Unknown));

                // The small print counts the steps above the basic rung by
                // technique, in the order of the ladder.
                let counted: Vec<String> = LADDER
                    .iter()
                    .filter(|entry| !basic.contains(entry.technique))
                    .map(|entry| (entry.id, steps.iter().filter(|s| s.id == entry.id).count()))
                    .filter(|&(_, count)| count > 0)
                    .map(|(id, count)| format!("{id} {count}"))
                    .collect();
                let used = techniques_used(&trace);
                if counted.is_empty() {
                    assert_eq!(used, "basic", "{variant} {target}");
                } else {
                    assert_eq!(used, counted.join(", "), "{variant} {target}");
                }
            }
        }
    }
}
