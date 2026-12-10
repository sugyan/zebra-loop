//! Timings on 8x8 and 10x10 boards. Not part of the default test run:
//!
//! ```text
//! cargo test -p lab-engine --release --test timing -- --ignored --nocapture
//! ```
//!
//! Solved boards come from `solve_random` on clue-free puzzles. Each board is
//! dressed with clues of one family, and the clue set is then thinned out by a
//! removal loop that keeps the puzzle solvable within a bound, which is the
//! use `solvable_within` is made for. Every call of the loop is timed.

mod common;

use std::time::{Duration, Instant};

use common::*;
use lab_core::{Clue, Loop, Puzzle, Rng64};
use lab_engine::agnostic::{Tier, UNBOUNDED, solvable_within, trace};
use lab_engine::{Rules, is_unique, solve, solve_random};

const BASES: [(&str, Rules); 3] = [
    ("BASIC", Rules::BASIC),
    ("FLOW", Rules::FLOW),
    ("ALL", Rules::ALL),
];
const BOUNDS: [(&str, Option<u8>); 4] = [
    ("None", None),
    ("1", Some(1)),
    ("2", Some(2)),
    ("4", Some(4)),
];

/// Call times of one kind, with the usual summary.
#[derive(Default)]
struct Times(Vec<Duration>);

impl Times {
    fn time<R>(&mut self, run: impl FnOnce() -> R) -> R {
        let start = Instant::now();
        let result = run();
        self.0.push(start.elapsed());
        result
    }

    /// `calls`, mean, median, 95th percentile and maximum in microseconds.
    fn summary(&mut self) -> String {
        if self.0.is_empty() {
            return "no calls".to_string();
        }
        self.0.sort();
        let micros = |d: Duration| d.as_secs_f64() * 1e6;
        let total: Duration = self.0.iter().sum();
        let at = |q: usize| micros(self.0[(self.0.len() - 1) * q / 100]);
        format!(
            "{:6} calls  mean {:9.1}  median {:9.1}  p95 {:9.1}  max {:9.1} us",
            self.0.len(),
            micros(total) / self.0.len() as f64,
            at(50),
            at(95),
            at(100),
        )
    }
}

/// `count` solved boards of size `n`, with the time each one took.
fn solved_boards(n: usize, count: usize, seed: u64) -> (Vec<Loop>, Times) {
    let mut rng = Rng64::new(seed);
    let mut times = Times::default();
    let open = board(n, &[]);
    let loops = (0..count)
        .map(|_| {
            let lp = times.time(|| solve_random(&open, &mut rng));
            lp.expect("an even board has a loop")
        })
        .collect();
    (loops, times)
}

/// The clue families the timings are taken on: every clue of one kind, or a
/// random mix of all kinds.
fn families(lp: &Loop, rng: &mut Rng64) -> Vec<(&'static str, Vec<Clue>)> {
    let sides = open_sides(lp);
    let one_ways = sides.iter().map(|&s| one_way_clue(lp, s, rng)).collect();
    let mut posts = post_clues(lp);
    posts.extend(line_count_clues(lp));
    let mixed = random_clues(lp, rng, 5 * lp.n);
    vec![
        ("walls", wall_clues(lp)),
        ("one-ways", one_ways),
        ("arrows", arrow_clues(lp)),
        ("posts", posts),
        ("mixed", mixed),
    ]
}

/// Adds walls on unused sides, a few at a time, until `enough` holds.
fn add_walls(puzzle: &mut Puzzle, lp: &Loop, rng: &mut Rng64, enough: impl Fn(&Puzzle) -> bool) {
    let mut walls = wall_clues(lp);
    rng.shuffle(&mut walls);
    while !enough(puzzle) {
        let more = walls.len().min(3);
        assert!(
            more > 0,
            "every wall is in place and it is still not enough"
        );
        puzzle.clues.extend(walls.drain(..more));
    }
}

/// Removes every clue the puzzle can spare while it stays solvable within
/// `bound`, trying the clues in random order.
fn thin_out(
    puzzle: &mut Puzzle,
    base: Rules,
    bound: Option<u8>,
    rng: &mut Rng64,
    times: &mut Times,
) {
    let mut order: Vec<usize> = (0..puzzle.clues.len()).collect();
    rng.shuffle(&mut order);
    // Removing in descending position keeps the earlier positions valid.
    let mut kept = vec![true; puzzle.clues.len()];
    let all = puzzle.clues.clone();
    for position in order {
        kept[position] = false;
        puzzle.clues = (0..all.len())
            .filter(|&i| kept[i])
            .map(|i| all[i].clone())
            .collect();
        if !times.time(|| solvable_within(puzzle, base, bound)) {
            kept[position] = true;
        }
    }
    puzzle.clues = (0..all.len())
        .filter(|&i| kept[i])
        .map(|i| all[i].clone())
        .collect();
}

