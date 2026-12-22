//! `lab samples`: puzzles for the sample page.
//!
//! The tiers of most samples are the rungs of the ladder of named
//! techniques: an easy puzzle takes the basic techniques only, a medium one
//! the local ones as well, a hard one those that look at regions, and an
//! expert one a what-if that fails within one round. A tutorial is an easy
//! puzzle that ends gently: of the candidates, one with the shortest
//! early-loop argument. These are the eight entries of [`PLAN`] for every
//! variant, 40 samples.
//!
//! Line counts have four samples more, of a level between medium and hard
//! that is no rung of the study: a fairly hard puzzle takes the local
//! techniques, "two-ways-in" and "colour-count" on all the cells on one side
//! of a grid line with a line count ([`LINES`]). Their steps are the trace
//! in that mode, so every count of colours in their hints is on one side of
//! one numbered grid line. Each is the first puzzle of its own boards whose
//! trace fits what [`LINE_PLAN`] asks of it; the file has them after the
//! medium samples of their size, before the hard one.

use lab_core::{Loop, Puzzle};
use lab_rate::{Areas, Cap, Technique, Trace, solvable_in};
use lab_variants::{
    ClueStats, OneWayProfile, Options, Rule, Tip, VariantId, clue_stats, rule_text, thin_to,
};
use serde::Serialize;

use crate::boards::{board, sample_board_seed, thin_seed};
use crate::steps::{Step, Text, steps, techniques_used};
use crate::study::{RUNGS, Scale};

/// The version of the sample file that `lab samples` writes and `lab verify`
/// checks. Version 1 had the rules of a variant as one list of sentences per
/// language and the label of a sample in English only.
pub const VERSION: u32 = 2;

/// The tier of a sample: a cap of the ladder of named techniques, the
/// regions that "colour-count" looks at under it, and the number of rungs
/// of the study below it. A puzzle of the tier is solved under the cap in
/// that mode and by none of the rungs below.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tier {
    pub id: &'static str,
    pub cap: Cap,
    pub areas: Areas,
    pub below: usize,
}

impl Tier {
    /// The tier of the rung of the study in place `rung` of [`RUNGS`], with
    /// every region.
    pub const fn of_rung(rung: usize) -> Tier {
        Tier {
            id: RUNGS[rung].id,
            cap: RUNGS[rung].cap,
            areas: Areas::All,
            below: rung,
        }
    }

    /// Whether the tier solves `puzzle`.
    pub fn solves(&self, puzzle: &Puzzle) -> bool {
        solvable_in(puzzle, self.cap, self.areas)
    }

    /// Every tier a sample can have: the rungs of the study, then
    /// [`LINES`].
    pub fn all() -> Vec<Tier> {
        let rungs = (0..RUNGS.len()).map(Tier::of_rung);
        rungs.chain([LINES]).collect()
    }

    /// The tier with the given id.
    pub fn from_id(id: &str) -> Option<Tier> {
        Tier::all().into_iter().find(|tier| tier.id == id)
    }
}

/// The tier of the fairly hard puzzles of line counts: the local
/// techniques, "two-ways-in" and "colour-count" on all the cells on one
/// side of a grid line with a line count. It is no rung of the study: the
/// rungs below it are `basic` and `local`.
pub const LINES: Tier = Tier {
    id: "lines",
    cap: Cap::through(Technique::BlockPatterns)
        .with(Technique::TwoWaysIn)
        .with(Technique::ColourCount),
    areas: Areas::Lines,
    below: 2,
};

/// How hard a sample is, in the words of the sample page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    /// A first puzzle of a variant, of the same tier as an easy one.
    Tutorial,
    Easy,
    Medium,
    /// Of the tier [`LINES`], which is no rung of the study.
    FairlyHard,
    Hard,
    Expert,
}

impl Level {
    pub const ALL: [Level; 6] = [
        Level::Tutorial,
        Level::Easy,
        Level::Medium,
        Level::FairlyHard,
        Level::Hard,
        Level::Expert,
    ];

    /// The word for the level in English and in Japanese.
    pub fn name(self) -> (&'static str, &'static str) {
        match self {
            Level::Tutorial => ("Tutorial", "チュートリアル"),
            Level::Easy => ("Easy", "やさしい"),
            Level::Medium => ("Medium", "ふつう"),
            Level::FairlyHard => ("Fairly hard", "ややむずかしい"),
            Level::Hard => ("Hard", "むずかしい"),
            Level::Expert => ("Expert", "エキスパート"),
        }
    }

    /// The rung of the level's puzzles, as an index into [`RUNGS`]; `None`
    /// for a level whose tier is no rung.
    pub fn rung(self) -> Option<usize> {
        match self {
            Level::Tutorial | Level::Easy => Some(0),
            Level::Medium => Some(1),
            Level::FairlyHard => None,
            Level::Hard => Some(2),
            Level::Expert => Some(3),
        }
    }

    /// The tier of the level's puzzles.
    pub fn tier(self) -> Tier {
        self.rung().map_or(LINES, Tier::of_rung)
    }
}

/// The label of a sample in the puzzle selector of the page: the size, the
/// level, the number of the sample among several of that size and level,
/// and, for a board with blocked cells, their number, as in "8×8 Medium,
/// 2 black cells" or "8×8 Fairly hard 3, 2 black cells".
pub fn label(n: usize, level: Level, number: Option<usize>, holes: usize) -> Text {
    let (level_en, level_ja) = level.name();
    let number = number.map_or(String::new(), |number| format!(" {number}"));
    let (holes_en, holes_ja) = match holes {
        0 => (String::new(), String::new()),
        1 => (", 1 black cell".to_string(), "・黒マス1個".to_string()),
        k => (format!(", {k} black cells"), format!("・黒マス{k}個")),
    };
    Text {
        en: format!("{n}×{n} {level_en}{number}{holes_en}"),
        ja: format!("{n}×{n} {level_ja}{number}{holes_ja}"),
    }
}

