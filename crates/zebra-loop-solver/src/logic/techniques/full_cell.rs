//! `full-cell`: a cell with two lines has no other.

use zebra_loop_core::{CellId, Mark};

use super::{Found, open_sides};
use crate::engine::{Contradiction, State};
use crate::logic::ladder::Technique;
use crate::logic::step::{Reason, Step};

/// Places: the cells, ascending.
pub(super) fn steps(state: &State) -> impl Iterator<Item = Found> + '_ {
    (0..state.grid().n_cells()).map(|cell| at(state, cell))
}

/// A cell with more than two lines is a contradiction. Black cells have none.
fn at(state: &State, cell: CellId) -> Found {
    let lines = state.cell_lines(cell);
    if lines > 2 {
        return Err(Contradiction);
    }
    if lines < 2 || state.cell_unknown(cell) == 0 {
        return Ok(None);
    }
    let sides = state.grid().cell_sides(cell).into_iter().flatten();
    Ok(Some(Step {
        technique: Technique::FullCell,
        marks: open_sides(state, sides, Mark::Cross),
        reason: Reason::FullCell { cell },
    }))
}
