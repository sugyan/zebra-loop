//! The measurements behind the README: how often an attempt succeeds, what a call
//! costs, what is left of the clues, and how even the puzzles of a difficulty are.
//!
//! ```text
//! cargo run --release -p zebra-loop-generator --example study -- terrains 8 medium 200
//! cargo run --release -p zebra-loop-generator --example study -- auto 200 6 8 10 12
//! cargo run --release -p zebra-loop-generator --example study -- spread 300 6 8 10 12
//! cargo run --release -p zebra-loop-generator --example study -- bands 300 6 8 10 12
//! ```
//!
//! - `terrains SIZE DIFFICULTY SEEDS`: one row for each terrain: open, and scattered
//!   cells and rocks of 2 or 3 cells up to a sixth of the board.
//! - `auto SEEDS SIZE...`: the automatic terrain, one row for each size and
//!   difficulty.
//! - `spread SEEDS SIZE...`: how much the puzzles of one difficulty differ.
//! - `bands SEEDS SIZE...`: the same calls without a band and with the proposed one.
//!
//! The seeds are 0, 1, 2 and so on, so only the times change from run to run. All
//! rows cover the difficulties that the ladder of the solver reaches. Quartiles and
//! percentiles are the values at that place of the sorted list.

mod support;

use std::error::Error;
use std::time::{Duration, Instant};

use support::{Way, reached_difficulties, way_through};
use zebra_loop_core::{Difficulty, Grid, Line, Puzzle, Rng64, SideId, sub_seed};
use zebra_loop_generator::{
    Generated, Params, Terrain, bottlenecks, full_clues, generate, proposed_band, thin,
};
use zebra_loop_sampler::{Field, LoopTable};
use zebra_loop_solver::logic::{LADDER, rating};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

/// The value at `percent` of the way through the sorted values.
fn percentile<T: Copy + Ord>(values: &[T], percent: usize) -> T {
    let mut values = values.to_vec();
    values.sort_unstable();
    values[(values.len() * percent / 100).min(values.len() - 1)]
}

fn median<T: Copy + Ord>(values: &[T]) -> T {
    percentile(values, 50)
}

/// Minimum, quartiles and maximum.
fn five_numbers(values: &[usize]) -> String {
    let number = |percent| percentile(values, percent).to_string();
    [0, 25, 50, 75, 100].map(number).join(" ")
}

fn ms(time: Duration) -> String {
    format!("{:.1}", time.as_secs_f64() * 1e3)
}

/// How many of 100 items `is` holds for.
fn share<T>(items: &[T], is: impl Fn(&T) -> bool) -> String {
    let count = items.iter().filter(|item| is(item)).count();
    format!("{:.1}", 100.0 * count as f64 / items.len() as f64)
}

fn mean(values: impl ExactSizeIterator<Item = usize>) -> f64 {
    let count = values.len() as f64;
    values.sum::<usize>() as f64 / count
}

// ----- terrains -----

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

fn terrains(n: usize, difficulty: Difficulty, seeds: u64) -> Result<()> {
    let amounts = || (2 + n % 2..=n * n / 6).step_by(2);
    let mut terrains = vec![Terrain::Open];
    terrains.extend(amounts().map(Terrain::Scattered));
    terrains.extend(amounts().map(Terrain::Rocks));

    println!("{n}x{n}, {difficulty}, {seeds} seeds\n");
    println!(
        "| Terrain | tries: median, 95%, max | exact at once | within 5 | within 20 | attempts \
         | ms: median, 95% | terrain, table, thinning |"
    );
    println!("|---|---:|---:|---:|---:|---:|---:|---:|");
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
        println!(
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
        );
        let exact = calls.into_iter().filter(|call| call.generated.exact);
        let puzzles: Vec<Puzzle> = exact.map(|call| call.generated.puzzle).collect();
        rows.push(match puzzles.is_empty() {
            true => format!("| {terrain} | no exact puzzle |"),
            false => format!("| {terrain} | {} |", what_is_left(&puzzles)),
        });
    }
    println!(
        "\nThe exact ones of these puzzles, medians; steps in the order of the ladder: {}.\n",
        LADDER.map(|rung| rung.id).join(", ")
    );
    println!("| Terrain | walls | counts | lines with a count, % | steps | bottlenecks | places |");
    println!("|---|---:|---:|---:|---|---|---:|");
    for row in rows {
        println!("{row}");
    }
    println!();
    Ok(())
}

