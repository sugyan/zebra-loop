//! How much of the rated difficulty of line-count puzzles does one counting
//! identity explain?
//!
//! In a band of rows (or columns) between two grid lines whose numbers are
//! known, every open cell has two lines, so
//!
//! ```text
//! lines inside the band = open cells - (a + b) / 2
//! ```
//!
//! where `a` and `b` are the two numbers and the frame counts as a line with
//! the number 0. A solver reads it off the margin: "this row has eight cells
//! and the lines above and below it are crossed 0 and 4 times, so six of the
//! seven sides inside it are lines".
//!
//! The ladder of named techniques has no step for it. This example adds the
//! identity to a puzzle as counting clues, which changes nothing about its
//! solutions, and rates the puzzle again on the named scale. It also thins
//! boards with the identity available from the start, to see whether puzzles
//! then get by with fewer walls or numbers.
//!
//! ```sh
//! cargo run --release -p lab-cli --example band_identity -- 60
//! ```
//!
//! The argument is the number of boards of each kind (8×8 open, 8×8 with two
//! black cells, 10×10 open); every board is thinned for each of the five
//! rungs.

use lab_core::{Clue, Puzzle, Rng64, sub_seed};
use lab_frontier::sample_board;
use lab_rate::{Cap as RateCap, EASY, Technique, solvable};
use lab_variants::{Cap, Options, VariantId, thin_to};

const NAMES: [&str; 5] = ["basic", "local", "regions", "what-if-1", "what-if-2"];

/// The rungs of the named scale, as `lab study --scale named` has them.
fn rungs() -> [RateCap; 5] {
    [
        EASY.cap,
        RateCap::through(Technique::BlockPatterns),
        RateCap::through(Technique::WidePatterns),
        RateCap::through(Technique::WhatIf1),
        RateCap::through(Technique::WhatIf2),
    ]
}

/// The puzzle with the identity as counting clues, and how many were added.
/// With `bands` every pair of known lines makes a band, otherwise only
/// neighbouring lines do.
fn with_identity(puzzle: &Puzzle, bands: bool) -> (Puzzle, usize) {
    let grid = puzzle.grid();
    let n = puzzle.n;
    // Per direction and line: its number, if known. Lines 0 and n are the
    // frame.
    let mut known = [vec![None; n + 1], vec![None; n + 1]];
    for lines in &mut known {
        lines[0] = Some(0usize);
        lines[n] = Some(0usize);
    }
    for clue in &puzzle.clues {
        if let Clue::LineCount {
            vertical,
            index,
            n: count,
        } = *clue
        {
            known[usize::from(vertical)][index] = Some(usize::from(count));
        }
    }
    let mut made = puzzle.clone();
    let mut added = 0;
    for vertical in [false, true] {
        let known = &known[usize::from(vertical)];
        for first in 0..n {
            for last in first + 1..=n {
                let whole_board = first == 0 && last == n;
                if (!bands && last != first + 1) || whole_board {
                    continue;
                }
                let (Some(a), Some(b)) = (known[first], known[last]) else {
                    continue;
                };
                let mut open = 0;
                let mut sides = Vec::new();
                for i in first..last {
                    for j in 0..n {
                        let (r, c) = if vertical { (j, i) } else { (i, j) };
                        if !puzzle.blocked[grid.cell(r, c)] {
                            open += 1;
                        }
                        // The side to the next cell along the band and the
                        // side to the next row (or column) of the band.
                        let along = (j + 1 < n).then(|| {
                            if vertical {
                                grid.h_side(r, c)
                            } else {
                                grid.v_side(r, c)
                            }
                        });
                        let across = (i + 1 < last).then(|| {
                            if vertical {
                                grid.v_side(r, c)
                            } else {
                                grid.h_side(r, c)
                            }
                        });
                        for side in [along, across].into_iter().flatten() {
                            if puzzle.side_is_open(side) {
                                sides.push(side);
                            }
                        }
                    }
                }
                if sides.len() >= 2 {
                    let inside = open - (a + b) / 2;
                    made.clues.push(Clue::Count {
                        sides,
                        n: u8::try_from(inside).expect("fewer than 256 lines"),
                    });
                    added += 1;
                }
            }
        }
    }
    (made, added)
}

/// The lowest rung that solves the puzzle; 5 if none does.
fn rung(puzzle: &Puzzle) -> usize {
    let solves = |&cap: &RateCap| solvable(puzzle, cap);
    rungs().iter().position(solves).unwrap_or(NAMES.len())
}

