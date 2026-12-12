//! Per-variant clue derivation and clue removal.
//!
//! For every rule variant under study this crate turns a solved board into
//! puzzles:
//!
//! 1. [`draft`] lists every clue the variant could show on the board as
//!    [`Slot`]s, each with alternatives from strong to weak, and gives the order
//!    in which they are tried for removal.
//! 2. [`reduce`] weakens the slots for as long as a cap (a solvability
//!    predicate) accepts the puzzle. [`thin_to`] makes a puzzle of one tier
//!    this way, retrying with other removal orders until the stricter caps
//!    reject the result; [`chain`] thins one draft down a list of caps.
//!
//! [`clue_stats`] counts what is left and [`rule_text`] has the sentences and
//! tips a player reads.

mod chain;
mod lakes;
mod slots;
mod stats;
mod text;
mod variant;

pub use chain::{
    Cap, Stage, TUTORIAL_CROSSINGS, Thinned, Tier, cap_agnostic, cap_unique, chain, thin_to,
};
pub use lakes::{LakeOptions, MAX_LAKE_CELLS, cut_lakes, stroke_count};
pub use slots::{Draft, Slot, SlotOption, reduce};
pub use stats::{ClueStats, clue_stats};
pub use text::{Rule, RuleText, Tip, When, rule_text};
pub use variant::{
    OneWayOrder, OneWayProfile, Options, PostBias, VariantId, anchored_points, draft, post_number,
    show_crossings,
};
