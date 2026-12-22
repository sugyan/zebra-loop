//! What the ladder of the logic solver gives on thinned puzzles.
//!
//! ```text
//! cargo run --release -p zebra-loop-solver --example ladder -- 100
//! ```
//!
//! For each kind of board, that many solved boards are drawn (20 without an
//! argument). Each is dressed with every line count and with a wall on every side
//! between two open cells that the loop does not cross. Then every clue is tried
//! once, the walls in random order before the counts in random order, and stays
//! away if the techniques of the cap solve the puzzle without it. There are
//! [`ATTEMPTS`] orders per board and cap. A puzzle is *exact* if the cap below does
//! not solve it.
//!
//! Prints for each kind of board and cap how many boards and attempts gave an
//! exact puzzle, and for the exact puzzles the median numbers of walls and counts,
//! the steps of each technique per puzzle, and in how many of 100 puzzles the
//! technique has a step; then the times. The seeds are fixed, so only the times
//! change from run to run.

use std::time::{Duration, Instant};

use zebra_loop_core::{Difficulty, Line, Puzzle, Rng64, SideId, Solution, sub_seed};
use zebra_loop_sampler::sample_solution;
use zebra_loop_solver::logic::{LADDER, solvable, trace};

const KINDS: [(usize, usize); 4] = [(8, 0), (8, 2), (10, 0), (10, 2)];
/// The caps that the techniques so far can tell apart, each with the one below.
const CAPS: [(Difficulty, Option<Difficulty>); 3] = [
    (Difficulty::Easy, None),
    (Difficulty::Medium, Some(Difficulty::Easy)),
    (Difficulty::Hard, Some(Difficulty::Medium)),
];
const ATTEMPTS: u64 = 3;

/// The clues of a puzzle that is being thinned.
#[derive(Clone)]
struct Clues {
    n: usize,
    black: Vec<bool>,
    walls: Vec<bool>,
    counts: Vec<Option<u8>>,
}

impl Clues {
    /// Every clue that can be read off `lp`.
    fn of(lp: &Solution) -> Clues {
        let grid = lp.grid();
        let wall = |side: SideId| {
            let (a, b) = grid.side_cells(side);
            !lp.has_line(side) && !lp.is_black(a) && !lp.is_black(b)
        };
        Clues {
            n: lp.n(),
            black: (0..grid.n_cells()).map(|cell| lp.is_black(cell)).collect(),
            walls: (0..grid.n_sides()).map(wall).collect(),
            counts: grid
                .lines()
                .map(|line: Line| Some(lp.crossings(line)))
                .collect(),
        }
    }

    fn puzzle(&self) -> Puzzle {
        let Clues {
            n,
            black,
            walls,
            counts,
        } = self.clone();
        Puzzle::new(n, black, walls, counts).expect("the clues are those of a loop")
    }
}

/// Takes away what the techniques of `cap` can do without. Returns the puzzle and
/// how many times `solvable` was asked.
fn thin(mut clues: Clues, cap: Difficulty, rng: &mut Rng64) -> (Puzzle, u32) {
    let mut asked = 0;
    let mut can_go = |clues: &Clues| {
        asked += 1;
        solvable(&clues.puzzle(), cap)
    };
    let mut walls: Vec<SideId> = (0..clues.walls.len())
        .filter(|&side| clues.walls[side])
        .collect();
    rng.shuffle(&mut walls);
    for side in walls {
        clues.walls[side] = false;
        clues.walls[side] = !can_go(&clues);
    }
    let mut lines: Vec<usize> = (0..clues.counts.len()).collect();
    rng.shuffle(&mut lines);
    for line in lines {
        let count = clues.counts[line].take();
        if !can_go(&clues) {
            clues.counts[line] = count;
        }
    }
    (clues.puzzle(), asked)
}

fn median(mut values: Vec<usize>) -> String {
    values.sort_unstable();
    match values.get(values.len() / 2) {
        Some(value) => value.to_string(),
        None => "-".into(),
    }
}

fn micros(time: Duration, count: u32) -> f64 {
    time.as_secs_f64() * 1e6 / f64::from(count.max(1))
}

/// Thins every board under one cap and prints the row of the table.
fn measure(boards: &[Solution], cap: Difficulty, below: Option<Difficulty>, seed: u64) {
    let (mut exact, mut exact_boards) = (Vec::new(), 0);
    let (mut time, mut asked) = (Duration::ZERO, 0);
    for (index, lp) in boards.iter().enumerate() {
        let before = exact.len();
        for attempt in 0..ATTEMPTS {
            let mut rng = Rng64::new(sub_seed(seed, ATTEMPTS * index as u64 + attempt));
            let clues = Clues::of(lp);
            let start = Instant::now();
            let (puzzle, calls) = thin(clues, cap, &mut rng);
            time += start.elapsed();
            asked += calls;
            if below.is_none_or(|below| !solvable(&puzzle, below)) {
                exact.push(puzzle);
            }
        }
        exact_boards += usize::from(exact.len() > before);
    }
    let attempts = boards.len() as u32 * ATTEMPTS as u32;
    println!(
        "  {:<7} {exact_boards:>4} of {:<4} {:>4} of {:<4} {:>5} {:>6} {:>12.1} {:>12.2}",
        cap.as_str(),
        boards.len(),
        exact.len(),
        attempts,
        median(exact.iter().map(|puzzle| puzzle.walls().count()).collect()),
        median(exact.iter().map(|puzzle| puzzle.counts().count()).collect()),
        micros(time, asked),
        micros(time, attempts) / 1000.0,
    );

    let mut steps = [0; LADDER.len()];
    let mut puzzles = [0; LADDER.len()];
    for puzzle in &exact {
        let trace = trace(puzzle);
        assert_eq!(trace.difficulty, Some(cap));
        for (position, count) in trace.counts.iter().enumerate() {
            steps[position] += count.steps;
            puzzles[position] += usize::from(count.steps > 0);
        }
    }
    let per_puzzle = |count: usize| count as f64 / exact.len().max(1) as f64;
    let fired: Vec<String> = LADDER
        .iter()
        .enumerate()
        .filter(|&(position, _)| steps[position] > 0)
        .map(|(position, rung)| {
            let share = 100.0 * per_puzzle(puzzles[position]);
            format!(
                "{} {:.2} ({share:.0}%)",
                rung.id,
                per_puzzle(steps[position])
            )
        })
        .collect();
    for line in fired.chunks(4) {
        println!("            {}", line.join(", "));
    }
}

fn main() {
    let boards: usize = std::env::args().nth(1).map_or(20, |arg| {
        arg.parse().expect("the number of boards is a number")
    });
    for (n, k) in KINDS {
        let seed = sub_seed(n as u64, k as u64);
        let mut rng = Rng64::new(seed);
        let solved: Vec<Solution> = (0..boards)
            .map(|_| sample_solution(n, k, &mut rng).expect("such boards have loops"))
            .collect();
        println!("{n}x{n}, {k} black cells");
        println!("  cap     exact boards exact puzzles walls counts  us/solvable  ms/thinning");
        for (cap, below) in CAPS {
            measure(&solved, cap, below, seed);
        }
        println!();
    }
}
