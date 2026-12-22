//! Closures: what a set of techniques reaches, without the steps.
//!
//! Every technique is sound and monotone, so the marks that a cap reaches
//! from the givens do not depend on the order in which its techniques are
//! applied. [`solvable`] makes use of that: it lets the engine propagate the
//! rules that the cap amounts to, applies the costlier techniques in bulk
//! and tries what-ifs side after side, with no thought for which step a
//! person would take first.

use std::cell::RefCell;

use lab_core::Puzzle;
use lab_engine::{Contradiction, Mark, Outcome, Rules, State, propagate};

use crate::board::{Topo, direction_flags, marks_of};
use crate::labels::{
    BASE, CORNER_AUDIT_RULES, FLOW_RULES, INSIDE_OUTSIDE_RULES, Labels, close_labels,
};
use crate::ladder::{Cap, LADDER, Technique};
use crate::region::{Areas, Regions};
use crate::solver::{is_directed, trace, trace_from, trace_in};
use crate::whatif::attempt;
use crate::window::{Cache, Fixed, Kind, Registry, apply_windows};

/// How a cap is applied in bulk.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Plan {
    /// The engine rules that the techniques below the windows amount to.
    rules: Rules,
    cell_patterns: bool,
    block_patterns: bool,
    wide_patterns: bool,
    two_ways_in: bool,
    colour_count: bool,
    /// The regions of "colour-count".
    areas: Areas,
    /// The largest depth of a what-if.
    what_if: Option<u32>,
}

impl Plan {
    /// The plan of `cap` for a puzzle with or without directed clues, with
    /// "colour-count" on all its regions. `None`
    /// for the caps that the bulk machinery does not cover; they leave out a
    /// technique that a later one of the cap builds on, which no ladder
    /// position and no preset does.
    fn of(cap: Cap, directed: bool) -> Option<Plan> {
        use Technique as T;
        if !(cap.contains(T::FullCell) && cap.contains(T::TwoExits)) {
            return None;
        }
        let mut rules = Rules::CELL;
        if cap.contains(T::EarlyLoop) {
            rules |= Rules::LOOP;
        }
        if cap.contains(T::Count) {
            rules |= Rules::EXACT;
        }
        if cap.contains(T::Junction) {
            rules |= Rules::JUNCTION;
        }
        // Each label technique derives what the ones before it derive.
        if cap.contains(T::CornerAudit) {
            rules |= CORNER_AUDIT_RULES;
        } else if cap.contains(T::InsideOutside) {
            rules |= INSIDE_OUTSIDE_RULES;
        } else if cap.contains(T::Flow) && directed {
            rules |= FLOW_RULES;
        }
        let plan = Plan {
            rules,
            cell_patterns: cap.contains(T::CellPatterns),
            block_patterns: cap.contains(T::BlockPatterns),
            wide_patterns: cap.contains(T::WidePatterns),
            two_ways_in: cap.contains(T::TwoWaysIn),
            colour_count: cap.contains(T::ColourCount),
            areas: Areas::All,
            what_if: cap.what_if_depth(),
        };
        // The windows read the labels of the main state, which must then be
        // all the labels there are; the what-ifs start from a fixpoint of
        // their base rule set.
        if plan.windows() && !cap.contains(T::CornerAudit) {
            return None;
        }
        if plan.what_if.is_some() && rules != BASE {
            return None;
        }
        // In bulk "colour-count" gives the two sides of a cut their lines as
        // "two-ways-in" does, without a look at the colours behind the cut.
        // A trace without "two-ways-in" solves the equations of such a cut
        // instead, and can end in a contradiction there.
        if plan.colour_count && !plan.two_ways_in {
            return None;
        }
        Some(plan)
    }

    fn windows(&self) -> bool {
        self.cell_patterns || self.block_patterns || self.wide_patterns
    }
}

/// The working state of a thread, reused from call to call.
struct Workspace {
    state: State,
    topo: Topo,
    /// The blocked cells of the puzzle of `state`.
    blocked: Vec<bool>,
    dir: Vec<u8>,
    labels: Labels,
    registry: Registry,
    cache: Cache,
    regions: Regions,
    /// The window shapes the registry and the cache are set up for, and
    /// whether the regions are, for the puzzle of `state`.
    windows_ready: [bool; 4],
    regions_ready: bool,
    /// The side the next what-if is tried on.
    pointer: usize,
}

