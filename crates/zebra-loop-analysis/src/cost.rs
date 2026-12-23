//! What a call of the generator costs, and what a filter adds to it.

use std::io::Write;
use std::ops::RangeInclusive;
use std::time::{Duration, Instant};

use clap::ValueEnum;
use zebra_loop_core::{Difficulty, Puzzle, Rng64};
use zebra_loop_generator::{
    GenerateError, Generated, Params, Terrain, bottlenecks, generate, proposed_band,
};
use zebra_loop_solver::logic::bottleneck::{Sweep, compute_bottlenecks};

use crate::Result;
use crate::puzzles::search;
use crate::stats::{mean, median, ms, percentile, share};

/// Results of `generate` with the time of each call.
fn timed(
    n: usize,
    difficulty: Difficulty,
    params: &Params,
    seeds: u64,
) -> Result<Vec<(Generated, Duration)>, GenerateError> {
    (0..seeds)
        .map(|seed| {
            let start = Instant::now();
            let generated = generate(n, seed, Some(difficulty), params)?;
            Ok((generated, start.elapsed()))
        })
        .collect()
}

pub fn cost(out: &mut dyn Write, sizes: &[usize], seeds: u64) -> Result {
    writeln!(out, "Automatic terrain, {seeds} seeds\n")?;
    writeln!(
        out,
        "| n | Difficulty | exact at once | within 5 | within 20 | within 100 \
         | attempts: mean, max | ms: median, 95%, max | MB |"
    )?;
    writeln!(out, "|---:|---|---:|---:|---:|---:|---:|---:|---:|")?;
    for &n in sizes {
        // The largest table of some boards without a black cell, or with one on a board
        // of odd size: more black cells make it smaller. A state takes 24 bytes.
        let mut rng = Rng64::new(0);
        let mut largest = 0;
        for _ in 0..20 {
            largest = largest.max(Terrain::Open.draw(n, &mut rng)?.n_states() * 24);
        }
        for difficulty in Difficulty::ALL {
            let calls = timed(n, difficulty, &Params::default(), seeds)?;
            let within = |most| share(&calls, |(g, _)| g.exact && g.attempts <= most);
            let attempts: Vec<usize> = calls.iter().map(|(g, _)| g.attempts as usize).collect();
            let times: Vec<Duration> = calls.iter().map(|&(_, time)| time).collect();
            writeln!(
                out,
                "| {n} | {difficulty} | {} | {} | {} | {} | {:.2}, {} | {}, {}, {} | {:.1} |",
                within(1),
                within(5),
                within(20),
                within(100),
                mean(attempts.iter().copied()),
                percentile(&attempts, 100),
                ms(median(&times)),
                ms(percentile(&times, 95)),
                ms(percentile(&times, 100)),
                largest as f64 / 1e6,
            )?;
        }
    }
    writeln!(out)?;
    Ok(())
}

/// Which puzzles are taken besides those that miss the difficulty.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum Filter {
    /// The bottlenecks of the generator, the top-tier steps, are in the proposed band.
    Band,
    /// They are two at least.
    Steps,
    /// The bottleneck count, the rounds of the top tier, is two at least. The generator
    /// cannot filter by it, so this does what it would do.
    Rounds,
}

/// What a call with a filter gave.
struct Filtered {
    /// Whether it is a puzzle of the difficulty that the filter takes.
    taken: bool,
    attempts: usize,
    time: Duration,
}

impl Filter {
    /// The filter in words. `None` if there is no such filter for these puzzles.
    fn describe(self, n: usize, difficulty: Difficulty) -> Option<String> {
        let band = proposed_band(n, difficulty)?;
        Some(match self {
            Filter::Band => format!("{} to {}", band.start(), band.end()),
            Filter::Steps => "2 or more".to_string(),
            Filter::Rounds => "2 or more rounds".to_string(),
        })
    }

    fn takes(self, puzzle: &Puzzle, difficulty: Difficulty) -> bool {
        match self {
            Filter::Rounds => {
                let profile = compute_bottlenecks(puzzle, Sweep::AtOnce);
                profile.is_some_and(|profile| profile.bottlenecks() >= 2)
            }
            _ => {
                let number = bottlenecks(puzzle).expect("the ladder solves it");
                let band = self.band(puzzle.n(), difficulty);
                band.is_some_and(|band| band.contains(&number))
            }
        }
    }

    /// The band of the generator that is this filter.
    fn band(self, n: usize, difficulty: Difficulty) -> Option<RangeInclusive<usize>> {
        match self {
            Filter::Band => proposed_band(n, difficulty),
            Filter::Steps => Some(2..=usize::MAX),
            Filter::Rounds => None,
        }
    }

