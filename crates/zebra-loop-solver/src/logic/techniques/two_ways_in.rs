//! `two-ways-in`: the loop gets into a part of the board and out of it.

use zebra_loop_core::{Mark, SideId};

use super::{Found, fill, open_sides};
use crate::engine::{Contradiction, State};
use crate::logic::cuts::{Cuts, smaller_part};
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
    let is_open = |side| state.mark(side) == Mark::Unknown;
    let mut pairs = Vec::new();
    for mut bundle in cuts.bundles() {
        while let Some(low) = bundle.next() {
            let highs = bundle.clone();
            pairs.extend(
                highs
                    .filter(|&high| is_open(low) || is_open(high))
                    .map(|high| [low, high]),
            );
        }
    }
    pairs.sort_unstable();
    pairs
}

fn step(state: &State, sides: [SideId; 2]) -> Step {
    Step {
        technique: Technique::TwoWaysIn,
        marks: open_sides(state, sides.into_iter(), Mark::Line),
        reason: Reason::TwoWaysIn {
            sides,
            part: smaller_part(state, &sides),
        },
    }
}
