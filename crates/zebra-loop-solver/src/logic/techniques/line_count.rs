//! `line-count`: a count that is reached, or that needs every open side.

use super::{Found, open_sides};
use crate::engine::{Counter, State};
use crate::logic::ladder::Technique;
use crate::logic::step::{Case, Reason, Step};

/// Places: the grid lines with a count, in the order of `Grid::lines`.
pub(super) fn steps(state: &State) -> impl Iterator<Item = Found> + '_ {
    state.counters().map(|counter| at(state, &counter))
}

/// More lines than the count, or too few sides left to reach it, are a
/// contradiction.
fn at(state: &State, counter: &Counter<'_>) -> Found {
    let (count, drawn, open) = (counter.count, counter.lines, counter.unknown);
    let case = Case::of(count as isize, drawn, open)?;
    Ok(case.map(|case| Step {
        technique: Technique::LineCount,
        marks: open_sides(state, counter.sides.iter().copied(), case.mark()),
        reason: Reason::LineCount {
            line: counter.line,
            count,
            drawn,
            open,
            case,
        },
    }))
}
