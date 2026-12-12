//! `lab study`: one puzzle per tier from the same boards for every variant.
//!
//! Every variant sees the same solved boards (series 0 of the master seed), so
//! that differences between the rows of one board come from the rules alone.
//! For every board, variant and tier the study thins the full draft as
//! [`lab_variants::thin_to`] does and records what comes out: the tier the
//! puzzle really has, its clues, and how much reasoning it takes, both on the
//! technique-agnostic scale of `lab_engine::agnostic` and in the named
//! techniques of `lab_rate`.
//!
//! The tiers come from one of two [scales](Scale): what-ifs by depth, or the
//! rungs of the ladder of named techniques.

use std::collections::HashSet;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use lab_core::{Clue, Loop, Puzzle, sub_seed};
use lab_engine::agnostic::{self, UNBOUNDED};
use lab_engine::{Rules, is_unique};
use lab_rate::Technique;
use lab_variants::{
    Cap, ClueStats, OneWayProfile, Options, Thinned, Tier, VariantId, clue_stats, thin_to,
};
use serde::{Deserialize, Serialize};

use crate::boards::{STUDY_SERIES, board, board_seed};

/// A tier of the named scale: every technique up to a place on the ladder of
/// `lab_rate`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rung {
    pub id: &'static str,
    pub cap: lab_rate::Cap,
}

/// The rungs of the named scale, from the strictest to the most lenient: the
/// groups of the ladder, with the what-ifs split by depth. The first one is
/// the easy preset of `lab_rate`: the basic techniques and, for puzzles with a
/// direction, following the flow.
pub const RUNGS: [Rung; 5] = [
    Rung {
        id: "basic",
        cap: lab_rate::EASY.cap,
    },
    Rung {
        id: "local",
        cap: lab_rate::Cap::through(Technique::BlockPatterns),
    },
    Rung {
        id: "regions",
        cap: lab_rate::Cap::through(Technique::WidePatterns),
    },
    Rung {
        id: "what-if-1",
        cap: lab_rate::Cap::through(Technique::WhatIf1),
    },
    Rung {
        id: "what-if-2",
        cap: lab_rate::Cap::through(Technique::WhatIf2),
    },
];

/// What makes the tiers of a study.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Scale {
    /// The technique-agnostic tiers of [`Tier`]: propagation, then what-ifs
    /// by the number of rounds until they fail.
    Agnostic,
    /// The [`RUNGS`] of the ladder of named techniques.
    Named,
}

impl Scale {
    pub const ALL: [Scale; 2] = [Scale::Agnostic, Scale::Named];

    /// The id used on the command line and in the rows.
    pub fn id(self) -> &'static str {
        match self {
            Scale::Agnostic => "agnostic",
            Scale::Named => "named",
        }
    }

    /// The scale with the given id.
    pub fn from_id(id: &str) -> Option<Scale> {
        Scale::ALL.into_iter().find(|scale| scale.id() == id)
    }

    /// The ids of the scale's tiers, from the strictest to the most lenient.
    pub fn tiers(self) -> Vec<&'static str> {
        match self {
            Scale::Agnostic => Tier::ALL.iter().map(|tier| tier.id()).collect(),
            Scale::Named => RUNGS.iter().map(|rung| rung.id).collect(),
        }
    }

    /// The caps of the scale's tiers for a variant, in the order of
    /// [`Scale::tiers`].
    pub fn caps<'a>(self, variant: VariantId) -> Vec<Cap<'a>> {
        match self {
            Scale::Agnostic => Tier::ALL
                .into_iter()
                .map(|tier| tier.cap(variant))
                .collect(),
            Scale::Named => RUNGS
                .iter()
                .map(|rung| -> Cap<'a> {
                    let cap = rung.cap;
                    Box::new(move |puzzle| lab_rate::solvable(puzzle, cap))
                })
                .collect(),
        }
    }
}

