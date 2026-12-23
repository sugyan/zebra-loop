//! What the logic solver reports: steps with their reasons, and traces.

use zebra_loop_core::{CellId, Difficulty, Grid, Line, Mark, Marks, SideId};

use super::ladder::{LADDER, Technique};

/// One application of one technique at one place.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Step {
    /// The technique.
    pub technique: Technique,
    /// The marks that the step proves, by ascending side: at least one, all of
    /// them `Line` or `Cross`, on sides that were `Unknown`.
    pub marks: Vec<(SideId, Mark)>,
    /// What the step rests on.
    pub reason: Reason,
}

/// What a step rests on: the places and the numbers of the deduction, as they
/// are on the board on which the step is taken. There is one variant per
/// technique, except that `what-if` and `deep-what-if` have [`Reason::WhatIf`] in
/// common: a variant is the shape of a reason, and which technique took the step is
/// said by [`Step::technique`].
///
/// `drawn` and `open` are the numbers of `Line` and of `Unknown` sides among
/// those that a step counts. The cells of a *chain* are in the order in which
/// its lines join them, from the lower of its two end cells to the higher one.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize),
    serde(tag = "kind", rename_all = "kebab-case")
)]
pub enum Reason {
    /// `cell` has its two lines.
    FullCell {
        /// The cell.
        cell: CellId,
    },
    /// All sides of `cell` but two are crosses.
    TwoOpenSides {
        /// The cell.
        cell: CellId,
    },
    /// `side` would close `chain`, which does not hold every open cell.
    NoEarlyLoop {
        /// The side between the two end cells.
        side: SideId,
        /// The end cells of the chain, ascending.
        ends: [CellId; 2],
        /// The cells of the chain.
        chain: Vec<CellId>,
    },
    /// The loop crosses `line` exactly `count` times.
    LineCount {
        /// The grid line.
        line: Line,
        /// Its count.
        count: usize,
        /// Lines across it.
        drawn: usize,
        /// Open sides on it, before the step.
        open: usize,
        /// Which end of the count is met.
        case: Case,
    },
    /// `joins = cells - (before + after) / 2` of the sides between two cells of a
    /// row or column are lines.
    RowCount {
        /// True for a column, false for a row.
        column: bool,
        /// The row from the top, or the column from the left, from 0.
        index: usize,
        /// Its open cells.
        cells: usize,
        /// The crossings of the boundary above the row, or left of the column.
        before: Boundary,
        /// The crossings of the boundary below the row, or right of the column.
        after: Boundary,
        /// How many of the sides between two of its cells are lines.
        joins: usize,
        /// How many of them are drawn.
        drawn: usize,
        /// How many of them are open, before the step.
        open: usize,
        /// Which end of the number is met.
        case: Case,
    },
    /// The other two open sides of `cell` lead to the two ends of `chain`, and
    /// the loop would close early if it took both.
    WaysThrough {
        /// The cell without a line.
        cell: CellId,
        /// Its third open side, which becomes a line.
        side: SideId,
        /// The end cells of the chain, ascending. Both are neighbours of `cell`.
        ends: [CellId; 2],
        /// The cells of the chain.
        chain: Vec<CellId>,
    },
    /// The loop gets into `part` and out of it by `sides` only.
    TwoWaysIn {
        /// The two sides, ascending. One of them may be a line already.
        sides: [SideId; 2],
        /// The cells of the smaller one of the two parts that the sides join,
        /// ascending. Of two parts of one size it is the one that holds the
        /// first cell of the lower side, the cell above it or to its left.
        part: Vec<CellId>,
    },
    /// The loop crosses `line` exactly `need` times at a cell of one colour in
    /// one half of the board: `count / 2` times, and once more for every cell
    /// that the half has more of this colour than of the other.
    LineColours {
        /// The grid line.
        line: Line,
        /// Its count.
        count: usize,
        /// The half whose cells are counted: the one with fewer open cells, and
        /// `Before` if both have as many.
        half: Half,
        /// The dark open cells of the half.
        dark: usize,
        /// The light open cells of the half.
        light: usize,
        /// The colour that the numbers below are about.
        colour: Colour,
        /// The crossings of the line at cells of the half of this colour.
        need: usize,
        /// How many of them are drawn.
        drawn: usize,
        /// Open sides on the line at cells of the half of this colour, before
        /// the step.
        open: usize,
        /// Which end of the number is met.
        case: Case,
    },
    /// The lines that leave `area` at its dark cells are `2 * (dark - light)` more
    /// than those that leave it at its light cells, and two at least leave it in
    /// all. The marks on its outline leave one pair of numbers for that.
    AreaColours {
        /// The area.
        area: Area,
        /// Its dark open cells.
        dark: usize,
        /// Its light open cells.
        light: usize,
        /// The sides on its outline at its dark cells.
        at_dark: Crossings,
        /// The sides on its outline at its light cells.
        at_light: Crossings,
    },
    /// With the mark `assumed` on `side` the easy techniques come to a conflict, so
    /// `side` has the other mark.
    WhatIf {
        /// The side.
        side: SideId,
        /// The mark that is refuted.
        assumed: Mark,
        /// What follows from it, round by round, by ascending side. In each round the
        /// easy techniques derive all that they can from the marks of the rounds
        /// before it, but only the marks that the conflict rests on, directly or
        /// through marks of later rounds, are listed. They are enough: each of them
        /// is a step of its technique on a board without the marks that are left
        /// out.
        ///
        /// The conflict shows after the last round and not before. There are no
        /// rounds if the assumed mark is in conflict by itself. A `what-if` has
        /// [`MAX_ROUNDS`](super::MAX_ROUNDS) at most, a `deep-what-if` has more than
        /// that and [`MAX_DEEP_ROUNDS`](super::MAX_DEEP_ROUNDS) at most. No round is
        /// empty: its marks rest on the round before it, or they would have been made
        /// earlier.
        rounds: Vec<Vec<Consequence>>,
        /// What is wrong after the last round. Its numbers are those of the board with
        /// the assumed mark and the marks of `rounds`, and no others: who puts these
        /// marks on the board counts the same.
        conflict: Conflict,
    },
}

