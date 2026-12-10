//! Named solving techniques and step traces.
//!
//! The crate rates puzzles of the lab by the techniques a person needs to
//! solve them. Its base is the [ladder](LADDER): a fixed order of named
//! techniques, cheapest first, with their tiers and their display strings. A
//! [`Cap`] is the set of techniques a solver may use: a ladder position, or
//! one of the presets [`EASY`], [`MEDIUM`], [`HARD`] and [`EXPERT`].

mod ladder;

pub use ladder::{
    Cap, EASY, EXPERT, Entry, HARD, LADDER, MEDIUM, PRESETS, Preset, Technique, Text, Tier,
};
