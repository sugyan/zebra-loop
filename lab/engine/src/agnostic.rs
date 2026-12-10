//! Technique-agnostic difficulty tiers.
//!
//! The scale asks a single question of a puzzle: with a given set of
//! propagation rules (the *base*), how deep do refutations have to look?
//!
//! # What-ifs
//!
//! Start from the fixpoint of the base rules. A **what-if** takes one `Unknown`
//! side, assumes it is `Line` (or `Cross`), and propagates the base rules in
//! rounds as defined in [`crate::propagate_rounds`]. If the state is
//! contradictory after `d` rounds, and not before, the what-if *works* and has
//! **depth** `d`: the assumption is refuted and the opposite mark is proved.
//! Only side marks count rounds; label bookkeeping is closed for free after
//! the assumption and after every round. Depth 0 therefore means that the
//! assumption is contradictory as it stands or by label bookkeeping alone.
//!
//! # Steps and tiers
//!
//! [`trace`] repeats one **step** until every side is decided or it is stuck:
//! among all `Unknown` sides and both assumptions, take a what-if of the
//! smallest depth (ties: the lowest side, then the `Line` assumption), set the
//! proved mark, and propagate the base rules to a fixpoint again.
//!
//! The tier of a puzzle is given by the deepest what-if of its trace:
//!
//! | Tier | Meaning |
//! |---|---|
//! | `P` | the base rules alone decide every side (no step) |
//! | `D1` | every step has depth 0 or 1 |
//! | `D2` | ... at most 2 |
//! | `D4` | ... at most 4 |
//! | `DINF` | some step needs more than 4 rounds |
//! | `XX` | stuck: some side stays `Unknown` whatever single what-if is tried |
//!
//! For a base that contains `CELL`, a what-if that works in some state works
//! at the same or a smaller depth once more sides are known. The deepest step
//! of the trace is then the smallest `max_depth` with which the puzzle can be
//! solved at all, in whatever order the what-ifs are tried, and
//! [`solvable_within`] agrees with [`trace`]. (Without `CELL` a cell can take a
//! third `Line` unnoticed, and the rules that follow paths then stand back.)
//!
//! # `max_depth`
//!
//! Both entry points take the same bound: `None` allows no what-if at all,
//! `Some(d)` allows what-ifs of depth up to `d`, and `Some(UNBOUNDED)` allows
//! every what-if. A puzzle that is not solved under the bound is reported as
//! `XX`, so only an unbounded trace tells `DINF` from "stuck for good".

use std::cell::RefCell;
use std::fmt;

use lab_core::{Puzzle, SideId};

use crate::propagate::{Outcome, propagate, propagate_rounds};
use crate::rules::Rules;
use crate::state::{Mark, State};

/// As a `max_depth`: what-ifs may run for any number of rounds.
pub const UNBOUNDED: u8 = u8::MAX;

/// The technique-agnostic difficulty of a puzzle; see the [module
/// documentation](self). The order is from easiest to hardest.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Tier {
    /// Propagation alone.
    P,
    /// What-ifs of depth at most 1.
    D1,
    /// What-ifs of depth at most 2.
    D2,
    /// What-ifs of depth at most 4.
    D4,
    /// What-ifs of any depth.
    DInf,
    /// Not solved by single what-ifs (within the bound that was given).
    XX,
}

impl Tier {
    /// Every tier, easiest first.
    pub const ALL: [Tier; 6] = [Tier::P, Tier::D1, Tier::D2, Tier::D4, Tier::DInf, Tier::XX];

    /// The tier of a solved puzzle whose deepest step has the given depth.
    pub fn of_depth(depth: u32) -> Tier {
        match depth {
            0..=1 => Tier::D1,
            2 => Tier::D2,
            3..=4 => Tier::D4,
            _ => Tier::DInf,
        }
    }

    /// The `max_depth` that admits exactly the puzzles of this tier and of the
    /// easier ones: `None` for `P`, `Some(1)`, `Some(2)`, `Some(4)`, and
    /// `Some(UNBOUNDED)` for `DInf`. `XX` has no such bound and also yields
    /// `Some(UNBOUNDED)`.
    pub fn max_depth(self) -> Option<u8> {
        match self {
            Tier::P => None,
            Tier::D1 => Some(1),
            Tier::D2 => Some(2),
            Tier::D4 => Some(4),
            Tier::DInf | Tier::XX => Some(UNBOUNDED),
        }
    }

    /// `"P"`, `"D1"`, `"D2"`, `"D4"`, `"DINF"` or `"XX"`.
    pub fn name(self) -> &'static str {
        match self {
            Tier::P => "P",
            Tier::D1 => "D1",
            Tier::D2 => "D2",
            Tier::D4 => "D4",
            Tier::DInf => "DINF",
            Tier::XX => "XX",
        }
    }
}