/// One line of the sample plan: a board size, a number of blocked cells and a
/// level, for every variant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entry {
    pub n: usize,
    pub holes: usize,
    /// Gives the tier of the puzzle and the word for it in the label.
    pub level: Level,
    /// The last part of the sample id.
    pub tag: &'static str,
    /// Tells the boards of the entries apart in the seeds. It belongs to the
    /// entry, not to its place in the plan, so that an entry keeps its puzzle
    /// when others are added or the order changes.
    pub stream: u64,
}

/// The samples of every variant, in the order of the file: by size, and
/// within a size by level, a board with black cells right after the plain
/// one of its level.
pub const PLAN: [Entry; 8] = [
    Entry {
        n: 6,
        holes: 0,
        level: Level::Tutorial,
        tag: "6-tutorial",
        stream: 0,
    },
    Entry {
        n: 8,
        holes: 0,
        level: Level::Easy,
        tag: "8-easy",
        stream: 1,
    },
    Entry {
        n: 8,
        holes: 0,
        level: Level::Medium,
        tag: "8-medium",
        stream: 2,
    },
    Entry {
        n: 8,
        holes: 2,
        level: Level::Medium,
        tag: "8-medium-blocks",
        stream: 5,
    },
    Entry {
        n: 8,
        holes: 0,
        level: Level::Hard,
        tag: "8-hard",
        stream: 3,
    },
    Entry {
        n: 8,
        holes: 0,
        level: Level::Expert,
        tag: "8-expert",
        stream: 6,
    },
    Entry {
        n: 10,
        holes: 0,
        level: Level::Medium,
        tag: "10-medium",
        stream: 7,
    },
    Entry {
        n: 10,
        holes: 0,
        level: Level::Hard,
        tag: "10-hard",
        stream: 4,
    },
];

/// How hard `lab samples` looks for each puzzle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Search {
    pub seed: u64,
    /// Boards tried per sample.
    pub boards: u64,
    /// Removal orders tried per board.
    pub attempts: u32,
    /// Puzzles of the wanted tier to collect before one of them is chosen.
    pub candidates: usize,
}

impl Default for Search {
    fn default() -> Search {
        Search {
            seed: 1,
            boards: 80,
            attempts: 4,
            candidates: 7,
        }
    }
}

/// What the page shows for a variant: its name, its rule sentences, each
/// with the condition under which it applies to a puzzle, and its tips.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct VariantInfo {
    pub id: &'static str,
    pub name: Text,
    pub rules: Vec<Rule>,
    pub tips: Vec<Tip>,
}

impl VariantInfo {
    pub fn of(variant: VariantId) -> VariantInfo {
        let text = rule_text(variant);
        VariantInfo {
            id: variant.id(),
            name: Text {
                en: text.name_en.into(),
                ja: text.name_ja.into(),
            },
            rules: text.rules,
            tips: text.tips,
        }
    }
}

/// Small print under a sample.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Meta {
    /// The id of the puzzle's rung.
    pub tier: &'static str,
    pub clues: String,
    /// The techniques above the basic rung that the steps use, with the
    /// number of steps of each.
    pub techniques: String,
    pub board: u64,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Sample {
    pub id: String,
    pub variant: &'static str,
    pub label: Text,
    pub puzzle: Puzzle,
    pub solution: Vec<bool>,
    pub steps: Vec<Step>,
    pub meta: Meta,
}

/// The document `lab samples` writes; `lab/player/README.md` describes it.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SampleFile {
    pub version: u32,
    pub variants: Vec<VariantInfo>,
    pub samples: Vec<Sample>,
}

/// A readable clue mix, for the small print: how many clues of each kind the
/// puzzle shows. It says nothing that only the solution knows, so one-way
/// sides are counted together, crossed or not.
pub fn describe(stats: &ClueStats) -> String {
    let mut parts = Vec::new();
    let mut add = |count: usize, one: &str| match count {
        0 => {}
        1 => parts.push(format!("1 {one}")),
        _ => parts.push(format!("{count} {one}s")),
    };
    add(stats.walls, "wall");
    add(stats.n_posts(), "number");
    add(stats.n_one_way(), "ledge");
    add(stats.arrows, "arrow");
    add(stats.line_counts, "line count");
    add(stats.lakes, "lake");
    if parts.is_empty() {
        "no clues".into()
    } else {
        parts.join(", ")
    }
}

/// The one-way variant's puzzles of the basic rung use its tutorial profile:
/// with the basic techniques alone the standard profile gives puzzles that are
/// mostly walls.
fn options_for(variant: VariantId, entry: &Entry) -> Options {
    let mut opts = Options::default();
    if variant == VariantId::OneWay && entry.level.rung() == Some(0) {
        opts.oneway_profile = OneWayProfile::Tutorial;
    }
    opts
}

/// What decides which candidate becomes the sample.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Rank {
    /// Steps above the basic rung.
    effort: usize,
    clues: usize,
    board: u64,
    /// The cells of the longest path that an early-loop step of the puzzle
    /// has to follow; 0 if it has no such step.
    closure: usize,
}

struct Candidate {
    rank: Rank,
    lp: Loop,
    puzzle: Puzzle,
}

/// The longest early-loop argument of a trace. An early-loop step sees that
/// a line would close a path into a loop that misses cells; its focus holds
/// the cells of that path, and the longer the path, the harder the step is
/// to see.
fn longest_closure(trace: &Trace) -> usize {
    trace
        .steps
        .iter()
        .filter(|step| step.technique == Technique::EarlyLoop)
        .map(|step| step.focus.cells.len())
        .max()
        .unwrap_or(0)
}

