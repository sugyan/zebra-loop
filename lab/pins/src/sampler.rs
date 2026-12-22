//! `crates/zebra-loop-sampler/tests/data/pinned.txt`: counts, loops by index and
//! draws of fixed seeds, as `lab-frontier` gives them.
//!
//! The header of the file describes its records. Three kinds of them cover what a
//! caller of the sampler can store and expects to find again: the index of a loop
//! on a board, and the seed of a loop, of a set of black cells or of a solved
//! board. After its draws a record has the next number of the generator, so that
//! the amount of randomness a draw consumes is pinned too.

use lab_core::{Loop, Rng64, SideId, sub_seed};
use lab_frontier::{
    Board, LoopTable, count_loops, count_loops_with_stats, sample_blocked, sample_board,
};

const HEADER: &str = "\
# What the crate gives for fixed fields and seeds. Read by tests/pinned.rs.
#
# These values must never change: loops stored by index and boards stored by seed
# depend on them. They were not computed by this crate but by the research code that
# it was ported from (`lab/frontier`). `lab/pins` writes this file:
#
# cargo run --release -p lab-pins --bin sampler > crates/zebra-loop-sampler/tests/data/pinned.txt
#
# The file is a list of records, separated by blank lines. Each line is a word and
# its values.
#
# field N             a field of size N, with the ids of its
# black CELL...         black cells,
# forbidden SIDE...     forbidden sides and
# forced SIDE...        forced sides
# count COUNT         how many loops it has
# states A B C D      layers, peak and total states of the scan, states of the table
# loop INDEX LOOP     the loop at an index of the canonical order
# seed SEED           a random number generator, which gives
# draw LOOP             the draws of `LoopTable::sample`, one after the other, and
# next WORD             its next 64 bits after them
#
# black-cells N K     `sample_black(N, K)` with the generator of `seed`;
#                     each `draw` lists the black cells
# solution N K        `sample_solution(N, K)`, likewise; each `draw` is a loop
#
# A loop is drawn with one glyph per cell and a slash between two rows; `#` is a
# black cell.
";

/// How often a record draws from its generator.
const DRAWS: usize = 3;

/// The sizes and numbers of black cells of the `solution` records: for every size
/// a board with few black cells and one with more.
const SOLVED_BOARDS: [(usize, usize); 14] = [
    (4, 0),
    (4, 2),
    (5, 1),
    (5, 3),
    (6, 0),
    (6, 4),
    (7, 3),
    (7, 5),
    (8, 2),
    (8, 6),
    (9, 1),
    (9, 5),
    (10, 0),
    (10, 4),
];

/// The complete file.
pub fn file() -> String {
    let mut lines = Vec::new();
    for n in 4..=10 {
        for dress in [Dress::Plain, Dress::Forbidden, Dress::Forced] {
            let seed = 100 * n as u64 + dress as u64;
            push_field(&mut lines, &dressed_board(n, dress), seed);
        }
    }
    push_field(&mut lines, &contradictory_board(), 1);
    push_field(&mut lines, &board_with_a_bridge(), 2);

    // Every number of black cells that suits the size, up to a little more than
    // one for every row.
    for n in 4..=10 {
        for k in (n % 2..=n + 2).step_by(2) {
            let seed = (1000 * n + k) as u64;
            push_header(&mut lines, format!("black-cells {n} {k}"));
            push_draws(&mut lines, seed, |rng| {
                sample_blocked(n, k, rng).map(|black| ids(&black))
            });
        }
    }
    for (n, k) in SOLVED_BOARDS {
        let seed = (2000 * n + k) as u64;
        push_header(&mut lines, format!("solution {n} {k}"));
        push_draws(&mut lines, seed, |rng| {
            sample_board(n, k, rng).map(|lp| art(&lp))
        });
    }

    let mut file = String::from(HEADER);
    for line in lines {
        file += &line;
        file.push('\n');
    }
    file
}

/// What a board of the `field` records has.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Dress {
    /// As few black cells as the size allows, and free sides only.
    Plain,
    /// Two or four black cells more, and forbidden sides.
    Forbidden,
    /// The same, and forced sides.
    Forced,
}

