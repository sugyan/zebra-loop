//! The measurements of the README's Cost section. Not part of the default test
//! run:
//!
//! ```text
//! cargo test -p zebra-loop-solver --release --test timing -- --ignored --nocapture
//! ```
//!
//! The puzzles are those of `tests/data/lab.txt` that have exactly one solution,
//! most of them with no clue to spare.

use std::hint::black_box;
use std::time::{Duration, Instant};

use zebra_loop_core::Puzzle;
use zebra_loop_solver::engine::{Rules, State, propagate};
use zebra_loop_solver::exact::{is_unique, solve};

/// The puzzles of size `n` with one solution.
fn unique_puzzles(n: usize) -> Vec<Puzzle> {
    include_str!("data/lab.txt")
        .lines()
        .filter(|line| !line.starts_with('#'))
        .map(|line| Puzzle::from_compact(line.split(' ').next().unwrap()).unwrap())
        .filter(|puzzle| puzzle.n() == n && is_unique(puzzle))
        .collect()
}

/// Mean, median and maximum over the puzzles of the time that `run` takes, each
/// the mean of a number of calls, in microseconds.
fn time(puzzles: &[Puzzle], run: impl Fn(&Puzzle)) -> String {
    const CALLS: u32 = 50;
    let mut times: Vec<Duration> = puzzles
        .iter()
        .map(|puzzle| {
            let start = Instant::now();
            for _ in 0..CALLS {
                run(black_box(puzzle));
            }
            start.elapsed() / CALLS
        })
        .collect();
    times.sort();
    let micros = |time: Duration| time.as_secs_f64() * 1e6;
    let mean = micros(times.iter().sum()) / times.len() as f64;
    let (median, max) = (times[times.len() / 2], times[times.len() - 1]);
    format!("{mean:.1} / {:.1} / {:.1}", micros(median), micros(max))
}

#[test]
#[ignore = "timing; run with --release -- --ignored --nocapture"]
fn timing() {
    println!("mean / median / maximum in microseconds");
    for n in [4, 6, 8, 10] {
        let puzzles = unique_puzzles(n);
        println!("{n}x{n}, {} puzzles", puzzles.len());
        let new = time(&puzzles, |puzzle| {
            black_box(State::new(puzzle));
        });
        println!("  State::new        {new}");
        for (name, rules) in [
            ("BASIC", Rules::BASIC),
            ("FLOW", Rules::FLOW),
            ("ALL", Rules::ALL),
        ] {
            let both = time(&puzzles, |puzzle| {
                let _ = black_box(propagate(&mut State::new(puzzle), rules));
            });
            println!("  and propagate {name:5} {both}");
        }
        let search = time(&puzzles, |puzzle| {
            black_box(solve(puzzle, 2));
        });
        println!("  solve, limit 2    {search}");
    }
}
