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
use crate::variant::{OneWayProfile, VariantId, show_crossings};

/// The number of crossed one-way sides [`thin_to`] puts on show in a puzzle of
/// the one-way tutorial profile.
pub const TUTORIAL_CROSSINGS: usize = 2;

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

/// The result of [`thin_to`].
#[derive(Clone, Debug, PartialEq)]
pub struct Thinned {
    pub puzzle: Puzzle,
    /// Index of the strictest cap that accepts the puzzle: its real tier.
    pub tier: usize,
    /// True if the real tier is the target.
    pub exact: bool,
    /// Attempts made in all.
    pub attempts: u32,
    /// Wall-clock time of all attempts in milliseconds.
    pub millis: f64,
}

/// Makes a puzzle of one tier from a solved board: thins the full draft
/// directly under the target's cap and keeps the result if the stricter caps
/// reject it. Otherwise it tries again with another removal order, up to
/// `max_attempts` times, and returns the attempt with the highest real tier.
///
/// `caps` lists the tiers from the strictest to the most lenient and `target`
/// indexes it. Attempt `i` draws its draft from `Rng64::new(sub_seed(seed, i))`,
/// so the result, its time apart, depends only on the arguments.
///
/// Thinning one draft down the list of caps, as [`chain`] does, gives fewer
/// puzzles of the higher tiers: a puzzle that is minimal for one cap is often
/// minimal for the next one too. With the default options on 40 open 8x8
/// boards, the third stage of a chain was a puzzle of its own on 35% of the
/// boards with posts, 23% with line counts, 12% with lakes and on none with
/// one-way sides or with walls alone. The full draft thinned under the third
/// cap was one, at the first attempt, on 95%, 63%, 20%, 33% and 0% of them
/// (the examples `measure` and `direct`, run with `8 40`, print these numbers).
///
/// A puzzle of the one-way tutorial profile gets [`TUTORIAL_CROSSINGS`] crossed
/// one-way sides for show after the thinning (see [`show_crossings`]), drawn
/// from the generator of the attempt after its draft; its tier is measured
/// with them.
///
/// # Panics
/// If `max_attempts` is zero or `target` is out of range.
pub fn thin_to(
    variant: VariantId,
    lp: &lab_core::Loop,
    opts: &crate::variant::Options,
    caps: &mut [Cap<'_>],
    target: usize,
    seed: u64,
    max_attempts: u32,
) -> Thinned {
    assert!(max_attempts > 0, "at least one attempt");
    let started = Instant::now();
    let mut best: Option<Thinned> = None;
    let mut attempts = 0;
    for attempt in 0..max_attempts {
        attempts = attempt + 1;
        let mut rng = lab_core::Rng64::new(lab_core::sub_seed(seed, u64::from(attempt)));
        let (mut draft, order) = crate::variant::draft(variant, lp, opts, &mut rng);
        reduce(&mut draft, &order, caps[target].as_mut());
        let mut puzzle = draft.puzzle();
        if variant == VariantId::OneWay && opts.oneway_profile == OneWayProfile::Tutorial {
            show_crossings(&mut puzzle, lp, TUTORIAL_CROSSINGS, &mut rng);
        }
        let tier = (0..target)
            .find(|&lower| caps[lower](&puzzle))
            .unwrap_or(target);
        let found = Thinned {
            puzzle,
            tier,
            exact: tier == target,
            attempts,
            millis: 0.0,
        };
        if best.as_ref().is_none_or(|b| found.tier > b.tier) {
            best = Some(found);
        }
        if tier == target {
            break;
        }
    }
    let mut best = best.expect("at least one attempt");
    best.attempts = attempts;
    best.millis = started.elapsed().as_secs_f64() * 1e3;
    best
}

#[cfg(test)]
mod tests {
    use lab_core::Clue;

    use super::*;
    use crate::slots::Slot;

    #[test]
    fn every_stage_thins_the_result_of_the_one_before_under_its_own_cap() {
        // Five walls, and caps that accept a puzzle with a number of clues.
        let slots = (0..5).map(|side| Slot::chain([Clue::Wall { side }]));
        let mut draft = Draft::new(3, vec![false; 9], slots.collect());
        let order = [3, 1, 4, 0, 2];
        let mut caps: Vec<Cap<'_>> = [5, 4, 4, 2, 0]
            .into_iter()
            .map(|least| -> Cap<'_> { Box::new(move |puzzle| puzzle.clues.len() >= least) })
            .collect();
        let stages = chain(&mut draft, &order, &mut caps);
        // Per stage: the slots that still show their wall, in the order of the
        // slots, taken from the puzzle and from the choices.
        let walls: Vec<Vec<usize>> = stages
            .iter()
            .map(|stage| {
                let shown = (0..5).filter(|&slot| stage.choice[slot] == 0);
                let sides: Vec<Clue> = shown.clone().map(|side| Clue::Wall { side }).collect();
                assert_eq!(stage.puzzle.clues, sides);
                shown.collect()
            })
            .collect();
        // Every stage visits the slots in the order given and stops removing
        // where its own cap does.
        assert_eq!(
            walls,
            [
                vec![0, 1, 2, 3, 4],
                vec![0, 1, 2, 4],
                vec![0, 1, 2, 4],
                vec![0, 2],
                vec![]
            ]
        );
        let weakened: Vec<usize> = stages.iter().map(|stage| stage.weakened).collect();
        assert_eq!(weakened, [0, 1, 0, 2, 2]);
        // The first stage counts as a puzzle of its own even if nothing was
        // removed; a later one only if it removed something.
        let exact: Vec<bool> = stages.iter().map(|stage| stage.exact).collect();
        assert_eq!(exact, [true, true, false, true, true]);
        assert_eq!(draft.choice, stages[4].choice);
    }

    #[test]
    fn the_tiers_are_the_table_of_the_documentation() {
        assert_eq!(
            Tier::ALL,
            [
                Tier::Easy,
                Tier::Medium,
                Tier::Hard,
                Tier::Expert,
                Tier::Minimal
            ]
        );
        assert!(Tier::ALL.windows(2).all(|pair| pair[0] < pair[1]));
        assert_eq!(
            Tier::ALL.map(Tier::id),
            ["easy", "medium", "hard", "expert", "minimal"]
        );
        // Only the one-way variant follows the flow of the loop in its easy
        // tier; above that every variant has the same rules and depths.
        for (variant, easy) in [
            (VariantId::Walls, Rules::BASIC),
            (VariantId::Posts, Rules::BASIC),
            (VariantId::OneWay, Rules::FLOW),
            (VariantId::Fords, Rules::BASIC),
            (VariantId::Lakes, Rules::BASIC),
        ] {
            assert_eq!(
                Tier::ALL.map(|tier| tier.agnostic(variant)),
                [
                    Some((easy, None)),
                    Some((Rules::ALL, Some(1))),
                    Some((Rules::ALL, Some(2))),
                    Some((Rules::ALL, Some(4))),
                    None,
                ],
                "{variant}"
            );
        }
    }
}
