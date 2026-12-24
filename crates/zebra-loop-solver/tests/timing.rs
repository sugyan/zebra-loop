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
use zebra_loop_solver::exact::{OutOfNodes, PATIENCE, is_unique, solve, solve_within};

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

/// What a node of the search costs: on puzzles that keep it busy, before it runs
/// out of patience and once it probes.
#[test]
#[ignore = "timing; run with --release -- --ignored --nocapture"]
fn nodes() {
    let open = |n: usize, black: &[usize], count: Option<u8>| {
        let (mut vertical, horizontal) = (vec![None; n - 1], vec![None; n - 1]);
        vertical[n / 2 - 1] = count;
        Puzzle::from_ids(n, black, &[], &vertical, &horizontal).unwrap()
    };
    let boards = [
        ("8x8, no clue", open(8, &[], None)),
        ("10x10, no clue", open(10, &[], None)),
        (
            "10x10, the middle line crossed twice",
            open(10, &[], Some(2)),
        ),
        (
            "12x12, eight black cells",
            open(12, &[13, 18, 40, 41, 54, 79, 116, 137], None),
        ),
    ];
    println!("microseconds per node, of the first nodes of a search for every solution");
    for (name, puzzle) in &boards {
        for max_nodes in [u64::from(PATIENCE), 2_000, 20_000] {
            let start = Instant::now();
            let (Ok(found) | Err(OutOfNodes(found))) =
                black_box(solve_within(puzzle, usize::MAX, max_nodes));
            let micros = start.elapsed().as_secs_f64() * 1e6;
            println!(
                "{name}: {:.1} for {} nodes, {} solutions",
                micros / found.nodes as f64,
                found.nodes,
                found.solutions.len()
            );
        }
    }
    println!("10x10 puzzles of tests/data/lab.txt, all nodes of a search for two solutions");
    let mut costs: Vec<(f64, u64)> = include_str!("data/lab.txt")
        .lines()
        .filter(|line| line.starts_with("z1.10."))
        .map(|line| Puzzle::from_compact(line.split(' ').next().unwrap()).unwrap())
        .filter_map(|puzzle| {
            let start = Instant::now();
            let nodes = black_box(solve(&puzzle, 2)).nodes;
            let micros = start.elapsed().as_secs_f64() * 1e6;
            (nodes >= 20).then_some((micros / nodes as f64, nodes))
        })
        .collect();
    costs.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (micros, nodes) in costs {
        println!("  {micros:.1} for {nodes} nodes");
    }
}