thread_local! {
    static WORKSPACE: RefCell<Option<Box<Workspace>>> = const { RefCell::new(None) };
}

/// Runs `run` on the workspace of this thread, set to the initial state of
/// `puzzle`.
fn with_workspace<R>(puzzle: &Puzzle, run: impl FnOnce(&mut Workspace) -> R) -> R {
    WORKSPACE.with_borrow_mut(|slot| {
        let workspace = match slot {
            Some(workspace) => {
                workspace.state.reset(puzzle);
                workspace
            }
            None => slot.insert(Box::new(Workspace {
                state: State::new(puzzle),
                topo: Topo::default(),
                blocked: Vec::new(),
                dir: Vec::new(),
                labels: Labels::default(),
                registry: Registry::default(),
                cache: Cache::default(),
                regions: Regions::default(),
                windows_ready: [false; 4],
                regions_ready: false,
                pointer: 0,
            })),
        };
        workspace.topo.build(workspace.state.grid());
        workspace.blocked.clone_from(&puzzle.blocked);
        direction_flags(&workspace.state, &mut workspace.dir);
        workspace.windows_ready = [false; 4];
        workspace.regions_ready = false;
        workspace.pointer = 0;
        run(workspace)
    })
}

impl Workspace {
    /// Sets the marks of `marks` on top of the givens.
    fn assume(&mut self, marks: &[Mark]) -> Result<(), Contradiction> {
        assert_eq!(
            marks.len(),
            self.state.grid().n_sides(),
            "marks must have one entry per side"
        );
        for (side, &mark) in marks.iter().enumerate() {
            match (self.state.mark(side), mark) {
                (_, Mark::Unknown) => {}
                (Mark::Unknown, _) => self.state.set(side, mark),
                (given, _) if given == mark => {}
                _ => return Err(Contradiction),
            }
        }
        Ok(())
    }

    /// Applies the window techniques of the given shapes once. The labels of
    /// the state must be closed under all the bookkeeping there is.
    fn windows(&mut self, kinds: &[Kind]) -> Result<bool, Contradiction> {
        if kinds.is_empty() {
            return Ok(false);
        }
        let n = self.state.grid().n();
        if kinds.iter().any(|kind| !self.windows_ready[kind.index()]) {
            // The cache outlives a change of the shapes: it belongs to the
            // puzzle and the marks only grow.
            if self.windows_ready == [false; 4] {
                self.cache.reset(n);
            }
            for kind in kinds {
                self.windows_ready[kind.index()] = true;
            }
            self.registry.build(&self.state, self.windows_ready);
        }
        self.labels.read(&self.state);
        let fixed = Fixed {
            n,
            n_open: self.state.n_open(),
            blocked: &self.blocked,
            dir: &self.dir,
            registry: &self.registry,
        };
        apply_windows(
            kinds,
            &fixed,
            &self.labels,
            &mut self.state,
            &mut self.cache,
        )
    }

    fn two_ways_in(&mut self) -> Result<bool, Contradiction> {
        self.ready_regions();
        self.regions.apply_two_ways_in(&mut self.state, &self.topo)
    }

    fn colour_count(&mut self, areas: Areas) -> Result<bool, Contradiction> {
        self.ready_regions();
        self.regions
            .apply_colour_count(&mut self.state, &self.topo, areas)
    }

    fn ready_regions(&mut self) {
        if !self.regions_ready {
            self.regions.prepare(&self.state);
            self.regions_ready = true;
        }
    }

    /// Applies everything of the plan but the what-ifs until nothing changes.
    fn settle(&mut self, plan: &Plan) -> Result<(), Contradiction> {
        let small: &[Kind] = match (plan.cell_patterns, plan.block_patterns) {
            (true, true) => &[Kind::Cell, Kind::Block],
            (true, false) => &[Kind::Cell],
            (false, true) => &[Kind::Block],
            (false, false) => &[],
        };
        let wide: &[Kind] = if plan.wide_patterns {
            &[Kind::Wide, Kind::Tall]
        } else {
            &[]
        };
        loop {
            propagate(&mut self.state, plan.rules)?;
            if self.state.is_decided() {
                return Ok(());
            }
            // The cheaper techniques get to act first after every change.
            let progress = self.windows(small)?
                || (plan.two_ways_in && self.two_ways_in()?)
                || (plan.colour_count && self.colour_count(plan.areas)?)
                || self.windows(wide)?;
            if !progress {
                return Ok(());
            }
        }
    }

