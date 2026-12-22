//! The step-by-step solver behind [`trace`], [`next_step`] and [`all_steps`].
//!
//! It keeps the marks in a state that is never propagated, and next to it up
//! to three copies whose point labels are closed under the bookkeeping of
//! "flow", of "inside-outside" and of everything. The copies are derived data:
//! they hold the same marks and nothing that does not follow from the marks.

use lab_core::{Clue, Puzzle};
use lab_engine::{Contradiction, Mark, Outcome as Sweep, Rules, State};

use crate::basic;
use crate::board::{Topo, direction_flags, marks_of};
use crate::labels::{BASE, FLOW_RULES, INSIDE_OUTSIDE_RULES, Labels, close_labels, label_steps};
use crate::ladder::{Cap, Technique};
use crate::region::{Areas, Regions};
use crate::step::{Deduction, Outcome, Step, Trace};
use crate::whatif;
use crate::window::{Cache, Fixed, Registry, window_steps};

/// True if the puzzle has a clue with a direction: a one-way side or an
/// arrow. Only then is "flow" on the ladder.
pub(crate) fn is_directed(puzzle: &Puzzle) -> bool {
    puzzle
        .clues
        .iter()
        .any(|clue| matches!(clue, Clue::OneWay { .. } | Clue::Arrow { .. }))
}

/// The three levels of label bookkeeping.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Level {
    Flow,
    InsideOutside,
    Full,
}

impl Level {
    /// The rules the copy of this level is closed under, at zero rounds: its
    /// bookkeeping, and mark rules that are evaluated but never applied. The
    /// last level takes the base rule set of the what-ifs so that an
    /// assumption can be propagated from it without a fresh start.
    fn rules(self) -> Rules {
        match self {
            Level::Flow => FLOW_RULES,
            Level::InsideOutside => INSIDE_OUTSIDE_RULES,
            Level::Full => BASE,
        }
    }
}

pub(crate) struct Solver {
    /// The marks, with the tallies and paths that follow from them.
    base: State,
    /// The copies, made when first needed; indexed by `Level`.
    levels: [Option<State>; 3],
    directed: bool,
    dir: Vec<u8>,
    topo: Topo,
    labels: Labels,
    /// Whether `labels` is a snapshot of the labels as they are now.
    labels_fresh: bool,
    windows: Option<(Registry, Cache)>,
    regions: Option<Regions>,
    /// The regions of "colour-count".
    areas: Areas,
}

impl Solver {
    pub fn new(puzzle: &Puzzle) -> Solver {
        let base = State::new(puzzle);
        let mut dir = Vec::new();
        direction_flags(&base, &mut dir);
        let mut topo = Topo::default();
        topo.build(base.grid());
        Solver {
            base,
            levels: [None, None, None],
            directed: is_directed(puzzle),
            dir,
            topo,
            labels: Labels::default(),
            labels_fresh: false,
            windows: None,
            regions: None,
            areas: Areas::All,
        }
    }

    /// Adds marks to the givens; `marks` has one entry per side. A mark that
    /// disagrees with a given is a contradiction.
    pub fn assume(&mut self, marks: &[Mark]) -> Result<(), Contradiction> {
        assert_eq!(
            marks.len(),
            self.base.grid().n_sides(),
            "marks must have one entry per side"
        );
        for (side, &mark) in marks.iter().enumerate() {
            match (self.base.mark(side), mark) {
                (_, Mark::Unknown) => {}
                (Mark::Unknown, _) => self.base.set(side, mark),
                (given, _) if given == mark => {}
                _ => return Err(Contradiction),
            }
        }
        Ok(())
    }

    pub fn state(&self) -> &State {
        &self.base
    }

    /// Sets the marks of a step.
    pub fn apply(&mut self, marks: &[Deduction]) {
        for &Deduction { side, mark } in marks {
            self.base.set(side, mark);
            for level in self.levels.iter_mut().flatten() {
                level.set(side, mark);
            }
        }
        self.labels_fresh = false;
    }

