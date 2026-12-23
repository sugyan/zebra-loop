//! The generated part of `docs/logic-solver-analysis.md`.

use std::io::Write;

use zebra_loop_core::Difficulty;
use zebra_loop_generator::{GenerateError, Params, Terrain};
use zebra_loop_solver::logic::{Technique, Trace};

use crate::batch::{Totals, write_ratings, write_usage};
use crate::bottlenecks::{Counted, count_row, cross_row, write_count_head, write_cross_head};
use crate::makeup::{expert_row, master_row, write_expert_head, write_master_head};
use crate::necessity::Tally;
use crate::puzzles::{Rated, exact, rated};
use crate::texture::{self, Rows, summary_row, write_extremes, write_summary_head};
use crate::yields;
use crate::{Result, say};

/// The difficulties that have an easier one below them. All steps of an easy puzzle are
/// of its top tier, so there is nothing to say about how they are spread.
const TIERS: [Difficulty; 4] = [
    Difficulty::Medium,
    Difficulty::Hard,
    Difficulty::Expert,
    Difficulty::Master,
];

/// The sets of techniques that are switched off in turn: each one above the easy ones,
/// and the two of expert together.
const DISABLED: [&[Technique]; 8] = [
    &[Technique::RowCount],
    &[Technique::WaysThrough],
    &[Technique::TwoWaysIn],
    &[Technique::LineColours],
    &[Technique::AreaColours],
    &[Technique::WhatIf],
    &[Technique::AreaColours, Technique::WhatIf],
    &[Technique::DeepWhatIf],
];

/// The size of the puzzles that are listed by their seeds, if it is among the sizes.
const LISTED_SIZE: usize = 8;

/// How many of them at each end.
const LISTED: usize = 10;

/// What to measure.
pub struct Plan {
    pub sizes: Vec<usize>,
    pub samples: u64,
    /// The samples of the sizes above 10.
    pub large_samples: u64,
    pub max_attempts: u32,
}

impl Plan {
    fn samples(&self, n: usize) -> u64 {
        if n > 10 {
            self.large_samples
        } else {
            self.samples
        }
    }

    fn params(&self, terrain: Terrain) -> Params {
        Params {
            terrain,
            max_attempts: self.max_attempts,
            band: None,
        }
    }

    /// The puzzles of one size and terrain for every difficulty.
    fn make(&self, n: usize, terrain: Terrain) -> Result<Vec<Vec<Rated>>, GenerateError> {
        say(format_args!("{n}x{n}, terrain {terrain}"));
        let params = self.params(terrain);
        Difficulty::ALL
            .into_iter()
            .map(|difficulty| rated(n, self.samples(n), Some(difficulty), &params))
            .collect()
    }
}

/// The tables that go through the sizes, as rows: each size gives some lines to each.
#[derive(Default)]
struct Tables {
    yields: Vec<String>,
    terrains: Vec<String>,
    necessity: [Vec<String>; DISABLED.len()],
    textures: Vec<String>,
    counts: Vec<String>,
    cross: Vec<String>,
    expert: Vec<String>,
    master: Vec<String>,
}

