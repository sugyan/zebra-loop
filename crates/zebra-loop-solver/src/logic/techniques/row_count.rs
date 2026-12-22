//! `row-count`: the lines between the cells of a row or column.
//!
//! Every open cell of the row has two lines. Added up over the row, a line
//! between two of its cells is counted twice and a line across one of its two
//! boundaries once. So where the crossings of both boundaries are known, as `a`
//! and `b`, the lines inside the row number `cells - (a + b) / 2`.

use zebra_loop_core::{Grid, Line, SideId};

use super::{Found, fill, open_sides, tally};
use crate::engine::{Contradiction, State};
use crate::logic::ladder::Technique;
use crate::logic::step::{Boundary, Case, Reason, Step};

/// Places: the rows from the top, then the columns from the left.
pub(super) fn steps(state: &State) -> impl Iterator<Item = Found> + '_ {
    let grid = state.grid();
    places(grid).map(move |(column, index)| {
        let found = read(state, column, index)?;
        Ok(found.map(|(case, reason)| Step {
            technique: Technique::RowCount,
            marks: open_sides(state, inner_sides(grid, column, index), case.mark()),
            reason,
        }))
    })
}

/// Marks every row and column that has something to mark.
pub(super) fn apply(state: &mut State) -> Result<bool, Contradiction> {
    let grid = state.grid();
    let mut progress = false;
    for (column, index) in places(grid) {
        if let Some((case, _)) = read(state, column, index)? {
            progress |= fill(state, inner_sides(grid, column, index), case.mark());
        }
    }
    Ok(progress)
}

/// `(column, index)` of every place.
fn places(grid: Grid) -> impl Iterator<Item = (bool, usize)> {
    [false, true]
        .into_iter()
        .flat_map(move |column| (0..grid.n()).map(move |index| (column, index)))
}

/// `None` if a boundary is not known or nothing follows. An odd number of
/// crossings of the two boundaries is a contradiction, and so is a number of
/// lines that the row has already exceeded or cannot reach any more.
fn read(
    state: &State,
    column: bool,
    index: usize,
) -> Result<Option<(Case, Reason)>, Contradiction> {
    let grid = state.grid();
    let (Some(before), Some(after)) = (
        boundary(state, column, index),
        boundary(state, column, index + 1),
    ) else {
        return Ok(None);
    };
    let crossings = before.crossings() + after.crossings();
    if crossings % 2 != 0 {
        return Err(Contradiction);
    }
    let cells = (0..grid.n())
        .map(|k| {
            if column {
                grid.cell(k, index)
            } else {
                grid.cell(index, k)
            }
        })
        .filter(|&cell| state.puzzle().is_open(cell))
        .count();
    let joins = cells as isize - (crossings / 2) as isize;
    let (drawn, open) = tally(state, inner_sides(grid, column, index));
    let case = Case::of(joins, drawn, open)?;
    Ok(case.map(|case| {
        let reason = Reason::RowCount {
            column,
            index,
            cells,
            before,
            after,
            // Not below `drawn`, or `Case::of` had refused it.
            joins: joins as usize,
            drawn,
            open,
            case,
        };
        (case, reason)
    }))
}

/// The boundary between the rows (or columns) `index - 1` and `index`, if it is
/// known how many times the loop crosses it.
fn boundary(state: &State, column: bool, index: usize) -> Option<Boundary> {
    let grid = state.grid();
    if index == 0 || index == grid.n() {
        return Some(Boundary::Frame);
    }
    let line = Line {
        vertical: column,
        index,
    };
    if let Some(count) = state.puzzle().count(line) {
        return Some(Boundary::Crossed(usize::from(count)));
    }
    let (drawn, open) = tally(state, grid.line_sides(line));
    (open == 0).then_some(Boundary::Crossed(drawn))
}

/// The sides between two cells of a row or column.
fn inner_sides(grid: Grid, column: bool, index: usize) -> impl Iterator<Item = SideId> {
    (0..grid.n() - 1).map(move |k| {
        if column {
            grid.h_side(k, index)
        } else {
            grid.v_side(index, k)
        }
    })
}
