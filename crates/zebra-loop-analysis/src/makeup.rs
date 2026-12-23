//! What the two highest difficulties are made of.

use std::io::Write;

use zebra_loop_solver::logic::{MAX_DEEP_ROUNDS, MAX_ROUNDS, Reason, Technique, Trace};

use crate::Result;
use crate::stats::{mean, percent};

/// The head of the table that [`expert_row`] fills.
pub fn write_expert_head(out: &mut dyn Write) -> Result {
    writeln!(
        out,
        "| n | Terrain | puzzles | only `area-colours`, % | both, % | only `what-if`, % \
         | `area-colours` steps: mean | `what-if` steps: mean |"
    )?;
    writeln!(out, "|---:|---|---:|---:|---:|---:|---:|---:|")?;
    Ok(())
}

/// Expert puzzles by the techniques of that difficulty in their traces.
pub fn expert_row(n: usize, terrain: &str, traces: &[&Trace]) -> String {
    if traces.is_empty() {
        return format!("| {n} | {terrain} | 0 | | | | | |");
    }
    let steps = |technique| move |trace: &&Trace| trace.steps_of(technique);
    let areas: Vec<usize> = traces.iter().map(steps(Technique::AreaColours)).collect();
    let what_ifs: Vec<usize> = traces.iter().map(steps(Technique::WhatIf)).collect();
    let among = |is: fn(usize, usize) -> bool| {
        let pairs = areas.iter().zip(&what_ifs);
        let count = pairs.filter(|&(&areas, &what_ifs)| is(areas, what_ifs));
        percent(count.count(), traces.len())
    };
    format!(
        "| {n} | {terrain} | {} | {} | {} | {} | {:.1} | {:.1} |",
        traces.len(),
        among(|areas, what_ifs| areas > 0 && what_ifs == 0),
        among(|areas, what_ifs| areas > 0 && what_ifs > 0),
        among(|areas, what_ifs| areas == 0 && what_ifs > 0),
        mean(areas.iter().copied()),
        mean(what_ifs.iter().copied()),
    )
}

/// The head of the table that [`master_row`] fills.
pub fn write_master_head(out: &mut dyn Write) -> Result {
    writeln!(
        out,
        "| n | Terrain | puzzles | 1 step, % | 2 | 3 | 4 | 5 or more | steps: mean, max \
         | steps of 3 rounds, % | of 4 rounds, % | puzzles with one of 4 rounds, % |"
    )?;
    writeln!(
        out,
        "|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|"
    )?;
    Ok(())
}

/// The rounds of every `deep-what-if` of a trace.
fn deep_rounds(trace: &Trace) -> Vec<usize> {
    let deep = trace.steps.iter();
    let deep = deep.filter(|step| step.technique == Technique::DeepWhatIf);
    deep.map(|step| match &step.reason {
        Reason::WhatIf { rounds, .. } => rounds.len(),
        reason => unreachable!("a what-if has the reason of one, not {reason:?}"),
    })
    .collect()
}

/// Master puzzles by the `deep-what-if` steps in their traces.
pub fn master_row(n: usize, terrain: &str, traces: &[&Trace]) -> String {
    if traces.is_empty() {
        return format!("| {n} | {terrain} | 0 | | | | | | | | | |");
    }
    let deep: Vec<Vec<usize>> = traces.iter().map(|trace| deep_rounds(trace)).collect();
    let mut histogram = [0; 5];
    for rounds in &deep {
        histogram[rounds.len().clamp(1, 5) - 1] += 1;
    }
    let rounds: Vec<usize> = deep.iter().flatten().copied().collect();
    let of = |wanted| rounds.iter().filter(|&&rounds| rounds == wanted).count();
    let deepest = deep.iter().filter(|r| r.contains(&MAX_DEEP_ROUNDS)).count();
    format!(
        "| {n} | {terrain} | {} | {} | {:.1}, {} | {} | {} | {} |",
        deep.len(),
        histogram
            .map(|count| percent(count, deep.len()))
            .join(" | "),
        mean(deep.iter().map(Vec::len)),
        deep.iter().map(Vec::len).max().unwrap_or(0),
        percent(of(MAX_ROUNDS + 1), rounds.len()),
        percent(of(MAX_DEEP_ROUNDS), rounds.len()),
        percent(deepest, deep.len()),
    )
}

#[cfg(test)]
mod tests {
    use zebra_loop_core::{Mark, Marks};
    use zebra_loop_solver::logic::{Conflict, LADDER, Outcome, Step, TechniqueCount};

    use super::*;

    /// A trace of steps that say nothing but their technique and, for the what-ifs,
    /// how many rounds they take.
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
    fn expert_puzzles_by_their_techniques() {
        use Technique::{AreaColours, WhatIf};
        let traces = [
            trace_of(&[(AreaColours, 0), (AreaColours, 0)]),
            trace_of(&[(AreaColours, 0)]),
            trace_of(&[(AreaColours, 0), (WhatIf, 1)]),
            trace_of(&[(WhatIf, 2), (WhatIf, 0)]),
        ];
        let traces: Vec<&Trace> = traces.iter().collect();
        assert_eq!(
            expert_row(6, "open", &traces),
            "| 6 | open | 4 | 50.0 | 25.0 | 25.0 | 1.0 | 0.8 |"
        );
        assert_eq!(
            expert_row(6, "open", &traces[..1])[..22],
            *"| 6 | open | 1 | 100.0"
        );
    }

    #[test]
    fn master_puzzles_by_their_deep_steps() {
        use Technique::{DeepWhatIf, WhatIf};
        let traces = [
            trace_of(&[(DeepWhatIf, 3)]),
            trace_of(&[(WhatIf, 2), (DeepWhatIf, 3), (DeepWhatIf, 4)]),
            trace_of(&[(DeepWhatIf, 3); 6]),
            trace_of(&[(DeepWhatIf, 4)]),
        ];
        let traces: Vec<&Trace> = traces.iter().collect();
        assert_eq!(
            master_row(8, "auto", &traces),
            "| 8 | auto | 4 | 50.0 | 25.0 | 0.0 | 0.0 | 25.0 | 2.5, 6 | 80.0 | 20.0 | 50.0 |"
        );
    }
}