pub fn report(out: &mut dyn Write, plan: &Plan) -> Result {
    let mut tables = Tables::default();
    let mut batches = Vec::new();
    let mut listed: Vec<(Difficulty, Rows)> = Vec::new();
    for &n in &plan.sizes {
        say(format_args!("{n}x{n}, any difficulty"));
        let puzzles = rated(n, plan.samples(n), None, &plan.params(Terrain::Auto))?;
        batches.push((n, Totals::of(&puzzles)));

        let auto = plan.make(n, Terrain::Auto)?;
        tables.yields.push(yield_row(&format!("{n}"), &auto));
        for terrain in yields::terrains(n) {
            let made = plan.make(n, terrain)?;
            let row = yield_row(&format!("{n} | {terrain}"), &made);
            tables.terrains.push(row);
            if terrain == Terrain::Open {
                add_makeup(&mut tables, n, terrain, &made);
            }
        }
        add_makeup(&mut tables, n, Terrain::Auto, &auto);

        let auto: Vec<Vec<Rated>> = auto.into_iter().map(exact).collect();
        say(format_args!("{n}x{n}, techniques switched off"));
        for (rows, disabled) in tables.necessity.iter_mut().zip(DISABLED) {
            let cells: Vec<String> = TIERS
                .iter()
                .map(|&tier| Tally::of(&auto[tier as usize], disabled).cell())
                .collect();
            rows.push(format!("| {n} | {} |", cells.join(" | ")));
        }
        say(format_args!("{n}x{n}, textures and bottlenecks"));
        for tier in TIERS {
            let puzzles = &auto[tier as usize];
            let rows = texture::rows(puzzles);
            tables.textures.push(summary_row(n, tier, &rows));
            if n == LISTED_SIZE {
                listed.push((tier, rows));
            }
            let counted: Vec<Counted> = puzzles.iter().map(Counted::of).collect();
            tables.counts.push(count_row(n, tier, &counted));
            tables.cross.push(cross_row(n, tier, &counted));
        }
    }
    write(out, plan, &tables, &batches, &listed)
}

/// `| label | easy | ... | master |`, from the calls for each difficulty.
fn yield_row(label: &str, made: &[Vec<Rated>]) -> String {
    let cells = made
        .iter()
        .map(|puzzles| yields::cell(puzzles.iter().map(|puzzle| &puzzle.found)));
    format!("| {label} | {} |", cells.collect::<Vec<_>>().join(" | "))
}

/// The rows of one size and terrain about expert and master puzzles.
fn add_makeup(tables: &mut Tables, n: usize, terrain: Terrain, made: &[Vec<Rated>]) {
    let traces = |difficulty: Difficulty| -> Vec<&Trace> {
        let puzzles = made[difficulty as usize].iter();
        let exact = puzzles.filter(|puzzle| puzzle.found.exact);
        exact.map(|puzzle| &puzzle.trace).collect()
    };
    let name = terrain.to_string();
    let expert = expert_row(n, &name, &traces(Difficulty::Expert));
    let master = master_row(n, &name, &traces(Difficulty::Master));
    tables.expert.push(expert);
    tables.master.push(master);
}

