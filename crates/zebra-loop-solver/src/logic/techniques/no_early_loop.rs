//! `no-early-loop`: the loop closes only when every open cell is in it.

use zebra_loop_core::{Mark, SideId};

use super::{Found, chain_between, chain_len};
use crate::engine::{Contradiction, State};
use crate::logic::ladder::Technique;
use crate::logic::step::{Reason, Step};

/// Places: the `Unknown` sides, ascending. A loop that is closed already and
/// misses an open cell is a contradiction, before any place.
pub(super) fn steps(state: &State) -> impl Iterator<Item = Found> + '_ {
    let closed = state.has_early_loop().then_some(Err(Contradiction));
    closed
        .into_iter()
        .chain(state.unknown_sides().map(|side| Ok(at(state, side))))
}

fn at(state: &State, side: SideId) -> Option<Step> {
    // The first cell of a side is the lower one.
    let (a, b) = state.grid().side_cells(side);
    if chain_len(state, a, b)? == state.n_open() {
        return None;
    }
    Some(Step {
        technique: Technique::NoEarlyLoop,
        marks: vec![(side, Mark::Cross)],
        reason: Reason::NoEarlyLoop {
            side,
            ends: [a, b],
            chain: chain_between(state, a, b),
        },
    })
}
