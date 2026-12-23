//! The puzzles that are measured, and the way of the logic solver through them.

use zebra_loop_core::{Board, Difficulty, Puzzle, Rng64, sub_seed};
use zebra_loop_generator::{GenerateError, Generated, Params, Terrain, full_clues, generate, thin};
use zebra_loop_solver::logic::{LADDER, Trace, all_steps, rating, trace};

/// A puzzle of the generator with its trace.
pub struct Rated {
    pub seed: u64,
    pub found: Generated,
    pub trace: Trace,
}

impl Rated {
    /// The puzzle that `generate` gives for these arguments.
    pub fn new(
        n: usize,
        seed: u64,
        difficulty: Option<Difficulty>,
        params: &Params,
    ) -> Result<Rated, GenerateError> {
        let found = generate(n, seed, difficulty, params)?;
        let trace = trace(&found.puzzle);
        Ok(Rated { seed, found, trace })
    }

    /// The steps of the trace that take a technique of the puzzle's own difficulty.
    pub fn top_steps(&self) -> usize {
        let steps = self.trace.steps.iter();
        steps
            .filter(|step| step.technique.difficulty() == self.found.difficulty)
            .count()
    }
}

/// The puzzles of the seeds from 0 to `samples`, those included that miss the
/// difficulty.
pub fn rated(
    n: usize,
    samples: u64,
    difficulty: Option<Difficulty>,
    params: &Params,
) -> Result<Vec<Rated>, GenerateError> {
    (0..samples)
        .map(|seed| Rated::new(n, seed, difficulty, params))
        .collect()
}

/// `rated` without the puzzles that miss the difficulty.
pub fn exact(puzzles: Vec<Rated>) -> Vec<Rated> {
    puzzles
        .into_iter()
        .filter(|puzzle| puzzle.found.exact)
        .collect()
}

/// The first puzzle of `difficulty` that `accept` takes, and how many boards were
/// tried for it. Does what [`generate`] does, which knows only one filter: as there, an
/// attempt that finds no board with a loop is the last one, and an error if it is the
/// first.
pub fn search(
    n: usize,
    seed: u64,
    difficulty: Difficulty,
    terrain: Terrain,
    max_attempts: u32,
    accept: impl Fn(&Puzzle) -> bool,
) -> Result<(Option<Puzzle>, u32), GenerateError> {
    for attempt in 0..max_attempts {
        let mut rng = Rng64::new(sub_seed(seed, u64::from(attempt)));
        let loops = match terrain.draw(n, &mut rng) {
            Ok(loops) => loops,
            Err(_) if attempt > 0 => return Ok((None, attempt + 1)),
            Err(error) => return Err(error),
        };
        let solution = loops
            .sample(&mut rng)
            .expect("the black cells leave a loop");
        let puzzle = thin(&full_clues(&solution), difficulty, &mut rng);
        if rating(&puzzle) == Some(difficulty) && accept(&puzzle) {
            return Ok((Some(puzzle), attempt + 1));
        }
    }
    Ok((None, max_attempts))
}

/// The number of steps of each technique, in the order of the ladder.
pub fn steps_per_technique(trace: &Trace) -> [usize; LADDER.len()] {
    LADDER.map(|rung| trace.steps_of(rung.technique))
}

/// What the logic solver meets on its way through a puzzle.
pub struct Way {
    /// The number of steps of each technique, in the order of the ladder.
    pub steps: [usize; LADDER.len()],
    /// For each step that takes a technique of the puzzle's own difficulty, at how many
    /// places of the board that technique had a step at that moment.
    pub places: Vec<usize>,
}

impl Way {
    /// Follows a trace that solves `puzzle`.
    pub fn along(puzzle: &Puzzle, trace: &Trace) -> Way {
        let difficulty = trace.difficulty.expect("the ladder solves the puzzle");
        let mut board = Board::new(puzzle);
        let mut places = Vec::new();
        for step in &trace.steps {
            if step.technique.difficulty() == difficulty {
                let steps = all_steps(puzzle, &board, step.technique);
                places.push(steps.expect("the puzzle has a solution").len());
            }
            for &(side, mark) in &step.marks {
                board.set(side, mark).expect("steps mark open sides");
            }
        }
        Way {
            steps: steps_per_technique(trace),
            places,
        }
    }
}

#[cfg(test)]
mod tests {
    use zebra_loop_solver::logic::Technique;

    use super::*;

    /// `search` with nothing to filter is `generate`.
    #[test]
    fn a_search_that_takes_everything_is_a_call_of_the_generator() {
        for difficulty in Difficulty::ALL {
            for seed in 0..8 {
                let params = Params {
                    max_attempts: 5,
                    ..Params::default()
                };
                let found = generate(6, seed, Some(difficulty), &params).unwrap();
                let (puzzle, attempts) =
                    search(6, seed, difficulty, Terrain::Auto, 5, |_| true).unwrap();
                assert_eq!(attempts, found.attempts);
                assert_eq!(puzzle, found.exact.then_some(found.puzzle));
            }
        }
    }

    /// Nearly every second attempt finds no board with a loop here. It ends the search as
    /// it ends the call, and an error is the same one.
    #[test]
    fn a_search_on_a_crowded_terrain_ends_like_a_call_of_the_generator() {
        let terrain = Terrain::Scattered(20);
        let params = Params {
            terrain,
            max_attempts: 5,
            band: None,
        };
        let (mut errors, mut cut_short) = (0, 0);
        for seed in 0..12 {
            let found = generate(6, seed, Some(Difficulty::Master), &params);
            let searched = search(6, seed, Difficulty::Master, terrain, 5, |_| true);
            errors += u32::from(found.is_err());
            let ended = |found: &Generated| !found.exact && found.attempts < 5;
            cut_short += u32::from(found.as_ref().is_ok_and(ended));
            let expected = found.map(|found| (found.exact.then_some(found.puzzle), found.attempts));
            assert_eq!(searched, expected, "seed {seed}");
        }
        assert!(errors > 0 && cut_short > 0, "{errors}, {cut_short}");
    }

    #[test]
    fn a_search_goes_on_until_a_puzzle_is_taken() {
        let seen = std::cell::RefCell::new(Vec::new());
        let third = |puzzle: &Puzzle| {
            seen.borrow_mut().push(puzzle.clone());
            seen.borrow().len() == 3
        };
        let (puzzle, attempts) = search(8, 1, Difficulty::Hard, Terrain::Open, 50, third).unwrap();
        assert!(attempts >= 3);
        assert_eq!(puzzle.as_ref(), seen.borrow().last());
        let none = search(8, 1, Difficulty::Hard, Terrain::Open, 4, |_| false);
        assert_eq!(none, Ok((None, 4)));
    }

    #[test]
    fn a_way_looks_around_at_each_top_step() {
        for puzzle in rated(8, 10, Some(Difficulty::Expert), &Params::default()).unwrap() {
            let way = Way::along(&puzzle.found.puzzle, &puzzle.trace);
            assert_eq!(way.places.len(), puzzle.top_steps());
            assert!(way.places.iter().all(|&places| places > 0));
            let steps = |technique: Technique| way.steps[technique.position()];
            let expert = steps(Technique::AreaColours) + steps(Technique::WhatIf);
            assert_eq!(expert, puzzle.top_steps());
        }
    }
}
