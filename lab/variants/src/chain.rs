//! Caps and tier chains.
//!
//! A *cap* is a predicate on puzzles: "solvable with this much reasoning".
//! A chain thins one draft under a list of caps from the strictest to the most
//! lenient, each stage starting from the result of the one before.

use std::time::Instant;

use lab_core::Puzzle;
use lab_engine::Rules;
use lab_engine::agnostic::solvable_within;

use crate::slots::{Draft, reduce};
use crate::variant::VariantId;

/// A cap: accepts the puzzles that are still solvable with the reasoning it
/// stands for. It must accept every puzzle that has the same solution and
/// stronger clues than one it accepts.
pub type Cap<'a> = Box<dyn FnMut(&Puzzle) -> bool + 'a>;

/// Exactly one solution, by the engine's search.
pub fn cap_unique<'a>() -> Cap<'a> {
    Box::new(lab_engine::is_unique)
}

/// Solvable by the engine's technique-agnostic measure: the base rules plus
/// what-ifs refuted within `max_depth` rounds (`None`: no what-ifs).
pub fn cap_agnostic<'a>(base: Rules, max_depth: Option<u8>) -> Cap<'a> {
    Box::new(move |puzzle| solvable_within(puzzle, base, max_depth))
}

/// Provisional difficulty tiers on the technique-agnostic scale.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Tier {
    /// Propagation alone.
    Easy,
    /// Label reasoning and what-ifs refuted in one round.
    Medium,
    /// What-ifs refuted within two rounds.
    Hard,
    /// What-ifs refuted within four rounds.
    Expert,
    /// Nothing but a unique solution.
    Minimal,
}

impl Tier {
    pub const ALL: [Tier; 5] = [
        Tier::Easy,
        Tier::Medium,
        Tier::Hard,
        Tier::Expert,
        Tier::Minimal,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Tier::Easy => "easy",
            Tier::Medium => "medium",
            Tier::Hard => "hard",
            Tier::Expert => "expert",
            Tier::Minimal => "minimal",
        }
    }

    /// The base rules and the what-if depth of the tier for a variant; `None`
    /// for [`Tier::Minimal`]. Following the flow of the loop is the one-way
    /// variant's basic move, so its easy tier includes it.
    pub fn agnostic(self, variant: VariantId) -> Option<(Rules, Option<u8>)> {
        let easy = if variant == VariantId::OneWay {
            Rules::FLOW
        } else {
            Rules::BASIC
        };
        match self {
            Tier::Easy => Some((easy, None)),
            Tier::Medium => Some((Rules::ALL, Some(1))),
            Tier::Hard => Some((Rules::ALL, Some(2))),
            Tier::Expert => Some((Rules::ALL, Some(4))),
            Tier::Minimal => None,
        }
    }

    /// The tier's cap for a variant.
    pub fn cap<'a>(self, variant: VariantId) -> Cap<'a> {
        match self.agnostic(variant) {
            Some((base, depth)) => cap_agnostic(base, depth),
            None => cap_unique(),
        }
    }
}

/// The result of one stage of a [`chain`].
#[derive(Clone, Debug, PartialEq)]
pub struct Stage {
    pub puzzle: Puzzle,
    /// The draft's choices after the stage.
    pub choice: Vec<usize>,
    /// Slots weakened in this stage.
    pub weakened: usize,
    /// True if the stage produced a puzzle of its own: the first stage always,
    /// a later stage if it weakened anything. With monotone caps a weakened
    /// puzzle is no longer accepted by the cap of the stage before.
    pub exact: bool,
    /// Wall-clock time of the stage in milliseconds.
    pub millis: f64,
}

/// Thins `draft` under each cap in turn, visiting the slots in `order` at every
/// stage, and returns one [`Stage`] per cap. The draft is left as the last
/// stage left it.
///
/// Caps go from the strictest to the most lenient. The draft as it comes in
/// must be accepted by the first cap.
pub fn chain(draft: &mut Draft, order: &[usize], caps: &mut [Cap<'_>]) -> Vec<Stage> {
    let mut stages = Vec::with_capacity(caps.len());
    for (i, cap) in caps.iter_mut().enumerate() {
        let started = Instant::now();
        let weakened = reduce(draft, order, cap.as_mut());
        stages.push(Stage {
            puzzle: draft.puzzle(),
            choice: draft.choice.clone(),
            weakened,
            exact: i == 0 || weakened > 0,
            millis: started.elapsed().as_secs_f64() * 1e3,
        });
    }
    stages
}
