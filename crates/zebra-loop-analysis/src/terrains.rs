//! What each terrain costs and gives.

use std::io::Write;
use std::time::{Duration, Instant};

use zebra_loop_core::{Difficulty, Puzzle, Rng64, sub_seed};
use zebra_loop_generator::{Generated, Params, Terrain, full_clues, generate, thin};
use zebra_loop_sampler::{Field, LoopTable};
use zebra_loop_solver::logic::{LADDER, rating, trace};

use crate::Result;
use crate::puzzles::Way;
use crate::stats::{five_numbers, mean, median, ms, percentile, share};

/// A call of `generate` taken apart.
struct Call {
    generated: Generated,
    /// For every attempt, how many sets of black cells it took to find a loop.
    tries: Vec<usize>,
    /// Drawing the sets that leave no loop, and the one that does.
    terrain: Duration,
    /// The loop table of the board, and one draw from it.
    table: Duration,
    /// Thinning and rating.
    thinning: Duration,
}

/// Does what `generate` does and takes the time of each part.
///
/// Only for terrains on which every attempt finds a board with a loop. `generate` gives an
/// attempt up after 10,000 sets of black cells, while this goes on until one leaves a
/// loop. [`terrains`] stays far below the boards where that makes a difference: it goes up
/// to a sixth of black cells.
fn call(n: usize, seed: u64, difficulty: Difficulty, params: &Params) -> Result<Call> {
    let generated = generate(n, seed, Some(difficulty), params)?;
    let mut tries = Vec::new();
    let [mut terrain, mut table, mut thinning] = [Duration::ZERO; 3];
    for attempt in 0..generated.attempts {
        let mut rng = Rng64::new(sub_seed(seed, u64::from(attempt)));
        let chosen = params.terrain.choose(n, &mut rng);
        let mut tried = 0;
        let loops = loop {
            let start = Instant::now();
            let black = chosen.candidate(n, &mut rng).ok_or("no black cells")?;
            terrain += start.elapsed();
            tried += 1;
            let start = Instant::now();
            let loops = LoopTable::new(&Field::with_black(n, black));
            let time = start.elapsed();
            if loops.count() > 0 {
                table += time;
                break loops;
            }
            terrain += time;
        };
        tries.push(tried);
        let start = Instant::now();
        let solution = loops.sample(&mut rng).ok_or("no loop")?;
        table += start.elapsed();
        let start = Instant::now();
        let puzzle = thin(&full_clues(&solution), difficulty, &mut rng);
        let reached = rating(&puzzle);
        thinning += start.elapsed();
        if attempt + 1 == generated.attempts && generated.exact {
            assert_eq!((&puzzle, reached), (&generated.puzzle, Some(difficulty)));
        }
    }
    Ok(Call {
        generated,
        tries,
        terrain,
        table,
        thinning,
    })
}

pub fn terrains(out: &mut dyn Write, n: usize, difficulty: Difficulty, seeds: u64) -> Result {
    let amounts = || (2 + n % 2..=n * n / 6).step_by(2);
    let mut terrains = vec![Terrain::Open];
    terrains.extend(amounts().map(Terrain::Scattered));
    terrains.extend(amounts().map(Terrain::Rocks));

    writeln!(out, "{n}x{n}, {difficulty}, {seeds} seeds\n")?;
    writeln!(
        out,
        "| Terrain | tries: median, 95%, max | exact at once | within 5 | within 20 | attempts \
         | ms: median, 95% | terrain, table, thinning |"
    )?;
    writeln!(out, "|---|---:|---:|---:|---:|---:|---:|---:|")?;
    let mut rows = Vec::new();
    for terrain in terrains {
        let params = Params {
            terrain,
            max_attempts: 20,
            ..Params::default()
        };
        let calls: Vec<Call> = (0..seeds)
            .map(|seed| call(n, seed, difficulty, &params))
            .collect::<Result<_>>()?;
        let tries: Vec<usize> = calls.iter().flat_map(|call| call.tries.clone()).collect();
        let within = |most| {
            share(&calls, |call| {
                call.generated.exact && call.generated.attempts <= most
            })
        };
        let times = |time: fn(&Call) -> Duration| calls.iter().map(time).collect::<Vec<_>>();
        let whole = times(|call| call.terrain + call.table + call.thinning);
        writeln!(
            out,
            "| {terrain} | {}, {}, {} | {} | {} | {} | {:.2} | {}, {} | {}, {}, {} |",
            median(&tries),
            percentile(&tries, 95),
            percentile(&tries, 100),
            within(1),
            within(5),
            within(20),
            mean(calls.iter().map(|call| call.generated.attempts as usize)),
            ms(median(&whole)),
            ms(percentile(&whole, 95)),
            ms(median(&times(|call| call.terrain))),
            ms(median(&times(|call| call.table))),
            ms(median(&times(|call| call.thinning))),
        )?;
        let exact = calls.into_iter().filter(|call| call.generated.exact);
        let puzzles: Vec<Puzzle> = exact.map(|call| call.generated.puzzle).collect();
        rows.push(match puzzles.is_empty() {
            true => format!("| {terrain} | no exact puzzle |"),
            false => format!("| {terrain} | {} |", what_is_left(&puzzles)),
        });
    }
    writeln!(
        out,
        "\nThe exact ones of these puzzles, medians; steps in the order of the ladder: {}.\n",
        LADDER.map(|rung| rung.id).join(", ")
    )?;
    writeln!(
        out,
        "| Terrain | walls | counts | lines with a count, % | steps | bottlenecks | places |"
    )?;
    writeln!(out, "|---|---:|---:|---:|---|---|---:|")?;
    for row in rows {
        writeln!(out, "{row}")?;
    }
    writeln!(out)?;
    Ok(())
}

/// The clues and the steps of some puzzles of one size and difficulty.
fn what_is_left(puzzles: &[Puzzle]) -> String {
    let walls: Vec<usize> = puzzles.iter().map(|p| p.walls().count()).collect();
    let counts: Vec<usize> = puzzles.iter().map(|p| p.counts().count()).collect();
    let ways: Vec<Way> = puzzles
        .iter()
        .map(|puzzle| Way::along(puzzle, &trace(puzzle)))
        .collect();
    let steps = (0..LADDER.len()).map(|position| {
        let steps: Vec<usize> = ways.iter().map(|way| way.steps[position]).collect();
        median(&steps).to_string()
    });
    let numbers: Vec<usize> = ways.iter().map(|way| way.places.len()).collect();
    let places: Vec<usize> = ways.iter().flat_map(|way| way.places.clone()).collect();
    format!(
        "{} | {} | {:.0} | {} | {} | {}",
        median(&walls),
        median(&counts),
        100.0 * mean(counts.iter().copied()) / puzzles[0].grid().n_lines() as f64,
        steps.collect::<Vec<_>>().join(" "),
        five_numbers(&numbers),
        median(&places),
    )
}
