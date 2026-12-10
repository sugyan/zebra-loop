//! `lab samples`: puzzles for the sample page.

use lab_core::{Clue, Loop, Puzzle};
use lab_engine::agnostic;
use lab_variants::{
    Cap, ClueStats, OneWayProfile, Options, Tier, VariantId, clue_stats, rule_text, thin_to,
};
use serde::Serialize;

use crate::boards::{board, board_seed, sample_series, thin_seed};
use crate::steps::{Step, Text, steps};

/// One line of the sample plan: a board size, a number of blocked cells and a
/// tier, for every variant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entry {
    pub n: usize,
    pub holes: usize,
    pub tier: Tier,
    /// The last part of the sample id.
    pub tag: &'static str,
    pub label: &'static str,
    /// The first puzzle of a variant: the one-way variant shows arrows here.
    pub tutorial: bool,
}

/// The samples of every variant.
pub const PLAN: [Entry; 6] = [
    Entry {
        n: 6,
        holes: 0,
        tier: Tier::Easy,
        tag: "6-tutorial",
        label: "6×6 Tutorial",
        tutorial: true,
    },
    Entry {
        n: 8,
        holes: 0,
        tier: Tier::Easy,
        tag: "8-easy",
        label: "8×8 Easy",
        tutorial: false,
    },
    Entry {
        n: 8,
        holes: 0,
        tier: Tier::Medium,
        tag: "8-medium",
        label: "8×8 Medium",
        tutorial: false,
    },
    Entry {
        n: 8,
        holes: 0,
        tier: Tier::Hard,
        tag: "8-hard",
        label: "8×8 Hard",
        tutorial: false,
    },
    Entry {
        n: 10,
        holes: 0,
        tier: Tier::Hard,
        tag: "10-hard",
        label: "10×10 Hard",
        tutorial: false,
    },
    Entry {
        n: 8,
        holes: 2,
        tier: Tier::Medium,
        tag: "8-medium-blocks",
        label: "8×8 Medium, 2 blocks",
        tutorial: false,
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
    pub tier: &'static str,
    pub clues: String,
    #[serde(rename = "what-ifs")]
    pub what_ifs: usize,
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

fn options_for(variant: VariantId, entry: &Entry) -> Options {
    let mut opts = Options::default();
    if variant == VariantId::OneWay && entry.tutorial {
        opts.oneway_profile = OneWayProfile::Tutorial;
    }
    opts
}

struct Candidate {
    board: u64,
    lp: Loop,
    puzzle: Puzzle,
    what_ifs: usize,
}

/// The typical puzzle of a variant for one plan entry: among the first
/// puzzles of exactly the wanted tier, the median by the number of what-ifs
/// and then of clues. `None` if no board yields the tier.
pub fn find(variant: VariantId, entry: &Entry, search: &Search) -> Option<Sample> {
    let opts = options_for(variant, entry);
    let target = Tier::ALL
        .iter()
        .position(|&t| t == entry.tier)
        .expect("a tier");
    let (base, depth) = entry
        .tier
        .agnostic(variant)
        .expect("samples have a bounded tier");
    let mut caps: Vec<Cap<'_>> = Tier::ALL.into_iter().map(|t| t.cap(variant)).collect();
    let mut found: Vec<Candidate> = Vec::new();
    for index in 0..search.boards {
        let seed = board_seed(
            search.seed,
            sample_series(variant),
            entry.n,
            entry.holes,
            index,
        );
        let lp = board(seed, entry.n, entry.holes)?;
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
        let what_ifs = agnostic::trace(&made.puzzle, base, depth).steps.len();
        found.push(Candidate {
            board: index,
            lp,
            puzzle: made.puzzle,
            what_ifs,
        });
        if found.len() >= search.candidates {
            break;
        }
    }
    found.sort_by_key(|c| (c.what_ifs, c.puzzle.clues.len(), c.board));
    let middle = found.len().checked_sub(1)? / 2;
    let chosen = found.swap_remove(middle);
    let (steps, _) = steps(&chosen.puzzle, base, depth);
    Some(Sample {
        id: format!("{}-{}", variant.id(), entry.tag),
        variant: variant.id(),
        label: entry.label,
        meta: Meta {
            tier: entry.tier.id(),
            clues: describe(&clue_stats(&chosen.puzzle, &chosen.lp)),
            what_ifs: chosen.what_ifs,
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
        for entry in plan {
            match find(variant, entry, search) {
                Some(sample) => samples.push(sample),
                None => missing.push(format!(
                    "{}-{}: no {} puzzle on {} boards",
                    variant.id(),
                    entry.tag,
                    entry.tier.id(),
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