fn median(values: &mut [usize]) -> f64 {
    if values.is_empty() {
        return f64::NAN;
    }
    values.sort_unstable();
    let middle = values.len() / 2;
    if values.len() % 2 == 1 {
        values[middle] as f64
    } else {
        (values[middle - 1] + values[middle]) as f64 / 2.0
    }
}

/// What one way of thinning made: per target rung, the walls and the numbers
/// of the puzzles that are exactly of that rung.
#[derive(Default)]
struct Made {
    walls: [Vec<usize>; 5],
    numbers: [Vec<usize>; 5],
}

fn main() {
    let boards: u64 = std::env::args()
        .nth(1)
        .and_then(|arg| arg.parse().ok())
        .unwrap_or(20);
    const KINDS: [(usize, usize); 3] = [(8, 0), (8, 2), (10, 0)];
    const MASTER: u64 = 20_261_218;
    const WAYS: [&str; 3] = [
        "as the study thins",
        "with the identity for neighbouring lines",
        "with the identity for every band",
    ];
    for (n, holes) in KINDS {
        // [neighbouring lines, every band][rung before][rung after]
        let mut moved = [[[0usize; 6]; 5]; 2];
        let mut before = [0usize; 5];
        let mut added = [Vec::new(), Vec::new()];
        let mut made: [Made; 3] = Default::default();
        for index in 0..boards {
            let seed = sub_seed(sub_seed(sub_seed(MASTER, n as u64), holes as u64), index);
            let Some(lp) = sample_board(n, holes, &mut Rng64::new(seed)) else {
                continue;
            };
            for (way, made) in made.iter_mut().enumerate() {
                let mut caps: Vec<Cap<'_>> = rungs()
                    .into_iter()
                    .map(|cap| -> Cap<'_> {
                        match way {
                            0 => Box::new(move |p: &Puzzle| solvable(p, cap)),
                            1 => Box::new(move |p: &Puzzle| {
                                solvable(&with_identity(p, false).0, cap)
                            }),
                            _ => {
                                Box::new(move |p: &Puzzle| solvable(&with_identity(p, true).0, cap))
                            }
                        }
                    })
                    .collect();
                for target in 0..NAMES.len() {
                    let seed = sub_seed(sub_seed(seed, 77 + way as u64), target as u64);
                    let options = Options::default();
                    let thinned =
                        thin_to(VariantId::Fords, &lp, &options, &mut caps, target, seed, 2);
                    let count = |wanted: fn(&Clue) -> bool| {
                        thinned.puzzle.clues.iter().filter(|c| wanted(c)).count()
                    };
                    if thinned.exact {
                        made.walls[target].push(count(|c| matches!(c, Clue::Wall { .. })));
                        made.numbers[target].push(count(|c| matches!(c, Clue::LineCount { .. })));
                    }
                    if way == 0 {
                        before[thinned.tier] += 1;
                        for (which, bands) in [false, true].into_iter().enumerate() {
                            let (puzzle, counts) = with_identity(&thinned.puzzle, bands);
                            added[which].push(counts);
                            moved[which][thinned.tier][rung(&puzzle)] += 1;
                        }
                    }
                }
            }
        }
        println!("{n}x{n}, {holes} black cells, {boards} boards");
        for (which, label) in ["neighbouring lines", "every band"].into_iter().enumerate() {
            println!(
                "  rated again with the identity for {label} (counts added per puzzle: median {})",
                median(&mut added[which])
            );
            let header = NAMES.map(|name| format!("{name:>9}")).join(" ");
            println!("    {:<10} {:>7}  -> {header}", "rung", "puzzles");
            for (from, name) in NAMES.iter().enumerate() {
                let row: Vec<String> = moved[which][from][..NAMES.len()]
                    .iter()
                    .map(|count| format!("{count:>9}"))
                    .collect();
                println!("    {name:<10} {:>7}  -> {}", before[from], row.join(" "));
            }
        }
        for (way, made) in made.iter_mut().enumerate() {
            println!(
                "  thinned {}: puzzles exactly of the rung, median walls, median numbers",
                WAYS[way]
            );
            for (target, name) in NAMES.iter().enumerate() {
                println!(
                    "    {name:<10} {:>4} of {boards}   walls {:>4}   numbers {:>4}",
                    made.walls[target].len(),
                    median(&mut made.walls[target]),
                    median(&mut made.numbers[target])
                );
            }
        }
    }
}
