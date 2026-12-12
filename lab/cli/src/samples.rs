//! `lab samples`: puzzles for the sample page.
//!
//! The tiers of the samples are the rungs of the ladder of named techniques:
//! an easy puzzle takes the basic techniques only, a medium one the local
//! ones as well, a hard one those that look at regions, and an expert one a
//! what-if that fails within one round.

use lab_core::{Clue, Loop, Puzzle};
use lab_variants::{ClueStats, OneWayProfile, Options, VariantId, clue_stats, rule_text, thin_to};
use serde::Serialize;

use crate::boards::{board, sample_board_seed, thin_seed};
use crate::steps::{Step, Text, steps, techniques_used};
use crate::study::{RUNGS, Scale};

/// One line of the sample plan: a board size, a number of blocked cells and a
/// tier, for every variant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entry {
    pub n: usize,
    pub holes: usize,
    /// The tier of the puzzle, as an index into [`RUNGS`].
    pub rung: usize,
    /// The last part of the sample id.
    pub tag: &'static str,
    pub label: &'static str,
    /// Tells the boards of the entries apart in the seeds. It belongs to the
    /// entry, not to its place in the plan, so that an entry keeps its puzzle
    /// when others are added or the order changes.
    pub stream: u64,
}

/// The samples of every variant.
pub const PLAN: [Entry; 7] = [
    Entry {
        n: 6,
        holes: 0,
        rung: 0,
        tag: "6-tutorial",
        label: "6×6 Tutorial",
        stream: 0,
    },
    Entry {
        n: 8,
        holes: 0,
        rung: 0,
        tag: "8-easy",
        label: "8×8 Easy",
        stream: 1,
    },
    Entry {
        n: 8,
        holes: 0,
        rung: 1,
        tag: "8-medium",
        label: "8×8 Medium",
        stream: 2,
    },
    Entry {
        n: 8,
        holes: 0,
        rung: 2,
        tag: "8-hard",
        label: "8×8 Hard",
        stream: 3,
    },
    Entry {
        n: 10,
        holes: 0,
        rung: 2,
        tag: "10-hard",
        label: "10×10 Hard",
        stream: 4,
    },
    Entry {
        n: 8,
        holes: 2,
        rung: 1,
        tag: "8-medium-blocks",
        label: "8×8 Medium, 2 blocks",
        stream: 5,
    },
    Entry {
        n: 8,
        holes: 0,
        rung: 3,
        tag: "8-expert",
        label: "8×8 Expert",
        stream: 6,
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
    /// Puzzles of the wanted tier to collect before the typical one is taken.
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

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct VariantInfo {
    pub id: &'static str,
    pub name: Text,
    pub rules: Rules,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Rules {
    pub en: Vec<&'static str>,
    pub ja: Vec<&'static str>,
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
    pub label: &'static str,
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

/// A readable clue mix, for the small print.
pub fn describe(stats: &ClueStats) -> String {
    let mut parts = Vec::new();
    let mut add = |count: usize, what: &str| {
        if count > 0 {
            parts.push(format!("{count} {what}"));
        }
    };
    add(stats.walls, "walls");
    add(stats.n_posts(), "numbers");
    add(stats.one_way_live, "one-way crossed");
    add(stats.one_way_dead, "one-way uncrossed");
    add(stats.arrows, "arrows");
    add(stats.line_counts, "line counts");
    add(stats.lakes, "lakes");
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
    if variant == VariantId::OneWay && entry.rung == 0 {
        opts.oneway_profile = OneWayProfile::Tutorial;
    }
    opts
}

struct Candidate {
    board: u64,
    lp: Loop,
    puzzle: Puzzle,
    /// Steps above the basic rung.
    effort: usize,
}

/// The typical puzzle of a variant for one plan entry: among the first
/// puzzles of exactly the wanted tier, the median by the number of steps above
/// the basic rung and then of clues. `None` if no board yields the tier.
///
/// `taken` lists the solutions of the variant's samples so far: a board with
/// one of them is passed over, because a solved sample would give the new one
/// away.
pub fn find(
    variant: VariantId,
    entry: &Entry,
    search: &Search,
    taken: &[Vec<bool>],
) -> Option<Sample> {
    let opts = options_for(variant, entry);
    let target = entry.rung;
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
        let lp = board(seed, entry.n, entry.holes)?;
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
            board: index,
            lp,
            puzzle: made.puzzle,
            effort,
        });
        if found.len() >= search.candidates {
            break;
        }
    }
    found.sort_by_key(|c| (c.effort, c.puzzle.clues.len(), c.board));
    let middle = found.len().checked_sub(1)? / 2;
    let chosen = found.swap_remove(middle);
    let (steps, trace) = steps(&chosen.puzzle);
    Some(Sample {
        id: format!("{}-{}", variant.id(), entry.tag),
        variant: variant.id(),
        label: entry.label,
        meta: Meta {
            tier: RUNGS[entry.rung].id,
            clues: describe(&clue_stats(&chosen.puzzle, &chosen.lp)),
            techniques: techniques_used(&trace),
            board: chosen.board,
        },
        solution: chosen.lp.lines.clone(),
        puzzle: chosen.puzzle,
        steps,
    })
}

/// All samples of the plan for the given variants, and one line for every
/// sample that could not be made.
pub fn sample_file(
    variants: &[VariantId],
    plan: &[Entry],
    search: &Search,
) -> (SampleFile, Vec<String>) {
    let mut samples = Vec::new();
    let mut missing = Vec::new();
    for &variant in variants {
        let mut taken: Vec<Vec<bool>> = Vec::new();
        for entry in plan {
            match find(variant, entry, search, &taken) {
                Some(sample) => {
                    taken.push(sample.solution.clone());
                    samples.push(sample);
                }
                None => missing.push(format!(
                    "{}-{}: no {} puzzle on {} boards",
                    variant.id(),
                    entry.tag,
                    RUNGS[entry.rung].id,
                    search.boards
                )),
            }
        }
    }
    let infos = variants
        .iter()
        .map(|&variant| {
            let has_arrows = samples.iter().any(|s: &Sample| {
                s.variant == variant.id()
                    && s.puzzle
                        .clues
                        .iter()
                        .any(|c| matches!(c, Clue::Arrow { .. }))
            });
            let text = rule_text(variant, has_arrows);
            VariantInfo {
                id: variant.id(),
                name: Text {
                    en: text.name_en.into(),
                    ja: text.name_ja.into(),
                },
                rules: Rules {
                    en: text.rules_en,
                    ja: text.rules_ja,
                },
            }
        })
        .collect();
    let file = SampleFile {
        version: 1,
        variants: infos,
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
        rung: 0,
        tag: "6-easy",
        label: "6×6 Easy",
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
        let (file, missing) = sample_file(&VariantId::ALL, &plan, &search);
        assert!(missing.is_empty(), "{missing:?}");
        assert_eq!(file.samples.len(), 20);
        for (i, a) in file.samples.iter().enumerate() {
            for b in &file.samples[..i] {
                assert_ne!(a.solution, b.solution, "{} and {}", a.id, b.id);
            }
        }
        // Entries with one stream draw the same boards, and a board is not
        // used twice.
        let (file, missing) = sample_file(&[VariantId::Walls], &[EASY, EASY], &search);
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
            label: "8×8 Easy",
            stream: 1,
            ..EASY
        };
        let (alone, _) = sample_file(&[VariantId::Posts], &[EASY], &search);
        let (second, _) = sample_file(&[VariantId::Posts], &[other, EASY], &search);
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
            assert!(entry.rung < RUNGS.len());
        }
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