/// The index of the candidate that becomes the sample; `None` without
/// candidates.
///
/// It is the typical one: the median by the number of steps above the basic
/// rung, then of clues, then by board. A tutorial should end gently, so it is
/// chosen in the same way, but only among the candidates whose longest
/// early-loop argument is the shortest there is.
fn choose(ranks: &[Rank], level: Level) -> Option<usize> {
    let shortest = ranks.iter().map(|rank| rank.closure).min()?;
    let mut order: Vec<usize> = (0..ranks.len())
        .filter(|&i| level != Level::Tutorial || ranks[i].closure == shortest)
        .collect();
    order.sort_by_key(|&i| (ranks[i].effort, ranks[i].clues, ranks[i].board));
    Some(order[(order.len() - 1) / 2])
}

/// The first puzzles of exactly the tier of a plan entry, at most
/// `search.candidates` of them, in the order of their boards. There is none
/// if the entry has no boards.
///
/// `taken` lists the solutions of the variant's samples so far: a board with
/// one of them is passed over, because a solved sample would give the new one
/// away.
fn candidates(
    variant: VariantId,
    entry: &Entry,
    search: &Search,
    taken: &[Vec<bool>],
) -> Vec<Candidate> {
    let opts = options_for(variant, entry);
    let target = entry
        .level
        .rung()
        .expect("the levels of the plan are rungs");
    let basic = RUNGS[0].cap;
    let mut caps = Scale::Named.caps(variant);
    let mut found: Vec<Candidate> = Vec::new();
    for index in 0..search.boards {
        let seed = sample_board_seed(
            search.seed,
            variant,
            entry.stream,
            entry.n,
            entry.holes,
            index,
        );
        let Some(lp) = board(seed, entry.n, entry.holes) else {
            // The size and the blocked cells do not go together.
            return Vec::new();
        };
        if taken.contains(&lp.lines) {
            continue;
        }
        let made = thin_to(
            variant,
            &lp,
            &opts,
            &mut caps,
            target,
            thin_seed(seed, variant, target),
            search.attempts,
        );
        if !made.exact {
            continue;
        }
        let trace = lab_rate::trace(&made.puzzle, lab_rate::Cap::FULL);
        let effort = trace
            .counts
            .iter()
            .filter(|count| !basic.contains(count.technique))
            .map(|count| count.steps)
            .sum();
        found.push(Candidate {
            rank: Rank {
                effort,
                clues: made.puzzle.clues.len(),
                board: index,
                closure: longest_closure(&trace),
            },
            lp,
            puzzle: made.puzzle,
        });
        if found.len() >= search.candidates {
            break;
        }
    }
    found
}

/// The sample of a variant for one plan entry: the one of its candidates
/// that `choose` picks, which is the typical one or, for a tutorial, the
/// typical one among those that end most gently. `None` if no board yields
/// the tier.
pub fn find(
    variant: VariantId,
    entry: &Entry,
    search: &Search,
    taken: &[Vec<bool>],
) -> Option<Sample> {
    let mut found = candidates(variant, entry, search, taken);
    let ranks: Vec<Rank> = found.iter().map(|candidate| candidate.rank).collect();
    let chosen = found.swap_remove(choose(&ranks, entry.level)?);
    let (steps, trace) = steps(&chosen.puzzle, Areas::All);
    Some(Sample {
        id: format!("{}-{}", variant.id(), entry.tag),
        variant: variant.id(),
        label: label(entry.n, entry.level, None, entry.holes),
        meta: Meta {
            tier: entry.level.tier().id,
            clues: describe(&clue_stats(&chosen.puzzle, &chosen.lp)),
            techniques: techniques_used(&trace),
            board: chosen.rank.board,
        },
        solution: chosen.lp.lines.clone(),
        puzzle: chosen.puzzle,
        steps,
    })
}

/// One fairly hard sample of line counts, of the tier [`LINES`].
#[derive(Clone, Copy, Debug)]
pub struct LineEntry {
    pub n: usize,
    pub holes: usize,
    /// The number of the sample in its label, where there are several of
    /// one size.
    pub number: Option<usize>,
    /// The last part of the sample id.
    pub tag: &'static str,
    /// Tells the boards of the entries apart in the seeds; the entries of
    /// [`PLAN`] have streams below 20.
    pub stream: u64,
    /// The tag of the entry of [`PLAN`] after whose sample this one stands
    /// in the file.
    pub after: &'static str,
    /// The first board to try. It is 0 but for an entry that keeps the
    /// puzzle it was given when its tier counted colours on every band
    /// between numbered grid lines: one side of a grid line takes over the
    /// step of such a band, and an earlier board fits now.
    pub first: u64,
    /// What the steps of "colour-count" of the trace must be like, given as
    /// the number of rows or columns of each one's side of its grid line.
    pub fits: fn(&[usize]) -> bool,
}

/// The fairly hard samples of line counts.
pub const LINE_PLAN: [LineEntry; 4] = [
    LineEntry {
        n: 8,
        holes: 0,
        number: Some(1),
        tag: "8-fairly-hard-1",
        stream: 20,
        after: "8-medium-blocks",
        first: 12,
        fits: |widths| matches!(widths, [width] if *width <= 3),
    },
    LineEntry {
        n: 8,
        holes: 0,
        number: Some(2),
        tag: "8-fairly-hard-2",
        stream: 21,
        after: "8-medium-blocks",
        first: 0,
        fits: |widths| (2..=3).contains(&widths.len()),
    },
    LineEntry {
        n: 8,
        holes: 2,
        number: Some(3),
        tag: "8-fairly-hard-3",
        stream: 22,
        after: "8-medium-blocks",
        first: 0,
        fits: |widths| (2..=3).contains(&widths.len()),
    },
    LineEntry {
        n: 10,
        holes: 0,
        number: None,
        tag: "10-fairly-hard",
        stream: 23,
        after: "10-medium",
        first: 0,
        fits: |widths| (2..=4).contains(&widths.len()),
    },
];