impl fmt::Display for Tier {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// One step of a trace: a side whose mark was proved by refuting the opposite.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Step {
    pub side: SideId,
    /// The proved mark, `Line` or `Cross`.
    pub mark: Mark,
    /// The number of rounds after which the opposite assumption was
    /// contradictory.
    pub depth: u32,
}

/// The result of [`trace`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Trace {
    /// `XX` if the puzzle was not solved under the given `max_depth`.
    pub tier: Tier,
    /// The what-ifs that were needed, in order.
    pub steps: Vec<Step>,
    /// Number of sides decided by the first propagation of the base rules. The
    /// givens (sides of blocked cells, `Wall` sides, `Arrow` exit sides) do not
    /// count.
    pub first_pass: usize,
    /// Number of sides that are not givens.
    pub undecided_before: usize,
    /// True if the puzzle turned out to have no solution; the tier is then
    /// `XX` and the other fields describe the work up to that discovery.
    pub contradiction: bool,
}

/// Solves `puzzle` by propagation of `base` plus single what-ifs of depth up to
/// `max_depth`, always taking a shallowest what-if; see the [module
/// documentation](self).
///
/// A puzzle with several solutions always ends as `XX`.
pub fn trace(puzzle: &Puzzle, base: Rules, max_depth: Option<u8>) -> Trace {
    with_state(puzzle, |state| trace_in(state, base, max_depth))
}

/// Whether propagation of `base` plus single what-ifs of depth up to
/// `max_depth` decide every side of `puzzle`; the same as
/// `trace(puzzle, base, max_depth).tier != Tier::XX`, but much cheaper.
///
/// `None` asks for tier `P` only. The function stops as soon as the answer is
/// known and keeps its working state between calls (per thread), so that it
/// can be called in a tight loop.
pub fn solvable_within(puzzle: &Puzzle, base: Rules, max_depth: Option<u8>) -> bool {
    with_state(puzzle, |state| solvable_in(state, base, max_depth))
}

thread_local! {
    /// The working state of this thread, reused from call to call.
    static WORKSPACE: RefCell<Option<State>> = const { RefCell::new(None) };
}

fn with_state<R>(puzzle: &Puzzle, run: impl FnOnce(&mut State) -> R) -> R {
    WORKSPACE.with_borrow_mut(|slot| {
        let state = match slot.take() {
            Some(mut state) => {
                state.reset(puzzle);
                state
            }
            None => State::new(puzzle),
        };
        run(slot.insert(state))
    })
}

/// The number of rounds a `max_depth` allows.
fn round_cap(max_depth: u8) -> u32 {
    if max_depth == UNBOUNDED {
        u32::MAX
    } else {
        u32::from(max_depth)
    }
}

fn trace_in(state: &mut State, base: Rules, max_depth: Option<u8>) -> Trace {
    let undecided_before = state.n_unknown();
    let mut trace = Trace {
        tier: Tier::XX,
        steps: Vec::new(),
        first_pass: 0,
        undecided_before,
        contradiction: false,
    };
    if propagate(state, base).is_err() {
        trace.contradiction = true;
        return trace;
    }
    trace.first_pass = undecided_before - state.n_unknown();
    if let Some(max_depth) = max_depth {
        while !state.is_decided() {
            let Some(found) = shallowest_what_if(state, base, round_cap(max_depth)) else {
                break;
            };
            let mark = found.assumed.opposite();
            state.set_raw(found.side, mark);
            trace.steps.push(Step {
                side: found.side,
                mark,
                depth: found.depth,
            });
            if propagate(state, base).is_err() {
                trace.contradiction = true;
                return trace;
            }
        }
    }
    if state.is_decided() {
        // Sound deductions lead to a solution if there is one.
        if state.to_loop().is_some() {
            let deepest = trace.steps.iter().map(|step| step.depth).max();
            trace.tier = deepest.map_or(Tier::P, Tier::of_depth);
        } else {
            trace.contradiction = true;
        }
    }
    trace
}

/// A refuted assumption.
struct WhatIf {
    side: SideId,
    assumed: Mark,
    depth: u32,
}