    fn call(self, n: usize, seed: u64, difficulty: Difficulty) -> Result<Filtered, GenerateError> {
        let params = Params {
            band: self.band(n, difficulty),
            ..Params::default()
        };
        let accept = |puzzle: &Puzzle| self.takes(puzzle, difficulty);
        let start = Instant::now();
        let (taken, attempts) = if self == Filter::Rounds {
            let most = params.max_attempts;
            let (puzzle, attempts) = search(n, seed, difficulty, params.terrain, most, accept)?;
            (puzzle.is_some(), attempts)
        } else {
            let found = generate(n, seed, Some(difficulty), &params)?;
            // A call that failed took all attempts, but so can one that did not.
            (found.exact && accept(&found.puzzle), found.attempts)
        };
        Ok(Filtered {
            taken,
            attempts: attempts as usize,
            time: start.elapsed(),
        })
    }
}

/// The calls of `generate` without a filter and with some.
pub fn bands(out: &mut dyn Write, sizes: &[usize], seeds: u64, filters: &[Filter]) -> Result {
    writeln!(
        out,
        "Automatic terrain without a filter and with one, {seeds} seeds\n"
    )?;
    writeln!(
        out,
        "| n | Difficulty | band | in it without | within 5 | within 20 | within 100 \
         | attempts: without, with | ms: median, 95%, without | with |"
    )?;
    writeln!(out, "|---:|---|---|---:|---:|---:|---:|---:|---:|---:|")?;
    for &n in sizes {
        for difficulty in Difficulty::ALL {
            let named = filters.iter().map(|f| (f, f.describe(n, difficulty)));
            let named: Vec<_> = named.filter_map(|(f, name)| Some((f, name?))).collect();
            if named.is_empty() {
                continue;
            }
            let without = timed(n, difficulty, &Params::default(), seeds)?;
            for (filter, name) in named {
                let with: Vec<Filtered> = (0..seeds)
                    .map(|seed| filter.call(n, seed, difficulty))
                    .collect::<Result<_, _>>()?;
                let within = |most| share(&with, |call| call.taken && call.attempts <= most);
                let times = |times: Vec<Duration>| {
                    format!("{}, {}", ms(median(&times)), ms(percentile(&times, 95)))
                };
                writeln!(
                    out,
                    "| {n} | {difficulty} | {name} | {} | {} | {} | {} | {:.2}, {:.2} | {} | {} |",
                    share(&without, |(found, _)| {
                        found.exact && filter.takes(&found.puzzle, difficulty)
                    }),
                    within(5),
                    within(20),
                    within(100),
                    mean(without.iter().map(|(found, _)| found.attempts as usize)),
                    mean(with.iter().map(|call| call.attempts)),
                    times(without.iter().map(|&(_, time)| time).collect()),
                    times(with.iter().map(|call| call.time).collect()),
                )?;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILTERS: [Filter; 3] = [Filter::Band, Filter::Steps, Filter::Rounds];

    /// A call with a filter ends with the puzzle of the call without one if the filter
    /// takes it, and goes on otherwise.
    #[test]
    fn a_filter_makes_a_call_go_on() {
        for difficulty in [Difficulty::Medium, Difficulty::Hard, Difficulty::Expert] {
            for filter in FILTERS {
                let (mut stayed, mut went_on) = (0, 0);
                for (found, _) in timed(6, difficulty, &Params::default(), 25).unwrap() {
                    let seed = stayed + went_on;
                    let call = filter.call(6, seed, difficulty).unwrap();
                    if filter.takes(&found.puzzle, difficulty) {
                        assert!(call.taken);
                        assert_eq!(call.attempts, found.attempts as usize);
                        stayed += 1;
                    } else {
                        assert!(call.attempts > found.attempts as usize);
                        went_on += 1;
                    }
                }
                assert!(stayed > 0 && went_on > 0, "{difficulty} {filter:?}");
            }
        }
    }

    /// One top step is one round, so whatever has two rounds has two top steps.
    #[test]
    fn the_filters_are_what_they_are_called() {
        let mut only_steps = 0;
        for (found, _) in timed(8, Difficulty::Hard, &Params::default(), 30).unwrap() {
            let puzzle = &found.puzzle;
            let number = bottlenecks(puzzle).unwrap();
            let [band, steps, rounds] =
                FILTERS.map(|filter| filter.takes(puzzle, found.difficulty));
            assert_eq!(band, (2..=4).contains(&number));
            assert_eq!(steps, number >= 2);
            assert!(steps || !rounds);
            only_steps += usize::from(steps && !rounds);
        }
        assert!(only_steps > 3, "{only_steps}");
        assert_eq!(Filter::Steps.describe(5, Difficulty::Hard), None);
        assert_eq!(Filter::Steps.describe(6, Difficulty::Easy), None);
    }
}
