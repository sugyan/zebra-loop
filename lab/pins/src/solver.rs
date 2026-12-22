//! `crates/zebra-loop-solver/tests/data/lab.txt`: what `lab-engine` finds for
//! puzzles of walls, black cells and line counts.
//!
//! `tests/lab.rs` beside the file describes its lines. The puzzles are of the kinds
//! that a solver meets while puzzles are made, and of those that it has a way of
//! its own to deal with:
//!
//! - puzzles read off random solved boards and thinned out, with one solution, with
//!   several and with none, on every size from 4 to 10;
//! - boards that are settled before the search, and boards without clues;
//! - puzzles on which the search finds nothing for so long that it starts to probe.

use std::collections::BTreeSet;

use lab_core::{Clue, Loop, Puzzle, Rng64, SideId};
use lab_engine::{Mark, Outcome, Rules, State, propagate_rounds, solve};
use lab_frontier::sample_board;

/// The seed of all the puzzles.
const SEED: u64 = 20;

/// How many solutions the search is asked for.
const LIMIT: usize = 12;

/// The rule sets that are propagated, in the order of the fields of a line.
const RULES: [Rules; 4] = [
    Rules::BASIC,
    Rules::FLOW,
    Rules::ALL,
    Rules::ALL.union(Rules::JUNCTION),
];

/// Puzzles that take more nodes are left out: the test that reads the file solves
/// every puzzle in it.
const MOST_NODES: u64 = 5000;

/// How many puzzles there are on which the search probes before it finds anything.
const N_PROBING: usize = 12;

/// Nodes to the first solution from which on a puzzle counts as one of those. The
/// search probes after `lab_engine::PATIENCE` dead ends, and about half of its nodes
/// are dead ends.
const PROBING_NODES: u64 = 600;

/// The complete file.
pub fn file() -> String {
    let mut pins = Pins::new();
    pins.add_all_sizes();
    pins.add_probing();
    header(pins.lines.len()) + &pins.text()
}

/// The start of the file: its header and all puzzles but the last twelve, those on
/// which the search probes. They take most of the time that [`file()`] takes. The header
/// has the number of all puzzles, `n_puzzles`.
pub fn start_of_file(n_puzzles: usize) -> String {
    let mut pins = Pins::new();
    pins.add_all_sizes();
    header(n_puzzles) + &pins.text()
}

fn header(n_puzzles: usize) -> String {
    format!(
        "\
# What `lab-engine` finds for {n_puzzles} puzzles of walls, black cells and line counts.
# See `tests/lab.rs` for the format. `lab/pins` writes this file:
# cargo run --release -p lab-pins --bin solver > crates/zebra-loop-solver/tests/data/lab.txt
"
    )
}

/// How many solutions a puzzle has.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Solutions {
    None,
    One,
    Several,
}

/// The puzzles of the file, as they are found.
struct Pins {
    rng: Rng64,
    /// The compact forms of the puzzles, so that none is there twice.
    seen: BTreeSet<String>,
    /// One line for each puzzle.
    lines: Vec<String>,
}

impl Pins {
    fn new() -> Pins {
        Pins {
            rng: Rng64::new(SEED),
            seen: BTreeSet::new(),
            lines: Vec::new(),
        }
    }

    fn text(&self) -> String {
        self.lines.iter().map(|line| format!("{line}\n")).collect()
    }

    /// Adds a puzzle, unless it is there already, takes too many nodes or does not
    /// have as many solutions as it is `wanted` to. Returns whether it was added.
    fn add(&mut self, puzzle: &Puzzle, wanted: Option<Solutions>) -> bool {
        let found = solve(puzzle, LIMIT);
        let solutions = match found.loops.len() {
            0 => Solutions::None,
            1 => Solutions::One,
            _ => Solutions::Several,
        };
        let compact = compact(puzzle);
        if found.nodes > MOST_NODES
            || wanted.is_some_and(|wanted| wanted != solutions)
            || self.seen.contains(&compact)
        {
            return false;
        }
        let loops: Vec<String> = found.loops.iter().map(|lp| hex(&lp.lines)).collect();
        let loops = match solutions {
            Solutions::None => "-".into(),
            _ => loops.join(","),
        };
        let mut line = format!("{compact} {} {loops}", found.nodes);
        for rules in RULES {
            line.push(' ');
            line += &propagated(puzzle, rules);
        }
        self.lines.push(line);
        self.seen.insert(compact);
        true
    }

    /// Adds the puzzles of every size, which the search gets through quickly.
    fn add_all_sizes(&mut self) {
        for n in 4..=10 {
            for (wanted, target) in [
                (Solutions::One, 24),
                (Solutions::Several, 14),
                (Solutions::None, 14),
            ] {
                let mut added = 0;
                while added < target {
                    if let Some(puzzle) = self.thinned_puzzle(n, wanted) {
                        added += usize::from(self.add(&puzzle, Some(wanted)));
                    }
                }
            }
            self.add(&unbalanced_board(n), Some(Solutions::None));
            self.add(&divided_board(n), Some(Solutions::None));
            self.add(&board_without_clues(n), Some(Solutions::Several));
        }
    }

