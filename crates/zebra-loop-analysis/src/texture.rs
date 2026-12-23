//! Difficulty texture: how the steps of a puzzle's own difficulty are spread over its
//! trace.
//!
//! A trace takes a step of some difficulty only when nothing easier has one. Put the
//! steps in *bursts*, runs of consecutive steps of one difficulty that are as long as
//! they can be. A burst of the *top tier*, the difficulty of the puzzle, is a *forced
//! stall*: the easier techniques had come to a halt.

use std::collections::BTreeMap;
use std::io::Write;

use zebra_loop_core::Difficulty;
use zebra_loop_generator::Params;
use zebra_loop_solver::logic::{Technique, Trace};

use crate::Result;
use crate::puzzles::{Rated, exact, rated};
use crate::stats::{median, percentile};

/// The texture of one trace.
pub struct Texture {
    /// The top tier, or `None` if the puzzle was not solved.
    pub difficulty: Option<Difficulty>,
    pub total_steps: usize,
    /// The lengths of the bursts of each difficulty, in the order of the trace.
    pub bursts: BTreeMap<Difficulty, Vec<usize>>,
    /// The difficulty of the step after a stall, with how many stalls have one of it.
    pub relief: BTreeMap<Difficulty, usize>,
    /// The stalls after which the puzzle was solved: one or none.
    pub solved_after: usize,
}

impl Texture {
    pub fn of(trace: &Trace) -> Texture {
        let steps = trace.steps.iter().map(|step| step.technique);
        Texture::from_steps(steps, trace.difficulty)
    }

    /// From the techniques of the steps, and the difficulty of the puzzle.
    pub fn from_steps(
        steps: impl IntoIterator<Item = Technique>,
        difficulty: Option<Difficulty>,
    ) -> Texture {
        let mut runs: Vec<(Difficulty, usize)> = Vec::new();
        for tier in steps.into_iter().map(Technique::difficulty) {
            match runs.last_mut() {
                Some((last, length)) if *last == tier => *length += 1,
                _ => runs.push((tier, 1)),
            }
        }
        let mut texture = Texture {
            difficulty,
            total_steps: runs.iter().map(|&(_, length)| length).sum(),
            bursts: BTreeMap::new(),
            relief: BTreeMap::new(),
            solved_after: 0,
        };
        for (at, &(tier, length)) in runs.iter().enumerate() {
            texture.bursts.entry(tier).or_default().push(length);
            if Some(tier) == difficulty {
                match runs.get(at + 1) {
                    Some(&(next, _)) => *texture.relief.entry(next).or_default() += 1,
                    None => texture.solved_after += 1,
                }
            }
        }
        texture
    }

    /// The bursts of the top tier.
    pub fn stall_lengths(&self) -> &[usize] {
        let top = self.difficulty.and_then(|tier| self.bursts.get(&tier));
        top.map_or(&[], Vec::as_slice)
    }

    pub fn stalls(&self) -> usize {
        self.stall_lengths().len()
    }

    /// The steps of the top tier.
    pub fn top_steps(&self) -> usize {
        self.stall_lengths().iter().sum()
    }

    pub fn longest_stall(&self) -> usize {
        self.stall_lengths().iter().copied().max().unwrap_or(0)
    }

    /// The stalls after which the solver came down to a difficulty between easy and
    /// the top tier, not to easy.
    pub fn mid_reliefs(&self) -> usize {
        let above_easy = self.relief.iter().filter(|&(&t, _)| t != Difficulty::Easy);
        above_easy.map(|(_, count)| count).sum()
    }

    /// Greater for a grindier puzzle: more stalls, then more top steps, then a longer
    /// stall.
    pub fn grind_key(&self) -> (usize, usize, usize) {
        (self.stalls(), self.top_steps(), self.longest_stall())
    }
}

/// The puzzles of one size and difficulty with their textures, by seed.
pub type Rows = Vec<(u64, Texture)>;

pub fn rows(puzzles: &[Rated]) -> Rows {
    let texture = |puzzle: &Rated| (puzzle.seed, Texture::of(&puzzle.trace));
    puzzles.iter().map(texture).collect()
}

/// The rows from the grindiest to the smoothest. Those with the same key stay in the
/// order of their seeds.
fn ranked(rows: &Rows) -> Vec<&(u64, Texture)> {
    let mut order: Vec<_> = rows.iter().collect();
    order.sort_by_key(|(_, texture)| std::cmp::Reverse(texture.grind_key()));
    order
}

