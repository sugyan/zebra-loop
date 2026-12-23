//! One puzzle, step by step.

use std::io::Write;

use zebra_loop_solver::logic::analysis_hooks::trace_without;
use zebra_loop_solver::logic::{LADDER, Outcome, Technique, describe};

use crate::Result;
use crate::bottlenecks::Counted;
use crate::necessity::names;
use crate::puzzles::{Rated, steps_per_technique};
use crate::texture::Texture;

pub fn explain(out: &mut dyn Write, puzzle: &Rated, disabled: &[Technique]) -> Result {
    let found = &puzzle.found;
    writeln!(out, "{}", found.puzzle)?;
    writeln!(out, "\n{}", found.puzzle.to_compact())?;
    writeln!(
        out,
        "\n=== Logic trace (n={}, seed={}, disable=[{}]) ===",
        found.puzzle.n(),
        puzzle.seed,
        names(disabled)
    )?;
    let trace = trace_without(&found.puzzle, disabled);
    for (at, step) in trace.steps.iter().enumerate() {
        writeln!(
            out,
            "{:>3}. [{}] {}",
            at + 1,
            step.technique,
            describe(step, &found.puzzle)
        )?;
    }

    writeln!(out, "\n=== Summary ===")?;
    let steps = trace.steps.len();
    match (trace.difficulty, trace.outcome) {
        (Some(difficulty), _) => writeln!(out, "  difficulty: {difficulty}  ({steps} steps)")?,
        (None, Outcome::Contradiction) => writeln!(
            out,
            "  difficulty: none, a contradiction after {steps} steps"
        )?,
        (None, _) => writeln!(out, "  difficulty: UNSOLVABLE  (stuck after {steps} steps)")?,
    }
    if !disabled.is_empty() {
        writeln!(out, "  with every technique: {}", found.difficulty)?;
    }
    writeln!(
        out,
        "  attempts: {}{}",
        found.attempts,
        if found.exact {
            ""
        } else {
            " (missed the difficulty asked for)"
        }
    )?;
    writeln!(
        out,
        "  walls: {}, counts: {}, black cells: {}",
        found.puzzle.walls().count(),
        found.puzzle.counts().count(),
        found.puzzle.black_cells().count()
    )?;
    let texture = Texture::of(&trace);
    writeln!(
        out,
        "  forced stalls: {}, top-tier steps: {}, longest stall: {}",
        texture.stalls(),
        texture.top_steps(),
        texture.longest_stall()
    )?;
    if disabled.is_empty() {
        let bottlenecks = Counted::of(puzzle).at_once.bottlenecks();
        writeln!(out, "  bottleneck count: {bottlenecks}")?;
    }
    writeln!(out, "  technique step counts:")?;
    for (rung, steps) in LADDER.iter().zip(steps_per_technique(&trace)) {
        if steps > 0 {
            writeln!(out, "    {}: {steps}", rung.id)?;
        }
    }
    Ok(())
}
