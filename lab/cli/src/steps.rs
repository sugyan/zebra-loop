//! Solver steps for the Hint button of the sample page.
//!
//! The steps replay the engine's technique-agnostic trace: propagation marks
//! one at a time in the order of the synchronous rounds, and every what-if as a
//! step of its own.

use lab_core::{Puzzle, SideId};
use lab_engine::agnostic::{self, Trace};
use lab_engine::{Mark, Outcome, Rules, State, propagate_rounds};
use serde::Serialize;

/// A text in the two languages of the sample page.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Text {
    pub en: String,
    pub ja: String,
}

/// One step of a sample's trace, in the shape the sample page reads.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Step {
    pub technique: Text,
    /// `[side, "line" | "cross"]` pairs.
    pub marks: Vec<(SideId, &'static str)>,
    pub note: Text,
}

fn mark_name(mark: Mark) -> &'static str {
    match mark {
        Mark::Line => "line",
        Mark::Cross => "cross",
        Mark::Unknown => unreachable!("only decided sides are recorded"),
    }
}

fn marks_of(state: &State) -> Vec<Mark> {
    (0..state.grid().n_sides()).map(|s| state.mark(s)).collect()
}

fn basic_step(side: SideId, mark: Mark) -> Step {
    // A mark of the propagation may come from the cells next to the side or,
    // with the rules beyond the basic ones, from marks further away.
    let (en, ja) = match mark {
        Mark::Line => (
            "The clues and the marks so far leave no other choice: the loop passes here.",
            "ヒントとここまでの印から、ここは線が通るしかありません。",
        ),
        _ => (
            "The clues and the marks so far rule it out: the loop does not pass here.",
            "ヒントとここまでの印から、ここは線が通れません。",
        ),
    };
    Step {
        technique: Text {
            en: "Direct".into(),
            ja: "直接わかる".into(),
        },
        marks: vec![(side, mark_name(mark))],
        note: Text {
            en: en.into(),
            ja: ja.into(),
        },
    }
}

fn what_if_step(side: SideId, proved: Mark, depth: u32) -> Step {
    let (assumed_en, assumed_ja) = match proved {
        Mark::Cross => ("a line", "線"),
        _ => ("a cross", "×"),
    };
    // Depth 0: the assumption contradicts what is already known, before any
    // consequence is drawn from it.
    let note = match depth {
        0 => Text {
            en: format!(
                "Suppose this side were {assumed_en}: that contradicts the marks so far at once."
            ),
            ja: format!("ここを{assumed_ja}と仮定すると、ここまでの印とすぐに矛盾します。"),
        },
        1 => Text {
            en: format!(
                "Suppose this side were {assumed_en}: the first round of consequences leads to a contradiction."
            ),
            ja: format!("ここを{assumed_ja}と仮定すると、1段先で矛盾します。"),
        },
        rounds => Text {
            en: format!(
                "Suppose this side were {assumed_en}: following the consequences for {rounds} rounds leads to a contradiction."
            ),
            ja: format!("ここを{assumed_ja}と仮定すると、{rounds}段先で矛盾します。"),
        },
    };
    Step {
        technique: Text {
            en: format!("What-if ({depth})"),
            ja: format!("仮定（{depth}段）"),
        },
        marks: vec![(side, mark_name(proved))],
        note,
    }
}

/// The steps that solve `puzzle` with the base rules and what-ifs up to
/// `max_depth`, and the engine's trace they follow. The steps decide every side
/// exactly when the trace's tier is not `XX`.
pub fn steps(puzzle: &Puzzle, base: Rules, max_depth: Option<u8>) -> (Vec<Step>, Trace) {
    let trace = agnostic::trace(puzzle, base, max_depth);
    let mut state = State::new(puzzle);
    let mut out = Vec::new();
    let mut what_ifs = trace.steps.iter();
    loop {
        // Propagation, one round at a time.
        loop {
            let before = marks_of(&state);
            let sweep = propagate_rounds(&mut state, base, 1);
            if sweep.outcome == Outcome::Contradiction {
                return (out, trace);
            }
            let after = marks_of(&state);
            for (side, (&a, &b)) in before.iter().zip(&after).enumerate() {
                if a != b {
                    out.push(basic_step(side, b));
                }
            }
            if sweep.outcome == Outcome::Fixpoint {
                break;
            }
        }
        let Some(step) = what_ifs.next() else {
            return (out, trace);
        };
        if state.mark(step.side) == Mark::Unknown {
            state.set(step.side, step.mark);
            out.push(what_if_step(step.side, step.mark, step.depth));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lab_core::{Rng64, sub_seed};
    use lab_frontier::sample_board;
    use lab_variants::{Options, Tier, VariantId, thin_to};

    #[test]
    fn steps_decide_every_side_as_in_the_solution() {
        for (i, variant) in VariantId::ALL.into_iter().enumerate() {
            for target in [0usize, 1, 2] {
                let seed = sub_seed(42, (i * 10 + target) as u64);
                let lp = sample_board(6, 0, &mut Rng64::new(seed)).expect("a board");
                let mut caps: Vec<_> = Tier::ALL.into_iter().map(|t| t.cap(variant)).collect();
                let made = thin_to(
                    variant,
                    &lp,
                    &Options::default(),
                    &mut caps,
                    target,
                    seed,
                    2,
                );
                let (base, depth) = Tier::ALL[target].agnostic(variant).expect("a bounded tier");
                let (steps, trace) = steps(&made.puzzle, base, depth);
                assert_ne!(trace.tier, agnostic::Tier::XX, "{variant} {target}");
                let givens = State::new(&made.puzzle);
                let mut seen = vec![false; lp.lines.len()];
                for step in &steps {
                    for &(side, mark) in &step.marks {
                        assert_eq!(mark == "line", lp.lines[side], "{variant}: side {side}");
                        assert_eq!(givens.mark(side), Mark::Unknown, "{variant}: a given");
                        assert!(!seen[side], "{variant}: side {side} twice");
                        seen[side] = true;
                    }
                }
                for (side, &decided) in seen.iter().enumerate() {
                    assert_eq!(
                        decided,
                        givens.mark(side) == Mark::Unknown,
                        "{variant}: side {side} is left open"
                    );
                }
                let what_ifs = steps
                    .iter()
                    .filter(|s| s.technique.en.starts_with("What-if"))
                    .count();
                assert_eq!(what_ifs, trace.steps.len(), "{variant}");
            }
        }
    }
}