/// The texture of one puzzle.
pub fn show(out: &mut dyn Write, puzzle: &Rated) -> Result {
    let texture = Texture::of(&puzzle.trace);
    let top = puzzle.found.difficulty;
    writeln!(out, "{}", puzzle.found.puzzle)?;
    writeln!(
        out,
        "\n=== Difficulty texture (n={}, seed={}) ===",
        puzzle.found.puzzle.n(),
        puzzle.seed
    )?;
    writeln!(out, "  overall difficulty: {top}")?;
    writeln!(out, "  steps: {}", texture.total_steps)?;
    writeln!(out, "\n  --- top tier: {top} ---")?;
    writeln!(
        out,
        "  forced stalls (bursts): {}   top-tier steps: {}   longest stall: {}",
        texture.stalls(),
        texture.top_steps(),
        texture.longest_stall()
    )?;
    writeln!(out, "  burst sizes: {:?}", texture.stall_lengths())?;
    let relief = texture.relief.iter().map(|(t, count)| (t.as_str(), *count));
    let relief: Vec<String> = relief
        .chain([("solved", texture.solved_after)])
        .filter(|&(_, count)| count > 0)
        .map(|(after, count)| format!("{after} x{count}"))
        .collect();
    writeln!(out, "  relief after each stall: {}", relief.join(", "))?;
    writeln!(out, "\n  --- all tiers ---")?;
    for (tier, bursts) in &texture.bursts {
        writeln!(
            out,
            "  {tier:<7} bursts={:<3} steps={:<3} sizes={bursts:?}",
            bursts.len(),
            bursts.iter().sum::<usize>()
        )?;
    }
    Ok(())
}

/// What `texture-scan` is asked for.
pub struct Scan {
    pub n: usize,
    pub difficulty: Difficulty,
    pub params: Params,
    pub samples: u64,
    /// How many puzzles to list at each end.
    pub top: usize,
    pub markdown: bool,
    /// A further seed to list by itself.
    pub reference: Option<u64>,
}

pub fn scan(out: &mut dyn Write, scan: &Scan) -> Result {
    let (n, difficulty) = (scan.n, scan.difficulty);
    let puzzles = exact(rated(n, scan.samples, Some(difficulty), &scan.params)?);
    let rows = rows(&puzzles);
    let reference = match scan.reference {
        Some(seed) => {
            let puzzle = Rated::new(n, seed, Some(difficulty), &scan.params)?;
            Some((seed, Texture::of(&puzzle.trace)))
        }
        None => None,
    };
    if scan.markdown {
        write_extremes(out, difficulty, &rows, scan.top)?;
        if let Some((seed, texture)) = reference {
            writeln!(
                out,
                "_Reference_: seed {seed} has {} stalls, {} top steps, longest stall {}.\n",
                texture.stalls(),
                texture.top_steps(),
                texture.longest_stall(),
            )?;
        }
        return Ok(());
    }

    writeln!(
        out,
        "=== Texture scan (n={n}, target={difficulty}, terrain={}, samples={}) ===",
        scan.params.terrain, scan.samples
    )?;
    writeln!(
        out,
        "  on target: {}   missed: {}\n",
        rows.len(),
        scan.samples as usize - rows.len()
    )?;
    writeln!(
        out,
        "  seed | steps | stalls | topSteps | maxStall | midRelief"
    )?;
    writeln!(
        out,
        "  -----+-------+--------+----------+----------+----------"
    )?;
    let row = |(seed, texture): &(u64, Texture)| {
        format!(
            "  {seed:>4} | {:>5} | {:>6} | {:>8} | {:>8} | {:>9}",
            texture.total_steps,
            texture.stalls(),
            texture.top_steps(),
            texture.longest_stall(),
            texture.mid_reliefs()
        )
    };
    for texture in &rows {
        writeln!(out, "{}", row(texture))?;
    }
    let order = ranked(&rows);
    writeln!(out, "\n  grindiest {}:", scan.top.min(rows.len()))?;
    for texture in order.iter().take(scan.top) {
        writeln!(out, "{}", row(texture))?;
    }
    writeln!(out, "\n  smoothest {}:", scan.top.min(rows.len()))?;
    for texture in order.iter().rev().take(scan.top) {
        writeln!(out, "{}", row(texture))?;
    }
    if let Some(reference) = &reference {
        writeln!(out, "\n  reference:\n{}", row(reference))?;
    }
    Ok(())
}

/// The head of the table that [`summary_row`] fills.
pub fn write_summary_head(out: &mut dyn Write) -> Result {
    writeln!(
        out,
        "| n | Difficulty | puzzles | stalls: min, median, max | 1 stall | 2 | 3 | 4 | 5 or more \
         | top steps: median | longest stall: median | mid reliefs, % |"
    )?;
    writeln!(
        out,
        "|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|"
    )?;
    Ok(())
}

/// The textures of one size and difficulty in a line.
pub fn summary_row(n: usize, difficulty: Difficulty, rows: &Rows) -> String {
    if rows.is_empty() {
        return format!("| {n} | {difficulty} | 0 | | | | | | | | | |");
    }
    let numbers = |number: fn(&Texture) -> usize| -> Vec<usize> {
        rows.iter().map(|(_, texture)| number(texture)).collect()
    };
    let stalls = numbers(Texture::stalls);
    let mut histogram = [0; 5];
    for &stalls in &stalls {
        histogram[stalls.clamp(1, 5) - 1] += 1;
    }
    let all: usize = stalls.iter().sum();
    let mid: usize = numbers(Texture::mid_reliefs).iter().sum();
    format!(
        "| {n} | {difficulty} | {} | {}, {}, {} | {} | {} | {} | {:.0} |",
        rows.len(),
        percentile(&stalls, 0),
        median(&stalls),
        percentile(&stalls, 100),
        histogram.map(|count: usize| count.to_string()).join(" | "),
        median(&numbers(Texture::top_steps)),
        median(&numbers(Texture::longest_stall)),
        100.0 * mid as f64 / all as f64,
    )
}

