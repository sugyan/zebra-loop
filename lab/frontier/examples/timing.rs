//! Timings and sizes of the frontier method on open boards.
//!
//! ```text
//! cargo run --release -p lab-frontier --example timing -- 6 8 10 12
//! ```
//!
//! Prints one line per board size: the number of loops, the size of the automaton,
//! and the time and memory for counting, for building a `LoopTable` and for drawing
//! one loop from it. Without arguments the sizes 6, 8, 10 and 12 are measured.
//!
//! The memory columns are estimates from the number of states: counting keeps two
//! layers of at most `peak` states at 56 bytes each (state, two counts, two moves);
//! a table keeps 24 bytes per state.

use std::time::{Duration, Instant};

use lab_core::Rng64;
use lab_frontier::{Board, LoopTable, count_loops_with_stats};

/// The shortest of `runs` timings of `f`, and its last result.
fn best_of<T>(runs: usize, mut f: impl FnMut() -> T) -> (Duration, T) {
    let mut best: Option<(Duration, T)> = None;
    for _ in 0..runs {
        let start = Instant::now();
        let value = f();
        let elapsed = start.elapsed();
        let shortest = best.map_or(elapsed, |(time, _)| time.min(elapsed));
        best = Some((shortest, value));
    }
    best.expect("at least one run")
}

fn ms(time: Duration) -> f64 {
    time.as_secs_f64() * 1e3
}

fn mib(bytes: usize) -> f64 {
    bytes as f64 / (1024.0 * 1024.0)
}

fn main() {
    let mut sizes: Vec<usize> = std::env::args()
        .skip(1)
        .map(|arg| arg.parse().expect("board sizes are numbers"))
        .collect();
    if sizes.is_empty() {
        sizes = vec![6, 8, 10, 12];
    }
    println!(
        "{:>2} {:>36} | {:>7} {:>10} {:>9} {:>6} | {:>10} {:>9} {:>7} | {:>7}",
        "n", "loops", "peak", "reached", "count ms", "MiB", "kept", "table ms", "MiB", "draw us"
    );
    for n in sizes {
        let board = Board::open(n);
        let runs = if n <= 10 { 20 } else { 1 };
        let (count_time, (loops, stats)) = best_of(runs, || count_loops_with_stats(&board));
        let (table_time, table) = best_of(runs, || LoopTable::new(&board));
        assert_eq!(table.count(), loops);

        let mut rng = Rng64::new(n as u64);
        let draws = 10_000u32;
        let start = Instant::now();
        let mut crossed = 0usize;
        for _ in 0..draws {
            if let Some(lp) = table.sample(&mut rng) {
                crossed += lp.lines.iter().filter(|&&line| line).count();
            }
        }
        let draw_time = start.elapsed() / draws;
        // A loop crosses as many sides as it has cells.
        assert!(loops == 0 || crossed == draws as usize * n * n);

        println!(
            "{:>2} {:>36} | {:>7} {:>10} {:>9.3} {:>6.1} | {:>10} {:>9.3} {:>7.1} | {:>7.2}",
            n,
            loops,
            stats.peak_states,
            stats.total_states,
            ms(count_time),
            mib(stats.peak_states * 56),
            table.n_states(),
            ms(table_time),
            mib(table.n_states() * 24),
            draw_time.as_secs_f64() * 1e6
        );
    }
}