/// A mark that follows from an assumption, see [`Reason::WhatIf`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Consequence {
    /// The side.
    pub side: SideId,
    /// Its mark.
    pub mark: Mark,
    /// The easy technique that derives it; the first one on the ladder if there
    /// are several.
    pub technique: Technique,
}

/// Why no solution agrees with some marks. If there are several reasons after all that
/// follows from an assumption, a [`Reason::WhatIf`] has the first one in the order of
/// these variants, at the lowest cell or at the first grid line in the order of
/// [`Grid::lines`](zebra_loop_core::Grid::lines).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize),
    serde(tag = "kind", rename_all = "kebab-case")
)]
pub enum Conflict {
    /// A cell has more than two lines.
    TooManyLines {
        /// The cell.
        cell: CellId,
        /// Its lines.
        lines: usize,
    },
    /// The loop cannot pass through a cell: fewer than two of its sides are not
    /// crosses.
    TooFewSides {
        /// The cell.
        cell: CellId,
        /// Its sides that are lines or open.
        left: usize,
    },
    /// The loop crosses a grid line more often than its count says.
    CountExceeded {
        /// The grid line.
        line: Line,
        /// Its count.
        count: usize,
        /// Lines across it.
        drawn: usize,
    },
    /// A grid line has too few sides left to reach its count.
    CountOutOfReach {
        /// The grid line.
        line: Line,
        /// Its count.
        count: usize,
        /// Lines across it.
        drawn: usize,
        /// Open sides on it.
        open: usize,
    },
    /// The lines close a loop that misses an open cell.
    EarlyLoop {
        /// The cells of the loop in the order in which it passes through them,
        /// from the lowest one on and on to the lower one of its two neighbours.
        cells: Vec<CellId>,
    },
}

/// A part of the board.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize),
    serde(rename_all = "kebab-case")
)]
pub enum Area {
    /// All cells from the row `top` to the row `bottom` and from the column `left`
    /// to the column `right`, counted from 0. Some of them may be black.
    Rectangle {
        /// The first row.
        top: usize,
        /// The first column.
        left: usize,
        /// The last row.
        bottom: usize,
        /// The last column.
        right: usize,
    },
    /// These open cells, ascending: a part of the board that two or three sides
    /// join to the rest, the smaller one of the two parts. If they are of one size
    /// it is the one that holds the first cell of the lowest of those sides.
    Cells(Vec<CellId>),
}