/// Tables of the `top` grindiest and smoothest puzzles of a difficulty.
pub fn write_extremes(
    out: &mut dyn Write,
    difficulty: Difficulty,
    rows: &Rows,
    top: usize,
) -> Result {
    writeln!(out, "### {difficulty}\n")?;
    if rows.is_empty() {
        writeln!(out, "No puzzle of this difficulty among the seeds.\n")?;
        return Ok(());
    }
    let order = ranked(rows);
    let count = top.min(rows.len());
    let mut table = |title: &str, rows: Vec<&&(u64, Texture)>| -> Result {
        writeln!(out, "**{title} {count}** of {}:\n", order.len())?;
        writeln!(out, "| seed | stalls | top steps | longest stall |")?;
        writeln!(out, "|---:|---:|---:|---:|")?;
        for (seed, texture) in rows {
            let (stalls, steps, longest) = texture.grind_key();
            writeln!(out, "| {seed} | {stalls} | {steps} | {longest} |")?;
        }
        writeln!(out)?;
        Ok(())
    };
    table("Grindiest", order.iter().take(count).collect())?;
    table("Smoothest", order.iter().rev().take(count).collect())
}

#[cfg(test)]
mod tests {
    use Technique::*;

    use super::*;

    fn of(steps: &[Technique], difficulty: Option<Difficulty>) -> Texture {
        Texture::from_steps(steps.iter().copied(), difficulty)
    }

    #[test]
    fn one_stall() {
        let steps = [
            FullCell,
            LineCount,
            LineColours,
            LineColours,
            TwoOpenSides,
            FullCell,
        ];
        let texture = of(&steps, Some(Difficulty::Hard));
        assert_eq!(texture.total_steps, 6);
        assert_eq!(texture.stall_lengths(), [2]);
        assert_eq!(texture.grind_key(), (1, 2, 2));
        assert_eq!(texture.relief, BTreeMap::from([(Difficulty::Easy, 1)]));
        assert_eq!((texture.solved_after, texture.mid_reliefs()), (0, 0));
        assert_eq!(texture.bursts[&Difficulty::Easy], [2, 2]);
    }

    /// Two techniques of one difficulty are one burst. One of a lower difficulty that is
    /// not easy ends it too.
    #[test]
    fn three_stalls() {
        let steps = [
            TwoOpenSides,
            AreaColours,
            WhatIf,
            WhatIf,
            FullCell,
            AreaColours,
            RowCount,
            LineColours,
            WhatIf,
            AreaColours,
        ];
        let texture = of(&steps, Some(Difficulty::Expert));
        assert_eq!(texture.stall_lengths(), [3, 1, 2]);
        assert_eq!(texture.grind_key(), (3, 6, 3));
        let relief = [(Difficulty::Easy, 1), (Difficulty::Medium, 1)];
        assert_eq!(texture.relief, BTreeMap::from(relief));
        assert_eq!((texture.solved_after, texture.mid_reliefs()), (1, 1));
        assert_eq!(texture.bursts[&Difficulty::Medium], [1]);
        assert_eq!(texture.bursts[&Difficulty::Hard], [1]);
    }

    /// A puzzle that is not solved has no top tier, and one without steps no burst.
    #[test]
    fn no_stall() {
        let texture = of(&[FullCell, LineColours, FullCell], None);
        assert_eq!(texture.grind_key(), (0, 0, 0));
        assert_eq!((texture.total_steps, texture.solved_after), (3, 0));
        assert!(texture.relief.is_empty());
        assert_eq!(of(&[], Some(Difficulty::Easy)).grind_key(), (0, 0, 0));
    }

    /// An easy trace is one burst.
    #[test]
    fn an_easy_trace_is_one_stall() {
        let texture = of(&[FullCell, NoEarlyLoop, LineCount], Some(Difficulty::Easy));
        assert_eq!(texture.grind_key(), (1, 3, 3));
        assert_eq!(texture.solved_after, 1);
    }

    #[test]
    fn more_stalls_are_grindier_than_longer_ones() {
        let textures = [
            of(&[RowCount; 9], Some(Difficulty::Medium)),
            of(&[RowCount, FullCell, RowCount], Some(Difficulty::Medium)),
            of(
                &[RowCount, FullCell, RowCount, RowCount],
                Some(Difficulty::Medium),
            ),
            of(&[RowCount, FullCell], Some(Difficulty::Medium)),
        ];
        let rows: Rows = (0..).zip(textures).collect();
        let order: Vec<u64> = ranked(&rows).iter().map(|(seed, _)| *seed).collect();
        assert_eq!(order, [2, 1, 0, 3]);
        assert_eq!(
            summary_row(8, Difficulty::Medium, &rows),
            "| 8 | medium | 4 | 1, 2, 2 | 2 | 2 | 0 | 0 | 0 | 3 | 2 | 0 |"
        );
    }
}