/// The clues and the steps of some puzzles of one size and difficulty.
fn what_is_left(puzzles: &[Puzzle]) -> String {
    let walls: Vec<usize> = puzzles.iter().map(|p| p.walls().count()).collect();
    let counts: Vec<usize> = puzzles.iter().map(|p| p.counts().count()).collect();
    let ways: Vec<Way> = puzzles.iter().map(way_through).collect();
    let steps = (0..LADDER.len()).map(|position| {
        let steps: Vec<usize> = ways.iter().map(|way| way.steps[position]).collect();
        median(&steps).to_string()
    });
    let numbers: Vec<usize> = ways.iter().map(|way| way.bottlenecks.len()).collect();
    format!(
        "{} | {} | {:.0} | {} | {} | {}",
        median(&walls),
        median(&counts),
        100.0 * mean(counts.iter().copied()) / puzzles[0].grid().n_lines() as f64,
        steps.collect::<Vec<_>>().join(" "),
        five_numbers(&numbers),
        median(&places(&ways)),
    )
}

/// The number of places of every bottleneck of some puzzles.
fn places(ways: &[Way]) -> Vec<usize> {
    let bottlenecks = ways.iter().flat_map(|way| &way.bottlenecks);
    bottlenecks.map(|bottleneck| bottleneck.places).collect()
}

// ----- the automatic terrain -----

/// Results of `generate` with the time of each call.
fn timed(
    n: usize,
    difficulty: Difficulty,
    params: &Params,
    seeds: u64,
) -> Result<Vec<(Generated, Duration)>> {
    (0..seeds)
        .map(|seed| {
            let start = Instant::now();
            let generated = generate(n, seed, Some(difficulty), params)?;
            Ok((generated, start.elapsed()))
        })
        .collect()
}

fn auto(sizes: &[usize], seeds: u64) -> Result<()> {
    println!("Automatic terrain, {seeds} seeds\n");
    println!(
        "| n | Difficulty | exact at once | within 5 | within 20 | within 100 \
         | attempts: mean, max | ms: median, 95%, max | MB |"
    );
    println!("|---:|---|---:|---:|---:|---:|---:|---:|---:|");
    for &n in sizes {
        // The largest table of some boards without a black cell, or with one on a board
        // of odd size: more black cells make it smaller. A state takes 24 bytes.
        let mut rng = Rng64::new(0);
        let mut largest = 0;
        for _ in 0..20 {
            largest = largest.max(Terrain::Open.draw(n, &mut rng)?.n_states() * 24);
        }
        for difficulty in reached_difficulties() {
            let calls = timed(n, difficulty, &Params::default(), seeds)?;
            let within = |most| share(&calls, |(g, _)| g.exact && g.attempts <= most);
            let attempts: Vec<usize> = calls.iter().map(|(g, _)| g.attempts as usize).collect();
            let times: Vec<Duration> = calls.iter().map(|&(_, time)| time).collect();
            println!(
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
            );
        }
    }
    println!();
    Ok(())
}

// ----- how even a difficulty is -----

/// The puzzle with rows and columns exchanged. It is as hard for a person.
fn transposed(puzzle: &Puzzle) -> Puzzle {
    let grid: Grid = puzzle.grid();
    let turn = |cell| {
        let (r, c) = grid.cell_rc(cell);
        grid.cell(c, r)
    };
    let black = (0..grid.n_cells()).map(|cell| puzzle.is_black(turn(cell)));
    let wall = |side: SideId| {
        let (a, b) = grid.side_cells(side);
        let side = grid.side_between(turn(a), turn(b));
        puzzle.has_wall(side.expect("neighbours stay neighbours"))
    };
    let count = |line: Line| {
        puzzle.count(Line {
            vertical: !line.vertical,
            ..line
        })
    };
    Puzzle::new(
        grid.n(),
        black.collect(),
        (0..grid.n_sides()).map(wall).collect(),
        grid.lines().map(count).collect(),
    )
    .expect("the clues are those of a puzzle")
}

