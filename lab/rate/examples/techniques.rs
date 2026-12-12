//! Timings and technique statistics on thinned puzzles of every clue family.
//!
//! ```text
//! cargo run --release -p lab-rate --example techniques [puzzles per family and size] [seed]
//! ```
//!
//! For each family (walls; posts, one-way sides, line counts or lakes, each
//! with walls) and each board size, a loop is sampled, every clue of the
//! family is derived from it, and the clues are removed in random order while
//! the engine still solves the puzzle with its preset rules and what-ifs of
//! depth two. On these puzzles the example reports:
//!
//! - the time of one call of `solvable` under each preset, and how many of
//!   the puzzles the preset solves;
//! - the time per call of `solvable` under `MEDIUM` while the full clue set
//!   of the same board is thinned under that preset, which is what a
//!   generator does;
//! - the time of a trace with the full ladder, the number of steps of each
//!   technique in it, and the share of puzzles solved without a what-if.
//!
//! The puzzles depend only on the seed; the times depend on the machine.

#[path = "../tests/common/mod.rs"]
mod common;

use std::cell::Cell;
use std::time::{Duration, Instant};

use common::{Family, full_clues, puzzle_of, sample, thin};
use lab_core::{Puzzle, Rng64};
use lab_engine::{Rules, agnostic};
use lab_rate::{Cap, LADDER, MEDIUM, PRESETS, Technique, solvable, trace};

/// Mean, median and maximum of a list of times, in microseconds.
fn spread(times: &mut [f64]) -> (f64, f64, f64) {
    times.sort_by(f64::total_cmp);
    let mean = times.iter().sum::<f64>() / times.len() as f64;
    (mean, times[times.len() / 2], times[times.len() - 1])
}

/// The time of one call in microseconds: calls are timed in batches of at
/// least a third of a millisecond, after one call to warm up, and the
/// fastest of seven batches counts. That keeps other work on the machine out
/// of the figure.
fn time_per_call(mut call: impl FnMut()) -> f64 {
    call();
    let mut best = f64::INFINITY;
    for _ in 0..7 {
        let start = Instant::now();
        let mut calls = 0u32;
        while calls < 2 || start.elapsed() < Duration::from_micros(330) {
            call();
            calls += 1;
        }
        best = best.min(start.elapsed().as_secs_f64() * 1e6 / f64::from(calls));
    }
    best
}

/// A puzzle of the family with its clues in random order, not yet thinned.
fn full_puzzle(n: usize, index: usize, family: Family, rng: &mut Rng64) -> (Puzzle, Vec<usize>) {
    let lp = sample(n, 2 * (index % 3), rng);
    let puzzle = puzzle_of(&lp, full_clues(&lp, family, rng));
    let mut order: Vec<usize> = (0..puzzle.clues.len()).collect();
    rng.shuffle(&mut order);
    (puzzle, order)
}

fn main() {
    let mut args = std::env::args().skip(1);
    let per_cell: usize = args.next().map_or(50, |arg| arg.parse().expect("a count"));
    let seed: u64 = args.next().map_or(2024, |arg| arg.parse().expect("a seed"));
    println!("{per_cell} puzzles per family and size, seed {seed}; times in microseconds");
    for n in [8, 10] {
        for (f, family) in Family::ALL.into_iter().enumerate() {
            let mut rng = Rng64::new(seed + 100 * n as u64 + f as u64);
            let mut solve_times = vec![Vec::new(); PRESETS.len()];
            let mut solved = vec![0usize; PRESETS.len()];
            let mut thinning_times = Vec::new();
            let mut thinning_calls = 0usize;
            let mut trace_times = Vec::new();
            let mut steps = [0usize; Technique::COUNT];
            let mut highest = [0usize; Technique::COUNT + 1];
            let mut without_what_if = 0usize;
            let mut clues = 0usize;
            for index in 0..per_cell {
                let (full, order) = full_puzzle(n, index, family, &mut rng);

                // The generator's workload: thinning under the preset itself.
                let calls = Cell::new(0usize);
                let mut fastest = f64::INFINITY;
                for _ in 0..3 {
                    calls.set(0);
                    let mut generated = full.clone();
                    let start = Instant::now();
                    thin(&mut generated, &order, |puzzle| {
                        calls.set(calls.get() + 1);
                        solvable(puzzle, MEDIUM.cap)
                    });
                    fastest = fastest.min(start.elapsed().as_secs_f64() * 1e6);
                }
                thinning_times.push(fastest / calls.get() as f64);
                thinning_calls += calls.get();

                // The puzzle of the measurements.
                let mut puzzle = full;
                thin(&mut puzzle, &order, |puzzle| {
                    agnostic::solvable_within(puzzle, Rules::ALL, Some(2))
                });
                clues += puzzle.clues.len();
                for (p, preset) in PRESETS.iter().enumerate() {
                    solved[p] += usize::from(solvable(&puzzle, preset.cap));
                    solve_times[p].push(time_per_call(|| {
                        std::hint::black_box(solvable(&puzzle, preset.cap));
                    }));
                }
                trace_times.push(time_per_call(|| {
                    std::hint::black_box(trace(&puzzle, Cap::FULL));
                }));
                let full_trace = trace(&puzzle, Cap::FULL);
                for count in &full_trace.counts {
                    steps[count.technique.index()] += count.steps;
                }
                highest[full_trace.highest_position()] += 1;
                without_what_if += usize::from(full_trace.solved && !full_trace.uses_what_if());
            }

            let per = |total: usize| total as f64 / per_cell as f64;
            println!();
            println!(
                "== {n}x{n}, {}: {:.1} clues per puzzle",
                family.name(),
                per(clues)
            );
            for (p, preset) in PRESETS.iter().enumerate() {
                let (mean, median, worst) = spread(&mut solve_times[p]);
                println!(
                    "solvable {:<7} mean {mean:8.1}  median {median:8.1}  worst {worst:8.1}  solves {:3.0}%",
                    preset.id,
                    100.0 * per(solved[p])
                );
            }
            let (mean, median, worst) = spread(&mut thinning_times);
            println!(
                "thinning under medium, per call: mean {mean:8.1}  median {median:8.1}  worst {worst:8.1}  ({:.0} calls per puzzle)",
                per(thinning_calls)
            );
            let (mean, median, worst) = spread(&mut trace_times);
            println!("full trace       mean {mean:8.1}  median {median:8.1}  worst {worst:8.1}");
            println!(
                "solved without a what-if: {:.0}%",
                100.0 * per(without_what_if)
            );
            print!("steps per puzzle:");
            for entry in &LADDER {
                print!(" {} {:.1}", entry.id, per(steps[entry.technique.index()]));
            }
            println!();
            print!("highest technique:");
            for entry in &LADDER {
                let count = highest[entry.technique.position()];
                if count > 0 {
                    print!(" {} {count}", entry.id);
                }
            }
            println!();
        }
    }
}