    /// A puzzle read off a random solved board and thinned out, then changed so that
    /// it is likely to have as many solutions as `wanted`. `None` if the draw is of
    /// no use.
    fn thinned_puzzle(&mut self, n: usize, wanted: Solutions) -> Option<Puzzle> {
        let rng = &mut self.rng;
        // Even boards need an even number of black cells, odd ones an odd number.
        let numbers_of_black: &[usize] = match n {
            4 => &[0, 0, 2],
            5 => &[1, 1, 3],
            _ if n % 2 == 0 => &[0, 0, 2, 4, 6],
            _ => &[1, 3, 5],
        };
        let k = numbers_of_black[rng.index(numbers_of_black.len())];
        let lp = sample_board(n, k, rng)?;

        let mut clues = all_clues(&lp);
        rng.shuffle(&mut clues);
        // Half of the puzzles lose their walls first and keep more line counts.
        if rng.chance(1, 2) {
            clues.sort_by_key(is_line_count);
        }
        // Three quarters are thinned out until no clue can go, the others in part.
        let tries = if rng.chance(3, 4) {
            clues.len()
        } else {
            rng.index(clues.len())
        };
        thin_out(&lp, &mut clues, tries);

        match wanted {
            Solutions::One => {}
            // Some clues fewer.
            Solutions::Several => {
                for _ in 0..1 + rng.index(4) {
                    if !clues.is_empty() {
                        clues.remove(rng.index(clues.len()));
                    }
                }
            }
            // A wall where the loop runs, or a line count that is two off.
            Solutions::None => {
                if rng.chance(1, 2) {
                    let crossed: Vec<SideId> =
                        (0..lp.lines.len()).filter(|&side| lp.lines[side]).collect();
                    let side = crossed[rng.index(crossed.len())];
                    clues.push(Clue::Wall { side });
                } else {
                    let count = clues.iter_mut().find_map(line_count_mut)?;
                    let too_high = usize::from(*count) + 2 > n;
                    if too_high || (*count > 0 && rng.chance(1, 2)) {
                        *count -= 2;
                    } else {
                        *count += 2;
                    }
                }
            }
        }

        // Now and then a wall beside a black cell, which says nothing new.
        if rng.chance(1, 4) {
            if let Some(black) = lp.blocked.iter().position(|&black| black) {
                let sides: Vec<SideId> =
                    lp.grid().cell_sides(black).into_iter().flatten().collect();
                let side = sides[rng.index(sides.len())];
                clues.push(Clue::Wall { side });
            }
        }
        Some(puzzle(&lp, clues))
    }

    /// Adds the puzzles on which the search probes before it finds anything: large
    /// boards with a few random clues, where propagation derives little.
    fn add_probing(&mut self) {
        let mut added = 0;
        while added < N_PROBING {
            let Some(puzzle) = self.loose_puzzle() else {
                continue;
            };
            // Asked for more solutions the search takes at least as many nodes, so a
            // puzzle that takes too many for the first one is out already.
            let nodes = solve(&puzzle, 1).nodes;
            if nodes > PROBING_NODES && nodes <= MOST_NODES {
                added += usize::from(self.add(&puzzle, None));
            }
        }
    }

    /// A few random clues of a random solved board of size 8 or 10, half of the time
    /// with one line count too low. `None` if no board was found.
    fn loose_puzzle(&mut self) -> Option<Puzzle> {
        let rng = &mut self.rng;
        let n = 8 + 2 * rng.index(2);
        let k = [0, 0, 2, 4][rng.index(4)];
        let lp = sample_board(n, k, rng)?;

        let mut clues = all_clues(&lp);
        rng.shuffle(&mut clues);
        let (mut counts, mut clues): (Vec<Clue>, Vec<Clue>) =
            clues.into_iter().partition(is_line_count);
        clues.truncate(1 + rng.index(2 * n));
        counts.truncate(rng.index(2 * n));
        clues.append(&mut counts);
        if rng.chance(1, 2) {
            if let Some(count) = clues.last_mut().and_then(line_count_mut) {
                if *count > 2 {
                    *count -= 2;
                }
            }
        }
        Some(puzzle(&lp, clues))
    }
}

/// A board whose open cells are not half dark and half light: one black cell on an
/// even board, a light one on an odd board.
fn unbalanced_board(n: usize) -> Puzzle {
    let mut puzzle = Puzzle::new(n, vec![false; n * n]);
    puzzle.blocked[n % 2] = true;
    puzzle
}

/// A board that a line count of 0 cuts in two.
fn divided_board(n: usize) -> Puzzle {
    let mut puzzle = board_without_clues(n);
    puzzle.clues.push(Clue::LineCount {
        vertical: n % 2 == 0,
        index: n / 2,
        n: 0,
    });
    puzzle
}

