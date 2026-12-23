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
//!
//! # What a reason keeps of them
//!
//! Most of what the rounds mark has nothing to do with the conflict. A reason keeps
//! the marks that the conflict rests on, directly or through other marks. A mark
//! rests on those that its technique read at its place:
//!
//! - `full-cell`: the two lines of the cell;
//! - `two-open-sides`: the crosses on the other sides of the cell;
//! - `no-early-loop`: the lines of the chain;
//! - `line-count`: the lines across the grid line if the count is reached, the
//!   crosses on it if the count needs all open sides.
//!
//! If a technique has two places for one mark, the first one counts. A conflict
//! rests on the lines of the cell with too many, on the crosses of the cell with too
//! few sides, on the lines across the grid line whose count is exceeded, on the
//! crosses on the one whose count is out of reach, and on the lines of the closed
//! loop. What was on the board before the assumption is not listed.
//!
//! What a mark rests on is all that its technique needs. So the kept marks of a round
//! are steps of their techniques on a board that has only the assumed mark and the
//! kept marks of the rounds before it, and the conflict is there after the last one.
//! No round is left without a mark. A mark of round `r > 1` rests on one of round
//! `r - 1` at least, or it would have been made a round earlier. And the conflict
//! rests on one of the last round, or it would have shown before that.
//!
//! The numbers of the conflict are those of that board. The board after all marks of
//! the rounds may have others: lines on the grid line whose count is out of reach are
//! nothing that the conflict rests on, and without them their sides are open. Which
//! conflict it is, is looked up on the board with all marks.

use std::ops::RangeInclusive;

use zebra_loop_core::{CellId, Dir, Line, Mark, SideId};

use super::{Found, chain_between, full_cell, line_count, no_early_loop, two_open_sides};
use crate::engine::{
    Checkpoint, Contradiction, Outcome, Rules, State, propagate, propagate_rounds,
};
use crate::logic::ladder::{Technique, Toolbox};
use crate::logic::step::{Conflict, Consequence, Reason, Step};

/// The most rounds in which `what-if` refutes a mark.
pub const MAX_ROUNDS: usize = 2;

/// The most rounds in which `deep-what-if` refutes a mark. It is for those that take
/// more than [`MAX_ROUNDS`].
pub const MAX_DEEP_ROUNDS: usize = 4;

const MARKS: [Mark; 2] = [Mark::Line, Mark::Cross];

/// The numbers of rounds in which a mark is refuted that is a place of `technique`,
/// one of the two of this module. Without `what-if` in `toolbox`, `deep-what-if` has
/// its places too.
fn rounds_of(technique: Technique, toolbox: Toolbox) -> RangeInclusive<usize> {
    match technique {
        Technique::DeepWhatIf if toolbox.has(Technique::WhatIf) => MAX_ROUNDS + 1..=MAX_DEEP_ROUNDS,
        Technique::DeepWhatIf => 0..=MAX_DEEP_ROUNDS,
        _ => 0..=MAX_ROUNDS,
    }
}

/// Places: a mark on an open side, by the number of rounds that refute it, then by
/// side, `Line` before `Cross`. If both marks of a side are refuted, no solution
/// agrees with the board, and the second one is a contradiction. It is one for
/// `deep-what-if` as well if fewer rounds than its own refute one of them or both.
pub(super) fn steps(
    state: &State,
    technique: Technique,
    toolbox: Toolbox,
) -> impl Iterator<Item = Found> + '_ {
    let allowed = rounds_of(technique, toolbox);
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
            |&(side, assumed)| match attempt(&mut trial, side, assumed, limit, toolbox) {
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
    let max_rounds = *rounds_of(technique, Toolbox::ALL).end() as u32;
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
    /// In a conflict, after these rounds, of which only what it rests on is kept. The
    /// numbers of the conflict are those of the board with the kept marks.
    Refuted(Vec<Vec<Consequence>>, Conflict),
    /// With a round that has nothing to mark.
    Nothing,
    /// With the last round that was allowed.
    Unfinished,
}

/// Puts `assumed` on `side`, goes on for `limit` rounds at most, and takes
/// everything back.
fn attempt(
    state: &mut State,
    side: SideId,
    assumed: Mark,
    limit: usize,
    toolbox: Toolbox,
) -> Trial {
    let start = state.checkpoint();
    state.set(side, assumed);
    // The marks of every round, with the moment before it.
    let mut rounds = Vec::new();
    let end = loop {
        if let Some(conflict) = conflict(state) {
            let kept = keep_needed(state, rounds, &conflict);
            for consequence in kept.iter().flatten() {
                state.set(consequence.side, consequence.mark);
            }
            break Trial::Refuted(kept, with_numbers_of(state, conflict));
        }
        if rounds.len() == limit {
            break Trial::Unfinished;
        }
        let round = round(state, toolbox);
        if round.is_empty() {
            break Trial::Nothing;
        }
        let before = state.checkpoint();
        for consequence in &round {
            state.set(consequence.side, consequence.mark);
        }
        rounds.push((before, round));
    };
    state.rollback(start);
    end
}

