//! The techniques, one module each (the two kinds of what-if have one in common),
//! and what they share.
//!
//! A technique goes through its *places* in canonical order. At a place it has a
//! step, or none, or it finds that no solution agrees with the marks.
//! [`steps_of`] gives that sequence. It is lazy, so that taking the first step
//! costs no more than the way to it; only `area-colours` has to look at all of its
//! places before it knows which one is the first.
//!
//! [`apply`] is the same deduction in bulk, for the closures of
//! [`solvable`](super::solvable): it sets the marks of all places and builds no
//! step.

mod area_colours;
mod full_cell;
mod line_colours;
mod line_count;
mod no_early_loop;
mod row_count;
mod two_open_sides;
mod two_ways_in;
mod ways_through;
mod what_if;

pub use what_if::{MAX_DEEP_ROUNDS, MAX_ROUNDS};

use zebra_loop_core::{CellId, Mark, SideId};

use super::ladder::{Technique, Toolbox};
use super::step::{Case, Step};
use crate::engine::{Contradiction, State};

/// What a technique finds at one place.
type Found = Result<Option<Step>, Contradiction>;

/// What `technique` finds at its places on the board of `state`, in canonical
/// order.
///
/// The what-ifs depend on `toolbox`: their rounds take its easy techniques, and
/// `deep-what-if` does what it leaves to `what-if` otherwise if that one is missing.
pub(super) fn steps_of(
    technique: Technique,
    state: &State,
    toolbox: Toolbox,
) -> Box<dyn Iterator<Item = Found> + '_> {
    match technique {
        Technique::FullCell => Box::new(full_cell::steps(state)),
        Technique::TwoOpenSides => Box::new(two_open_sides::steps(state)),
        Technique::NoEarlyLoop => Box::new(no_early_loop::steps(state)),
        Technique::LineCount => Box::new(line_count::steps(state)),
        Technique::RowCount => Box::new(row_count::steps(state)),
        Technique::WaysThrough => Box::new(ways_through::steps(state)),
        Technique::TwoWaysIn => Box::new(two_ways_in::steps(state)),
        Technique::LineColours => Box::new(line_colours::steps(state)),
        Technique::AreaColours => Box::new(area_colours::steps(state)),
        Technique::WhatIf | Technique::DeepWhatIf => {
            Box::new(what_if::steps(state, technique, toolbox))
        }
    }
}

/// Applies `technique` at all of its places and returns whether it set a mark.
/// The techniques that the engine propagates have nothing to do here, see
/// [`bulk`](super::bulk).
pub(super) fn apply(technique: Technique, state: &mut State) -> Result<bool, Contradiction> {
    match technique {
        Technique::FullCell
        | Technique::TwoOpenSides
        | Technique::NoEarlyLoop
        | Technique::LineCount
        | Technique::WaysThrough => Ok(false),
        Technique::RowCount => row_count::apply(state),
        Technique::TwoWaysIn => two_ways_in::apply(state),
        Technique::LineColours => line_colours::apply(state),
        Technique::AreaColours => area_colours::apply(state),
        Technique::WhatIf | Technique::DeepWhatIf => what_if::apply(state, technique),
    }
}

// ----- shared by the techniques that count -----

impl Case {
    /// What it means for some sides, `drawn` of them lines and `open` of them
    /// open, that exactly `need` of them are lines in a solution. `None` if it
    /// decides nothing.
    fn of(need: isize, drawn: usize, open: usize) -> Result<Option<Case>, Contradiction> {
        let missing = need - drawn as isize;
        if missing < 0 || missing > open as isize {
            return Err(Contradiction);
        }
        Ok(if open == 0 {
            None
        } else if missing == 0 {
            Some(Case::Reached)
        } else if missing == open as isize {
            Some(Case::NeedsAll)
        } else {
            None
        })
    }

    /// The mark that the open sides get.
    fn mark(self) -> Mark {
        match self {
            Case::Reached => Mark::Cross,
            Case::NeedsAll => Mark::Line,
        }
    }
}

/// The numbers of `Line` and of `Unknown` sides among `sides`.
fn tally(state: &State, sides: impl Iterator<Item = SideId>) -> (usize, usize) {
    let (mut drawn, mut open) = (0, 0);
    for side in sides {
        match state.mark(side) {
            Mark::Line => drawn += 1,
            Mark::Unknown => open += 1,
            Mark::Cross => {}
        }
    }
    (drawn, open)
}

/// `mark` for each `Unknown` side among `sides`, by ascending side.
fn open_sides(
    state: &State,
    sides: impl Iterator<Item = SideId>,
    mark: Mark,
) -> Vec<(SideId, Mark)> {
    let mut marks: Vec<(SideId, Mark)> = sides
        .filter(|&side| state.mark(side) == Mark::Unknown)
        .map(|side| (side, mark))
        .collect();
    marks.sort_unstable_by_key(|&(side, _)| side);
    marks
}

/// Sets each `Unknown` side among `sides` to `mark`; returns whether there was
/// one.
fn fill(state: &mut State, sides: impl Iterator<Item = SideId>, mark: Mark) -> bool {
    let mut progress = false;
    for side in sides {
        if state.mark(side) == Mark::Unknown {
            state.set(side, mark);
            progress = true;
        }
    }
    progress
}

// ----- shared by the techniques that follow chains -----

/// The cells of the chain between two end cells, from the lower one to the
/// higher one.
fn chain_between(state: &State, a: CellId, b: CellId) -> Vec<CellId> {
    let grid = state.grid();
    let (first, last) = (a.min(b), a.max(b));
    let mut chain = vec![first];
    let (mut previous, mut cell) = (first, first);
    while cell != last {
        let next = grid
            .cell_sides(cell)
            .into_iter()
            .flatten()
            .filter(|&side| state.mark(side) == Mark::Line)
            .map(|side| {
                let (u, v) = grid.side_cells(side);
                if u == cell { v } else { u }
            })
            .find(|&nbr| nbr != previous)
            .expect("the lines of a chain join its end cells");
        (previous, cell) = (cell, next);
        chain.push(cell);
    }
    chain
}

/// Whether `a` and `b` are the two end cells of a chain, and how many cells it
/// has. `None` as well while some cell has more than two lines: chains are not
/// followed then.
fn chain_len(state: &State, a: CellId, b: CellId) -> Option<usize> {
    let (end, len) = state.path_end(a)?;
    (a != b && end == b).then_some(len)
}