fn write(
    out: &mut dyn Write,
    plan: &Plan,
    tables: &Tables,
    batches: &[(usize, Totals)],
    listed: &[(Difficulty, Rows)],
) -> Result {
    let samples = samples_in_words(plan);
    let names = Difficulty::ALL.map(|difficulty| difficulty.as_str());
    let tiers = TIERS.map(|difficulty| difficulty.as_str());

    writeln!(out, "## Target yield\n")?;
    writeln!(
        out,
        "Automatic terrain, {samples} for each\nsize and difficulty, at most {} attempts. Each \
         cell shows `reached / at once / attempts`: the\npercentage of seeds that reached the \
         difficulty exactly, the percentage that did with the\nfirst board, and the mean number of \
         attempts, failed calls included.\n",
        plan.max_attempts
    )?;
    writeln!(out, "| n | {} |", names.join(" | "))?;
    writeln!(out, "|---:|{}", "---:|".repeat(names.len()))?;
    write_rows(out, &tables.yields)?;

    writeln!(out, "### By terrain\n")?;
    writeln!(
        out,
        "The same for each terrain that the automatic one chooses from, with as many seeds for \
         each\ncell.\n"
    )?;
    writeln!(out, "| n | Terrain | {} |", names.join(" | "))?;
    writeln!(out, "|---:|---|{}", "---:|".repeat(names.len()))?;
    write_rows(out, &tables.terrains)?;

    writeln!(out, "## Technique necessity\n")?;
    writeln!(
        out,
        "The puzzles of the table of target yield that reached the difficulty (automatic \
         terrain),\nsolved again with techniques switched off. Each cell shows `used / harder / \
         unsolvable`:\nhow many puzzles have a step of a technique that is switched off in their \
         trace, how many\nare still solved but take a harder technique, and how many are not \
         solved any more.\n"
    )?;
    for (disabled, rows) in DISABLED.iter().zip(&tables.necessity) {
        let ids: Vec<String> = disabled.iter().map(|t| format!("`{t}`")).collect();
        writeln!(out, "### Without {}\n", ids.join(" and "))?;
        writeln!(out, "| n | {} |", tiers.join(" | "))?;
        writeln!(out, "|---:|{}", "---:|".repeat(tiers.len()))?;
        write_rows(out, rows)?;
    }

    writeln!(out, "## Batch results\n")?;
    writeln!(
        out,
        "Puzzles for which no difficulty was asked: the first board of each seed, thinned under \
         the\nwhole ladder. Automatic terrain, {samples}\nfor each size. The columns easy to \
         master count puzzles.\n"
    )?;
    write_ratings(out, batches)?;
    writeln!(out, "\n## Technique usage\n")?;
    writeln!(
        out,
        "The steps of each technique in these puzzles, all together:\n"
    )?;
    write_usage(out, batches, |totals| &totals.steps)?;
    writeln!(out, "\nThe puzzles in which it has a step:\n")?;
    write_usage(out, batches, |totals| &totals.puzzles)?;

    writeln!(out, "\n## Difficulty texture\n")?;
    writeln!(
        out,
        "The puzzles of the table of target yield that reached the difficulty (automatic \
         terrain).\nThe columns from 1 stall to 5 or more count puzzles; *mid reliefs* are the \
         stalls after which\nthe solver came down to a difficulty between easy and the top \
         tier.\n"
    )?;
    write_summary_head(out)?;
    write_rows(out, &tables.textures)?;
    if !listed.is_empty() {
        writeln!(
            out,
            "The puzzles at both ends for size {LISTED_SIZE}, by stalls, then top steps, then \
             longest stall:\n"
        )?;
    }
    for (difficulty, rows) in listed {
        write_extremes(out, *difficulty, rows, LISTED)?;
    }

    writeln!(out, "## Bottleneck count\n")?;
    writeln!(
        out,
        "The same puzzles. The columns from count 1 to 5 or more count puzzles; the widths and\n\
         cascades are those of all their rounds.\n"
    )?;
    write_count_head(out)?;
    write_rows(out, &tables.counts)?;

    writeln!(out, "## Puzzles with a single bottleneck\n")?;
    writeln!(
        out,
        "The same puzzles again, by the top-tier steps of the trace and by the bottleneck count, \
         its\nrounds. A puzzle never has more rounds than steps. The columns from `1 step: 1 round` \
         to\n`3 or more` count puzzles. The last four are percentages of the puzzles, the third of \
         them of\nthose with 2 or more steps.\n"
    )?;
    write_cross_head(out)?;
    write_rows(out, &tables.cross)?;

    writeln!(out, "## What expert and master puzzles are made of\n")?;
    writeln!(
        out,
        "The puzzles of the tables of target yield that reached the difficulty, on the open and \
         on\nthe automatic terrain. Expert puzzles by the techniques of that difficulty in their \
         trace:\n"
    )?;
    write_expert_head(out)?;
    write_rows(out, &tables.expert)?;
    writeln!(
        out,
        "Master puzzles by the number of `deep-what-if` steps in their trace, and how many \
         rounds\nthese steps take:\n"
    )?;
    write_master_head(out)?;
    for row in &tables.master {
        writeln!(out, "{row}")?;
    }
    Ok(())
}

fn write_rows(out: &mut dyn Write, rows: &[String]) -> Result {
    for row in rows {
        writeln!(out, "{row}")?;
    }
    writeln!(out)?;
    Ok(())
}

/// `300 seeds (100 for sizes above 10)`.
fn samples_in_words(plan: &Plan) -> String {
    let large = plan.sizes.iter().filter(|&&n| n > 10).count();
    match large {
        0 => format!("{} seeds", plan.samples),
        all if all == plan.sizes.len() => format!("{} seeds", plan.large_samples),
        _ => format!(
            "{} seeds ({} for sizes above 10)",
            plan.samples, plan.large_samples
        ),
    }
}
