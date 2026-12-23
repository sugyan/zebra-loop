//! The bottlenecks of a puzzle: how often the easier techniques come to a halt and
//! it takes the hardest ones to go on. Only with the feature `analysis-hooks`.
//!
//! Let the *top techniques* be those of the difficulty that the puzzle has. Apply
//! all easier techniques until none of them has a step. Then, for as long as a side
//! is open, do a *round*: take every step that a top technique has on the board as
//! it is, set the marks of all of them together, and apply the easier techniques
//! again until none has a step. The number of rounds is the *bottleneck count*.
//!
//! A round has two more numbers. Its *width* is how many steps of the top
//! techniques there were to choose from; a wide round is easy to get through. Its
//! *cascade* is how many sides the easier techniques marked afterwards, which is
//! what the round was good for.
//!
//! The techniques are sound and monotone (see the [module documentation](super)), so
//! the rounds and their cascades do not depend on the order of the steps. (A width
//! can: where steps overlap, those that come first in canonical order count.) And the
//! rounds are never more than the steps of top techniques in the
//! [`trace`](super::trace): a trace needs at least one of them for every round.

use zebra_loop_core::{Difficulty, Mark, Puzzle};

use super::bulk::{close, rating};
use super::ladder::{LADDER, Technique, Toolbox};
use super::step::Step;
use super::techniques::steps_of;
use crate::engine::{Contradiction, State};

/// Which steps of the top techniques belong to one round.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sweep {
    /// The steps on the board as it is at the start of the round. This is what a
    /// round is unless something else is said.
    AtOnce,
    /// Each top technique by itself goes on from its own marks until it has no
    /// further step. A step that needs one of the same technique first is in the
    /// same round, so there can be fewer rounds. One that needs a step of another
    /// technique first, a top one or an easier one, still waits for the next round.
    Exhaustive,
}

/// One round.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BottleneckRound {
    /// The steps of the top techniques. A step counts if it marks a side that no
    /// earlier step of its technique in the round has marked: two areas that prove
    /// the same marks are one step.
    pub width: usize,
    /// The sides that the easier techniques marked after these steps.
    pub cascade: usize,
}

/// The rounds of a puzzle.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BottleneckProfile {
    /// The difficulty of the puzzle, which is that of the top techniques.
    pub top: Difficulty,
    /// The rounds, in order.
    pub rounds: Vec<BottleneckRound>,
}

impl BottleneckProfile {
    /// The bottleneck count: the number of rounds.
    ///
    /// `bottlenecks(&puzzle)` of the crate `zebra-loop-generator` is another number: it
    /// counts the steps of the top techniques in the trace of the puzzle, one by one,
    /// where all of them that are there at once are one round here. So it is never less
    /// than this one, and often more. The band of that crate's parameters is about those
    /// steps, not about these rounds.
    pub fn bottlenecks(&self) -> usize {
        self.rounds.len()
    }

    /// The rounds after which an easier technique had a step.
    pub fn releases(&self) -> usize {
        self.rounds.iter().filter(|round| round.cascade > 0).count()
    }

    /// The rounds after which no easier technique had a step: only a further round
    /// went on from there, or the board was complete.
    pub fn buildup_rounds(&self) -> usize {
        self.bottlenecks() - self.releases()
    }

    /// The width of all rounds together.
    pub fn total_top_steps(&self) -> usize {
        self.rounds.iter().map(|round| round.width).sum()
    }
}

/// Counts the bottlenecks of `puzzle`. `None` if the ladder does not solve it.
///
/// For an easy puzzle there is nothing below the top techniques, so the rounds are
/// those of the easy techniques all together, and every cascade is 0.
pub fn compute_bottlenecks(puzzle: &Puzzle, sweep: Sweep) -> Option<BottleneckProfile> {
    let top = rating(puzzle)?;
    let rounds = rounds(puzzle, top, sweep).expect("a puzzle that the ladder solves has a loop");
    Some(BottleneckProfile { top, rounds })
}

fn rounds(
    puzzle: &Puzzle,
    top: Difficulty,
    sweep: Sweep,
) -> Result<Vec<BottleneckRound>, Contradiction> {
    let below = &LADDER[..LADDER.partition_point(|rung| rung.difficulty < top)];
    let close_below = |state: &mut State| match below {
        [] => Ok(()),
        _ => close(state, below),
    };
    let mut state = State::new(puzzle);
    close_below(&mut state)?;
    let mut rounds = Vec::new();
    while !state.is_decided() {
        let mut width = 0;
        let mut after = Vec::new();
        for rung in LADDER.iter().filter(|rung| rung.difficulty == top) {
            let mut board = state.clone();
            width += take_all(rung.technique, &mut board, sweep)?;
            after.push(board);
        }
        assert!(width > 0, "the top techniques go on from here");
        let open: Vec<_> = state.unknown_sides().collect();
        for board in &after {
            for &side in &open {
                add_mark(&mut state, side, board.mark(side))?;
            }
        }
        let left = state.n_unknown();
        close_below(&mut state)?;
        let cascade = left - state.n_unknown();
        rounds.push(BottleneckRound { width, cascade });
    }
    Ok(rounds)
}

/// Sets the marks of the steps of `technique` that belong to one round on `board`,
/// and returns how many of them had something to mark.
fn take_all(technique: Technique, board: &mut State, sweep: Sweep) -> Result<usize, Contradiction> {
    let mut width = 0;
    let mut take = |board: &mut State, step: &Step| {
        let open = board.n_unknown();
        for &(side, mark) in &step.marks {
            add_mark(board, side, mark)?;
        }
        width += usize::from(board.n_unknown() < open);
        Ok(())
    };
    match sweep {
        Sweep::AtOnce => {
            let start = board.clone();
            for found in steps_of(technique, &start, Toolbox::ALL) {
                if let Some(step) = found? {
                    take(board, &step)?;
                }
            }
        }
        Sweep::Exhaustive => loop {
            let first = steps_of(technique, board, Toolbox::ALL).find_map(Result::transpose);
            let Some(step) = first.transpose()? else {
                break;
            };
            take(board, &step)?;
        },
    }
    Ok(width)
}

/// Marks `side` if it is open. The other mark on it is a contradiction.
fn add_mark(state: &mut State, side: usize, mark: Mark) -> Result<(), Contradiction> {
    match state.mark(side) {
        Mark::Unknown if mark != Mark::Unknown => state.set(side, mark),
        before if mark != Mark::Unknown && before != mark => return Err(Contradiction),
        _ => {}
    }
    Ok(())
}
