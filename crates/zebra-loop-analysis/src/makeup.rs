//! What master puzzles are made of.

use std::io::Write;

use zebra_loop_core::Difficulty;
use zebra_loop_solver::logic::{MAX_DEEP_ROUNDS, Reason, Technique, Trace};

use crate::Result;
use crate::stats::{mean, percent};

/// The head of the table that [`kinds_row`] fills.
pub fn write_kinds_head(out: &mut dyn Write) -> Result {
    writeln!(
        out,
        "| n | Terrain | puzzles | only `what-if`, % | both, % | only `deep-what-if`, % \
         | `what-if` steps: mean | `deep-what-if` steps: mean |"
    )?;
    writeln!(out, "|---:|---|---:|---:|---:|---:|---:|---:|")?;
    Ok(())
}

/// Master puzzles by the techniques of that difficulty in their traces.
pub fn kinds_row(n: usize, terrain: &str, traces: &[&Trace]) -> String {
    if traces.is_empty() {
        return format!("| {n} | {terrain} | 0 | | | | | |");
    }
    let steps = |technique| move |trace: &&Trace| trace.steps_of(technique);
    let short: Vec<usize> = traces.iter().map(steps(Technique::WhatIf)).collect();
    let deep: Vec<usize> = traces.iter().map(steps(Technique::DeepWhatIf)).collect();
    let among = |is: fn(usize, usize) -> bool| {
        let pairs = short.iter().zip(&deep);
        let count = pairs.filter(|&(&short, &deep)| is(short, deep));
        percent(count.count(), traces.len())
    };
    format!(
        "| {n} | {terrain} | {} | {} | {} | {} | {:.1} | {:.1} |",
        traces.len(),
        among(|short, deep| short > 0 && deep == 0),
        among(|short, deep| short > 0 && deep > 0),
        among(|short, deep| short == 0 && deep > 0),
        mean(short.iter().copied()),
        mean(deep.iter().copied()),
    )
}

/// The head of the table that [`rounds_row`] fills.
pub fn write_rounds_head(out: &mut dyn Write) -> Result {
    writeln!(
        out,
        "| n | Terrain | puzzles | 1 step, % | 2 | 3 | 4 | 5 or more | steps: mean, max \
         | steps of 1 round, % | of 2 | of 3 | of 4 | puzzles with one of 4 rounds, % |"
    )?;
    writeln!(
        out,
        "|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|"
    )?;
    Ok(())
}

/// The rounds of every what-if of a trace, short or deep.
fn rounds(trace: &Trace) -> Vec<usize> {
    let what_ifs = trace.steps.iter();
    let what_ifs = what_ifs.filter(|step| step.technique.difficulty() == Difficulty::Master);
    what_ifs
        .map(|step| match &step.reason {
            Reason::WhatIf { rounds, .. } => rounds.len(),
            reason => unreachable!("a what-if has the reason of one, not {reason:?}"),
        })
        .collect()
}

/// Master puzzles by the number of what-ifs in their traces.
pub fn rounds_row(n: usize, terrain: &str, traces: &[&Trace]) -> String {
    if traces.is_empty() {
        return format!("| {n} | {terrain} | 0 | | | | | | | | | | |");
    }
    let what_ifs: Vec<Vec<usize>> = traces.iter().map(|trace| rounds(trace)).collect();
    let mut histogram = [0; 5];
    for rounds in &what_ifs {
        histogram[rounds.len().clamp(1, 5) - 1] += 1;
    }
    let steps: usize = what_ifs.iter().map(Vec::len).sum();
    let of = |wanted| {
        let rounds = what_ifs.iter().flatten();
        percent(rounds.filter(|&&rounds| rounds == wanted).count(), steps)
    };
    let deepest = what_ifs.iter().filter(|r| r.contains(&MAX_DEEP_ROUNDS));
    format!(
        "| {n} | {terrain} | {} | {} | {:.1}, {} | {} | {} |",
        what_ifs.len(),
        histogram
            .map(|count| percent(count, what_ifs.len()))
            .join(" | "),
        mean(what_ifs.iter().map(Vec::len)),
        what_ifs.iter().map(Vec::len).max().unwrap_or(0),
        [1, 2, 3, MAX_DEEP_ROUNDS].map(of).join(" | "),
        percent(deepest.count(), what_ifs.len()),
    )
}

#[cfg(test)]
mod tests {
    use zebra_loop_core::{Mark, Marks};
    use zebra_loop_solver::logic::{Conflict, LADDER, Outcome, Step, TechniqueCount};

    use Technique::{AreaColours, DeepWhatIf, WhatIf};

    use super::*;

    /// A trace of steps that say nothing but their technique and how many rounds they take.
    fn trace_of(steps: &[(Technique, usize)]) -> Trace {
        let reason = |rounds| Reason::WhatIf {
            side: 0,
            assumed: Mark::Line,
            rounds: vec![Vec::new(); rounds],
            conflict: Conflict::TooFewSides { cell: 0, left: 1 },
        };
        let step = |&(technique, rounds)| Step {
            technique,
            marks: Vec::new(),
            reason: reason(rounds),
        };
        let count = |technique| steps.iter().filter(|step| step.0 == technique).count();
        Trace {
            steps: steps.iter().map(step).collect(),
            outcome: Outcome::Solved,
            solved: true,
            difficulty: steps.iter().map(|step| step.0.difficulty()).max(),
            counts: LADDER
                .iter()
                .map(|rung| TechniqueCount {
                    technique: rung.technique,
                    steps: count(rung.technique),
                })
                .collect(),
            marks: Marks {
                lines: Vec::new(),
                crosses: Vec::new(),
            },
        }
    }

    #[test]
    fn puzzles_by_their_techniques() {
        let traces = [
            trace_of(&[(WhatIf, 2), (WhatIf, 1)]),
            trace_of(&[(WhatIf, 1)]),
            trace_of(&[(WhatIf, 1), (AreaColours, 0), (DeepWhatIf, 3)]),
            trace_of(&[(DeepWhatIf, 4), (DeepWhatIf, 3)]),
        ];
        let traces: Vec<&Trace> = traces.iter().collect();
        assert_eq!(
            kinds_row(6, "open", &traces),
            "| 6 | open | 4 | 50.0 | 25.0 | 25.0 | 1.0 | 0.8 |"
        );
        assert_eq!(
            kinds_row(6, "open", &traces[..1])[..22],
            *"| 6 | open | 1 | 100.0"
        );
    }

    /// Steps of another difficulty are not among them.
    #[test]
    fn puzzles_by_their_steps_and_rounds() {
        let traces = [
            trace_of(&[(WhatIf, 1)]),
            trace_of(&[(WhatIf, 2), (AreaColours, 0), (DeepWhatIf, 4)]),
            trace_of(&[(DeepWhatIf, 3); 6]),
            trace_of(&[(DeepWhatIf, 4)]),
        ];
        let traces: Vec<&Trace> = traces.iter().collect();
        assert_eq!(
            rounds_row(8, "auto", &traces),
            "| 8 | auto | 4 | 50.0 | 25.0 | 0.0 | 0.0 | 25.0 | 2.5, 6 \
             | 10.0 | 10.0 | 60.0 | 20.0 | 50.0 |"
        );
    }
}