/// One line of the study: a variant with its knobs and the tiers to aim at.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Config {
    pub name: &'static str,
    pub scale: Scale,
    pub variant: VariantId,
    pub options: Options,
    /// Indexes into the scale's [tiers](Scale::tiers).
    pub targets: Vec<usize>,
    /// Tells the configurations apart in the seeds; fixed per configuration,
    /// so that a run over fewer variants repeats the rows of a full run.
    stream: u64,
}

/// The configurations of the given variants on a scale: each variant with its
/// default knobs at each of the given tiers (indexes into the scale's tiers),
/// and the one-way variant's tutorial profile at the first tier, which is what
/// it is for. Leaving out a variant or a tier does not change the rows of the
/// others.
pub fn configs(scale: Scale, variants: &[VariantId], tiers: &[usize]) -> Vec<Config> {
    let targets: Vec<usize> = (0..scale.tiers().len())
        .filter(|target| tiers.contains(target))
        .collect();
    let mut out = Vec::new();
    if targets.is_empty() {
        return out;
    }
    // The streams of the agnostic scale are the ones of the first studies,
    // which had no other scale.
    let first = match scale {
        Scale::Agnostic => 0,
        Scale::Named => 100,
    };
    for &variant in variants {
        let index = VariantId::ALL
            .iter()
            .position(|&v| v == variant)
            .expect("a known variant") as u64;
        out.push(Config {
            name: variant.id(),
            scale,
            variant,
            options: Options::default(),
            targets: targets.clone(),
            stream: first + 2 * index,
        });
        if variant == VariantId::OneWay && targets.contains(&0) {
            out.push(Config {
                name: "oneway-tutorial",
                scale,
                variant,
                options: Options {
                    oneway_profile: OneWayProfile::Tutorial,
                    ..Options::default()
                },
                targets: vec![0],
                stream: first + 2 * index + 1,
            });
        }
    }
    out
}

/// What to measure.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plan {
    pub seed: u64,
    /// Board sizes with their numbers of blocked cells.
    pub cells: Vec<(usize, usize)>,
    /// Boards per size and number of blocked cells.
    pub boards: u64,
    /// Removal orders tried per puzzle.
    pub attempts: u32,
    pub threads: usize,
}

/// A puzzle in the named techniques of `lab_rate`: the trace that always
/// takes the cheapest technique of the whole ladder that has a step.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Named {
    /// The number of steps of each technique, in ladder order.
    pub steps: Vec<u32>,
    /// The number of marks those steps prove, in ladder order.
    pub marks: Vec<u32>,
    /// The trace decides every side. Otherwise not even single what-ifs of
    /// any depth solve the puzzle.
    pub solved: bool,
}

impl Named {
    pub fn of(puzzle: &Puzzle) -> Named {
        let trace = lab_rate::trace(puzzle, lab_rate::Cap::FULL);
        Named {
            steps: trace.counts.iter().map(|c| c.steps as u32).collect(),
            marks: trace.counts.iter().map(|c| c.marks as u32).collect(),
            solved: trace.solved,
        }
    }

    /// The techniques with a step, in ladder order.
    pub fn used(&self) -> impl Iterator<Item = Technique> + '_ {
        lab_rate::LADDER
            .iter()
            .zip(&self.steps)
            .filter(|&(_, &steps)| steps > 0)
            .map(|(entry, _)| entry.technique)
    }

    /// The number of steps of the techniques for which `which` holds.
    pub fn steps_where(&self, which: impl Fn(Technique) -> bool) -> u32 {
        lab_rate::LADDER
            .iter()
            .zip(&self.steps)
            .filter(|(entry, _)| which(entry.technique))
            .map(|(_, &steps)| steps)
            .sum()
    }

    /// The lowest of the [`RUNGS`] that solves the puzzle, as an index;
    /// `None` if none does. The cheapest-first trace never uses a technique
    /// above the lowest ladder position that solves the puzzle, so this is
    /// the rung of the highest technique it used.
    pub fn rung(&self) -> Option<usize> {
        if !self.solved {
            return None;
        }
        match self.used().last() {
            None => Some(0),
            Some(highest) => RUNGS.iter().position(|rung| rung.cap.contains(highest)),
        }
    }
}

