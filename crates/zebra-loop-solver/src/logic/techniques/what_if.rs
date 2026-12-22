//! `what-if` and `deep-what-if`: a mark that the easy techniques refute, in a few
//! rounds or in some more.
//!
//! # Rounds
//!
//! Put a mark on an open side, and let the easy techniques go on from there in
//! *rounds*. A round goes over the whole board as it is at the start of the round,
//! takes every step that `full-cell`, `two-open-sides`, `no-early-loop` and
//! `line-count` have on it, and then sets the marks of all of them together. If two
//! techniques mark the same side, the first one on the ladder does.
//!
//! The board is looked at before the first round and after every round. It is in
//! *conflict* when a cell has more than two lines, or fewer than two sides that are
//! not crosses, when a count is exceeded or out of reach, or when a loop is closed
//! that misses an open cell. The mark is *refuted in `r` rounds* if the board is in
//! conflict after `r` rounds and was not before. `what-if` refutes the marks that
//! take up to [`MAX_ROUNDS`] rounds, `deep-what-if` those that take more and up to
//! [`MAX_DEEP_ROUNDS`]. Both give up on a mark earlier if a round has nothing to
//! mark.
//!
//! No step of a round sees another mark of the same round, so none of this depends
//! on the order in which cells, sides and grid lines are visited. And no conflict
//! gets lost where two techniques disagree on a side: with either mark the
//! place of the other technique is in conflict after the round. So these are the
//! rounds of [`propagate_rounds`] with the rules [`Rules::BASIC`], which counts a
//! round that asks for both marks on one side as one that ends in a contradiction.

use std::ops::RangeInclusive;

use zebra_loop_core::{CellId, Dir, Mark, SideId};

use super::{Found, full_cell, line_count, no_early_loop, two_open_sides};
use crate::engine::{Contradiction, Outcome, Rules, State, propagate, propagate_rounds};
use crate::logic::ladder::Technique;
use crate::logic::step::{Conflict, Consequence, Reason, Step};

/// The most rounds in which `what-if` refutes a mark.
pub const MAX_ROUNDS: usize = 2;

/// The most rounds in which `deep-what-if` refutes a mark. It is for those that take
/// more than [`MAX_ROUNDS`].
pub const MAX_DEEP_ROUNDS: usize = 4;

const MARKS: [Mark; 2] = [Mark::Line, Mark::Cross];

/// The numbers of rounds in which a mark is refuted that is a place of `technique`,
/// one of the two of this module.
fn rounds_of(technique: Technique) -> RangeInclusive<usize> {
    match technique {
        Technique::DeepWhatIf => MAX_ROUNDS + 1..=MAX_DEEP_ROUNDS,
        _ => 0..=MAX_ROUNDS,
    }
}

/// Places: a mark on an open side, by the number of rounds that refute it, then by
/// side, `Line` before `Cross`. If both marks of a side are refuted, no solution
/// agrees with the board, and the second one is a contradiction. It is one for
/// `deep-what-if` as well if fewer rounds than its own refute one of them or both.
pub(super) fn steps(state: &State, technique: Technique) -> impl Iterator<Item = Found> + '_ {
    let allowed = rounds_of(technique);
    let mut trial = state.clone();
    let mut open: Vec<(SideId, Mark)> = state
        .unknown_sides()
        .flat_map(|side| MARKS.map(|mark| (side, mark)))
        .collect();
    let mut refuted = vec![false; state.grid().n_sides()];
    // The marks are tried again for every number of rounds, so that the first step
    // costs no more rounds than it has. Those that lead nowhere are not.
    allowed.clone().flat_map(move |limit| {
        let mut found = Vec::new();
        open.retain(
            |&(side, assumed)| match attempt(&mut trial, side, assumed, limit) {
                Trial::Refuted(rounds, conflict) => {
                    if std::mem::replace(&mut refuted[side], true) {
                        found.push(Err(Contradiction));
                    } else if allowed.contains(&rounds.len()) {
                        let reason = Reason::WhatIf {
                            side,
                            assumed,
                            rounds,
                            conflict,
                        };
                        found.push(Ok(Some(Step {
                            technique,
                            marks: vec![(side, other(assumed))],
                            reason,
                        })));
                    }
                    false
                }
                Trial::Nothing => false,
                Trial::Unfinished => true,
            },
        );
        found
    })
}

