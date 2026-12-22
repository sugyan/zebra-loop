//! `ways-through`: a cell that would close a loop early with two of its three
//! open sides takes the third.
//!
//! Where the techniques above it on the ladder have no step, this is all that
//! the engine rule [`Rules::JUNCTION`](crate::engine::Rules::JUNCTION) adds to
//! them.

use zebra_loop_core::{CellId, Dir, Mark};

use super::{Found, chain_between, chain_len};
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

/// A cell whose only two open sides would close a loop early is a contradiction.
fn at(state: &State, cell: CellId) -> Found {
    let unknown = state.cell_unknown(cell);
    if state.cell_lines(cell) > 0 || !(2..=3).contains(&unknown) {
        return Ok(None);
    }
    let grid = state.grid();
    // The cells that the open sides lead to.
    let ways: Vec<CellId> = Dir::ALL
        .into_iter()
        .filter_map(|d| Some((grid.cell_side(cell, d)?, grid.neighbor(cell, d)?)))
        .filter(|&(side, _)| state.mark(side) == Mark::Unknown)
        .map(|(_, nbr)| nbr)
        .collect();
    let closes_early = |a, b| chain_len(state, a, b).is_some_and(|len| len + 1 < state.n_open());
    for (i, &a) in ways.iter().enumerate() {
        for (j, &b) in ways.iter().enumerate().skip(i + 1) {
            if !closes_early(a, b) {
                continue;
            }
            // The positions of three ways add up to 3.
            let Some(&third) = ways.get(3 - i - j) else {
                return Err(Contradiction);
            };
            let side = grid
                .side_between(cell, third)
                .expect("the ways lead to neighbours");
            return Ok(Some(Step {
                technique: Technique::WaysThrough,
                marks: vec![(side, Mark::Line)],
                reason: Reason::WaysThrough {
                    cell,
                    side,
                    ends: [a.min(b), a.max(b)],
                    chain: chain_between(state, a, b),
                },
            }));
        }
    }
    Ok(None)
}