fn agnostic_scale() -> String {
    Scale::Agnostic.id().into()
}

/// One puzzle of the study.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Row {
    pub n: usize,
    pub holes: usize,
    pub board: u64,
    /// The id of the [`Scale`] of the tiers.
    #[serde(default = "agnostic_scale")]
    pub scale: String,
    pub config: String,
    /// The tier the thinning aimed at.
    pub target: String,
    /// The tier the puzzle has: the strictest tier whose cap accepts it.
    pub tier: String,
    pub exact: bool,
    pub attempts: u32,
    /// Wall-clock time of all attempts in milliseconds, to the microsecond.
    /// The only field that differs from run to run.
    pub millis: f64,
    /// Exactly one solution, by the engine's search.
    pub unique: bool,
    pub clues: ClueStats,
    /// Clues that give something away on their own; see [`giveaways`].
    pub giveaways: usize,
    /// Sides that are not given by blocked cells, walls or arrows.
    pub open_sides: usize,
    /// How many of them the first propagation decides with the rules of the
    /// variant's easy tier.
    pub first_pass_easy: usize,
    /// The same with all rules.
    pub first_pass_all: usize,
    /// The technique-agnostic tier with all rules and what-ifs of any depth:
    /// `P`, `D1`, `D2`, `D4`, `DINF`, or `XX` if single what-ifs do not solve
    /// the puzzle.
    pub depth_tier: String,
    /// The what-ifs of that trace by depth: 0 to 1, 2, 3 to 4, 5 and more.
    pub what_ifs: [u32; 4],
    pub deepest: u32,
    /// The puzzle in named techniques. Rows of the first studies have none.
    #[serde(default)]
    pub named: Option<Named>,
}

/// The number of clues that settle a side all by themselves: on the board
/// with this clue alone, the first propagation of `rules` decides more sides
/// than on the board without any clue. Walls and arrows are not counted: they
/// are marks on the board to begin with.
pub fn giveaways(puzzle: &Puzzle, rules: Rules) -> usize {
    let mut alone = Puzzle::new(puzzle.n, puzzle.blocked.clone());
    let bare = agnostic::trace(&alone, rules, None).first_pass;
    puzzle
        .clues
        .iter()
        .filter(|clue| !matches!(clue, Clue::Wall { .. } | Clue::Arrow { .. }))
        .filter(|&clue| {
            alone.clues = vec![clue.clone()];
            agnostic::trace(&alone, rules, None).first_pass > bare
        })
        .count()
}

fn measure(
    cell: (usize, usize),
    index: u64,
    config: &Config,
    target: usize,
    lp: &Loop,
    made: &Thinned,
) -> Row {
    let puzzle: &Puzzle = &made.puzzle;
    let (easy, _) = Tier::Easy
        .agnostic(config.variant)
        .expect("the easy tier is bounded");
    let first = agnostic::trace(puzzle, easy, None);
    let deep = agnostic::trace(puzzle, Rules::ALL, Some(UNBOUNDED));
    let mut what_ifs = [0u32; 4];
    for step in &deep.steps {
        let class = match step.depth {
            0..=1 => 0,
            2 => 1,
            3..=4 => 2,
            _ => 3,
        };
        what_ifs[class] += 1;
    }
    let tiers = config.scale.tiers();
    Row {
        n: cell.0,
        holes: cell.1,
        board: index,
        scale: config.scale.id().into(),
        config: config.name.into(),
        target: tiers[target].into(),
        tier: tiers[made.tier].into(),
        exact: made.exact,
        attempts: made.attempts,
        millis: (made.millis * 1e3).round() / 1e3,
        unique: is_unique(puzzle),
        clues: clue_stats(puzzle, lp),
        giveaways: giveaways(puzzle, easy),
        open_sides: deep.undecided_before,
        first_pass_easy: first.first_pass,
        first_pass_all: deep.first_pass,
        depth_tier: deep.tier.name().into(),
        what_ifs,
        deepest: deep.steps.iter().map(|s| s.depth).max().unwrap_or(0),
        named: Some(Named::of(puzzle)),
    }
}