/// A random board of size `n` with enough loops to tell their order from another
/// one: at least 20, or 2 below size 6, where boards have few.
fn dressed_board(n: usize, dress: Dress) -> Board {
    let mut rng = Rng64::new(sub_seed(n as u64, dress as u64));
    let enough = if n < 6 { 2 } else { 20 };
    loop {
        // Even boards need an even number of black cells, odd ones an odd number.
        let mut k = n % 2;
        if dress != Dress::Plain {
            k += 2 * (1 + rng.index(2));
        }
        let black = sample_blocked(n, k, &mut rng).expect("there are such black cells");
        let mut board = Board::with_blocked(n, black);
        if dress != Dress::Plain {
            for _ in 0..1 + n / 3 {
                let side = rng.index(board.forbidden.len());
                board.forbidden[side] = true;
            }
        }
        let Some(lp) = LoopTable::new(&board).sample(&mut rng) else {
            continue;
        };
        if dress == Dress::Forced {
            // Sides of one loop, so that this loop at least is left.
            let crossed: Vec<SideId> = (0..lp.lines.len()).filter(|&side| lp.lines[side]).collect();
            for _ in 0..n / 3 {
                board.forced[crossed[rng.index(crossed.len())]] = true;
            }
        }
        if count_loops(&board) >= enough {
            return board;
        }
    }
}

/// A board without a loop: one side is both forbidden and forced.
fn contradictory_board() -> Board {
    let mut board = Board::open(6);
    board.forbidden[7] = true;
    board.forced[7] = true;
    board
}

/// A board without a loop: a single side joins its two parts, so the scan runs
/// out of states halfway.
fn board_with_a_bridge() -> Board {
    let mut board = Board::open(6);
    let grid = board.grid();
    for c in (0..6).filter(|&c| c != 2) {
        board.forbidden[grid.h_side(2, c)] = true;
    }
    board
}

/// Appends a `field` record. Its loops are the first two, the last two and three in
/// between, each of them once if some coincide.
fn push_field(lines: &mut Vec<String>, board: &Board, seed: u64) {
    let (count, stats) = count_loops_with_stats(board);
    let table = LoopTable::new(board);
    assert_eq!(table.count(), count, "{board:?}");

    push_header(lines, format!("field {}", board.n));
    lines.push(with_values("black", &ids(&board.blocked)));
    lines.push(with_values("forbidden", &ids(&board.forbidden)));
    lines.push(with_values("forced", &ids(&board.forced)));
    lines.push(format!("count {count}"));
    lines.push(format!(
        "states {} {} {} {}",
        stats.layers,
        stats.peak_states,
        stats.total_states,
        table.n_states()
    ));
    if let Some(last) = count.checked_sub(1) {
        let mut indices = vec![
            0,
            1,
            count / 7,
            count / 3,
            count / 2,
            last.saturating_sub(1),
            last,
        ];
        indices.retain(|&index| index <= last);
        indices.sort_unstable();
        indices.dedup();
        for index in indices {
            let lp = table.nth(index);
            assert_eq!(table.rank(&lp), Some(index), "{board:?}");
            lines.push(format!("loop {index} {}", art(&lp)));
        }
    }
    push_draws(lines, seed, |rng| table.sample(rng).map(|lp| art(&lp)));
}

/// Starts a record: a blank line and its first line.
fn push_header(lines: &mut Vec<String>, first: String) {
    lines.push(String::new());
    lines.push(first);
}

/// Appends the end of a record: the seed, what `draw` gives with its generator,
/// and the next number of the generator.
fn push_draws(lines: &mut Vec<String>, seed: u64, draw: impl Fn(&mut Rng64) -> Option<String>) {
    lines.push(format!("seed {seed}"));
    let mut rng = Rng64::new(seed);
    for _ in 0..DRAWS {
        let drawn = draw(&mut rng).unwrap_or_else(|| "none".into());
        lines.push(with_values("draw", &drawn));
    }
    lines.push(format!("next {}", rng.next_u64()));
}

/// A line of the file: `word` and its values, without a space at the end if there
/// are none.
fn with_values(word: &str, values: &str) -> String {
    format!("{word} {values}").trim_end().into()
}

/// The ids of the cells or sides whose flag is set.
fn ids(flags: &[bool]) -> String {
    let set = (0..flags.len()).filter(|&id| flags[id]);
    set.map(|id| id.to_string()).collect::<Vec<_>>().join(" ")
}

/// A loop in one line: the rows of its art with a slash between two of them.
fn art(lp: &Loop) -> String {
    lp.to_ascii().lines().collect::<Vec<_>>().join("/")
}