fn time_boards(n: usize, count: usize, seed: u64) {
    let (loops, mut board_times) = solved_boards(n, count, seed);
    println!(
        "{n}x{n} solve_random, clue-free:        {}",
        board_times.summary()
    );

    let mut rng = Rng64::new(seed ^ 0x5eed);
    let mut removal: Vec<Vec<Times>> = (0..BASES.len())
        .map(|_| (0..BOUNDS.len()).map(|_| Times::default()).collect())
        .collect();
    let mut on_thinned: Vec<Vec<Times>> = (0..BASES.len())
        .map(|_| (0..BOUNDS.len()).map(|_| Times::default()).collect())
        .collect();
    let mut solve_full = Times::default();
    let mut solve_thinned = Times::default();
    let mut solve_short = Times::default();
    let mut trace_times = Times::default();
    let mut tiers = [0usize; 6];
    let mut clue_counts: Vec<(usize, usize)> = Vec::new();
    for lp in &loops {
        for (family, clues) in families(lp, &mut rng) {
            let mut full = with_clues(&board(n, &[]), clues);
            add_walls(&mut full, lp, &mut rng, is_unique);
            let found = solve_full.time(|| solve(&full, 2));
            assert_eq!(found.loops, std::slice::from_ref(lp), "{family}");
            for (b, (_, base)) in BASES.into_iter().enumerate() {
                for (d, (_, bound)) in BOUNDS.into_iter().enumerate() {
                    let mut puzzle = full.clone();
                    add_walls(&mut puzzle, lp, &mut rng, |p| {
                        solvable_within(p, base, bound)
                    });
                    let before = puzzle.clues.len();
                    thin_out(&mut puzzle, base, bound, &mut rng, &mut removal[b][d]);
                    clue_counts.push((before, puzzle.clues.len()));
                    assert!(solvable_within(&puzzle, base, bound), "{family}");
                    // The thinned puzzle at every bound, and one clue short.
                    for (e, (_, other)) in BOUNDS.into_iter().enumerate() {
                        on_thinned[b][e].time(|| solvable_within(&puzzle, base, other));
                    }
                    assert_eq!(solve_thinned.time(|| solve(&puzzle, 2)).loops.len(), 1);
                    let found = trace_times.time(|| trace(&puzzle, base, Some(UNBOUNDED)));
                    tiers[Tier::ALL.iter().position(|&t| t == found.tier).unwrap()] += 1;
                    if let Some(clue) = puzzle.clues.pop() {
                        solve_short.time(|| solve(&puzzle, 2));
                        puzzle.clues.push(clue);
                    }
                }
            }
        }
    }
    let (before, after): (usize, usize) = clue_counts
        .iter()
        .fold((0, 0), |(b, a), &(x, y)| (b + x, a + y));
    println!(
        "{n}x{n} puzzles: {} thinned, {:.1} clues before and {:.1} after on average; tiers P/D1/D2/D4/DINF/XX {tiers:?}",
        clue_counts.len(),
        before as f64 / clue_counts.len() as f64,
        after as f64 / clue_counts.len() as f64,
    );
    println!(
        "{n}x{n} solve(limit 2), full clue set:     {}",
        solve_full.summary()
    );
    println!(
        "{n}x{n} solve(limit 2), thinned:           {}",
        solve_thinned.summary()
    );
    println!(
        "{n}x{n} solve(limit 2), one clue short:    {}",
        solve_short.summary()
    );
    println!(
        "{n}x{n} trace(unbounded), thinned:         {}",
        trace_times.summary()
    );
    for (b, (base, _)) in BASES.into_iter().enumerate() {
        for (d, (bound, _)) in BOUNDS.into_iter().enumerate() {
            println!(
                "{n}x{n} solvable_within {base:5} max_depth {bound:4} in the removal loop: {}",
                removal[b][d].summary()
            );
        }
    }
    for (b, (base, _)) in BASES.into_iter().enumerate() {
        for (d, (bound, _)) in BOUNDS.into_iter().enumerate() {
            println!(
                "{n}x{n} solvable_within {base:5} max_depth {bound:4} on thinned puzzles:  {}",
                on_thinned[b][d].summary()
            );
        }
    }
}

#[test]
#[ignore = "timing; run with --release -- --ignored --nocapture"]
fn timing_8x8() {
    time_boards(8, 6, 8);
}

#[test]
#[ignore = "timing; run with --release -- --ignored --nocapture"]
fn timing_10x10() {
    time_boards(10, 4, 10);
}

/// A smoke test of the same pipeline on a small board, so that the timing code
/// cannot rot unnoticed.
#[test]
fn the_pipeline_runs_on_a_small_board() {
    let (loops, _) = solved_boards(6, 2, 6);
    let mut rng = Rng64::new(66);
    for lp in &loops {
        assert!(lp.validate().is_ok());
        for (family, clues) in families(lp, &mut rng) {
            let mut puzzle = with_clues(&board(6, &[]), clues);
            add_walls(&mut puzzle, lp, &mut rng, is_unique);
            add_walls(&mut puzzle, lp, &mut rng, |p| {
                solvable_within(p, Rules::ALL, Some(2))
            });
            thin_out(
                &mut puzzle,
                Rules::ALL,
                Some(2),
                &mut rng,
                &mut Times::default(),
            );
            assert!(solvable_within(&puzzle, Rules::ALL, Some(2)), "{family}");
            assert!(solvable_within(&puzzle, Rules::ALL, Some(4)), "{family}");
            assert_eq!(
                solve(&puzzle, 2).loops,
                std::slice::from_ref(lp),
                "{family}"
            );
            // Thinned out: no clue can go.
            for index in 0..puzzle.clues.len() {
                let mut short = puzzle.clone();
                short.clues.remove(index);
                assert!(!solvable_within(&short, Rules::ALL, Some(2)), "{family}");
            }
        }
    }
}
