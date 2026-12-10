//! The what-if techniques: proof by contradiction.
//!
//! A what-if assumes one mark on one `Unknown` side and propagates the base
//! rule set [`BASE`] in synchronous rounds. If the state is contradictory
//! after `d` rounds, and not before, the assumption is refuted at depth `d`
//! and the opposite mark is proved. Depth 0 means that the assumption is
//! contradictory as it stands or by label bookkeeping alone.
//!
//! The four techniques differ in the depth they look at: "what-if-1" refutes
//! at depth 0 or 1, "what-if-2" at depth up to 2, "what-if-4" up to 4 and
//! "what-if-deep" at any depth. Each of them alone finds everything a
//! shallower one finds; on the ladder the shallower one comes first, so that
//! a step of "what-if-2" has depth 2 and one of "what-if-4" depth 3 or 4.

use lab_core::SideId;
use lab_engine::{Contradiction, Mark, Outcome, State, Sweep, propagate_rounds};

use crate::labels::BASE;
use crate::ladder::{Cap, Technique};
use crate::step::{Deduction, Focus, Step};

/// A refuted assumption.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct WhatIf {
    pub side: SideId,
    /// The refuted mark; the opposite one is proved.
    pub assumed: Mark,
    /// The number of rounds after which the assumption was contradictory.
    pub depth: u32,
}

impl WhatIf {
    /// The step that proves the opposite mark.
    pub fn step(self, technique: Technique) -> Step {
        Step {
            technique,
            kind: None,
            marks: vec![Deduction {
                side: self.side,
                mark: self.assumed.opposite(),
            }],
            focus: Focus {
                sides: vec![self.side],
                ..Focus::default()
            },
            depth: Some(self.depth),
        }
    }
}

/// Assumes `assumed` on `side`, propagates for at most `limit` rounds and
/// takes everything back.
pub(crate) fn attempt(state: &mut State, side: SideId, assumed: Mark, limit: u32) -> Sweep {
    let checkpoint = state.checkpoint();
    state.set(side, assumed);
    let sweep = propagate_rounds(state, BASE, limit);
    state.rollback(checkpoint);
    sweep
}

/// The what-if of the smallest depth up to `cap`; ties go to the lowest side,
/// then to the `Line` assumption. The state itself must not be contradictory.
pub(crate) fn shallowest(state: &mut State, cap: u32) -> Option<WhatIf> {
    let n_sides = state.grid().n_sides();
    // Shallow what-ifs are the common case and cheap to test. The sides are
    // first tried with a bound of one round, and the bound is doubled only
    // while nothing works and some attempt was cut short.
    let mut bound = cap.min(1);
    loop {
        let mut best: Option<WhatIf> = None;
        // Only a what-if that beats the best one so far is of interest.
        let mut limit = bound;
        let mut cut_short = false;
        'sides: for side in 0..n_sides {
            if state.mark(side) != Mark::Unknown {
                continue;
            }
            for assumed in [Mark::Line, Mark::Cross] {
                let sweep = attempt(state, side, assumed, limit);
                match sweep.outcome {
                    Outcome::Contradiction => {
                        let depth = sweep.rounds;
                        best = Some(WhatIf {
                            side,
                            assumed,
                            depth,
                        });
                        if depth == 0 {
                            break 'sides;
                        }
                        limit = depth - 1;
                    }
                    Outcome::Limit => cut_short = true,
                    Outcome::Fixpoint => {}
                }
            }
        }
        if best.is_some() || !cut_short || bound == cap {
            return best;
        }
        bound = bound.saturating_mul(2).min(cap);
    }
}

/// Every what-if of depth up to `cap`, by depth, then side, then with the
/// `Line` assumption first. A side both of whose marks are refuted makes the
/// state contradictory.
pub(crate) fn every(state: &mut State, cap: u32) -> Result<Vec<WhatIf>, Contradiction> {
    let mut found = Vec::new();
    for side in 0..state.grid().n_sides() {
        if state.mark(side) != Mark::Unknown {
            continue;
        }
        let mut refuted = 0;
        for assumed in [Mark::Line, Mark::Cross] {
            let sweep = attempt(state, side, assumed, cap);
            if sweep.outcome == Outcome::Contradiction {
                refuted += 1;
                found.push(WhatIf {
                    side,
                    assumed,
                    depth: sweep.rounds,
                });
            }
        }
        if refuted == 2 {
            return Err(Contradiction);
        }
    }
    found.sort_by_key(|what_if| (what_if.depth, what_if.side, what_if.assumed == Mark::Cross));
    Ok(found)
}

/// The what-if technique of `cap` that is lowest on the ladder among those
/// that look as deep as `depth`.
pub(crate) fn technique_for(cap: Cap, depth: u32) -> Option<Technique> {
    cap.techniques().find(|technique| {
        technique
            .what_if_depth()
            .is_some_and(|bound| bound >= depth)
    })
}
