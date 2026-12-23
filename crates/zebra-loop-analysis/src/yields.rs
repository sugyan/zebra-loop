//! How often the generator reaches a difficulty.

use std::io::Write;

use zebra_loop_core::Difficulty;
use zebra_loop_generator::{Generated, Params, Terrain, generate};

use crate::Result;
use crate::stats::{mean, percentile, share};

pub fn target_yield(
    out: &mut dyn Write,
    n: usize,
    difficulty: Difficulty,
    samples: u64,
    params: &Params,
) -> Result {
    let mut calls = Vec::new();
    for seed in 0..samples {
        let found = generate(n, seed, Some(difficulty), params)?;
        let outcome = match found.exact {
            true => format!("ok    attempts={}", found.attempts),
            false => format!("fail  best={}", found.difficulty),
        };
        writeln!(out, "seed={seed:>3}  {outcome}")?;
        calls.push(found);
    }
    let reached = calls.iter().filter(|found| found.exact).count();
    writeln!(
        out,
        "\n=== Summary (n={n}, target={difficulty}, terrain={}, samples={samples}, max_attempts={}) ===",
        params.terrain, params.max_attempts
    )?;
    writeln!(
        out,
        "  succeeded: {reached} / {samples}  ({}%)",
        share(&calls, |found| found.exact)
    )?;
    writeln!(out, "  failed:    {}", samples as usize - reached)?;
    let attempts = attempts(&calls);
    writeln!(
        out,
        "  attempts:  {:.2} on average, {} at most",
        mean(attempts.iter().copied()),
        percentile(&attempts, 100)
    )?;
    for most in [1, 5, 20] {
        writeln!(out, "  within {most:>2}: {}%", within(&calls, most))?;
    }
    Ok(())
}

fn attempts(calls: &[Generated]) -> Vec<usize> {
    calls.iter().map(|found| found.attempts as usize).collect()
}

/// The share of the calls that reached the difficulty in so many attempts.
fn within(calls: &[Generated], most: u32) -> String {
    share(calls, |found| found.exact && found.attempts <= most)
}

/// The yield of some calls in a table cell: `reached / at once / attempts`.
pub fn cell<'a>(calls: impl IntoIterator<Item = &'a Generated>) -> String {
    let calls: Vec<Generated> = calls.into_iter().cloned().collect();
    format!(
        "{} / {} / {:.1}",
        share(&calls, |found| found.exact),
        within(&calls, 1),
        mean(attempts(&calls).iter().copied())
    )
}

/// The open terrain and those that `Auto` chooses from.
pub fn terrains(n: usize) -> Vec<Terrain> {
    Terrain::auto(n)
        .iter()
        .map(|&(terrain, _)| terrain)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cell_counts_only_what_reached_the_difficulty() {
        let made = |exact, attempts| Generated {
            exact,
            attempts,
            ..generate(4, 0, None, &Params::default()).unwrap()
        };
        let calls = [made(true, 1), made(true, 3), made(false, 1), made(false, 7)];
        assert_eq!(cell(&calls), "50.0 / 25.0 / 3.0");
        assert_eq!(within(&calls, 3), "50.0");
        assert_eq!(within(&calls, 2), "25.0");
    }

    #[test]
    fn the_open_terrain_is_among_those_of_every_size() {
        for n in zebra_loop_generator::SIZES {
            assert_eq!(terrains(n)[0], Terrain::Open);
        }
    }
}
