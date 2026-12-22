//! `two-ways-in`: the loop gets into a part of the board and out of it.

use zebra_loop_core::{Mark, SideId};

use super::{Found, fill, open_sides};
use crate::engine::{Contradiction, State};
use crate::logic::cuts::{Cuts, Splitter};
use crate::logic::ladder::Technique;
use crate::logic::step::{Reason, Step};

/// Places: the pairs of sides that cut the board in two, by the lower side, then
/// the higher one. A board in several parts, or one that a single side holds
/// together, is a contradiction, before any place.
pub(super) fn steps(state: &State) -> impl Iterator<Item = Found> + '_ {
    let (broken, pairs) = match Cuts::of(state) {
        Ok(cuts) => (None, open_pairs(state, &cuts)),
        Err(contradiction) => (Some(Err(contradiction)), Vec::new()),
    };
    let steps = pairs.into_iter().map(|sides| Ok(Some(step(state, sides))));
    broken.into_iter().chain(steps)
}

/// Makes every side of such a pair a line.
pub(super) fn apply(state: &mut State) -> Result<bool, Contradiction> {
    let cuts = Cuts::of(state)?;
    let mut progress = false;
    for bundle in cuts.bundles() {
        progress |= fill(state, bundle, Mark::Line);
    }
    Ok(progress)
}

/// The pairs with an `Unknown` side, in the order of the places.
fn open_pairs(state: &State, cuts: &Cuts) -> Vec<[SideId; 2]> {
    let is_open = |side: &SideId| state.mark(*side) == Mark::Unknown;
    let mut pairs: Vec<[SideId; 2]> = cuts
        .pairs()
        .filter(|pair| pair.iter().any(is_open))
        .collect();
    pairs.sort_unstable();
    pairs
}

fn step(state: &State, sides: [SideId; 2]) -> Step {
    let mut splitter = Splitter::new(state.grid());
    Step {
        technique: Technique::TwoWaysIn,
        marks: open_sides(state, sides.into_iter(), Mark::Line),
        reason: Reason::TwoWaysIn {
            sides,
            part: splitter.smaller_part(state, &sides).sorted(),
        },
    }
}