/// The number of rows or columns of the side of its grid line that a step
/// of "colour-count" in the mode [`Areas::Lines`] is on.
fn width_of(n: usize, step: &lab_rate::Step) -> usize {
    let grid = lab_core::Grid::new(n);
    let vertical = grid.is_v_side(step.focus.sides[0]);
    let across = |&cell: &usize| {
        let (r, c) = grid.cell_rc(cell);
        if vertical { c } else { r }
    };
    let first = step.focus.cells.iter().map(across).min();
    let last = step.focus.cells.iter().map(across).max();
    last.zip(first).map_or(0, |(last, first)| last - first + 1)
}

/// The sample of a line entry: the puzzle of the first board of the entry
/// that the thinning makes into one of exactly the tier [`LINES`] and whose
/// trace fits the entry. `None` if no board of the search does.
fn find_on_lines(entry: &LineEntry, search: &Search, taken: &[Vec<bool>]) -> Option<Sample> {
    let variant = VariantId::Fords;
    let tiers = [Tier::of_rung(0), Tier::of_rung(1), LINES];
    let mut caps: Vec<lab_variants::Cap> = tiers
        .into_iter()
        .map(|tier| -> lab_variants::Cap { Box::new(move |puzzle: &Puzzle| tier.solves(puzzle)) })
        .collect();
    let target = tiers.len() - 1;
    for index in entry.first..search.boards {
        let seed = sample_board_seed(
            search.seed,
            variant,
            entry.stream,
            entry.n,
            entry.holes,
            index,
        );
        let lp = board(seed, entry.n, entry.holes)?;
        if taken.contains(&lp.lines) {
            continue;
        }
        let made = thin_to(
            variant,
            &lp,
            &Options::default(),
            &mut caps,
            target,
            thin_seed(seed, variant, target),
            search.attempts,
        );
        if !made.exact {
            continue;
        }
        let (steps, trace) = steps(&made.puzzle, LINES.areas);
        let widths: Vec<usize> = trace
            .steps
            .iter()
            .filter(|step| step.technique == Technique::ColourCount)
            .map(|step| width_of(entry.n, step))
            .collect();
        if !(entry.fits)(&widths) {
            continue;
        }
        return Some(Sample {
            id: format!("{}-{}", variant.id(), entry.tag),
            variant: variant.id(),
            label: label(entry.n, Level::FairlyHard, entry.number, entry.holes),
            meta: Meta {
                tier: LINES.id,
                clues: describe(&clue_stats(&made.puzzle, &lp)),
                techniques: techniques_used(&trace),
                board: index,
            },
            solution: lp.lines,
            puzzle: made.puzzle,
            steps,
        });
    }
    None
}