    /// Goes round the sides once, from where the last turn stopped, and
    /// tries both marks on every `Unknown` side. Sets the opposite of the
    /// first mark that is refuted within `bound` rounds and returns true;
    /// false after a full turn without a proof.
    fn what_if_turn(&mut self, bound: u32) -> bool {
        let n_sides = self.state.grid().n_sides();
        for _ in 0..n_sides {
            let side = self.pointer;
            self.pointer = (self.pointer + 1) % n_sides;
            if self.state.mark(side) != Mark::Unknown {
                continue;
            }
            for assumed in [Mark::Line, Mark::Cross] {
                if attempt(&mut self.state, side, assumed, bound).outcome == Outcome::Contradiction
                {
                    self.state.set(side, assumed.opposite());
                    return true;
                }
            }
        }
        false
    }

    /// Brings the state to the closure of the plan.
    fn close(&mut self, plan: &Plan) -> Result<(), Contradiction> {
        loop {
            self.settle(plan)?;
            let Some(bound) = plan.what_if else {
                return Ok(());
            };
            if self.state.is_decided() || !self.what_if_turn(bound) {
                return Ok(());
            }
        }
    }

    fn is_solved(&self) -> bool {
        self.state.is_decided() && self.state.to_loop().is_some()
    }
}

/// Whether the techniques of `cap` solve `puzzle`: the same answer as
/// `trace(puzzle, cap).solved`, without the steps and much faster.
///
/// The function keeps its working state between calls (per thread), so that
/// a generator can call it in a tight loop.
pub fn solvable(puzzle: &Puzzle, cap: impl Into<Cap>) -> bool {
    solvable_in(puzzle, cap, Areas::All)
}

/// Like [`solvable`], with "colour-count" on the regions of `areas` only: the
/// same answer as `trace_in(puzzle, cap, areas).solved`.
pub fn solvable_in(puzzle: &Puzzle, cap: impl Into<Cap>, areas: Areas) -> bool {
    let cap = cap.into();
    match Plan::of(cap, is_directed(puzzle)) {
        Some(plan) => with_workspace(puzzle, |workspace| {
            workspace.close(&Plan { areas, ..plan }).is_ok() && workspace.is_solved()
        }),
        None => trace_in(puzzle, cap, areas).solved,
    }
}

/// Like [`solvable`], but starting from the givens plus `marks` (one entry
/// per side, `Unknown` where nothing is assumed); the same answer as
/// `trace_from(puzzle, marks, cap).solved`.
///
/// # Panics
/// If `marks` does not have one entry per side.
pub fn solvable_from(puzzle: &Puzzle, marks: &[Mark], cap: impl Into<Cap>) -> bool {
    let cap = cap.into();
    match Plan::of(cap, is_directed(puzzle)) {
        Some(plan) => with_workspace(puzzle, |workspace| {
            workspace.assume(marks).is_ok()
                && workspace.close(&plan).is_ok()
                && workspace.is_solved()
        }),
        None => trace_from(puzzle, marks, cap).solved,
    }
}

/// The marks that the techniques of `cap` reach from the givens: the final
/// marks of `trace(puzzle, cap)`, one per side. `None` if the trace ends in a
/// contradiction, which only happens for a puzzle without a solution.
pub fn closure(puzzle: &Puzzle, cap: impl Into<Cap>) -> Option<Vec<Mark>> {
    closure_in(puzzle, cap, Areas::All)
}

/// Like [`closure`], with "colour-count" on the regions of `areas` only: the
/// final marks of `trace_in(puzzle, cap, areas)`.
pub fn closure_in(puzzle: &Puzzle, cap: impl Into<Cap>, areas: Areas) -> Option<Vec<Mark>> {
    let cap = cap.into();
    match Plan::of(cap, is_directed(puzzle)) {
        Some(plan) => with_workspace(puzzle, |workspace| {
            let consistent = workspace.close(&Plan { areas, ..plan }).is_ok()
                && if workspace.state.is_decided() {
                    workspace.is_solved()
                } else {
                    // A trace that stops here has closed the labels for
                    // "corner-audit" or a technique that builds on it. That
                    // evaluates every rule of the base set, and so it also
                    // sees what contradicts a technique the cap leaves out.
                    !cap.contains(Technique::CornerAudit)
                        || close_labels(&mut workspace.state, BASE) != Outcome::Contradiction
                };
            consistent.then(|| marks_of(&workspace.state))
        }),
        None => {
            let trace = trace_in(puzzle, cap, areas);
            (trace.outcome != crate::step::Outcome::Contradiction).then_some(trace.marks)
        }
    }
}