/// The rows of one board, or nothing if there is no board of that size with
/// that many blocked cells.
fn study_board(plan: &Plan, cell: (usize, usize), index: u64, configs: &[Config]) -> Vec<Row> {
    let (n, holes) = cell;
    let seed = board_seed(plan.seed, STUDY_SERIES, n, holes, index);
    let Some(lp) = board(seed, n, holes) else {
        return Vec::new();
    };
    let mut rows = Vec::new();
    for config in configs {
        let mut caps = config.scale.caps(config.variant);
        for &target in &config.targets {
            let thin_seed = sub_seed(sub_seed(seed, 1000 + config.stream), target as u64);
            let made = thin_to(
                config.variant,
                &lp,
                &config.options,
                &mut caps,
                target,
                thin_seed,
                plan.attempts,
            );
            rows.push(measure(cell, index, config, target, &lp, &made));
        }
    }
    rows
}

/// Runs the study and returns its rows in the order of the plan: by size and
/// number of blocked cells, board, configuration and tier. Apart from the
/// times the rows depend on the plan's seed, cells, boards and attempts only,
/// not on the number of threads. `progress` is called after every board with
/// the number of boards done and the number of boards in all.
///
/// # Panics
/// If the plan has no thread or no attempt.
pub fn run(plan: &Plan, configs: &[Config], progress: &(dyn Fn(usize, usize) + Sync)) -> Vec<Row> {
    assert!(plan.threads > 0, "at least one thread");
    assert!(plan.attempts > 0, "at least one attempt");
    let jobs: Vec<((usize, usize), u64)> = plan
        .cells
        .iter()
        .flat_map(|&cell| (0..plan.boards).map(move |index| (cell, index)))
        .collect();
    let next = AtomicUsize::new(0);
    let finished = AtomicUsize::new(0);
    let results: Mutex<Vec<Vec<Row>>> = Mutex::new(vec![Vec::new(); jobs.len()]);
    std::thread::scope(|scope| {
        for _ in 0..plan.threads.min(jobs.len().max(1)) {
            scope.spawn(|| {
                loop {
                    let job = next.fetch_add(1, Ordering::Relaxed);
                    let Some(&(cell, index)) = jobs.get(job) else {
                        break;
                    };
                    let rows = study_board(plan, cell, index, configs);
                    results.lock().expect("no worker panicked")[job] = rows;
                    progress(finished.fetch_add(1, Ordering::Relaxed) + 1, jobs.len());
                }
            });
        }
    });
    let results = results.into_inner().expect("no worker panicked");
    results.into_iter().flatten().collect()
}

/// The boards of the plan that have no row: the sampler found no board for
/// their seed. It gives up on a board when too few of the sets of blocked
/// cells it draws leave room for a loop, as with many blocked cells.
pub fn undrawn(plan: &Plan, rows: &[Row]) -> Vec<((usize, usize), u64)> {
    let drawn: HashSet<(usize, usize, u64)> =
        rows.iter().map(|r| (r.n, r.holes, r.board)).collect();
    plan.cells
        .iter()
        .flat_map(|&cell| (0..plan.boards).map(move |index| (cell, index)))
        .filter(|&((n, holes), index)| !drawn.contains(&(n, holes, index)))
        .collect()
}