    /// The copy of a level with its labels closed.
    fn closed(&mut self, level: Level) -> Result<&mut State, Contradiction> {
        let base = &self.base;
        let state = self.levels[level as usize].get_or_insert_with(|| {
            let mut state = State::new(base.puzzle());
            for side in 0..base.grid().n_sides() {
                if state.mark(side) == Mark::Unknown && base.mark(side) != Mark::Unknown {
                    state.set(side, base.mark(side));
                }
            }
            state
        });
        match close_labels(state, level.rules()) {
            Sweep::Contradiction => Err(Contradiction),
            Sweep::Fixpoint | Sweep::Limit => Ok(state),
        }
    }

    /// The steps of one technique at the current marks, in the canonical
    /// order of its places; only the first one unless `all`.
    pub fn find(
        &mut self,
        technique: Technique,
        all: bool,
        out: &mut Vec<Step>,
    ) -> Result<(), Contradiction> {
        match technique {
            Technique::FullCell => basic::full_cell(&self.base, all, out),
            Technique::TwoExits => basic::two_exits(&self.base, all, out),
            Technique::EarlyLoop => basic::early_loop(&self.base, all, out),
            Technique::Count => basic::count(&self.base, all, out),
            Technique::Junction => basic::junction(&self.base, all, out),
            Technique::Flow | Technique::InsideOutside | Technique::CornerAudit => {
                let level = match technique {
                    Technique::Flow if !self.directed => return Ok(()),
                    Technique::Flow => Level::Flow,
                    Technique::InsideOutside => Level::InsideOutside,
                    _ => Level::Full,
                };
                self.closed(level)?;
                let state = self.levels[level as usize]
                    .as_ref()
                    .expect("the level was just closed");
                label_steps(state, &self.dir, technique, all, out)
            }
            Technique::CellPatterns | Technique::BlockPatterns | Technique::WidePatterns => {
                self.closed(Level::Full)?;
                let full = self.levels[Level::Full as usize]
                    .as_ref()
                    .expect("the level was just closed");
                if !self.labels_fresh {
                    self.labels.read(full);
                    self.labels_fresh = true;
                }
                let n = full.grid().n();
                let (registry, cache) = self.windows.get_or_insert_with(|| {
                    let mut registry = Registry::default();
                    registry.build(full, [true; 4]);
                    let mut cache = Cache::default();
                    cache.reset(n);
                    (registry, cache)
                });
                let fixed = Fixed {
                    n,
                    n_open: full.n_open(),
                    blocked: &full.puzzle().blocked,
                    dir: &self.dir,
                    registry,
                };
                window_steps(technique, &fixed, &self.labels, full, cache, all, out)
            }
            Technique::TwoWaysIn | Technique::ColourCount => {
                let base = &self.base;
                let regions = self.regions.get_or_insert_with(|| {
                    let mut regions = Regions::default();
                    regions.prepare(base);
                    regions
                });
                if technique == Technique::TwoWaysIn {
                    regions.two_ways_in_steps(base, &self.topo, all, out)
                } else {
                    regions.colour_count_steps(base, &self.topo, self.areas, all, out)
                }
            }
            Technique::WhatIf1
            | Technique::WhatIf2
            | Technique::WhatIf4
            | Technique::WhatIfDeep => {
                let bound = technique
                    .what_if_depth()
                    .expect("a what-if technique has a depth");
                let full = self.closed(Level::Full)?;
                if all {
                    let found = whatif::every(full, bound)?;
                    out.extend(found.into_iter().map(|what_if| what_if.step(technique)));
                } else if let Some(what_if) = whatif::shallowest(full, bound) {
                    out.push(what_if.step(technique));
                }
                Ok(())
            }
        }
    }

    /// The next step under `cap`: the first step of the first technique of
    /// the cap, in ladder order, that has one.
    pub fn next(&mut self, cap: Cap) -> Result<Option<Step>, Contradiction> {
        let mut out = Vec::with_capacity(1);
        for technique in cap.techniques() {
            if technique.what_if_depth().is_some() {
                // The what-if techniques of a cap share one search for the
                // shallowest what-if; its depth says whose step it is. They
                // are the last entries of the ladder, so no other technique
                // is left to try after them.
                let bound = cap
                    .what_if_depth()
                    .expect("the cap has a what-if technique");
                let full = self.closed(Level::Full)?;
                return Ok(whatif::shallowest(full, bound).map(|what_if| {
                    let technique = whatif::technique_for(cap, what_if.depth)
                        .expect("the bound is that of a technique of the cap");
                    what_if.step(technique)
                }));
            }
            self.find(technique, false, &mut out)?;
            if let Some(step) = out.pop() {
                return Ok(Some(step));
            }
        }
        Ok(None)
    }
}