/// The lowest ladder position whose techniques, together with all the ones
/// before it, solve `puzzle`: the technique at that position. `None` if even
/// the whole ladder does not solve it, as for a puzzle with several solutions
/// or with none.
///
/// This is also the highest technique in `trace(puzzle, Cap::FULL)` of a
/// puzzle that the ladder solves, unless the givens decide every side: the
/// trace of such a puzzle has no step and no highest technique, and its rating
/// is the first position.
pub fn rating(puzzle: &Puzzle) -> Option<Technique> {
    let directed = is_directed(puzzle);
    // The positions without a plan first, each from scratch.
    let mut first_planned = LADDER.len();
    for (at, entry) in LADDER.iter().enumerate() {
        let cap = Cap::through(entry.technique);
        if Plan::of(cap, directed).is_some() {
            first_planned = at;
            break;
        }
        if trace(puzzle, cap).solved {
            return Some(entry.technique);
        }
    }
    // Then one state for all the others: a larger cap continues where the
    // smaller one stopped.
    with_workspace(puzzle, |workspace| {
        for entry in &LADDER[first_planned..] {
            let cap = Cap::through(entry.technique);
            let solved = match Plan::of(cap, directed) {
                Some(plan) => {
                    if workspace.close(&plan).is_err() {
                        return None;
                    }
                    if workspace.state.is_decided() {
                        return workspace.is_solved().then_some(entry.technique);
                    }
                    false
                }
                None => trace(puzzle, cap).solved,
            };
            if solved {
                return Some(entry.technique);
            }
        }
        None
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ladder::{EASY, EXPERT, HARD, MEDIUM};

    #[test]
    fn ladder_positions_and_presets_have_plans() {
        for directed in [false, true] {
            for entry in &LADDER[1..] {
                let cap = Cap::through(entry.technique);
                assert!(Plan::of(cap, directed).is_some(), "{}", entry.id);
            }
            for preset in [EASY, MEDIUM, HARD, EXPERT] {
                assert!(Plan::of(preset.cap, directed).is_some(), "{}", preset.id);
            }
            assert_eq!(Plan::of(Cap::NONE, directed), None);
            assert_eq!(Plan::of(Cap::only(Technique::WhatIf1), directed), None);
        }
    }

    #[test]
    fn colour_count_has_a_plan_only_next_to_two_ways_in() {
        let cells = Cap::through(Technique::TwoExits);
        let local = Cap::through(Technique::BlockPatterns);
        for directed in [false, true] {
            for cap in [cells, local, local.with(Technique::WidePatterns)] {
                let alone = cap.with(Technique::ColourCount);
                assert_eq!(Plan::of(alone, directed), None, "{alone:?}");
                let both = alone.with(Technique::TwoWaysIn);
                let plan = Plan::of(both, directed).unwrap();
                assert!(plan.two_ways_in && plan.colour_count, "{both:?}");
            }
        }
    }

    #[test]
    fn plans_follow_the_cap() {
        let easy = Plan::of(EASY.cap, false).unwrap();
        assert_eq!(easy.rules, Rules::BASIC);
        let easy = Plan::of(EASY.cap, true).unwrap();
        assert_eq!(easy.rules, Rules::BASIC | FLOW_RULES);
        let medium = Plan::of(MEDIUM.cap, false).unwrap();
        assert_eq!(medium.rules, BASE);
        assert!(medium.cell_patterns && medium.block_patterns && !medium.wide_patterns);
        assert!(medium.two_ways_in && !medium.colour_count);
        assert_eq!(medium.what_if, Some(1));
        let hard = Plan::of(HARD.cap, true).unwrap();
        assert!(hard.wide_patterns && hard.colour_count);
        assert_eq!(hard.what_if, Some(2));
        assert_eq!(Plan::of(EXPERT.cap, true).unwrap().what_if, Some(4));
        assert_eq!(Plan::of(Cap::FULL, true).unwrap().what_if, Some(u32::MAX));
    }
}
