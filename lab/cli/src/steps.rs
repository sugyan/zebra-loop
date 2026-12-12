//! Solver steps for the Hint button of the sample page.
//!
//! The steps are the trace of `lab_rate` with its whole ladder: always the
//! cheapest named technique that has a step. Each step carries the name of
//! its technique, a sentence that explains it, and what to highlight.

use lab_core::{CellId, PointId, Puzzle, SideId};
use lab_engine::Mark;
use lab_rate::{SubKind, Technique, Trace};
use serde::Serialize;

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
}

/// One step of a sample's trace, in the shape the sample page reads.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Step {
    /// The id of the technique on the ladder of `lab_rate`.
    pub id: &'static str,
    pub technique: Text,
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

/// A what-if in words: what was assumed, how soon it failed, what follows.
fn what_if_note(proved: Mark, depth: u32) -> Text {
    let (assumed_en, assumed_ja, then_en, then_ja) = match proved {
        Mark::Cross => ("were a line", "線", "it gets a cross", "×"),
        _ => ("had a cross", "×", "it is a line", "線"),
    };
    let (fails_en, fails_ja) = match depth {
        0 => (
            "that breaks a rule at once".to_string(),
            "すぐにルールに反します".to_string(),
        ),
        1 => (
            "the moves this forces break a rule after one round".to_string(),
            "決まるところを1回進めると矛盾します".to_string(),
        ),
        rounds => (
            format!("the moves this forces break a rule after {rounds} rounds"),
            format!("決まるところを{rounds}回進めると矛盾します"),
        ),
    };
    Text {
        en: format!("Suppose the highlighted side {assumed_en}: {fails_en}. So {then_en}."),
        ja: format!(
            "印のついた辺を{assumed_ja}だと仮定すると、{fails_ja}。だからこの辺は{then_ja}です。"
        ),
    }
}

/// The sentence shown with a step: the explanation of its technique, or a
/// more specific one where the kind of place says more. A sentence uses the
/// words of the rules: a lake is a tinted region there, 色のついた領域.
fn note_of(step: &lab_rate::Step) -> Text {
    if let Some(depth) = step.depth {
        return what_if_note(step.marks[0].mark, depth);
    }
    match (step.technique, step.kind) {
        (Technique::Count, Some(SubKind::LakeOutline)) => Text {
            en: "The loop crosses the outline of a tinted region exactly twice, once on the \
                 way in and once on the way out: with both crossings known the rest of the \
                 outline gets a cross, and when only two of its sides are left, both are lines."
                .into(),
            ja: "輪が色のついた領域の輪郭を横切るのは、入るときと出るときのちょうど2回です。\
                 2か所とも決まれば輪郭の残りの辺は×、通れる辺が2本しか残っていなければ\
                 その2本が線になります。"
                .into(),
        },
        (Technique::Count, Some(SubKind::LakeInterior)) => Text {
            en: "A tinted region is passed in one go, so the sides between its cells carry one \
                 line fewer than it has cells: once they are all there the other inner sides \
                 get a cross, and when it needs every inner side it has left, they are all \
                 lines."
                .into(),
            ja: "色のついた領域はひと筆で通り抜けるので、領域の中のマスどうしの間の辺には\
                 「マス数より1本少ない」線が入ります。その本数がそろえば残りの内側の辺は×、\
                 残りを全部使わないと足りなければ全部が線になります。"
                .into(),
        },
        (technique, _) => technique.explanation().into(),
    }
}

fn step_of(step: &lab_rate::Step) -> Step {
    Step {
        id: step.technique.id(),
        technique: step.technique.name().into(),
        marks: step
            .marks
            .iter()
            .map(|deduction| (deduction.side, mark_name(deduction.mark)))
            .collect(),
        note: note_of(step),
        focus: Focus {
            cells: step.focus.cells.clone(),
            points: step.focus.points.clone(),
            sides: step.focus.sides.clone(),
        },
    }
}