/// A board without clues, with a black corner if its size is odd.
fn board_without_clues(n: usize) -> Puzzle {
    let mut puzzle = Puzzle::new(n, vec![false; n * n]);
    puzzle.blocked[0] = n % 2 == 1;
    puzzle
}

/// Every clue that a solved board allows: a wall on each side between open cells that
/// the loop does not cross, and the count of every grid line.
fn all_clues(lp: &Loop) -> Vec<Clue> {
    let grid = lp.grid();
    let mut clues = Vec::new();
    for side in 0..grid.n_sides() {
        let (a, b) = grid.side_cells(side);
        if !lp.lines[side] && !lp.blocked[a] && !lp.blocked[b] {
            clues.push(Clue::Wall { side });
        }
    }
    for vertical in [true, false] {
        for index in 1..lp.n {
            let sides = grid.line_sides(vertical, index);
            let n = sides.iter().filter(|&&side| lp.lines[side]).count() as u8;
            clues.push(Clue::LineCount { vertical, index, n });
        }
    }
    clues
}

fn is_line_count(clue: &Clue) -> bool {
    matches!(clue, Clue::LineCount { .. })
}

/// The number of a line count.
fn line_count_mut(clue: &mut Clue) -> Option<&mut u8> {
    match clue {
        Clue::LineCount { n, .. } => Some(n),
        _ => None,
    }
}

/// The black cells of a solved board with some of its clues.
fn puzzle(lp: &Loop, clues: Vec<Clue>) -> Puzzle {
    let mut puzzle = Puzzle::new(lp.n, lp.blocked.clone());
    puzzle.clues = clues;
    puzzle
}

/// Tries to do without each of the first `tries` clues in turn, and leaves out those
/// without which the puzzle still has one solution.
fn thin_out(lp: &Loop, clues: &mut Vec<Clue>, tries: usize) {
    let mut kept = 0;
    for _ in 0..tries {
        let clue = clues.remove(kept);
        if solve(&puzzle(lp, clues.clone()), 2).loops.len() != 1 {
            clues.insert(kept, clue);
            kept += 1;
        }
    }
}

/// What the synchronous rounds of `rules` make of a puzzle: how many there are, a
/// colon, and the marks, two bits per side, or `x` for a contradiction.
fn propagated(puzzle: &Puzzle, rules: Rules) -> String {
    let mut state = State::new(puzzle);
    let sweep = propagate_rounds(&mut state, rules, u32::MAX);
    let marks = if sweep.outcome == Outcome::Contradiction {
        "x".into()
    } else {
        let bits: Vec<bool> = (0..puzzle.grid().n_sides())
            .map(|side| state.mark(side))
            .flat_map(|mark| [mark == Mark::Line, mark == Mark::Cross])
            .collect();
        hex(&bits)
    };
    format!("{}:{marks}", sweep.rounds)
}

/// The compact form of a puzzle, as the README of `zebra-loop-core` describes it.
/// Written out here because the lab does not use the code of the product.
fn compact(puzzle: &Puzzle) -> String {
    let n = puzzle.n;
    let mut walls = vec![false; puzzle.grid().n_sides()];
    let mut codes = vec![0; 2 * (n - 1)];
    for clue in &puzzle.clues {
        match *clue {
            Clue::Wall { side } => walls[side] = true,
            Clue::LineCount {
                vertical,
                index,
                n: count,
            } => {
                let first = if vertical { 0 } else { n - 1 };
                codes[first + index - 1] = count / 2 + 1;
            }
            _ => unreachable!("only walls and line counts are put into a puzzle"),
        }
    }
    let counts: Vec<bool> = codes
        .iter()
        .flat_map(|code| [16, 8, 4, 2, 1].map(|bit| code & bit != 0))
        .collect();
    let [black, walls, counts] = [&puzzle.blocked, &walls, &counts].map(|bits| base64url(bits));
    format!("z1.{n}.{black}.{walls}.{counts}")
}

/// Bits in hexadecimal digits, the highest bit first, filled up with zeros.
fn hex(bits: &[bool]) -> String {
    digits(bits, 4, b"0123456789abcdef")
}

/// Bits as bytes, filled up with zeros, in base64url without padding.
fn base64url(bits: &[bool]) -> String {
    let mut bits = bits.to_vec();
    bits.resize(bits.len().next_multiple_of(8), false);
    digits(
        &bits,
        6,
        b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_",
    )
}

/// One digit of `alphabet` for every `width` bits, the highest bit first; the last
/// digit is filled up with zeros.
fn digits(bits: &[bool], width: usize, alphabet: &[u8]) -> String {
    bits.chunks(width)
        .map(|chunk| {
            let value = chunk
                .iter()
                .fold(0, |value, &bit| 2 * value + usize::from(bit));
            char::from(alphabet[value << (width - chunk.len())])
        })
        .collect()
}