fn spread(sizes: &[usize], seeds: u64) -> Result<()> {
    println!("Exact puzzles of the automatic terrain, {seeds} seeds\n");
    println!(
        "| n | Difficulty | bottlenecks: min, quartiles, max | places: quartiles | one place, % \
         | steps: min, quartiles, max | same transposed, % | mean difference |"
    );
    println!("|---:|---|---|---|---:|---|---:|---:|");
    let mut rows = Vec::new();
    for &n in sizes {
        for difficulty in reached_difficulties() {
            let calls = timed(n, difficulty, &Params::default(), seeds)?;
            let puzzles: Vec<Puzzle> = calls
                .into_iter()
                .filter(|(generated, _)| generated.exact)
                .map(|(generated, _)| generated.puzzle)
                .collect();
            if puzzles.is_empty() {
                println!("| {n} | {difficulty} | no exact puzzle |");
                continue;
            }
            let ways: Vec<Way> = puzzles.iter().map(way_through).collect();
            let numbers: Vec<usize> = ways.iter().map(|way| way.bottlenecks.len()).collect();
            let steps: Vec<usize> = ways.iter().map(|way| way.steps.iter().sum()).collect();
            let places = places(&ways);
            let differences: Vec<usize> = puzzles
                .iter()
                .zip(&numbers)
                .map(|(puzzle, &number)| {
                    let turned = bottlenecks(&transposed(puzzle));
                    turned.expect("the ladder solves it").abs_diff(number)
                })
                .collect();
            println!(
                "| {n} | {difficulty} | {} | {} {} {} | {} | {} | {} | {:.1} |",
                five_numbers(&numbers),
                percentile(&places, 25),
                median(&places),
                percentile(&places, 75),
                share(&places, |&places| places == 1),
                five_numbers(&steps),
                share(&differences, |&difference| difference == 0),
                mean(differences.iter().copied()),
            );
            let per_technique = (0..LADDER.len()).map(|position| {
                let steps = ways.iter().map(|way| way.steps[position]);
                format!("{:.1}", mean(steps))
            });
            rows.push(format!(
                "| {n} | {difficulty} | {} |",
                per_technique.collect::<Vec<_>>().join(" | ")
            ));
        }
    }
    println!("\nSteps of each technique, means\n");
    println!(
        "| n | Difficulty | {} |",
        LADDER.map(|rung| rung.id).join(" | ")
    );
    println!("|---:|---|{}", "---:|".repeat(LADDER.len()));
    for row in rows {
        println!("{row}");
    }
    println!();
    Ok(())
}

fn bands(sizes: &[usize], seeds: u64) -> Result<()> {
    println!("Automatic terrain without a band and with the proposed one, {seeds} seeds\n");
    println!(
        "| n | Difficulty | band | in it without | within 5 | within 20 | within 100 \
         | attempts: without, with | ms: median, 95%, without | with |"
    );
    println!("|---:|---|---|---:|---:|---:|---:|---:|---:|---:|");
    for &n in sizes {
        for difficulty in reached_difficulties() {
            let Some(band) = proposed_band(n, difficulty) else {
                continue;
            };
            let holds = |generated: &Generated| {
                let number = bottlenecks(&generated.puzzle).expect("the ladder solves it");
                generated.exact && band.contains(&number)
            };
            let banded = Params {
                band: Some(band.clone()),
                ..Params::default()
            };
            let without = timed(n, difficulty, &Params::default(), seeds)?;
            let with = timed(n, difficulty, &banded, seeds)?;
            let within = |most| share(&with, |(g, _)| g.attempts <= most && holds(g));
            let attempts = |calls: &[(Generated, Duration)]| {
                mean(calls.iter().map(|(g, _)| g.attempts as usize))
            };
            let times = |calls: &[(Generated, Duration)]| {
                let times: Vec<Duration> = calls.iter().map(|&(_, time)| time).collect();
                format!("{}, {}", ms(median(&times)), ms(percentile(&times, 95)))
            };
            println!(
                "| {n} | {difficulty} | {} to {} | {} | {} | {} | {} | {:.2}, {:.2} | {} | {} |",
                band.start(),
                band.end(),
                share(&without, |(generated, _)| holds(generated)),
                within(5),
                within(20),
                within(100),
                attempts(&without),
                attempts(&with),
                times(&without),
                times(&with),
            );
        }
    }
    println!();
    Ok(())
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let sizes = |sizes: &[&str]| -> Result<Vec<usize>> {
        Ok(sizes
            .iter()
            .map(|n| n.parse())
            .collect::<std::result::Result<_, _>>()?)
    };
    match args[..] {
        ["terrains", n, difficulty, seeds] => {
            terrains(n.parse()?, difficulty.parse()?, seeds.parse()?)
        }
        ["auto", seeds, ref ns @ ..] => auto(&sizes(ns)?, seeds.parse()?),
        ["spread", seeds, ref ns @ ..] => spread(&sizes(ns)?, seeds.parse()?),
        ["bands", seeds, ref ns @ ..] => bands(&sizes(ns)?, seeds.parse()?),
        _ => Err(
            "usage: study terrains SIZE DIFFICULTY SEEDS | auto SEEDS SIZE... \
                  | spread SEEDS SIZE... | bands SEEDS SIZE..."
                .into(),
        ),
    }
}