/// Solves `puzzle` step by step with the techniques of `cap`.
///
/// The trace starts from the givens (the sides of blocked cells, walls and
/// arrow exits, as [`lab_engine::State::new`] marks them) and repeats: take
/// the first technique of the cap, in ladder order, that yields a step; among
/// its steps take the one at the smallest place in the technique's canonical
/// order (see the [crate documentation](crate)); set its marks. It ends when
/// every side is decided, when no technique yields a step, or when a
/// technique finds that the puzzle has no solution.
///
/// A cap is a set of techniques; a [`Technique`] stands for every technique
/// up to and including it, and the presets ([`crate::MEDIUM`] and so on)
/// carry their cap in the field `cap`.
pub fn trace(puzzle: &Puzzle, cap: impl Into<Cap>) -> Trace {
    trace_in(puzzle, cap, Areas::All)
}

/// Like [`trace`], with "colour-count" on the regions of `areas` only.
pub fn trace_in(puzzle: &Puzzle, cap: impl Into<Cap>, areas: Areas) -> Trace {
    let mut solver = Solver::new(puzzle);
    solver.areas = areas;
    run(solver, Ok(()), cap.into())
}

/// Like [`trace`], but starting from the givens plus `marks` (one entry per
/// side, `Unknown` where nothing is assumed).
///
/// # Panics
/// If `marks` does not have one entry per side.
pub fn trace_from(puzzle: &Puzzle, marks: &[Mark], cap: impl Into<Cap>) -> Trace {
    let mut solver = Solver::new(puzzle);
    let start = solver.assume(marks);
    run(solver, start, cap.into())
}

fn run(mut solver: Solver, start: Result<(), Contradiction>, cap: Cap) -> Trace {
    let mut steps = Vec::new();
    let mut outcome = Outcome::Contradiction;
    if start.is_ok() {
        outcome = loop {
            if solver.state().is_decided() {
                // Decided marks that are no solution: the puzzle has none.
                break if solver.state().to_loop().is_some() {
                    Outcome::Solved
                } else {
                    Outcome::Contradiction
                };
            }
            match solver.next(cap) {
                Err(Contradiction) => break Outcome::Contradiction,
                Ok(None) => break Outcome::Stuck,
                Ok(Some(step)) => {
                    solver.apply(&step.marks);
                    steps.push(step);
                }
            }
        };
    }
    Trace::new(steps, outcome, marks_of(solver.state()))
}

/// The next step of a trace that has reached `marks` (one entry per side; the
/// givens need not be repeated): what a hint would show.
///
/// `Ok(None)` if no technique of the cap yields a step, which is also the
/// answer when every side is decided; `Err` if a technique finds that no loop
/// satisfies the puzzle and agrees with the marks.
///
/// # Panics
/// If `marks` does not have one entry per side.
pub fn next_step(
    puzzle: &Puzzle,
    marks: &[Mark],
    cap: impl Into<Cap>,
) -> Result<Option<Step>, Contradiction> {
    let mut solver = Solver::new(puzzle);
    solver.assume(marks)?;
    solver.next(cap.into())
}

/// Every step the one technique yields at `marks` (one entry per side; the
/// givens need not be repeated), in the canonical order of its places. The
/// first entry is the step a trace would take if the technique were the first
/// one with a step.
///
/// "flow" yields nothing in a puzzle without a one-way side or an arrow.
/// `Err` if the technique finds that no loop satisfies the puzzle and agrees
/// with the marks.
///
/// # Panics
/// If `marks` does not have one entry per side.
pub fn all_steps(
    puzzle: &Puzzle,
    marks: &[Mark],
    technique: Technique,
) -> Result<Vec<Step>, Contradiction> {
    let mut solver = Solver::new(puzzle);
    solver.assume(marks)?;
    let mut out = Vec::new();
    solver.find(technique, true, &mut out)?;
    Ok(out)
}