/// Why no `n`×`n` board has `holes` blocked cells, if none has, whatever the
/// seed: these are the numbers the sampler refuses without drawing.
pub fn no_board(n: usize, holes: usize) -> Option<&'static str> {
    if holes + 4 > n * n {
        Some("a loop takes at least four open cells")
    } else if holes % 2 != n % 2 {
        Some("the open cells must be even in number")
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plan(threads: usize) -> Plan {
        Plan {
            seed: 9,
            cells: vec![(6, 0), (6, 2)],
            boards: 3,
            attempts: 2,
            threads,
        }
    }

    fn without_times(mut rows: Vec<Row>) -> Vec<Row> {
        for row in &mut rows {
            row.millis = 0.0;
        }
        rows
    }

    /// Every variant at every tier of a scale.
    fn everything(scale: Scale) -> Vec<Config> {
        let tiers: Vec<usize> = (0..scale.tiers().len()).collect();
        configs(scale, &VariantId::ALL, &tiers)
    }

    #[test]
    fn rows_do_not_depend_on_threads_or_on_the_other_variants() {
        let all = everything(Scale::Agnostic);
        let one = without_times(run(&plan(1), &all, &|_, _| {}));
        let three = without_times(run(&plan(3), &all, &|_, _| {}));
        assert_eq!(one, three);
        // Five variants at five tiers and the one-way tutorial, on six boards.
        assert_eq!(one.len(), 6 * (5 * 5 + 1));

        let some = [VariantId::OneWay, VariantId::Posts];
        let fewer = configs(Scale::Agnostic, &some, &[0, 1, 2, 3, 4]);
        let fewer = without_times(run(&plan(2), &fewer, &|_, _| {}));
        let mut expected = Vec::new();
        for index in 0..6 {
            let board = &one[index * 26..(index + 1) * 26];
            for name in ["oneway", "oneway-tutorial", "posts"] {
                expected.extend(board.iter().filter(|r| r.config == name).cloned());
            }
        }
        assert_eq!(fewer, expected);

        // Nor on the other tiers. Without the easy tier there is no tutorial.
        let harder = configs(Scale::Agnostic, &VariantId::ALL, &[2, 1]);
        let harder = without_times(run(&plan(2), &harder, &|_, _| {}));
        let expected: Vec<Row> = one
            .iter()
            .filter(|r| r.target == "medium" || r.target == "hard")
            .cloned()
            .collect();
        assert_eq!(harder, expected);
        assert_eq!(harder.len(), 6 * 5 * 2);
        assert!(configs(Scale::Agnostic, &VariantId::ALL, &[]).is_empty());
        assert!(configs(Scale::Named, &VariantId::ALL, &[9]).is_empty());
    }

    #[test]
    fn rows_are_consistent() {
        let done = AtomicUsize::new(0);
        let rows = run(
            &plan(2),
            &everything(Scale::Agnostic),
            &|finished, total| {
                assert!(finished <= total && total == 6);
                done.fetch_add(1, Ordering::Relaxed);
            },
        );
        assert_eq!(done.load(Ordering::Relaxed), 6);
        let tier_index = |id: &str| Tier::ALL.iter().position(|t| t.id() == id).expect("a tier");
        let mut exact_medium = 0;
        for row in &rows {
            let name = format!("{} {} board {}", row.config, row.target, row.board);
            assert!(row.unique, "{name}");
            let (target, tier) = (tier_index(&row.target), tier_index(&row.tier));
            assert!(tier <= target, "{name}");
            assert_eq!(row.exact, tier == target, "{name}");
            assert!((1..=2).contains(&row.attempts), "{name}");
            assert!(row.exact || row.attempts == 2, "{name}");
            assert!(row.first_pass_easy <= row.open_sides, "{name}");
            assert!(row.first_pass_all <= row.open_sides, "{name}");
            assert!(row.first_pass_easy <= row.first_pass_all, "{name}");
            // An easy puzzle is solved by the first pass of the easy rules.
            assert_eq!(tier == 0, row.first_pass_easy == row.open_sides, "{name}");
            let steps: u32 = row.what_ifs.iter().sum();
            assert_eq!(steps == 0, row.depth_tier == "P", "{name}");
            assert_eq!(row.deepest > 4, row.what_ifs[3] > 0, "{name}");
            // The agnostic tier with all rules is never harder than the tier.
            let bound = ["P", "D1", "D2", "D4"];
            if tier < 4 {
                let depth = bound.iter().position(|&d| d == row.depth_tier);
                assert!(
                    depth.is_some_and(|d| d <= tier),
                    "{name}: {}",
                    row.depth_tier
                );
            }
            if row.config == "walls" {
                assert_eq!(row.clues.total, row.clues.walls, "{name}");
            }
            assert!(
                row.giveaways <= row.clues.total - row.clues.walls - row.clues.arrows,
                "{name}"
            );
            exact_medium += usize::from(row.exact && row.target == "medium");

            // The named techniques contain the agnostic tiers: propagation
            // is the basic rung, and what-ifs of one and of two rounds are
            // within the rungs of that name.
            assert_eq!(row.scale, "agnostic", "{name}");
            let named = row.named.as_ref().expect("the puzzle in named techniques");
            assert_eq!(named.steps.len(), Technique::COUNT, "{name}");
            assert_eq!(named.marks.len(), Technique::COUNT, "{name}");
            for (steps, marks) in named.steps.iter().zip(&named.marks) {
                assert!(steps <= marks, "{name}: a step proves at least one mark");
            }
            let proved: u32 = named.marks.iter().sum();
            assert!(proved as usize <= row.open_sides, "{name}");
            assert_eq!(named.solved, row.depth_tier != "XX", "{name}");
            let bound = [Some(0), Some(3), Some(4)];
            if let Some(&Some(highest)) = bound.get(tier) {
                assert!(named.rung().is_some_and(|r| r <= highest), "{name}");
            }
        }
        assert!(exact_medium > 0);
    }

    #[test]
    fn the_named_scale_thins_under_the_rungs_of_the_ladder() {
        assert_eq!(
            Scale::Named.tiers(),
            ["basic", "local", "regions", "what-if-1", "what-if-2"]
        );
        for pair in RUNGS.windows(2) {
            assert!(pair[1].cap.includes(pair[0].cap) && pair[0].cap != pair[1].cap);
        }
        for scale in Scale::ALL {
            assert_eq!(Scale::from_id(scale.id()), Some(scale));
        }
        assert_eq!(Scale::from_id("depth"), None);

        let rows = run(&plan(2), &everything(Scale::Named), &|_, _| {});
        assert_eq!(rows.len(), 6 * (5 * 5 + 1));
        let rung_index = |id: &str| RUNGS.iter().position(|r| r.id == id).expect("a rung");
        let mut beyond_basic = 0;
        for row in &rows {
            let name = format!("{} {} board {}", row.config, row.target, row.board);
            assert_eq!(row.scale, "named", "{name}");
            assert!(row.unique, "{name}");
            let (target, tier) = (rung_index(&row.target), rung_index(&row.tier));
            assert!(tier <= target, "{name}");
            assert_eq!(row.exact, tier == target, "{name}");
            // The tier is the strictest rung whose techniques solve the
            // puzzle, and the cheapest-first trace finds the same rung.
            let named = row.named.as_ref().expect("the puzzle in named techniques");
            assert_eq!(named.rung(), Some(tier), "{name}");
            let above = named.steps_where(|t| !RUNGS[tier].cap.contains(t));
            assert_eq!(above, 0, "{name}: a step above the tier");
            beyond_basic += usize::from(row.exact && tier > 0);
        }
        assert!(beyond_basic > 0);

        // The boards are those of the agnostic scale, the puzzles are not
        // tied to them: the seeds of the two scales differ.
        let agnostic = run(&plan(2), &everything(Scale::Agnostic), &|_, _| {});
        assert_eq!(agnostic.len(), rows.len());
        assert!(
            rows.iter()
                .zip(&agnostic)
                .all(|(a, b)| (a.n, a.holes, a.board, &a.config)
                    == (b.n, b.holes, b.board, &b.config))
        );
    }

    #[test]
    fn rows_of_the_first_studies_are_still_read() {
        let mut row = run(&plan(1), &everything(Scale::Named), &|_, _| {}).swap_remove(0);
        let mut value = serde_json::to_value(&row).expect("a row");
        let fields = value.as_object_mut().expect("an object");
        assert!(fields.remove("scale").is_some());
        assert!(fields.remove("named").is_some());
        let old: Row = serde_json::from_value(value).expect("a row without the new fields");
        row.scale = "agnostic".into();
        row.named = None;
        assert_eq!(old, row);
    }

    #[test]
    fn giveaways_are_clues_that_decide_something_alone() {
        use lab_core::Grid;
        let grid = Grid::new(6);
        let mut puzzle = Puzzle::new(6, vec![false; 36]);
        puzzle.clues = vec![
            // A wall is a mark, not a giveaway.
            Clue::Wall {
                side: grid.v_side(2, 2),
            },
            // A crossing in every row of a grid line: every side of it is
            // decided.
            Clue::LineCount {
                vertical: true,
                index: 3,
                n: 6,
            },
            // Two crossings somewhere on a line of six sides decide nothing.
            Clue::LineCount {
                vertical: false,
                index: 3,
                n: 2,
            },
            // A point with no crossing decides its four sides, one with two
            // crossings decides nothing.
            Clue::Post {
                point: grid.point(3, 3),
                n: 0,
            },
            Clue::Post {
                point: grid.point(4, 4),
                n: 2,
            },
        ];
        // Every clue of the example can be satisfied on its own.
        for clue in &puzzle.clues {
            let mut alone = Puzzle::new(6, vec![false; 36]);
            alone.clues = vec![clue.clone()];
            assert_eq!(lab_engine::solve(&alone, 1).loops.len(), 1, "{clue:?}");
        }
        assert_eq!(giveaways(&puzzle, Rules::BASIC), 2);
        puzzle.clues.truncate(1);
        assert_eq!(giveaways(&puzzle, Rules::BASIC), 0);
    }

    #[test]
    fn sizes_without_a_board_are_refused_with_a_reason() {
        let odd = Some("the open cells must be even in number");
        let few = Some("a loop takes at least four open cells");
        assert_eq!(no_board(6, 0), None);
        assert_eq!(no_board(6, 1), odd);
        assert_eq!(no_board(7, 0), odd);
        assert_eq!(no_board(7, 1), None);
        assert_eq!(no_board(6, 32), None);
        assert_eq!(no_board(6, 33), few);
        assert_eq!(no_board(6, 34), few);
        assert_eq!(no_board(6, 99), few);
        assert_eq!(no_board(2, 0), None);
        // The sampler draws no board for the numbers that are refused, and
        // one for every other number of blocked cells of a small board.
        for n in 2..=5 {
            for holes in 0..=n * n + 1 {
                let drawn = board(board_seed(3, STUDY_SERIES, n, holes, 0), n, holes);
                assert_eq!(drawn.is_none(), no_board(n, holes).is_some(), "{n} {holes}");
            }
        }

        let lonely = Plan {
            cells: vec![(6, 1)],
            ..plan(1)
        };
        let rows = run(&lonely, &everything(Scale::Agnostic), &|_, _| {});
        assert!(rows.is_empty());
        assert_eq!(
            undrawn(&lonely, &rows),
            [((6, 1), 0), ((6, 1), 1), ((6, 1), 2)]
        );
    }

    #[test]
    fn a_board_that_the_sampler_does_not_find_has_no_row_and_is_named() {
        // Among the sets of twenty blocked cells on a 6×6 board, those that
        // leave room for a loop are rare: the sampler gives up on some seeds.
        let dense = Plan {
            seed: 1,
            cells: vec![(6, 0), (6, 20)],
            boards: 5,
            attempts: 1,
            threads: 2,
        };
        let walls = configs(Scale::Named, &[VariantId::Walls], &[0]);
        let rows = run(&dense, &walls, &|_, _| {});
        let missing = undrawn(&dense, &rows);
        assert!(!missing.is_empty() && missing.len() < 5, "{missing:?}");
        assert!(missing.iter().all(|&(cell, _)| cell == (6, 20)));
        assert_eq!(rows.len() + missing.len(), 10);
        for ((n, holes), index) in missing {
            assert!(
                rows.iter()
                    .all(|r| (r.n, r.holes, r.board) != (n, holes, index))
            );
        }
        assert_eq!(undrawn(&plan(1), &run(&plan(1), &walls, &|_, _| {})), []);
    }
}