/// All samples of the plan for the given variants, with those of the line
/// entries for line counts, and one line for every sample that could not
/// be made. A sample of a line entry stands after the sample of the plan
/// that the entry names, and after the samples of line entries before it
/// that stand there; it is made after all samples of the plan, so that the
/// line entries change none of them.
pub fn sample_file(
    variants: &[VariantId],
    plan: &[Entry],
    lines: &[LineEntry],
    search: &Search,
) -> (SampleFile, Vec<String>) {
    let mut samples = Vec::new();
    let mut missing = Vec::new();
    for &variant in variants {
        let mut own: Vec<Sample> = Vec::new();
        let mut taken: Vec<Vec<bool>> = Vec::new();
        for entry in plan {
            match find(variant, entry, search, &taken) {
                Some(sample) => {
                    taken.push(sample.solution.clone());
                    own.push(sample);
                }
                None => missing.push(format!(
                    "{}-{}: no {} puzzle on {} boards",
                    variant.id(),
                    entry.tag,
                    entry.level.tier().id,
                    search.boards
                )),
            }
        }
        if variant == VariantId::Fords {
            for entry in lines {
                let Some(sample) = find_on_lines(entry, search, &taken) else {
                    missing.push(format!(
                        "{}-{}: no {} puzzle on {} boards",
                        variant.id(),
                        entry.tag,
                        LINES.id,
                        search.boards
                    ));
                    continue;
                };
                taken.push(sample.solution.clone());
                let after = format!("{}-{}", variant.id(), entry.after);
                let mut at = own
                    .iter()
                    .position(|sample| sample.id == after)
                    .map_or(own.len(), |place| place + 1);
                while at < own.len() && own[at].meta.tier == LINES.id {
                    at += 1;
                }
                own.insert(at, sample);
            }
        }
        samples.extend(own);
    }
    let file = SampleFile {
        version: VERSION,
        variants: variants.iter().copied().map(VariantInfo::of).collect(),
        samples,
    };
    (file, missing)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EASY: Entry = Entry {
        n: 6,
        holes: 0,
        level: Level::Easy,
        tag: "6-easy",
        stream: 0,
    };

    #[test]
    fn the_samples_of_a_variant_have_different_solutions() {
        // One board per sample: without streams of their own all samples of
        // a size would be cut from the same one.
        let search = Search {
            seed: 3,
            boards: 1,
            attempts: 1,
            candidates: 1,
        };
        let plan: Vec<Entry> = (0..4).map(|stream| Entry { stream, ..EASY }).collect();
        let (file, missing) = sample_file(&VariantId::ALL, &plan, &[], &search);
        assert!(missing.is_empty(), "{missing:?}");
        assert_eq!(file.samples.len(), 20);
        for (i, a) in file.samples.iter().enumerate() {
            for b in &file.samples[..i] {
                assert_ne!(a.solution, b.solution, "{} and {}", a.id, b.id);
            }
        }
        // Entries with one stream draw the same boards, and a board is not
        // used twice.
        let (file, missing) = sample_file(&[VariantId::Walls], &[EASY, EASY], &[], &search);
        assert_eq!((file.samples.len(), missing.len()), (1, 1));
    }

    #[test]
    fn an_entry_keeps_its_puzzle_wherever_it_stands_in_the_plan() {
        let search = Search {
            seed: 3,
            boards: 20,
            attempts: 2,
            candidates: 2,
        };
        let other = Entry {
            n: 8,
            tag: "8-easy",
            stream: 1,
            ..EASY
        };
        let (alone, _) = sample_file(&[VariantId::Posts], &[EASY], &[], &search);
        let (second, _) = sample_file(&[VariantId::Posts], &[other, EASY], &[], &search);
        assert_eq!(alone.samples.len(), 1);
        assert_eq!(second.samples.len(), 2);
        assert_eq!(alone.samples[0], second.samples[1]);
    }

    #[test]
    fn the_entries_of_the_plan_have_their_own_ids_and_boards() {
        for (i, entry) in PLAN.iter().enumerate() {
            for earlier in &PLAN[..i] {
                assert_ne!(entry.tag, earlier.tag);
                assert_ne!(entry.stream, earlier.stream, "{}", entry.tag);
            }
            // The open cells of a board with a loop are even in number.
            assert_eq!((entry.n * entry.n - entry.holes) % 2, 0, "{}", entry.tag);
            // The id of a sample is its variant, a hyphen and the tag, in
            // lower-case letters, digits and hyphens: `lab verify` takes no
            // other.
            let plain = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-';
            assert!(!entry.tag.is_empty() && entry.tag.chars().all(plain));
        }
        for variant in VariantId::ALL {
            assert!(variant.id().chars().all(|c| c.is_ascii_lowercase()));
        }
    }

    #[test]
    fn the_samples_of_a_variant_stand_by_size_and_then_by_level() {
        // The place of an entry in the list of the page: its size, its
        // level, and a board with black cells after the plain one.
        let rank = |level: Level| Level::ALL.iter().position(|&l| l == level);
        let place = |n: usize, level: Level, holes: usize| (n, rank(level), holes);
        let places: Vec<_> = PLAN.iter().map(|e| place(e.n, e.level, e.holes)).collect();
        assert!(places.is_sorted(), "{places:?}");
        // A fairly hard sample stands after the last sample of the plan of
        // its size below its level, and so before the next level.
        for line in &LINE_PLAN {
            let at = PLAN.iter().position(|e| e.tag == line.after);
            let at = at.expect("an entry of the plan");
            let own = place(line.n, Level::FairlyHard, line.holes);
            assert!(places[at] < own, "{}", line.tag);
            assert!(
                places.get(at + 1).is_none_or(|next| own < *next),
                "{}",
                line.tag
            );
        }
    }

    #[test]
    fn the_clue_mix_counts_each_kind_and_keeps_the_solution_to_itself() {
        let many = ClueStats {
            walls: 4,
            posts: [1, 0, 2, 0, 0],
            one_way_live: 6,
            one_way_dead: 10,
            arrows: 2,
            line_counts: 5,
            lakes: 3,
            ..ClueStats::default()
        };
        assert_eq!(
            describe(&many),
            "4 walls, 3 numbers, 16 ledges, 2 arrows, 5 line counts, 3 lakes"
        );
        let one_each = ClueStats {
            walls: 1,
            posts: [0, 0, 0, 1, 0],
            one_way_dead: 1,
            arrows: 1,
            line_counts: 1,
            lakes: 1,
            ..ClueStats::default()
        };
        assert_eq!(
            describe(&one_each),
            "1 wall, 1 number, 1 ledge, 1 arrow, 1 line count, 1 lake"
        );
        // Which ledges the loop crosses is the solver's business.
        let crossed = ClueStats {
            one_way_live: 5,
            ..ClueStats::default()
        };
        let uncrossed = ClueStats {
            one_way_dead: 5,
            ..ClueStats::default()
        };
        assert_eq!(describe(&crossed), "5 ledges");
        assert_eq!(describe(&uncrossed), "5 ledges");
        assert_eq!(describe(&ClueStats::default()), "no clues");
    }

    #[test]
    fn labels_name_size_level_and_black_cells_in_both_languages() {
        let text = |en: &str, ja: &str| Text {
            en: en.into(),
            ja: ja.into(),
        };
        assert_eq!(
            label(6, Level::Tutorial, None, 0),
            text("6×6 Tutorial", "6×6 チュートリアル")
        );
        assert_eq!(
            label(8, Level::Easy, None, 0),
            text("8×8 Easy", "8×8 やさしい")
        );
        assert_eq!(
            label(8, Level::Medium, None, 2),
            text("8×8 Medium, 2 black cells", "8×8 ふつう・黒マス2個")
        );
        assert_eq!(
            label(10, Level::Hard, None, 1),
            text("10×10 Hard, 1 black cell", "10×10 むずかしい・黒マス1個")
        );
        assert_eq!(
            label(8, Level::Expert, None, 0),
            text("8×8 Expert", "8×8 エキスパート")
        );
        // One of several samples of a size and level has its number, before
        // the black cells.
        assert_eq!(
            label(8, Level::FairlyHard, Some(1), 0),
            text("8×8 Fairly hard 1", "8×8 ややむずかしい 1")
        );
        assert_eq!(
            label(8, Level::FairlyHard, Some(3), 2),
            text(
                "8×8 Fairly hard 3, 2 black cells",
                "8×8 ややむずかしい 3・黒マス2個"
            )
        );
        // The levels are told apart by their words, and each has a tier:
        // a rung of the study, or for a fairly hard puzzle the tier of
        // colour counts on one side of a numbered grid line, above the
        // rungs basic and local.
        for (i, level) in Level::ALL.into_iter().enumerate() {
            for earlier in &Level::ALL[..i] {
                assert_ne!(level.name().0, earlier.name().0);
                assert_ne!(level.name().1, earlier.name().1);
                assert!(earlier.tier().below <= level.tier().below);
            }
            match level.rung() {
                Some(rung) => assert_eq!(level.tier(), Tier::of_rung(rung)),
                None => assert_eq!(level.tier(), LINES),
            }
            assert_eq!(Tier::from_id(level.tier().id), Some(level.tier()));
        }
        assert_eq!(Level::FairlyHard.tier().id, "lines");
        let ids: Vec<&str> = Tier::all().iter().map(|tier| tier.id).collect();
        assert_eq!(
            ids,
            [
                "basic",
                "local",
                "regions",
                "what-if-1",
                "what-if-2",
                "lines"
            ]
        );
    }

    #[test]
    fn the_file_has_the_texts_of_its_variants_and_labels_in_two_languages() {
        let search = Search {
            seed: 3,
            boards: 20,
            attempts: 2,
            candidates: 1,
        };
        let blocked = Entry {
            holes: 2,
            tag: "6-easy-blocks",
            stream: 1,
            ..EASY
        };
        let variants = [VariantId::OneWay, VariantId::Walls];
        let (file, missing) = sample_file(&variants, &[EASY, blocked], &[], &search);
        assert!(missing.is_empty(), "{missing:?}");
        let doc = serde_json::to_value(&file).expect("a document");
        assert_eq!(doc["version"], 2);
        assert_eq!(
            doc["samples"][1]["label"],
            serde_json::json!({"en": "6×6 Easy, 2 black cells", "ja": "6×6 やさしい・黒マス2個"})
        );
        assert_eq!(doc["samples"][2]["label"]["ja"], "6×6 やさしい");

        // The variants in the order asked for, each with the lab's texts.
        let oneway = &doc["variants"][0];
        assert_eq!(oneway["id"], "oneway");
        assert_eq!(
            oneway["name"],
            serde_json::json!({"en": "One-way", "ja": "一方通行"})
        );
        let rules = oneway["rules"].as_array().expect("a list of entries");
        let conditions: Vec<&str> = rules
            .iter()
            .map(|rule| {
                rule.get("when")
                    .map_or("", |when| when.as_str().expect("a word"))
            })
            .collect();
        assert_eq!(conditions, ["open", "blocked", "walls", "", "", "arrows"]);
        assert!(
            rules
                .iter()
                .all(|rule| rule["en"].is_string() && rule["ja"].is_string())
        );
        let tips = oneway["tips"].as_array().expect("a list");
        assert_eq!(tips.len(), 4);
        assert!(tips.iter().all(|tip| tip.get("when").is_none()));
        // A tip that is not for every puzzle has its condition, too; the
        // tip of the base rule, first, is for every puzzle.
        assert_eq!(doc["variants"][1]["id"], "walls");
        let tips = doc["variants"][1]["tips"].as_array().expect("a list");
        let conditions: Vec<&str> = tips
            .iter()
            .map(|tip| {
                tip.get("when")
                    .map_or("", |when| when.as_str().expect("a word"))
            })
            .collect();
        assert_eq!(conditions, ["", "open", "blocked"]);
        assert_eq!(
            doc["variants"][1]["rules"]
                .as_array()
                .expect("a list")
                .len(),
            3
        );
    }

    fn rank(effort: usize, clues: usize, board: u64, closure: usize) -> Rank {
        Rank {
            effort,
            clues,
            board,
            closure,
        }
    }

    #[test]
    fn a_tutorial_is_the_typical_candidate_among_the_gentlest() {
        // Five candidates of one effort, in the order of their boards.
        let ranks = [
            rank(0, 9, 0, 26),
            rank(0, 7, 1, 4),
            rank(0, 8, 2, 12),
            rank(0, 6, 3, 4),
            rank(0, 10, 4, 4),
        ];
        // The typical one is the median by clues, whatever its closure.
        for level in [Level::Easy, Level::Medium, Level::Hard, Level::Expert] {
            assert_eq!(choose(&ranks, level), Some(2), "{level:?}");
        }
        // Three candidates have the shortest closure, with 7, 6 and 10
        // clues: the tutorial is the median of those.
        assert_eq!(choose(&ranks, Level::Tutorial), Some(1));

        // A single gentlest candidate is the tutorial, however much effort
        // it takes; a puzzle without an early-loop step is the gentlest.
        let mut ranks = ranks.to_vec();
        ranks.push(rank(5, 20, 5, 0));
        assert_eq!(choose(&ranks, Level::Tutorial), Some(5));
        // For the other levels it is the last of six, and the median the
        // third.
        assert_eq!(choose(&ranks, Level::Easy), Some(2));

        // The order is by effort first, then by clues, then by board; of an
        // even number the lower median is taken.
        let ranks = [
            rank(2, 1, 0, 3),
            rank(0, 9, 1, 3),
            rank(1, 5, 2, 3),
            rank(1, 5, 3, 3),
        ];
        assert_eq!(choose(&ranks, Level::Tutorial), Some(2));
        assert_eq!(choose(&ranks, Level::Hard), Some(2));
        assert_eq!(choose(&ranks[..1], Level::Tutorial), Some(0));
        assert_eq!(choose(&[], Level::Tutorial), None);
        assert_eq!(choose(&[], Level::Easy), None);
    }

    #[test]
    fn the_tutorial_of_a_variant_is_one_of_its_gentlest_candidates() {
        let search = Search {
            seed: 3,
            boards: 30,
            attempts: 2,
            candidates: 5,
        };
        let tutorial = Entry {
            level: Level::Tutorial,
            tag: "6-tutorial",
            ..EASY
        };
        let early_loop = Technique::EarlyLoop.id();
        let mut with_early_loop = 0;
        for variant in VariantId::ALL {
            let found = candidates(variant, &tutorial, &search, &[]);
            assert!(!found.is_empty(), "{variant}");
            // The closure of a candidate, counted on the steps of its sample.
            let mut shortest = usize::MAX;
            for candidate in &found {
                let (steps, _) = steps(&candidate.puzzle, Areas::All);
                let paths: Vec<usize> = steps
                    .iter()
                    .filter(|step| step.id == early_loop)
                    .map(|step| step.focus.cells.len())
                    .collect();
                // The path that would close is at least two cells long and
                // misses a cell.
                assert!(paths.iter().all(|&len| (2..36).contains(&len)), "{paths:?}");
                let longest = paths.iter().copied().max().unwrap_or(0);
                assert_eq!(candidate.rank.closure, longest, "{variant}");
                with_early_loop += usize::from(longest > 0);
                shortest = shortest.min(longest);
            }
            // The tutorial is one of the candidates that end most gently.
            let sample = find(variant, &tutorial, &search, &[]).expect("a sample");
            let chosen = found
                .iter()
                .find(|candidate| candidate.lp.lines == sample.solution)
                .expect("the sample is a candidate");
            assert_eq!(chosen.rank.closure, shortest, "{variant}");
            assert_eq!(sample.meta.board, chosen.rank.board);
        }
        assert!(with_early_loop > 0, "no candidate has an early-loop step");
    }

    /// A 6×6 entry of the second tier on boards of its own.
    const MEDIUM: Entry = Entry {
        holes: 2,
        level: Level::Medium,
        tag: "6-medium",
        stream: 4,
        ..EASY
    };

    #[test]
    fn only_the_first_puzzles_of_one_way_have_its_tutorial_profile() {
        for variant in VariantId::ALL {
            for level in Level::ALL {
                let first = matches!(level, Level::Tutorial | Level::Easy);
                let profile = if variant == VariantId::OneWay && first {
                    OneWayProfile::Tutorial
                } else {
                    OneWayProfile::Standard
                };
                let expected = Options {
                    oneway_profile: profile,
                    ..Options::default()
                };
                let entry = Entry { level, ..EASY };
                assert_eq!(
                    options_for(variant, &entry),
                    expected,
                    "{variant} {level:?}"
                );
            }
        }
    }

    #[test]
    fn a_sample_is_made_again_from_the_seed_and_the_number_of_its_board() {
        let search = Search {
            seed: 3,
            boards: 30,
            attempts: 2,
            candidates: 3,
        };
        for variant in VariantId::ALL {
            for entry in [EASY, MEDIUM] {
                let sample = find(variant, &entry, &search, &[]).expect("a sample");
                // The board: of the seed, the variant, the stream of the
                // entry, its size and its blocked cells.
                let number = sample.meta.board;
                let seed =
                    sample_board_seed(3, variant, entry.stream, entry.n, entry.holes, number);
                let lp = board(seed, entry.n, entry.holes).expect("a board");
                assert_eq!(sample.solution, lp.lines, "{}", sample.id);
                let holes = sample.puzzle.blocked.iter().filter(|&&b| b).count();
                assert_eq!(holes, entry.holes, "{}", sample.id);
                // The puzzle: thinned for the tier of the entry with a seed
                // of that tier, in the profile of the entry.
                let tutorial = variant == VariantId::OneWay && entry.level == Level::Easy;
                let opts = Options {
                    oneway_profile: if tutorial {
                        OneWayProfile::Tutorial
                    } else {
                        OneWayProfile::Standard
                    },
                    ..Options::default()
                };
                let tier = entry.level.rung().expect("a rung");
                let mut caps = Scale::Named.caps(variant);
                let thinning = thin_seed(seed, variant, tier);
                let made = thin_to(variant, &lp, &opts, &mut caps, tier, thinning, 2);
                assert!(made.exact, "{}", sample.id);
                assert_eq!(sample.puzzle, made.puzzle, "{}", sample.id);
                assert_eq!(sample.meta.tier, ["basic", "local"][tier]);
            }
        }
    }

    #[test]
    fn another_seed_gives_other_samples_and_the_same_seed_the_same() {
        let search = Search {
            seed: 3,
            boards: 20,
            attempts: 2,
            candidates: 2,
        };
        let other = Search { seed: 4, ..search };
        for variant in VariantId::ALL {
            let sample = find(variant, &EASY, &search, &[]).expect("a sample");
            let again = find(variant, &EASY, &search, &[]).expect("a sample");
            assert_eq!(sample, again, "{variant}");
            let another = find(variant, &EASY, &other, &[]).expect("a sample");
            assert_ne!(sample.solution, another.solution, "{variant}");
        }
    }

    #[test]
    fn the_sample_is_the_typical_one_of_its_candidates() {
        let search = Search {
            seed: 3,
            boards: 30,
            attempts: 2,
            candidates: 5,
        };
        let basic = RUNGS[0].cap;
        let mut not_the_first = 0;
        let mut with_effort = 0;
        for variant in VariantId::ALL {
            for entry in [EASY, MEDIUM] {
                let found = candidates(variant, &entry, &search, &[]);
                // No more candidates than asked for: every board gives an
                // easy puzzle, so those are the first five boards.
                assert!(found.len() <= 5, "{variant}");
                if entry.level == Level::Easy {
                    let boards: Vec<u64> = found.iter().map(|c| c.rank.board).collect();
                    assert_eq!(boards, [0, 1, 2, 3, 4], "{variant}");
                }
                // What a candidate is ranked by, counted on the steps of its
                // sample: the steps above the basic rung, the clues, the board.
                let mut order = Vec::new();
                for candidate in &found {
                    let (steps, _) = steps(&candidate.puzzle, Areas::All);
                    let above = |step: &&Step| {
                        let technique = Technique::from_id(step.id).expect("on the ladder");
                        !basic.contains(technique)
                    };
                    let effort = steps.iter().filter(above).count();
                    assert_eq!(candidate.rank.effort, effort, "{variant}");
                    assert_eq!(effort == 0, entry.level == Level::Easy, "{variant}");
                    assert_eq!(candidate.rank.clues, candidate.puzzle.clues.len());
                    order.push((effort, candidate.rank.clues, candidate.rank.board));
                    with_effort += usize::from(effort > 1);
                }
                assert!(order.windows(2).all(|pair| pair[0].2 < pair[1].2));
                // The middle one, or the lower of the two in the middle.
                order.sort_unstable();
                let typical = order[(order.len() - 1) / 2].2;
                let chosen = found
                    .iter()
                    .find(|candidate| candidate.rank.board == typical)
                    .expect("a candidate");
                let sample = find(variant, &entry, &search, &[]).expect("a sample");
                assert_eq!(sample.meta.board, typical, "{}", sample.id);
                assert_eq!(sample.puzzle, chosen.puzzle, "{}", sample.id);
                assert_eq!(sample.solution, chosen.lp.lines, "{}", sample.id);
                not_the_first += usize::from(typical != found[0].rank.board);
            }
        }
        assert!(
            not_the_first > 0,
            "the typical candidate is the first everywhere"
        );
        assert!(
            with_effort > 0,
            "no candidate takes two steps above the basic rung"
        );
    }

    #[test]
    fn more_attempts_find_a_puzzle_on_more_boards() {
        let hard = Entry {
            level: Level::Hard,
            tag: "6-hard",
            ..EASY
        };
        let boards_with = |variant: VariantId, attempts: u32| -> Vec<u64> {
            let search = Search {
                seed: 3,
                boards: 12,
                attempts,
                candidates: 12,
            };
            let found = candidates(variant, &hard, &search, &[]);
            found.iter().map(|candidate| candidate.rank.board).collect()
        };
        let mut more = 0;
        for variant in VariantId::ALL {
            let (once, often) = (boards_with(variant, 1), boards_with(variant, 6));
            // The first attempt is the same, so its boards stay.
            assert!(once.iter().all(|board| often.contains(board)), "{variant}");
            more += often.len() - once.len();
        }
        assert!(more > 0, "six attempts find no more than one");
    }

    #[test]
    fn a_line_entry_stands_after_its_entry_of_the_plan() {
        let search = Search {
            seed: 3,
            boards: 30,
            attempts: 2,
            candidates: 1,
        };
        let medium = Entry {
            tag: "6-medium",
            stream: 1,
            ..MEDIUM
        };
        let line = |tag: &'static str, stream: u64, after: &'static str| LineEntry {
            n: 6,
            holes: 0,
            number: None,
            tag,
            stream,
            after,
            first: 0,
            fits: |widths| !widths.is_empty(),
        };
        let lines = [
            line("6-fairly-hard-1", 20, "6-easy"),
            line("6-fairly-hard-2", 21, "6-medium"),
            line("6-fairly-hard-3", 22, "6-easy"),
        ];
        let (file, missing) = sample_file(
            &[VariantId::Walls, VariantId::Fords],
            &[EASY, medium],
            &lines,
            &search,
        );
        assert!(missing.is_empty(), "{missing:?}");
        let ids: Vec<&str> = file.samples.iter().map(|s| s.id.as_str()).collect();
        assert_eq!(
            ids,
            [
                "walls-6-easy",
                "walls-6-medium",
                "fords-6-easy",
                "fords-6-fairly-hard-1",
                "fords-6-fairly-hard-3",
                "fords-6-medium",
                "fords-6-fairly-hard-2",
            ]
        );
        // The samples of the plan are those of a file without line entries.
        let (plain, _) = sample_file(&[VariantId::Fords], &[EASY, medium], &[], &search);
        assert_eq!(file.samples[2], plain.samples[0]);
        assert_eq!(file.samples[5], plain.samples[1]);
        for sample in file.samples.iter().filter(|s| s.meta.tier == LINES.id) {
            // Exactly the tier of lines, with the steps of its trace in that
            // mode, at least one of them a count of colours.
            assert!(LINES.solves(&sample.puzzle), "{}", sample.id);
            for rung in &RUNGS[..LINES.below] {
                assert!(
                    !lab_rate::solvable(&sample.puzzle, rung.cap),
                    "{}",
                    sample.id
                );
            }
            assert_eq!(sample.steps, steps(&sample.puzzle, Areas::Lines).0);
            assert!(sample.steps.iter().any(|step| step.id == "colour-count"));
            assert_eq!(sample.label, label(6, Level::FairlyHard, None, 0));
        }
        // Without line counts there is no place for them.
        let (walls, missing) = sample_file(&[VariantId::Walls], &[EASY], &lines, &search);
        assert!(missing.is_empty() && walls.samples.len() == 1);
    }

    #[test]
    fn the_fairly_hard_samples_are_the_first_puzzles_that_fit_from_their_first_board() {
        let search = Search::default();
        let mut taken = Vec::new();
        let mut boards = Vec::new();
        for entry in &LINE_PLAN {
            let sample = find_on_lines(entry, &search, &taken).expect("a sample");
            taken.push(sample.solution.clone());
            boards.push(sample.meta.board);
            assert_eq!(sample.id, format!("fords-{}", entry.tag));
            assert!(sample.meta.board >= entry.first);
        }
        // The boards of the puzzles they had when their tier counted on
        // every numbered band; the first entry begins at its board, where an
        // earlier one fits as well.
        assert_eq!(boards, [12, 4, 3, 0]);
        let earlier = LineEntry {
            first: 0,
            ..LINE_PLAN[0]
        };
        let sample = find_on_lines(&earlier, &search, &[]).expect("a sample");
        assert!(sample.meta.board < 12);
    }

    #[test]
    fn a_board_that_is_taken_is_passed_over() {
        let search = Search {
            seed: 3,
            boards: 2,
            attempts: 1,
            candidates: 1,
        };
        let first = find(VariantId::Walls, &EASY, &search, &[]).expect("a sample");
        assert_eq!(first.meta.board, 0);
        let taken = [first.solution.clone()];
        let second = find(VariantId::Walls, &EASY, &search, &taken).expect("a sample");
        assert_eq!(second.meta.board, 1);
        assert_ne!(second.solution, first.solution);
        // With both boards taken there is nothing left.
        let taken = [first.solution, second.solution];
        assert!(find(VariantId::Walls, &EASY, &search, &taken).is_none());
    }
}
