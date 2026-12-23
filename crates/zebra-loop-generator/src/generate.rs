//! From a seed to a puzzle.

use std::ops::RangeInclusive;

use zebra_loop_core::{Difficulty, Puzzle, Rng64, Solution, sub_seed};
use zebra_loop_solver::logic::{LADDER, rating};

use crate::bottlenecks::bottlenecks;
use crate::clues::{full_clues, thin};
use crate::error::GenerateError;
use crate::terrain::Terrain;

/// The board sizes that [`generate`] takes.
pub const SIZES: RangeInclusive<usize> = 4..=12;

/// What [`generate`] can be told besides size, seed and difficulty.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(default)
)]
pub struct Params {
    /// The black cells.
    pub terrain: Terrain,
    /// How many boards to try at most until one gives the difficulty asked for. There
    /// are fewer if the terrain is so crowded that no set of black cells with a loop is
    /// found for one of them: that attempt is the last one. On such a terrain nearly all
    /// the time of a call goes into looking for black cells, so a small number is wise;
    /// the README has what an attempt costs.
    pub max_attempts: u32,
    /// If given, a puzzle is only taken if its number of [`bottlenecks`] is in this
    /// range; one outside counts as a failed attempt, like one of a lower difficulty.
    /// These are the steps of its own difficulty in its trace, not the rounds that the
    /// solver's `BottleneckProfile` calls by the same name.
    ///
    /// If no attempt gives a puzzle in the range, the call returns one outside it, and
    /// nothing in [`Generated`] says so: a caller who has to know counts the
    /// [`bottlenecks`] of the result.
    pub band: Option<RangeInclusive<usize>>,
}

impl Default for Params {
    /// `Auto` terrain, at most 100 attempts and no band.
    fn default() -> Params {
        Params {
            terrain: Terrain::Auto,
            max_attempts: 100,
            band: None,
        }
    }
}

/// A puzzle with exactly one solution, as [`generate`] returns it.
///
/// It does not tell whether the puzzle is in the [`band`](Params::band) that was asked
/// for: `exact` can be true for one outside. Its number of [`bottlenecks`] does.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Generated {
    /// The puzzle.
    pub puzzle: Puzzle,
    /// Its only solution.
    pub solution: Solution,
    /// The lowest difficulty whose techniques solve the puzzle.
    pub difficulty: Difficulty,
    /// Whether that is the difficulty that was asked for. Always true when none
    /// was asked for. A band has no part in it.
    pub exact: bool,
    /// How many attempts were made: up to the one that gave this puzzle if it is what
    /// was asked for. If not, [`Params::max_attempts`], or fewer if one of them, which is
    /// counted too, ended the call without a board.
    pub attempts: u32,
}

/// Makes a puzzle of size `n`.
///
/// Every attempt draws a solved board and takes clues away for as long as the
/// techniques of `difficulty` solve the puzzle. The first puzzle that takes a
/// technique of that difficulty, and is in the band if there is one, is the result.
/// If none of `max_attempts` boards gives one, the result is the most difficult
/// puzzle that came up, the first of them if there are several; if it is easier than
/// `difficulty`, `exact` is false. Without a `difficulty` the whole ladder is used
/// and a puzzle of any difficulty will do.
///
/// An attempt whose terrain leaves no loop, however often its black cells are drawn,
/// ends the call: further ones would cost as much again. The result is then the most
/// difficult puzzle of the attempts before it, as when the attempts run out. If it is
/// the first attempt, there is none, and the call returns [`GenerateError::NoLoop`]. The
/// terrains that [`Terrain::Auto`] chooses from are nowhere near that crowded.
///
/// The same arguments give the same result on every platform, for as long as
/// [`GENERATOR_VERSION`](crate::GENERATOR_VERSION) stays the same.
pub fn generate(
    n: usize,
    seed: u64,
    difficulty: Option<Difficulty>,
    params: &Params,
) -> Result<Generated, GenerateError> {
    if !SIZES.contains(&n) {
        return Err(GenerateError::Size(n));
    }
    let cap = difficulty.unwrap_or(LADDER[LADDER.len() - 1].difficulty);
    let in_band = |puzzle: &Puzzle| {
        params
            .band
            .as_ref()
            .is_none_or(|band| bottlenecks(puzzle).is_some_and(|number| band.contains(&number)))
    };
    let mut best: Option<Generated> = None;
    let mut made = 0;
    for attempts in 1..=params.max_attempts {
        made = attempts;
        let seed = sub_seed(seed, u64::from(attempts - 1));
        let (puzzle, solution) = match attempt(n, seed, cap, params.terrain) {
            Ok(board) => board,
            Err(_) if best.is_some() => break,
            Err(error) => return Err(error),
        };
        let reached = rating(&puzzle).expect("thinning keeps a puzzle solvable");
        let exact = difficulty.is_none_or(|wanted| reached == wanted);
        let found = Generated {
            puzzle,
            solution,
            difficulty: reached,
            exact,
            attempts,
        };
        if exact && in_band(&found.puzzle) {
            return Ok(found);
        }
        if best.as_ref().is_none_or(|best| reached > best.difficulty) {
            best = Some(found);
        }
    }
    let best = best.ok_or(GenerateError::NoAttempts)?;
    Ok(Generated {
        attempts: made,
        ..best
    })
}

/// The puzzle that one seed of an attempt gives, with its solution.
fn attempt(
    n: usize,
    seed: u64,
    cap: Difficulty,
    terrain: Terrain,
) -> Result<(Puzzle, Solution), GenerateError> {
    let mut rng = Rng64::new(seed);
    let solution = terrain
        .draw(n, &mut rng)?
        .sample(&mut rng)
        .expect("the black cells leave a loop");
    let puzzle = thin(&full_clues(&solution), cap, &mut rng);
    Ok((puzzle, solution))
}