/// Everything that the easy techniques of `toolbox` mark on the board as it is, by
/// ascending side. The board is not in conflict.
fn round(state: &State, toolbox: Toolbox) -> Vec<Consequence> {
    let found = full_cell::steps(state)
        .chain(two_open_sides::steps(state))
        .chain(no_early_loop::steps(state))
        .chain(line_count::steps(state));
    let mut round: Vec<Consequence> = Vec::new();
    let steps = found.filter_map(|found| found.ok().flatten());
    for step in steps.filter(|step| toolbox.has(step.technique)) {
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

/// What is left of some rounds without the marks that the conflict after them does not
/// rest on. Takes the rounds back, the last one first, so that each mark is looked at
/// on the board from which its technique derived it. The board that is left has the
/// assumed mark and none of the rounds.
fn keep_needed(
    state: &mut State,
    rounds: Vec<(Checkpoint, Vec<Consequence>)>,
    conflict: &Conflict,
) -> Vec<Vec<Consequence>> {
    let mut needed = vec![false; state.grid().n_sides()];
    for side in premises_of_conflict(state, conflict) {
        needed[side] = true;
    }
    let mut kept = Vec::with_capacity(rounds.len());
    for (before, mut round) in rounds.into_iter().rev() {
        state.rollback(before);
        round.retain(|consequence| needed[consequence.side]);
        for consequence in &round {
            for side in premises(state, consequence) {
                needed[side] = true;
            }
        }
        kept.push(round);
    }
    kept.reverse();
    kept
}

/// The sides whose marks `consequence` rests on, on the board at the start of its
/// round.
fn premises(state: &State, consequence: &Consequence) -> Vec<SideId> {
    let grid = state.grid();
    let side = consequence.side;
    // The lower cell comes first, as among the places of the techniques.
    let (a, b) = grid.side_cells(side);
    match consequence.technique {
        Technique::FullCell => {
            let cell = if state.cell_lines(a) == 2 { a } else { b };
            around(state, cell, Mark::Line)
        }
        Technique::TwoOpenSides => {
            let left = state.cell_lines(a) + state.cell_unknown(a);
            around(state, if left == 2 { a } else { b }, Mark::Cross)
        }
        Technique::NoEarlyLoop => along(state, &chain_between(state, a, b)),
        Technique::LineCount => {
            let (vertical, r, c) = grid.side_rc(side);
            let index = if vertical { c } else { r } + 1;
            // Crosses because the lines are there, lines because the crosses are.
            across(state, Line { vertical, index }, other(consequence.mark))
        }
        _ => unreachable!("a round takes easy techniques only"),
    }
}

/// The sides whose marks `conflict` rests on, on the board that is in conflict.
fn premises_of_conflict(state: &State, conflict: &Conflict) -> Vec<SideId> {
    match conflict {
        Conflict::TooManyLines { cell, .. } => around(state, *cell, Mark::Line),
        Conflict::TooFewSides { cell, .. } => around(state, *cell, Mark::Cross),
        Conflict::CountExceeded { line, .. } => across(state, *line, Mark::Line),
        Conflict::CountOutOfReach { line, .. } => across(state, *line, Mark::Cross),
        Conflict::EarlyLoop { cells } => {
            let mut sides = along(state, cells);
            sides.extend(state.grid().side_between(cells[0], cells[cells.len() - 1]));
            sides
        }
    }
}

/// The sides of `cell` with the given mark.
fn around(state: &State, cell: CellId, mark: Mark) -> Vec<SideId> {
    let sides = state.grid().cell_sides(cell).into_iter().flatten();
    sides.filter(|&side| state.mark(side) == mark).collect()
}

/// The sides on `line` with the given mark.
fn across(state: &State, line: Line, mark: Mark) -> Vec<SideId> {
    let sides = state.grid().line_sides(line);
    sides.filter(|&side| state.mark(side) == mark).collect()
}

/// The sides between each of `cells` and the next one, which is a neighbour.
fn along(state: &State, cells: &[CellId]) -> Vec<SideId> {
    let grid = state.grid();
    cells
        .windows(2)
        .filter_map(|pair| grid.side_between(pair[0], pair[1]))
        .collect()
}

/// The conflict of the same kind at the same place with the numbers of the board as it
/// is, which has all that the conflict rests on.
fn with_numbers_of(state: &State, conflict: Conflict) -> Conflict {
    match conflict {
        Conflict::TooManyLines { cell, .. } => Conflict::TooManyLines {
            cell,
            lines: state.cell_lines(cell),
        },
        Conflict::TooFewSides { cell, .. } => Conflict::TooFewSides {
            cell,
            left: state.cell_lines(cell) + state.cell_unknown(cell),
        },
        Conflict::CountExceeded { line, count, .. } => Conflict::CountExceeded {
            line,
            count,
            drawn: across(state, line, Mark::Line).len(),
        },
        Conflict::CountOutOfReach { line, count, .. } => Conflict::CountOutOfReach {
            line,
            count,
            drawn: across(state, line, Mark::Line).len(),
            open: across(state, line, Mark::Unknown).len(),
        },
        // Its cells are all there is to count, and it rests on all lines between them.
        Conflict::EarlyLoop { cells } => Conflict::EarlyLoop { cells },
    }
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
