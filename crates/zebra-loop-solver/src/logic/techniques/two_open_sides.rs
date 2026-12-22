//! `two-open-sides`: a cell that the loop can leave in two directions only is
//! left in both.

use zebra_loop_core::{CellId, Mark};

use super::{Found, open_sides};
use crate::engine::{Contradiction, State};
use crate::logic::ladder::Technique;
use crate::logic::step::{Reason, Step};

/// Places: the open cells, ascending.
pub(super) fn steps(state: &State) -> impl Iterator<Item = Found> + '_ {
    let cells = 0..state.grid().n_cells();
    cells
        .filter(|&cell| state.puzzle().is_open(cell))
        .map(|cell| at(state, cell))
}

/// Fewer than two sides that are not crosses are a contradiction.
fn at(state: &State, cell: CellId) -> Found {
    let unknown = state.cell_unknown(cell);
    let left = state.cell_lines(cell) + unknown;
    if left < 2 {
        return Err(Contradiction);
    }
    if left > 2 || unknown == 0 {
        return Ok(None);
    }
    let sides = state.grid().cell_sides(cell).into_iter().flatten();
    Ok(Some(Step {
        technique: Technique::TwoOpenSides,
        marks: open_sides(state, sides, Mark::Line),
        reason: Reason::TwoOpenSides { cell },
    }))
}
