//! `lab study`: one puzzle per tier from the same boards for every variant.
//!
//! Every variant sees the same solved boards (series 0 of the master seed), so
//! that differences between the rows of one board come from the rules alone.
//! For every board, variant and tier the study thins the full draft as
//! [`lab_variants::thin_to`] does and records what comes out: the tier the
//! puzzle really has, its clues, and how much reasoning it takes on the
//! technique-agnostic scale of `lab_engine::agnostic`.

use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use lab_core::{Clue, Loop, Puzzle, sub_seed};
use lab_engine::agnostic::{self, UNBOUNDED};
use lab_engine::{Rules, is_unique};
use lab_variants::{
    Cap, ClueStats, OneWayProfile, Options, Thinned, Tier, VariantId, clue_stats, thin_to,
};
use serde::{Deserialize, Serialize};

use crate::boards::{STUDY_SERIES, board, board_seed};

/// One line of the study: a variant with its knobs and the tiers to aim at.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Config {
    pub name: &'static str,
    pub variant: VariantId,
    pub options: Options,
    /// Indexes into [`Tier::ALL`].
    pub targets: Vec<usize>,
    /// Tells the configurations apart in the seeds; fixed per configuration,
    /// so that a run over fewer variants repeats the rows of a full run.
    stream: u64,
}

/// The configurations of the given variants: each variant with its default
/// knobs at each of the given tiers, and the one-way variant's tutorial
/// profile at the easy tier, which is what it is for. Leaving out a variant or
/// a tier does not change the rows of the others.
pub fn configs(variants: &[VariantId], tiers: &[Tier]) -> Vec<Config> {
    let targets: Vec<usize> = (0..Tier::ALL.len())
        .filter(|&t| tiers.contains(&Tier::ALL[t]))
        .collect();
    let mut out = Vec::new();
    if targets.is_empty() {
        return out;
    }
    for &variant in variants {
        let index = VariantId::ALL
            .iter()
            .position(|&v| v == variant)
            .expect("a known variant") as u64;
        out.push(Config {
            name: variant.id(),
            variant,
            options: Options::default(),
            targets: targets.clone(),
            stream: 2 * index,
        });
        if variant == VariantId::OneWay && tiers.contains(&Tier::Easy) {
            out.push(Config {
                name: "oneway-tutorial",
                variant,
                options: Options {
                    oneway_profile: OneWayProfile::Tutorial,
                    ..Options::default()
                },
                targets: vec![0],
                stream: 2 * index + 1,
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

/// One puzzle of the study.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Row {
    pub n: usize,
    pub holes: usize,
    pub board: u64,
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
    Row {
        n: cell.0,
        holes: cell.1,
        board: index,
        config: config.name.into(),
        target: Tier::ALL[target].id().into(),
        tier: Tier::ALL[made.tier].id().into(),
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
        let mut caps: Vec<Cap<'_>> = Tier::ALL
            .into_iter()
            .map(|t| t.cap(config.variant))
            .collect();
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

/// The sizes and numbers of blocked cells of `cells` for which there is no
/// board at all: an odd number of open cells cannot carry a loop.
pub fn impossible_cells(cells: &[(usize, usize)]) -> Vec<(usize, usize)> {
    cells
        .iter()
        .copied()
        .filter(|&(n, holes)| board(board_seed(0, STUDY_SERIES, n, holes, 0), n, holes).is_none())
        .collect()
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

    #[test]
    fn rows_do_not_depend_on_threads_or_on_the_other_variants() {
        let all = configs(&VariantId::ALL, &Tier::ALL);
        let one = without_times(run(&plan(1), &all, &|_, _| {}));
        let three = without_times(run(&plan(3), &all, &|_, _| {}));
        assert_eq!(one, three);
        // Five variants at five tiers and the one-way tutorial, on six boards.
        assert_eq!(one.len(), 6 * (5 * 5 + 1));

        let some = [VariantId::OneWay, VariantId::Posts];
        let fewer = without_times(run(&plan(2), &configs(&some, &Tier::ALL), &|_, _| {}));
        let mut expected = Vec::new();
        for index in 0..6 {
            let board = &one[index * 26..(index + 1) * 26];
            for name in ["oneway", "oneway-tutorial", "posts"] {
                expected.extend(board.iter().filter(|r| r.config == name).cloned());
            }
        }
        assert_eq!(fewer, expected);

        // Nor on the other tiers. Without the easy tier there is no tutorial.
        let tiers = [Tier::Hard, Tier::Medium];
        let harder = without_times(run(&plan(2), &configs(&VariantId::ALL, &tiers), &|_, _| {}));
        let expected: Vec<Row> = one
            .iter()
            .filter(|r| r.target == "medium" || r.target == "hard")
            .cloned()
            .collect();
        assert_eq!(harder, expected);
        assert_eq!(harder.len(), 6 * 5 * 2);
        assert!(configs(&VariantId::ALL, &[]).is_empty());
    }

    #[test]
    fn rows_are_consistent() {
        let done = AtomicUsize::new(0);
        let rows = run(
            &plan(2),
            &configs(&VariantId::ALL, &Tier::ALL),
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
        }
        assert!(exact_medium > 0);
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
    fn cells_without_a_board_are_named() {
        assert_eq!(
            impossible_cells(&[(6, 0), (6, 1), (7, 0), (7, 1)]),
            [(6, 1), (7, 0)]
        );
        let lonely = Plan {
            cells: vec![(6, 1)],
            ..plan(1)
        };
        assert!(run(&lonely, &configs(&VariantId::ALL, &Tier::ALL), &|_, _| {}).is_empty());
    }
}
