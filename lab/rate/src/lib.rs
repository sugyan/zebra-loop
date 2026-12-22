//! Named solving techniques and step traces.
//!
//! This crate solves a puzzle of the lab the way a person would: step by
//! step, always with the cheapest technique that yields something, from a
//! fixed [ladder](LADDER) of named techniques. It serves three purposes:
//!
//! - [`trace`] and [`next_step`] give the steps, for a hint or for a count of
//!   the steps and the different techniques a puzzle needs;
//! - [`solvable`] answers "do the techniques up to this one solve the
//!   puzzle?" in bulk, for a generator that thins out clues under a cap;
//! - [`rating`] gives the lowest ladder position that solves a puzzle.
//!
//! All of it works for every kind of [`lab_core::Clue`]; the ladder is the
//! same for all the rule variants of the lab.
//!
//! # Model
//!
//! What the solver knows is the mark of every side, [`Mark::Line`] or
//! [`Mark::Cross`], and nothing else. A technique is a function of the puzzle
//! and the marks that returns new marks. Whatever it computes on the way
//! (inside/outside labels of grid points, regions) is computed from the marks
//! and forgotten; label bookkeeping is never a step by itself.
//!
//! Every technique is *sound*: a mark it derives holds in every loop that
//! satisfies the puzzle and agrees with the marks. If there is no such loop
//! a technique may derive anything, and reports a [`Contradiction`] where it
//! notices. Every technique is also *monotone*: with more marks or more
//! clues it derives everything it derived before, or finds it marked
//! already. For "early-loop" and "junction", which follow the paths of the
//! loop, this holds next to "full-cell", as in every ladder position and
//! every preset. Together the two properties make the marks that a set of
//! techniques reaches from the givens independent of the order in which the
//! techniques are applied, so that "the techniques up to X solve the
//! puzzle" is well defined and [`solvable`] can take shortcuts that
//! [`trace`] cannot.
//!
//! # The ladder
//!
//! | # | id | derives |
//! |---|---|---|
//! | 1 | `full-cell` | a cell with two lines: its other sides are crosses |
//! | 2 | `two-exits` | a cell with two sides left that are not crosses: both are lines |
//! | 3 | `early-loop` | a side that would join the two ends of a path that misses a cell: cross |
//! | 4 | `count` | a counting clue with all its lines: crosses; one that needs all its open sides: lines |
//! | 5 | `flow` | marks read off labels that follow from lines along the frame and directed crossings |
//! | 6 | `junction` | the sides in all, or in none, of a cell's viable completions |
//! | 7 | `inside-outside` | marks read off labels that also follow from crosses |
//! | 8 | `corner-audit` | marks read off labels that also follow from the corners of a cell |
//! | 9 | `cell-patterns` | everything that follows from one cell and its four grid points |
//! | 10 | `block-patterns` | the same for a 2×2 block of cells and its nine points |
//! | 11 | `two-ways-in` | the two sides of a 2-edge cut are lines |
//! | 12 | `colour-count` | checkerboard counting on rectangles, bands, lakes and small cuts |
//! | 13 | `wide-patterns` | the window technique on 2×3 and 3×2 blocks |
//! | 14 | `what-if-1` | an assumption that fails at once or after one round |
//! | 15 | `what-if-2` | ... after two rounds |
//! | 16 | `what-if-4` | ... after three or four rounds |
//! | 17 | `what-if-deep` | ... after any number of rounds |
//!
//! The table [`LADDER`] holds the order, the tiers and the display strings in
//! English and Japanese; positions are read from it and nowhere else.
//!
//! **Basic** (1 to 4). The engine rules `CELL` (in its two halves), `LOOP`
//! and `EXACT`, applied to one cell, one side or one clue at a time. A lake
//! is two counting clues: its outline is crossed twice, and of the sides
//! between its `k` cells `k - 1` are lines. A loop that is closed already
//! and misses an open cell is a contradiction for "early-loop", and for
//! "junction" below, as it is for the engine rules `LOOP` and `JUNCTION`.
//!
//! **Flow** (5), only in puzzles with a one-way side or an arrow; in other
//! puzzles the technique yields nothing. The loop is read clockwise, so the
//! inside is on the right of the direction of travel. The bookkeeping gives
//! the two end points of a line different labels (`LABEL_LINE`), the end
//! points of a cross of a full cell equal labels (`LABEL_FULL`), and the end
//! points of a crossed directed side their labels outright (the labelling
//! half of `ONEWAY`); frame points are outside. The marks: a side whose end
//! points have equal labels is a cross, different labels a line (`BANK`),
//! and a one-way side that could only be crossed against its direction is a
//! cross (the crossing half of `ONEWAY`).
//!
//! **Local** (6 to 10). "junction" is the engine rule `JUNCTION`.
//! "inside-outside" adds `LABEL_CROSS` to the bookkeeping (the end points of
//! every cross have equal labels) and "corner-audit" adds `LABEL_DIAG` (two
//! opposite corners of a cell with equal labels make the other two differ);
//! the marks are read off as for "flow". The two pattern techniques
//! enumerate the labellings of the grid points of a window, see below.
//!
//! In a puzzle without directions "corner-audit" has no step once the
//! techniques before it have none: the two corners it relates lie on
//! different sides of a closed chain of decided sides, so the relation
//! joins no two neighbouring points. With directions it can have one,
//! because a line across a directed side labels its end points without a
//! chain to the frame.
//!
//! **Regions** (11 to 13). "two-ways-in" and "colour-count" look at the
//! graph of open cells joined by the sides that are not crosses. In
//! "colour-count" a region `R` of open cells, neither empty nor everything,
//! with `d` more dark than light cells, has `2 d` more crossed boundary sides
//! at dark cells than at light cells; the crossed boundary sides number at
//! least two, and exactly the number of a counting clue that covers the
//! boundary (2 for the outline of a lake, the line counts for a band of rows
//! or columns between counted grid lines). Whenever this forces all unknown
//! boundary sides of one colour, they are marked. The regions: every
//! rectangle of cells, every lake, and one side of every cut of two or three
//! sides. The cuts are read off the planar dual in time linear in the board
//! plus the number of triangles of the dual, only cuts with an unknown side
//! are examined, and the region of a cut is found by a flood from both sides
//! in lockstep, at a cost proportional to the smaller side; the two sides of
//! a cut give the same equations. That supposes a board with as many dark as
//! light open cells: any other board has no loop, and "colour-count" reports
//! it as a contradiction before it looks at a region.
//!
//! [`trace_in`], [`solvable_in`] and [`closure_in`] restrict "colour-count"
//! to fewer regions, for experiments with what a person looks at: the
//! [`Areas`] are all of the above, the bands of full rows or columns, the
//! bands whose bounding grid lines all carry a line count, or all the cells
//! on one side of a grid line with a line count. A cut of two sides stays
//! in every mode; the functions without the suffix look at all the regions.
//! Each restriction makes a technique that is sound and monotone in its own
//! right, so everything said here about one cap holds for a cap in one
//! mode. The last two modes solve the same puzzles: each side of a numbered
//! grid line pins how often the loop crosses it from dark and from light
//! cells, and the equations of a band between two such lines are the
//! difference of those of two sides.
//!
//! **What-if** (14 to 17). Assume one mark on one unknown side and propagate
//! the base rule set `Rules::ALL | Rules::JUNCTION` of the engine in
//! synchronous rounds; a contradiction after `r` rounds proves the opposite
//! mark by a what-if of depth `r`, as [`lab_engine::propagate_rounds`] counts
//! rounds.
//!
//! ## Windows
//!
//! A window is a block of cells with its grid points: one cell and four
//! points, 2×2 cells and nine points, 2×3 or 3×2 cells and twelve points. The
//! technique enumerates every way to call each point inside or outside that
//! is consistent with what is known locally:
//!
//! - the labels and pairwise relations that all the bookkeeping above gives
//!   for the points of the window (this includes the marks of the sides
//!   between two of them, and frame points being outside);
//! - an open cell has exactly two crossed sides and a blocked cell none, a
//!   side being crossed when its end points differ;
//! - every counting clue all of whose sides lie in the window holds;
//! - a crossed directed side has the point on the right of its direction
//!   inside;
//! - no closed loop inside the window, unless it passes through every open
//!   cell of the board.
//!
//! A side that is crossed in every such labelling is a line, one that is
//! crossed in none is a cross.
//!
//! # Steps and canonical order
//!
//! A [`Step`] is one application of one technique at one *place* and carries
//! every mark the technique proves there. [`trace`] always takes the first
//! technique in ladder order that has a step, and of its steps the one at
//! the smallest place:
//!
//! | technique | places, smallest first |
//! |---|---|
//! | `full-cell`, `two-exits`, `junction` | cells in ascending order |
//! | `early-loop` | sides in ascending order |
//! | `count` | counters in clue order, the outline of a lake before its interior |
//! | `flow`, `inside-outside`, `corner-audit` | sides in ascending order |
//! | `cell-patterns`, `block-patterns` | windows by their top-left cell |
//! | `wide-patterns` | windows by their top-left cell, 2×3 before 3×2 |
//! | `two-ways-in` | cuts by their lower side, then their higher side |
//! | `colour-count` | regions by size; then rectangles by top row, left column, bottom row, right column; then lakes in clue order; then cuts by their sides |
//! | what-ifs | by depth, then side, the `Line` assumption first |
//!
//! # Caps and presets
//!
//! A [`Cap`] is the set of techniques a solver may use. A [`Technique`]
//! converts into the cap of everything up to and including its ladder
//! position; the presets [`EASY`], [`MEDIUM`], [`HARD`] and [`EXPERT`] are
//! caps that skip rungs. Their boundaries are provisional.

mod basic;
mod board;
mod closure;
mod labels;
mod ladder;
mod region;
mod solver;
mod step;
mod whatif;
mod window;

pub use lab_engine::{Contradiction, Mark};

pub use closure::{closure, closure_in, rating, solvable, solvable_from, solvable_in};
pub use ladder::{
    Cap, EASY, EXPERT, Entry, HARD, LADDER, MEDIUM, PRESETS, Preset, Technique, Text, Tier,
};
pub use region::Areas;
pub use solver::{all_steps, next_step, trace, trace_from, trace_in};
pub use step::{Deduction, Focus, Outcome, Step, SubKind, TechniqueCount, Trace};