impl Area {
    /// Whether `cell` belongs to the area.
    pub fn contains(&self, grid: Grid, cell: CellId) -> bool {
        match self {
            Area::Rectangle {
                top,
                left,
                bottom,
                right,
            } => {
                let (r, c) = grid.cell_rc(cell);
                (*top..=*bottom).contains(&r) && (*left..=*right).contains(&c)
            }
            Area::Cells(cells) => cells.binary_search(&cell).is_ok(),
        }
    }
}

/// The sides on the outline of an area at its cells of one colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Crossings {
    /// How many of them are lines in the end.
    pub need: usize,
    /// How many of them are drawn.
    pub drawn: usize,
    /// How many of them are open, before the step.
    pub open: usize,
    /// Which end of the number is met. `None` if no side is open, or if some of
    /// the open sides are lines and some are not.
    pub case: Option<Case>,
}

/// The two ways in which a number of lines among some sides decides the open
/// ones.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize),
    serde(rename_all = "kebab-case")
)]
pub enum Case {
    /// All the lines are drawn: the open sides are crosses.
    Reached,
    /// It takes every open side to get there: the open sides are lines.
    NeedsAll,
}

/// The grid line or the frame along one side of a row or column.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Boundary {
    /// The frame, which the loop never crosses.
    Frame,
    /// A grid line that the loop crosses so many times: its count, or, without a
    /// count, the number of its lines once none of its sides is open.
    Crossed(usize),
}

impl Boundary {
    /// How many times the loop crosses the boundary.
    pub fn crossings(self) -> usize {
        match self {
            Boundary::Frame => 0,
            Boundary::Crossed(times) => times,
        }
    }
}

/// One of the two halves into which a grid line cuts the board. They need not be
/// of one size.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize),
    serde(rename_all = "kebab-case")
)]
pub enum Half {
    /// Above a horizontal grid line, or left of a vertical one.
    Before,
    /// Below a horizontal grid line, or right of a vertical one.
    After,
}

/// The colour of a cell on the checkerboard, see
/// [`Grid::is_dark`](zebra_loop_core::Grid::is_dark).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize),
    serde(rename_all = "kebab-case")
)]
pub enum Colour {
    /// Row plus column is even.
    Dark,
    /// Row plus column is odd.
    Light,
}

/// How a trace ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize),
    serde(rename_all = "kebab-case")
)]
pub enum Outcome {
    /// The lines are the solution, and the only one that agrees with the marks
    /// the trace started from.
    Solved,
    /// No technique has a step.
    Stuck,
    /// No solution agrees with the marks the trace started from.
    Contradiction,
}

/// How often a technique was used in a trace.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct TechniqueCount {
    /// The technique.
    pub technique: Technique,
    /// The number of its steps.
    pub steps: usize,
}

/// The way of the logic solver through a puzzle, see [`trace`](super::trace).
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Trace {
    /// The steps in the order in which they were taken.
    pub steps: Vec<Step>,
    /// How the trace ended.
    pub outcome: Outcome,
    /// Whether `outcome` is [`Outcome::Solved`].
    pub solved: bool,
    /// The difficulty of the highest technique among the steps, or `None` if the
    /// puzzle was not solved. A board that was solved from the start is `Easy`.
    pub difficulty: Option<Difficulty>,
    /// One entry per technique, in the order of [`LADDER`].
    pub counts: Vec<TechniqueCount>,
    /// The marks at the end, without the givens.
    pub marks: Marks,
}

impl Trace {
    pub(super) fn new(steps: Vec<Step>, outcome: Outcome, marks: Marks) -> Trace {
        let mut counts = LADDER.map(|rung| TechniqueCount {
            technique: rung.technique,
            steps: 0,
        });
        let mut highest = Difficulty::Easy;
        for step in &steps {
            counts[step.technique.position()].steps += 1;
            highest = highest.max(step.technique.difficulty());
        }
        let solved = outcome == Outcome::Solved;
        Trace {
            steps,
            outcome,
            solved,
            difficulty: solved.then_some(highest),
            counts: counts.to_vec(),
            marks,
        }
    }

    /// The number of steps of one technique.
    pub fn steps_of(&self, technique: Technique) -> usize {
        self.counts[technique.position()].steps
    }
}