/// Goes over the open sides once, and gives each one of which a mark is refuted
/// the other mark. For `deep-what-if` this includes the marks that `what-if`
/// refutes, which is before it on the ladder.
///
/// The state has to be where the rules `BASIC` and `JUNCTION` derive nothing, and
/// it is again after every mark.
pub(super) fn apply(state: &mut State, technique: Technique) -> Result<bool, Contradiction> {
    let max_rounds = *rounds_of(technique).end() as u32;
    let mut progress = false;
    for side in 0..state.grid().n_sides() {
        for assumed in MARKS {
            if state.mark(side) != Mark::Unknown {
                break;
            }
            let start = state.checkpoint();
            state.set(side, assumed);
            let sweep = propagate_rounds(state, Rules::BASIC, max_rounds);
            state.rollback(start);
            if sweep.outcome == Outcome::Contradiction {
                state.set(side, other(assumed));
                propagate(state, Rules::BASIC | Rules::JUNCTION)?;
                progress = true;
            }
        }
    }
    Ok(progress)
}

fn other(mark: Mark) -> Mark {
    match mark {
        Mark::Line => Mark::Cross,
        _ => Mark::Line,
    }
}

/// How the rounds after a mark ended.
enum Trial {
    /// In a conflict, after these rounds.
    Refuted(Vec<Vec<Consequence>>, Conflict),
    /// With a round that has nothing to mark.
    Nothing,
    /// With the last round that was allowed.
    Unfinished,
}

/// Puts `assumed` on `side`, goes on for `limit` rounds at most, and takes
/// everything back.
fn attempt(state: &mut State, side: SideId, assumed: Mark, limit: usize) -> Trial {
    let start = state.checkpoint();
    state.set(side, assumed);
    let mut rounds = Vec::new();
    let end = loop {
        if let Some(conflict) = conflict(state) {
            break Trial::Refuted(rounds, conflict);
        }
        if rounds.len() == limit {
            break Trial::Unfinished;
        }
        let round = round(state);
        if round.is_empty() {
            break Trial::Nothing;
        }
        for consequence in &round {
            state.set(consequence.side, consequence.mark);
        }
        rounds.push(round);
    };
    state.rollback(start);
    end
}

/// Everything that the easy techniques mark on the board as it is, by ascending
/// side. The board is not in conflict.
fn round(state: &State) -> Vec<Consequence> {
    let found = full_cell::steps(state)
        .chain(two_open_sides::steps(state))
        .chain(no_early_loop::steps(state))
        .chain(line_count::steps(state));
    let mut round: Vec<Consequence> = Vec::new();
    for step in found.filter_map(|found| found.ok().flatten()) {
        round.extend(step.marks.iter().map(|&(side, mark)| Consequence {
            side,
            mark,
            technique: step.technique,
        }));
    }
    // The sort is stable, so the first technique stays first.
    round.sort_by_key(|consequence| consequence.side);
    round.dedup_by_key(|consequence| consequence.side);
    round
}

/// What is wrong with the board, if one of the easy techniques objects to it. Of
/// several conflicts it is the first one in the order of the variants of
/// [`Conflict`], at the lowest cell or the first grid line.
fn conflict(state: &State) -> Option<Conflict> {
    let cells = (0..state.grid().n_cells()).filter(|&cell| state.puzzle().is_open(cell));
    let mut few = None;
    for cell in cells {
        let lines = state.cell_lines(cell);
        if lines > 2 {
            return Some(Conflict::TooManyLines { cell, lines });
        }
        let left = lines + state.cell_unknown(cell);
        if left < 2 && few.is_none() {
            few = Some(Conflict::TooFewSides { cell, left });
        }
    }
    few.or_else(|| {
        let exceeded = state.counters().find(|c| c.lines > c.count)?;
        Some(Conflict::CountExceeded {
            line: exceeded.line,
            count: exceeded.count,
            drawn: exceeded.lines,
        })
    })
    .or_else(|| {
        let mut counters = state.counters();
        let short = counters.find(|c| c.lines + c.unknown < c.count)?;
        Some(Conflict::CountOutOfReach {
            line: short.line,
            count: short.count,
            drawn: short.lines,
            open: short.unknown,
        })
    })
    .or_else(|| {
        let cells = state.has_early_loop().then(|| early_loop(state))?;
        Some(Conflict::EarlyLoop { cells })
    })
}

/// The cells of a closed loop, from its lowest one on, in the direction of the
/// lower one of its two neighbours. Of several loops it is the one with the lowest
/// cell.
fn early_loop(state: &State) -> Vec<CellId> {
    let grid = state.grid();
    let next = |cell: CellId, previous: Option<CellId>| {
        let ways = Dir::ALL.into_iter().filter_map(|d| {
            let side = grid.cell_side(cell, d)?;
            (state.mark(side) == Mark::Line).then(|| grid.neighbor(cell, d))?
        });
        ways.filter(|&nbr| Some(nbr) != previous).min()
    };
    (0..grid.n_cells())
        .find_map(|start| {
            let mut cells = vec![start];
            let (mut previous, mut cell) = (start, next(start, None)?);
            while cell != start {
                cells.push(cell);
                (previous, cell) = (cell, next(cell, Some(previous))?);
            }
            Some(cells)
        })
        .expect("the lines close a loop")
}
