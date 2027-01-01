//! The ladder: the techniques in order, with their ids and difficulties.

use std::fmt;

use zebra_loop_core::Difficulty;

/// A named technique. The variants are in the order of [`LADDER`].
///
/// A *chain* is a path of two or more cells joined by lines; its two *end cells*
/// have one line each. A side is *open* while it is `Unknown`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Technique {
    /// A cell with two lines: its open sides are crosses.
    FullCell,
    /// A cell with only two sides that are not crosses: both are lines.
    TwoOpenSides,
    /// A side between the two end cells of a chain that does not hold every open
    /// cell: a cross.
    NoEarlyLoop,
    /// A grid line with a count that has all its lines: its open sides are
    /// crosses. One that needs all its open sides: they are lines.
    LineCount,
    /// The same for the sides between the cells of a row or column. How many of
    /// them are lines follows from the crossings of the two boundaries of the
    /// row, where both are known: every cell has two lines, a line inside the
    /// row is counted for two cells, a line across a boundary for one.
    RowCount,
    /// A cell without lines and with three open sides, two of which lead to the
    /// two end cells of a chain that misses another open cell besides this one:
    /// taking both would close a loop early, so the third side is a line.
    WaysThrough,
    /// Two sides that are the only way between two parts of the board: both are
    /// lines.
    TwoWaysIn,
    /// The rule of `line-count` for the dark and for the light cells along one
    /// side of a counted grid line. How often the loop crosses the line at a dark
    /// cell follows from the count and from the numbers of dark and light cells
    /// between the line and the frame, because every line joins a dark cell and
    /// a light one.
    LineColours,
    /// The colours along the outline of any rectangle of cells, or of a part of
    /// the board that two or three sides join to the rest. How many more lines
    /// leave the area at its dark cells than at its light ones follows from the
    /// numbers of its dark and light cells, and at least two leave it in all. The
    /// open sides at the cells of one colour are lines, or crosses, if the marks
    /// leave no other way.
    AreaColours,
    /// A mark on an open side from which the easy techniques come to a conflict
    /// within [`MAX_ROUNDS`](super::MAX_ROUNDS) rounds: the side has the other
    /// mark. In a round they are applied all at once to everything that was on the
    /// board before it. A conflict is a cell with more than two lines, or with
    /// fewer than two sides that are not crosses, a count that is exceeded or out
    /// of reach, or a loop that misses an open cell.
    WhatIf,
    /// The same for a mark that takes more rounds than that, and
    /// [`MAX_DEEP_ROUNDS`](super::MAX_DEEP_ROUNDS) at most.
    DeepWhatIf,
}

/// One entry of [`LADDER`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rung {
    /// The technique.
    pub technique: Technique,
    /// Its name in texts and in the serde forms.
    pub id: &'static str,
    /// The difficulty of a puzzle that needs it.
    pub difficulty: Difficulty,
}

/// Every technique, from the first one to try to the last one. The difficulty
/// never falls along the ladder.
///
/// The two that suppose a mark, `what-if` and `deep-what-if`, are of the difficulty
/// `Master`. So up to `Expert` every step of a puzzle follows from the board as it is,
/// and a puzzle that takes a supposition is a master puzzle, however short it is.
pub const LADDER: [Rung; 11] = [
    rung(Technique::FullCell, "full-cell", Difficulty::Easy),
    rung(Technique::TwoOpenSides, "two-open-sides", Difficulty::Easy),
    rung(Technique::NoEarlyLoop, "no-early-loop", Difficulty::Easy),
    rung(Technique::LineCount, "line-count", Difficulty::Easy),
    rung(Technique::RowCount, "row-count", Difficulty::Medium),
    rung(Technique::WaysThrough, "ways-through", Difficulty::Medium),
    rung(Technique::TwoWaysIn, "two-ways-in", Difficulty::Medium),
    rung(Technique::LineColours, "line-colours", Difficulty::Hard),
    rung(Technique::AreaColours, "area-colours", Difficulty::Expert),
    rung(Technique::WhatIf, "what-if", Difficulty::Master),
    rung(Technique::DeepWhatIf, "deep-what-if", Difficulty::Master),
];

const fn rung(technique: Technique, id: &'static str, difficulty: Difficulty) -> Rung {
    Rung {
        technique,
        id,
        difficulty,
    }
}

/// The techniques that a solver has at hand. It has all of them, unless the feature
/// `analysis-hooks` takes some away.
#[derive(Clone, Copy)]
pub(super) struct Toolbox(u16);

impl Toolbox {
    pub(super) const ALL: Toolbox = Toolbox((1 << LADDER.len()) - 1);

    #[cfg(feature = "analysis-hooks")]
    pub(super) fn without(disabled: &[Technique]) -> Toolbox {
        let taken = |tools, technique: &Technique| tools & !(1 << technique.position());
        Toolbox(disabled.iter().fold(Toolbox::ALL.0, taken))
    }

    pub(super) fn has(self, technique: Technique) -> bool {
        self.0 & (1 << technique.position()) != 0
    }
}

impl Technique {
    /// The position in [`LADDER`], from 0.
    pub fn position(self) -> usize {
        self as usize
    }

    /// The name of the technique, as in [`LADDER`].
    pub fn id(self) -> &'static str {
        LADDER[self.position()].id
    }

    /// The difficulty of a puzzle that needs the technique, as in [`LADDER`].
    pub fn difficulty(self) -> Difficulty {
        LADDER[self.position()].difficulty
    }
}

impl fmt::Display for Technique {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(self.id())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_table_is_in_the_order_of_the_variants() {
        for (position, rung) in LADDER.iter().enumerate() {
            assert_eq!(rung.technique.position(), position);
            assert_eq!(rung.technique.id(), rung.id);
            assert_eq!(rung.technique.difficulty(), rung.difficulty);
            assert_eq!(rung.technique.to_string(), rung.id);
        }
        assert!(
            LADDER
                .windows(2)
                .all(|w| w[0].difficulty <= w[1].difficulty)
        );
    }

    #[test]
    fn every_difficulty_has_a_technique() {
        for difficulty in Difficulty::ALL {
            assert!(LADDER.iter().any(|rung| rung.difficulty == difficulty));
        }
    }
}