/// The what-if of the smallest depth up to `cap`; ties go to the lowest side,
/// then to the `Line` assumption. `state` must be a fixpoint of `base`.
fn shallowest_what_if(state: &mut State, base: Rules, cap: u32) -> Option<WhatIf> {
    // Shallow what-ifs are the common case and cheap to test, deep ones are
    // neither. So the sides are first tried with a bound of one round, and the
    // bound is doubled only while nothing works.
    let mut bound = cap.min(1);
    loop {
        let mut best: Option<WhatIf> = None;
        // Only a what-if that beats the best one so far is of interest.
        let mut limit = bound;
        let mut cut_short = false;
        'sides: for side in 0..state.n_sides() {
            if state.marks[side] != Mark::Unknown {
                continue;
            }
            for assumed in [Mark::Line, Mark::Cross] {
                let checkpoint = state.checkpoint();
                state.set_raw(side, assumed);
                let sweep = propagate_rounds(state, base, limit);
                state.rollback(checkpoint);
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
        // Without a hit, a larger bound can only help if some what-if was
        // still deriving marks when the bound stopped it.
        if best.is_some() || !cut_short || bound == cap {
            return best;
        }
        bound = bound.saturating_mul(2).min(cap);
    }
}

fn solvable_in(state: &mut State, base: Rules, max_depth: Option<u8>) -> bool {
    if propagate(state, base).is_err() {
        return false;
    }
    if let Some(max_depth) = max_depth {
        let cap = round_cap(max_depth);
        let n_sides = state.n_sides();
        // Go round the sides until every side is decided or a full turn has
        // passed without a proof. Any order of proofs reaches the same end.
        let mut side = 0;
        let mut since_proof = 0;
        while !state.is_decided() && since_proof < n_sides {
            since_proof += 1;
            if state.marks[side] == Mark::Unknown {
                for assumed in [Mark::Line, Mark::Cross] {
                    let checkpoint = state.checkpoint();
                    state.set_raw(side, assumed);
                    let outcome = propagate_rounds(state, base, cap).outcome;
                    state.rollback(checkpoint);
                    if outcome == Outcome::Contradiction {
                        state.set_raw(side, assumed.opposite());
                        if propagate(state, base).is_err() {
                            return false;
                        }
                        since_proof = 0;
                        break;
                    }
                }
            }
            side = (side + 1) % n_sides;
        }
    }
    state.is_decided() && state.to_loop().is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tiers_are_ordered_and_named() {
        assert!(Tier::ALL.windows(2).all(|pair| pair[0] < pair[1]));
        let names: Vec<String> = Tier::ALL.iter().map(Tier::to_string).collect();
        assert_eq!(names, ["P", "D1", "D2", "D4", "DINF", "XX"]);
    }

    #[test]
    fn depth_bands() {
        let tiers: Vec<Tier> = (0..=6).map(Tier::of_depth).collect();
        assert_eq!(
            tiers,
            [
                Tier::D1,
                Tier::D1,
                Tier::D2,
                Tier::D4,
                Tier::D4,
                Tier::DInf,
                Tier::DInf
            ]
        );
        assert_eq!(Tier::of_depth(u32::MAX), Tier::DInf);
        // The bound of a tier admits what-ifs of that tier and of no harder one.
        for tier in [Tier::D1, Tier::D2, Tier::D4] {
            let bound = u32::from(tier.max_depth().unwrap());
            assert_eq!(Tier::of_depth(bound), tier);
            assert!(Tier::of_depth(bound + 1) > tier);
        }
        assert_eq!(Tier::P.max_depth(), None);
        assert_eq!(Tier::DInf.max_depth(), Some(UNBOUNDED));
        assert_eq!(round_cap(UNBOUNDED), u32::MAX);
        assert_eq!(round_cap(4), 4);
    }

    #[test]
    fn workspace_is_reused_without_leaking_state() {
        let open = Puzzle::new(4, vec![false; 16]);
        let ring = Puzzle::new(2, vec![false; 4]);
        for _ in 0..3 {
            // The clue-free 4x4 board has six loops, the 2x2 board one.
            assert!(!solvable_within(&open, Rules::ALL, Some(UNBOUNDED)));
            assert!(solvable_within(&ring, Rules::BASIC, None));
            let stuck = trace(&open, Rules::ALL, Some(UNBOUNDED));
            assert_eq!(stuck.tier, Tier::XX);
            assert!(!stuck.contradiction);
            let solved = trace(&ring, Rules::BASIC, None);
            assert_eq!(solved.tier, Tier::P);
            assert_eq!((solved.first_pass, solved.undecided_before), (4, 4));
        }
    }

    #[test]
    fn unsatisfiable_puzzles_are_reported() {
        let odd = Puzzle::new(3, vec![false; 9]);
        let result = trace(&odd, Rules::ALL, Some(UNBOUNDED));
        assert_eq!(result.tier, Tier::XX);
        assert!(result.contradiction);
        assert!(!solvable_within(&odd, Rules::ALL, Some(UNBOUNDED)));
        assert!(!solvable_within(&odd, Rules::BASIC, None));
    }
}