/// The steps that solve `puzzle` with named techniques, always the cheapest
/// one that has a step, and the trace they come from. The steps decide every
/// side exactly when the trace is solved, which it is for every puzzle that a
/// rung of the ladder solves.
pub fn steps(puzzle: &Puzzle) -> (Vec<Step>, Trace) {
    let trace = lab_rate::trace(puzzle, lab_rate::Cap::FULL);
    (trace.steps.iter().map(step_of).collect(), trace)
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
    use crate::study::Scale;
    use lab_core::{Rng64, sub_seed};
    use lab_engine::State;
    use lab_frontier::sample_board;
    use lab_variants::{Options, VariantId, thin_to};

    #[test]
    fn steps_decide_every_side_as_in_the_solution() {
        let mut what_ifs = 0;
        let mut focused = 0;
        for (i, variant) in VariantId::ALL.into_iter().enumerate() {
            for target in 0..5usize {
                // The what-if rungs are rare on the smallest boards.
                let n = if target < 3 { 6 } else { 8 };
                let seed = sub_seed(42, (i * 10 + target) as u64);
                let lp = sample_board(n, 0, &mut Rng64::new(seed)).expect("a board");
                let mut caps = Scale::Named.caps(variant);
                let made = thin_to(
                    variant,
                    &lp,
                    &Options::default(),
                    &mut caps,
                    target,
                    seed,
                    4,
                );
                let (steps, trace) = steps(&made.puzzle);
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
                    assert_eq!(step.technique, technique.name().into());
                    assert!(!step.note.en.is_empty() && !step.note.ja.is_empty());
                    assert!(step.focus.cells.iter().all(|&c| c < grid.n_cells()));
                    assert!(step.focus.points.iter().all(|&p| p < grid.n_points()));
                    assert!(step.focus.sides.iter().all(|&s| s < grid.n_sides()));
                    let empty = step.focus == Focus::default();
                    focused += usize::from(!empty);
                    if technique.what_if_depth().is_some() {
                        what_ifs += 1;
                        assert!(step.note.en.starts_with("Suppose the highlighted side"));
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
    fn notes_use_the_words_of_the_rules() {
        let note = |technique, kind| {
            note_of(&lab_rate::Step {
                technique,
                kind,
                marks: Vec::new(),
                focus: lab_rate::Focus::default(),
                depth: None,
            })
        };
        // The rules call a lake a tinted region, in both languages.
        let lake = [SubKind::LakeOutline, SubKind::LakeInterior];
        for kind in lake {
            let text = note(Technique::Count, Some(kind));
            assert!(text.en.contains("tinted region"), "{}", text.en);
            assert!(text.ja.contains("色のついた領域"), "{}", text.ja);
        }
        assert_ne!(
            note(Technique::Count, Some(lake[0])),
            note(Technique::Count, Some(lake[1]))
        );
        // Without a kind that says more, a step has the sentence of its technique.
        assert_eq!(
            note(Technique::Count, Some(SubKind::Post)),
            Technique::Count.explanation().into()
        );
        // No sentence speaks of a lake, which the rules never mention, or
        // calls a clue a hint: ヒント is the button that shows these sentences.
        let mut notes: Vec<Text> = lake
            .iter()
            .map(|&kind| note(Technique::Count, Some(kind)))
            .collect();
        notes.extend(
            lab_rate::LADDER
                .iter()
                .map(|entry| note(entry.technique, None)),
        );
        notes.push(what_if_note(Mark::Line, 0));
        notes.push(what_if_note(Mark::Cross, 2));
        for text in notes {
            assert!(
                !text.ja.contains("ヒント") && !text.ja.contains('湖'),
                "{}",
                text.ja
            );
            let en = text.en.to_lowercase();
            assert!(!en.contains("hint") && !en.contains("lake"), "{}", text.en);
        }
    }

    #[test]
    fn what_ifs_say_what_was_assumed() {
        let cross = what_if_note(Mark::Cross, 0);
        assert_eq!(
            cross.en,
            "Suppose the highlighted side were a line: that breaks a rule at once. So it gets a cross."
        );
        assert!(cross.ja.contains("線だと仮定") && cross.ja.ends_with("×です。"));
        let line = what_if_note(Mark::Line, 3);
        assert_eq!(
            line.en,
            "Suppose the highlighted side had a cross: the moves this forces break a rule after 3 rounds. So it is a line."
        );
        assert!(line.ja.contains("×だと仮定") && line.ja.contains("3回"));
        assert!(what_if_note(Mark::Line, 1).en.contains("after one round"));
    }
}
