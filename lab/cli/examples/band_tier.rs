//! Does Line counts have a tier of puzzles that take colour counts on bands
//! and on nothing else?
//!
//! "colour-count" of `lab_rate` colours the cells like a checkerboard: a
//! region with `d` more dark than light cells is left `2 d` more often from
//! dark cells than from light ones. The ladder tries this on every rectangle
//! of the board, on tinted regions and on small cuts. A person has a reason
//! to look at a *band* (full rows or full columns) because its boundary is
//! one or two grid lines, and where those carry numbers the number of times
//! the loop leaves the band is known. This example measures what the modes
//! of [`Areas`] make of the hard tier of Line counts. The tiers:
//!
//! | tier | techniques |
//! |---|---|
//! | `basic` | the easy preset |
//! | `local` | the ladder through "block-patterns" |
//! | `bands` | `local`, "two-ways-in" and "colour-count" on bands |
//! | `numbered-bands` | the same on bands whose grid lines all carry a count |
//! | `lines` | the same on all the cells on one side of a numbered grid line |
//! | `regions` | the ladder through "wide-patterns", colour counts anywhere |
//!
//! The last two band tiers solve the same puzzles (see [`Areas`]); part 5
//! checks it on the puzzles thinned for each.
//!
//! Part 6 asks what is left of the tier `lines` for a solver who also counts
//! along rows, a deduction that the ladder does not have (see
//! [`with_row_counts`]; it is the identity of the example `band_identity`
//! for a band of one row or column).
//!
//! The boards are those of `lab study` with its default seed, and the
//! puzzles of `basic`, `local` and `regions` that `lab study --scale named`
//! makes for Line counts are made here the same way. Every puzzle is thinned
//! with [`thin_to`] and four attempts; apart from the times the output
//! depends on the arguments only.
//!
//! ```sh
//! cargo run --release -p lab-cli --example band_tier -- 200 100 3
//! ```
//!
//! The arguments are the number of boards of each kind of size 8 and of size
//! 10 (each without and with two black cells), and the number of threads.

use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use lab_core::{Clue, Grid, Puzzle, Rng64, sub_seed};
use lab_frontier::sample_board;
use lab_rate::{Areas, Cap as RateCap, EASY, Step, Technique, solvable_in, trace_in};
use lab_variants::{Cap, Options, Thinned, VariantId, thin_to};

/// A tier of this study: a cap, the regions of "colour-count", and whether
/// its solver also counts along rows (see [`with_row_counts`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Tier {
    id: &'static str,
    cap: RateCap,
    areas: Areas,
    rows: bool,
}

const LOCAL_CAP: RateCap = RateCap::through(Technique::BlockPatterns);
const BAND_CAP: RateCap = LOCAL_CAP
    .with(Technique::TwoWaysIn)
    .with(Technique::ColourCount);

const BASIC: Tier = Tier {
    id: "basic",
    cap: EASY.cap,
    areas: Areas::All,
    rows: false,
};
const LOCAL: Tier = Tier {
    id: "local",
    cap: LOCAL_CAP,
    areas: Areas::All,
    rows: false,
};
const BANDS: Tier = Tier {
    id: "bands",
    cap: BAND_CAP,
    areas: Areas::Bands,
    rows: false,
};
const NUMBERED: Tier = Tier {
    id: "numbered-bands",
    cap: BAND_CAP,
    areas: Areas::NumberedBands,
    rows: false,
};
const LINES: Tier = Tier {
    id: "lines",
    cap: BAND_CAP,
    areas: Areas::Lines,
    rows: false,
};
const REGIONS: Tier = Tier {
    id: "regions",
    cap: RateCap::through(Technique::WidePatterns),
    areas: Areas::All,
    rows: false,
};

/// The band tiers, in the order of the tables.
const BAND_TIERS: [Tier; 3] = [BANDS, NUMBERED, LINES];

/// The tiers of part 6: those of the same names for a solver who also
/// counts along rows.
const BASIC_ROWS: Tier = Tier {
    rows: true,
    ..BASIC
};
const LOCAL_ROWS: Tier = Tier {
    rows: true,
    ..LOCAL
};
const LINES_ROWS: Tier = Tier {
    rows: true,
    ..LINES
};
const REGIONS_ROWS: Tier = Tier {
    rows: true,
    ..REGIONS
};

/// The puzzle as a solver sees it who counts along rows.
///
/// Every cell has two lines, and a line that leaves a row of cells crosses
/// one of the two grid lines beside it. So a row or column with `c` open
/// cells whose grid lines are crossed `a` and `b` times holds `c - (a + b) /
/// 2` lines between its cells; the frame counts as 0. First-time players
/// used this from their first puzzle on ("a 2 beside the row along the frame
/// makes that row one straight run"). The ladder of `lab_rate` has no such
/// step, so the count is handed to it as one more counting clue for every
/// row and column both of whose grid lines carry a count or are the frame;
/// the basic technique "count" then uses it.
fn with_row_counts(puzzle: &Puzzle) -> Puzzle {
    let n = puzzle.n;
    let grid = Grid::new(n);
    // The count of grid line `index`, by `vertical`; lines 0 and n are the frame.
    let mut counts = [vec![None; n + 1], vec![None; n + 1]];
    for line in &mut counts {
        line[0] = Some(0);
        line[n] = Some(0);
    }
    for clue in &puzzle.clues {
        if let Clue::LineCount {
            vertical,
            index,
            n: count,
        } = *clue
        {
            counts[usize::from(vertical)][index] = Some(usize::from(count));
        }
    }
    let open = |r: usize, c: usize| !puzzle.blocked[grid.cell(r, c)];
    let mut seen = puzzle.clone();
    for k in 0..n {
        // Row k lies between the horizontal lines k and k + 1, column k
        // between the vertical ones.
        for column in [false, true] {
            let (Some(a), Some(b)) = (
                counts[usize::from(column)][k],
                counts[usize::from(column)][k + 1],
            ) else {
                continue;
            };
            let cell = |i: usize| if column { open(i, k) } else { open(k, i) };
            let cells = (0..n).filter(|&i| cell(i)).count();
            let sides = (0..n - 1)
                .filter(|&i| cell(i) && cell(i + 1))
                .map(|i| {
                    if column {
                        grid.h_side(i, k)
                    } else {
                        grid.v_side(k, i)
                    }
                })
                .collect();
            let lines = cells
                .checked_sub((a + b) / 2)
                .expect("the counts beside a row are those of a loop");
            seen.clues.push(Clue::Count {
                sides,
                n: u8::try_from(lines).expect("a row has few cells"),
            });
        }
    }
    seen
}

fn solves(tier: Tier, puzzle: &Puzzle) -> bool {
    if tier.rows {
        solvable_in(&with_row_counts(puzzle), tier.cap, tier.areas)
    } else {
        solvable_in(puzzle, tier.cap, tier.areas)
    }
}

/// The caps of `tiers` for [`thin_to`].
fn caps<'a>(tiers: &[Tier]) -> Vec<Cap<'a>> {
    tiers
        .iter()
        .map(|&tier| -> Cap<'a> { Box::new(move |puzzle: &Puzzle| solves(tier, puzzle)) })
        .collect()
}

/// The seed of `lab study`, its series of boards, and the stream of Line
/// counts on its named scale.
const STUDY_SEED: u64 = 1;
const STUDY_SERIES: u64 = 0;
const STUDY_STREAM: u64 = 106;

/// The seed of board `index` of size `n` with `holes` black cells, as
/// `lab study` draws it.
fn board_seed(n: usize, holes: usize, index: u64) -> u64 {
    let mut seed = sub_seed(STUDY_SEED, STUDY_SERIES);
    for part in [n as u64, holes as u64, index] {
        seed = sub_seed(seed, part);
    }
    seed
}

/// Thins the board for the last of `tiers`, with the others below it; the
/// stream `stream` and the place of the target make the seed, as in
/// `lab study`.
fn thin(lp: &lab_core::Loop, seed: u64, stream: u64, tiers: &[Tier]) -> Thinned {
    let target = tiers.len() - 1;
    let mut caps = caps(tiers);
    let seed = sub_seed(sub_seed(seed, stream), target as u64);
    thin_to(
        VariantId::Fords,
        lp,
        &Options::default(),
        &mut caps,
        target,
        seed,
        4,
    )
}

/// A step of "colour-count" on a band.
#[derive(Clone, Copy, Debug)]
struct BandStep {
    /// The band touches the frame: one grid line bounds it.
    frame: bool,
    /// Rows or columns.
    width: usize,
    /// The step names the line counts it rests on.
    numbers: bool,
}

/// The band of a step of "colour-count" on a band: its boundary sides lie
/// on vertical or on horizontal grid lines, and its cells span the rows or
/// columns between them.
fn band_step(puzzle: &Puzzle, step: &Step) -> BandStep {
    let grid = puzzle.grid();
    let vertical = grid.is_v_side(step.focus.sides[0]);
    let across = |&cell: &usize| {
        let (r, c) = grid.cell_rc(cell);
        if vertical { c } else { r }
    };
    let first = step.focus.cells.iter().map(across).min().expect("cells");
    let last = step.focus.cells.iter().map(across).max().expect("cells");
    BandStep {
        frame: first == 0 || last + 1 == puzzle.n,
        width: last - first + 1,
        numbers: !step.focus.clues.is_empty(),
    }
}

/// A puzzle that needs exactly a band tier, in the techniques of its tier.
#[derive(Clone, Debug)]
struct Exact {
    walls: usize,
    counts: usize,
    /// Steps of techniques above the easy preset.
    after_basic: usize,
    two_ways_in: usize,
    colour_counts: Vec<BandStep>,
}

impl Exact {
    fn of(puzzle: &Puzzle, tier: Tier) -> Exact {
        let trace = trace_in(puzzle, tier.cap, tier.areas);
        assert!(trace.solved, "a puzzle of the tier is solved by its trace");
        let count = |wanted: fn(&Clue) -> bool| puzzle.clues.iter().filter(|c| wanted(c)).count();
        let exact = Exact {
            walls: count(|c| matches!(c, Clue::Wall { .. })),
            counts: count(|c| matches!(c, Clue::LineCount { .. })),
            after_basic: trace
                .steps
                .iter()
                .filter(|step| !EASY.cap.contains(step.technique))
                .count(),
            two_ways_in: trace.steps_of(Technique::TwoWaysIn),
            colour_counts: trace
                .steps
                .iter()
                .filter(|step| step.technique == Technique::ColourCount)
                .map(|step| band_step(puzzle, step))
                .collect(),
        };
        assert!(exact.two_ways_in + exact.colour_counts.len() > 0);
        exact
    }
}

/// What one board gives.
#[derive(Clone, Debug, Default)]
struct Board {
    drawn: bool,
    /// Part 1: the puzzle of `lab study` for `regions` needs exactly that
    /// tier; and whether the band tiers solve it.
    regions_exact: bool,
    regions_in: [bool; 3],
    /// Part 2: per band tier, the puzzle thinned for it if it needs exactly
    /// that tier, and the time of the thinning in milliseconds.
    exact: [Option<Exact>; 3],
    millis: [f64; 3],
    /// Part 3: per band tier, a puzzle thinned for `regions` that the band
    /// tier does not solve.
    above: [bool; 3],
    /// Part 5: whether `lines` solves the puzzle of part 2 for
    /// `numbered-bands`, and `numbered-bands` the one for `lines`, where
    /// there is one.
    swapped: [Option<bool>; 2],
    /// Part 4: the puzzles of `lab study` for `basic` and `local` need
    /// exactly their tier.
    basic_exact: bool,
    local_exact: bool,
    /// Part 6: whether a solver who counts along rows solves the puzzle of
    /// part 2 for `lines` at `basic` and at `local`, where there is one.
    rows_below: Option<[bool; 2]>,
    /// Part 6, with the count along rows in every tier: whether the board
    /// gives a puzzle of exactly `local`; the number of colour-count steps
    /// of its puzzle of exactly `lines`, if it gives one; and whether it
    /// gives a puzzle of `regions` that `lines` does not solve.
    rows_local: bool,
    rows_lines: Option<usize>,
    rows_above: bool,
}

fn study_board(n: usize, holes: usize, index: u64) -> Board {
    let seed = board_seed(n, holes, index);
    let Some(lp) = sample_board(n, holes, &mut Rng64::new(seed)) else {
        return Board::default();
    };
    let mut board = Board {
        drawn: true,
        ..Board::default()
    };
    let study = 1000 + STUDY_STREAM;
    board.basic_exact = thin(&lp, seed, study, &[BASIC]).exact;
    board.local_exact = thin(&lp, seed, study, &[BASIC, LOCAL]).exact;
    let regions = thin(&lp, seed, study, &[BASIC, LOCAL, REGIONS]);
    if regions.exact {
        board.regions_exact = true;
        board.regions_in = BAND_TIERS.map(|tier| solves(tier, &regions.puzzle));
    }
    for (which, tier) in BAND_TIERS.into_iter().enumerate() {
        let stream = 7000 + 10 * which as u64;
        let made = thin(&lp, seed, stream, &[BASIC, LOCAL, tier]);
        board.millis[which] = made.millis;
        if made.exact {
            board.exact[which] = Some(Exact::of(&made.puzzle, tier));
            match tier.id {
                "numbered-bands" => board.swapped[0] = Some(solves(LINES, &made.puzzle)),
                "lines" => {
                    board.swapped[1] = Some(solves(NUMBERED, &made.puzzle));
                    board.rows_below =
                        Some([BASIC_ROWS, LOCAL_ROWS].map(|t| solves(t, &made.puzzle)));
                }
                _ => {}
            }
        }
        let above = thin(&lp, seed, stream + 1, &[BASIC, LOCAL, tier, REGIONS]);
        board.above[which] = above.exact;
    }
    let with_rows = [BASIC_ROWS, LOCAL_ROWS, LINES_ROWS, REGIONS_ROWS];
    board.rows_local = thin(&lp, seed, 7100, &with_rows[..2]).exact;
    let lines = thin(&lp, seed, 7101, &with_rows[..3]);
    if lines.exact {
        let trace = trace_in(
            &with_row_counts(&lines.puzzle),
            LINES_ROWS.cap,
            LINES_ROWS.areas,
        );
        assert!(trace.solved, "a puzzle of the tier is solved by its trace");
        board.rows_lines = Some(trace.steps_of(Technique::ColourCount));
    }
    board.rows_above = thin(&lp, seed, 7102, &with_rows).exact;
    board
}

/// The boards of one kind, in the order of their index, on `threads`
/// threads.
fn study_kind(n: usize, holes: usize, boards: u64, threads: usize) -> Vec<Board> {
    let next = AtomicUsize::new(0);
    let results = Mutex::new(vec![Board::default(); boards as usize]);
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| {
                loop {
                    let index = next.fetch_add(1, Ordering::Relaxed);
                    if index >= boards as usize {
                        break;
                    }
                    let board = study_board(n, holes, index as u64);
                    results.lock().expect("no worker panicked")[index] = board;
                }
            });
        }
    });
    results.into_inner().expect("no worker panicked")
}

fn median_of(mut values: Vec<f64>) -> f64 {
    if values.is_empty() {
        return f64::NAN;
    }
    values.sort_by(f64::total_cmp);
    let middle = values.len() / 2;
    if values.len() % 2 == 1 {
        values[middle]
    } else {
        (values[middle - 1] + values[middle]) / 2.0
    }
}

fn median(values: impl Iterator<Item = usize>) -> f64 {
    median_of(values.map(|value| value as f64).collect())
}

/// `part` of `whole` with its share in per cent.
fn share(part: usize, whole: usize) -> String {
    if whole == 0 {
        format!("{part}")
    } else {
        format!("{part} ({:.0}%)", 100.0 * part as f64 / whole as f64)
    }
}

/// The smallest and the largest share among the kinds of board, as text.
fn range(shares: &[(usize, usize)]) -> String {
    let percent: Vec<f64> = shares
        .iter()
        .filter(|&&(_, whole)| whole > 0)
        .map(|&(part, whole)| 100.0 * part as f64 / whole as f64)
        .collect();
    let low = percent.iter().copied().fold(f64::INFINITY, f64::min);
    let high = percent.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    if percent.is_empty() {
        "no puzzle".into()
    } else if (high - low).abs() < 0.5 {
        format!("{low:.0}%")
    } else {
        format!("{low:.0}% to {high:.0}%")
    }
}

fn row(cells: &[String]) {
    println!("| {} |", cells.join(" | "));
}

fn header(cells: &[&str]) {
    println!("| {} |", cells.join(" | "));
    println!("|{}", "---|".repeat(cells.len()));
}

/// The boards of one kind with their name.
struct Kind {
    name: String,
    boards: Vec<Board>,
}

impl Kind {
    fn drawn(&self) -> usize {
        self.boards.iter().filter(|board| board.drawn).count()
    }

    fn count(&self, which: impl Fn(&Board) -> bool) -> usize {
        self.boards.iter().filter(|board| which(board)).count()
    }

    fn exact(&self, which: usize) -> impl Iterator<Item = &Exact> {
        self.boards
            .iter()
            .filter_map(move |board| board.exact[which].as_ref())
    }
}

fn part_1(kinds: &[Kind]) {
    println!("## 1. What part of today's hard tier is band work\n");
    println!(
        "The puzzles of `lab study --scale named` for `regions`, kept where they need exactly \
         that tier (not solvable at `local`).\n"
    );
    let solvable: Vec<String> = BAND_TIERS
        .iter()
        .map(|tier| format!("solvable at `{}`", tier.id))
        .collect();
    let mut columns = vec!["boards", "drawn", "need exactly `regions`"];
    columns.extend(solvable.iter().map(String::as_str));
    header(&columns);
    let mut shares = BAND_TIERS.map(|_| Vec::new());
    for kind in kinds {
        let exact = kind.count(|b| b.regions_exact);
        let mut cells = vec![
            kind.name.clone(),
            kind.drawn().to_string(),
            exact.to_string(),
        ];
        for (which, shares) in shares.iter_mut().enumerate() {
            let part = kind.count(|b| b.regions_exact && b.regions_in[which]);
            shares.push((part, exact));
            cells.push(share(part, exact));
        }
        row(&cells);
    }
    println!(
        "\nOf the puzzles that need exactly `regions`, `bands` solves {}, `numbered-bands` {} and \
         `lines` {}, depending on the kind of board.\n",
        range(&shares[0]),
        range(&shares[1]),
        range(&shares[2])
    );
}

fn part_2(kinds: &[Kind]) {
    println!("## 2. A tier of its own\n");
    for (which, tier) in BAND_TIERS.iter().enumerate() {
        println!(
            "### Thinned for `{}`\n\nEach board thinned directly for `{}` (four attempts); \
             a puzzle counts if it needs exactly that tier (not solvable at `local`). Its \
             trace is the one of the tier, in the tier's own mode.\n",
            tier.id, tier.id
        );
        header(&[
            "boards",
            "drawn",
            "exact puzzle",
            "median walls",
            "median counts",
            "median steps after basic",
            "need a colour count",
            "two-ways-in alone",
        ]);
        let mut exact_shares = Vec::new();
        let mut cc_shares = Vec::new();
        for kind in kinds {
            let exact: Vec<&Exact> = kind.exact(which).collect();
            let need = exact.iter().filter(|e| !e.colour_counts.is_empty()).count();
            exact_shares.push((exact.len(), kind.drawn()));
            cc_shares.push((need, exact.len()));
            row(&[
                kind.name.clone(),
                kind.drawn().to_string(),
                share(exact.len(), kind.drawn()),
                median(exact.iter().map(|e| e.walls)).to_string(),
                median(exact.iter().map(|e| e.counts)).to_string(),
                median(exact.iter().map(|e| e.after_basic)).to_string(),
                share(need, exact.len()),
                share(exact.len() - need, exact.len()),
            ]);
        }
        println!(
            "\nAn attempt ends in a puzzle of exactly `{}` on {} of the boards; {} of those \
             puzzles have a colour count in their trace.\n",
            tier.id,
            range(&exact_shares),
            range(&cc_shares)
        );

        println!("Colour-count steps per puzzle, among the puzzles that have one:\n");
        header(&[
            "boards",
            "puzzles",
            "1",
            "2",
            "3",
            "4",
            "5 or more",
            "median",
        ]);
        for kind in kinds {
            let per: Vec<usize> = kind
                .exact(which)
                .map(|e| e.colour_counts.len())
                .filter(|&steps| steps > 0)
                .collect();
            let mut cells = vec![kind.name.clone(), per.len().to_string()];
            for steps in 1..=5 {
                let count = per
                    .iter()
                    .filter(|&&s| s == steps || (steps == 5 && s >= 5))
                    .count();
                cells.push(share(count, per.len()));
            }
            cells.push(median(per.iter().copied()).to_string());
            row(&cells);
        }
        let ones: Vec<(usize, usize)> = kinds
            .iter()
            .map(|kind| {
                let per: Vec<usize> = kind
                    .exact(which)
                    .map(|e| e.colour_counts.len())
                    .filter(|&steps| steps > 0)
                    .collect();
                (per.iter().filter(|&&s| s == 1).count(), per.len())
            })
            .collect();
        println!(
            "\nA single colour-count step is the whole of it in {} of these puzzles.\n",
            range(&ones)
        );

        println!("The colour-count steps themselves:\n");
        header(&[
            "boards",
            "steps",
            "at the frame",
            "between two lines",
            "width 1",
            "2",
            "3",
            "4 or more",
            "with the numbers",
            "colours alone",
        ]);
        let mut frame_shares = Vec::new();
        let mut number_shares = Vec::new();
        for kind in kinds {
            let steps: Vec<BandStep> = kind
                .exact(which)
                .flat_map(|e| e.colour_counts.iter().copied())
                .collect();
            let total = steps.len();
            let frame = steps.iter().filter(|s| s.frame).count();
            let numbers = steps.iter().filter(|s| s.numbers).count();
            frame_shares.push((frame, total));
            number_shares.push((numbers, total));
            let mut cells = vec![
                kind.name.clone(),
                total.to_string(),
                share(frame, total),
                share(total - frame, total),
            ];
            for width in 1..=4 {
                let count = steps
                    .iter()
                    .filter(|s| s.width == width || (width == 4 && s.width >= 4))
                    .count();
                cells.push(share(count, total));
            }
            cells.push(share(numbers, total));
            cells.push(share(total - numbers, total));
            row(&cells);
        }
        println!(
            "\n{} of the steps are on a band at the frame, and {} name the line counts they \
             rest on.\n",
            range(&frame_shares),
            range(&number_shares)
        );
    }
}

fn part_3(kinds: &[Kind]) {
    println!("## 3. What is left above\n");
    println!(
        "Each board thinned for `regions` so that the result is not solvable at the band tier \
         (four attempts).\n"
    );
    let above: Vec<String> = BAND_TIERS
        .iter()
        .map(|tier| format!("above `{}`", tier.id))
        .collect();
    let mut columns = vec!["boards", "drawn"];
    columns.extend(above.iter().map(String::as_str));
    header(&columns);
    let mut shares = BAND_TIERS.map(|_| Vec::new());
    for kind in kinds {
        let mut cells = vec![kind.name.clone(), kind.drawn().to_string()];
        for (which, shares) in shares.iter_mut().enumerate() {
            let part = kind.count(|b| b.above[which]);
            shares.push((part, kind.drawn()));
            cells.push(share(part, kind.drawn()));
        }
        row(&cells);
    }
    println!(
        "\nA puzzle of `regions` that `bands` does not solve comes out on {} of the boards, one \
         that `numbered-bands` does not solve on {}, one that `lines` does not solve on {}.\n",
        range(&shares[0]),
        range(&shares[1]),
        range(&shares[2])
    );
}

fn part_4(kinds: &[Kind]) {
    println!("## 4. Three tiers from one board\n");
    println!(
        "Boards on which every tier of the row gives a puzzle that needs exactly that tier: \
         `basic` and `local` as `lab study` thins them, the band tier from part 2, and \
         `regions` above the band tier from part 3.\n"
    );
    let tiers: Vec<String> = BAND_TIERS
        .iter()
        .map(|tier| format!("basic, local, {}", tier.id))
        .collect();
    let mut columns = vec!["boards", "drawn", "basic", "local"];
    for tier in &tiers {
        columns.push(tier);
        columns.push("and regions");
    }
    header(&columns);
    let mut shares = BAND_TIERS.map(|_| [Vec::new(), Vec::new()]);
    for kind in kinds {
        let drawn = kind.drawn();
        let mut cells = vec![
            kind.name.clone(),
            drawn.to_string(),
            share(kind.count(|b| b.drawn && b.basic_exact), drawn),
            share(kind.count(|b| b.drawn && b.local_exact), drawn),
        ];
        for (which, shares) in shares.iter_mut().enumerate() {
            let three = |b: &Board| b.basic_exact && b.local_exact && b.exact[which].is_some();
            let part = kind.count(three);
            shares[0].push((part, drawn));
            cells.push(share(part, drawn));
            let part = kind.count(|b| three(b) && b.above[which]);
            shares[1].push((part, drawn));
            cells.push(share(part, drawn));
        }
        row(&cells);
    }
    println!(
        "\n`basic`, `local` and `bands` come from {} of the boards, with `regions` as a fourth \
         from {}; with `numbered-bands` in place of `bands` from {} and {}; with `lines` from {} \
         and {}.\n",
        range(&shares[0][0]),
        range(&shares[0][1]),
        range(&shares[1][0]),
        range(&shares[1][1]),
        range(&shares[2][0]),
        range(&shares[2][1])
    );
}

fn part_5(kinds: &[Kind]) {
    println!("## 5. One side of a line, or a band between two\n");
    println!(
        "The puzzles of part 2 that need exactly `numbered-bands`, and whether `lines` solves \
         them; those that need exactly `lines`, and whether `numbered-bands` solves them.\n"
    );
    header(&[
        "boards",
        "need `numbered-bands`",
        "solvable at `lines`",
        "need `lines`",
        "solvable at `numbered-bands`",
    ]);
    let mut totals = [(0, 0), (0, 0)];
    for kind in kinds {
        let mut cells = vec![kind.name.clone()];
        for (which, total) in totals.iter_mut().enumerate() {
            let thinned = kind.count(|b| b.swapped[which].is_some());
            let solved = kind.count(|b| b.swapped[which] == Some(true));
            total.0 += solved;
            total.1 += thinned;
            cells.push(thinned.to_string());
            cells.push(share(solved, thinned));
        }
        row(&cells);
    }
    println!(
        "\nOf {} puzzles thinned for `numbered-bands`, `lines` solves {}; of {} thinned for \
         `lines`, `numbered-bands` solves {}.\n",
        totals[0].1, totals[0].0, totals[1].1, totals[1].0
    );
}

fn part_6(kinds: &[Kind]) {
    println!("## 6. A solver who counts along rows\n");
    println!(
        "A row or column of cells whose two grid lines carry counts (the frame counts as 0) \
         holds as many lines between its cells as it has cells, less half the sum of the two \
         counts. The ladder has no such step; here every such count is one more counting clue \
         for the rater.\n"
    );
    println!(
        "The puzzles of part 2 that need exactly `lines`, given to a solver who counts along \
         rows:\n"
    );
    header(&[
        "boards",
        "need `lines`",
        "solvable at `basic` with row counts",
        "solvable at `local` with row counts",
    ]);
    let mut below = [0, 0, 0];
    for kind in kinds {
        let thinned = kind.count(|b| b.rows_below.is_some());
        let solved = [0, 1].map(|at| kind.count(|b| b.rows_below.is_some_and(|s| s[at])));
        below[0] += thinned;
        below[1] += solved[0];
        below[2] += solved[1];
        row(&[
            kind.name.clone(),
            thinned.to_string(),
            share(solved[0], thinned),
            share(solved[1], thinned),
        ]);
    }
    println!(
        "\nOf {} puzzles that need `lines`, row counts solve {} with the basic techniques and \
         {} with the local ones.\n",
        below[0], below[1], below[2]
    );
    println!(
        "Each board thinned again with row counts in every tier: for `local`, for `lines`, and \
         for `regions` above `lines` (four attempts each); a puzzle counts if it needs exactly \
         its tier.\n"
    );
    header(&[
        "boards",
        "drawn",
        "exact `local`",
        "exact `lines`",
        "median colour counts",
        "one colour count",
        "`regions` above `lines`",
    ]);
    let mut exact = Vec::new();
    for kind in kinds {
        let drawn = kind.drawn();
        let steps: Vec<usize> = kind.boards.iter().filter_map(|b| b.rows_lines).collect();
        exact.push((steps.len(), drawn));
        row(&[
            kind.name.clone(),
            drawn.to_string(),
            share(kind.count(|b| b.rows_local), drawn),
            share(steps.len(), drawn),
            format!("{}", median(steps.iter().copied())),
            share(steps.iter().filter(|&&k| k == 1).count(), steps.len()),
            share(kind.count(|b| b.rows_above), drawn),
        ]);
    }
    println!(
        "\nWith row counts in every tier, a puzzle of exactly `lines` comes from {} of the \
         boards.\n",
        range(&exact)
    );
}

fn part_7(kinds: &[Kind], threads: usize) {
    println!("## 7. Time per puzzle\n");
    println!(
        "Wall-clock time of one thinning for the band tier, all attempts, on {threads} \
         threads.\n"
    );
    let medians: Vec<String> = BAND_TIERS
        .iter()
        .map(|tier| format!("`{}` median ms", tier.id))
        .collect();
    let mut columns = vec!["boards"];
    for median in &medians {
        columns.push(median);
        columns.push("slowest ms");
    }
    header(&columns);
    let mut slowest: f64 = 0.0;
    for kind in kinds {
        let mut cells = vec![kind.name.clone()];
        for which in 0..BAND_TIERS.len() {
            let times: Vec<f64> = kind
                .boards
                .iter()
                .filter(|b| b.drawn)
                .map(|b| b.millis[which])
                .collect();
            let max = times.iter().copied().fold(0.0, f64::max);
            slowest = slowest.max(max);
            cells.push(format!("{:.0}", median_of(times)));
            cells.push(format!("{max:.0}"));
        }
        row(&cells);
    }
    println!(
        "\nThe slowest thinning for a band tier took {slowest:.0} ms. These times are the only \
         numbers that change from run to run.\n"
    );
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let number = |at: usize, default: u64| -> u64 {
        args.get(at)
            .and_then(|arg| arg.parse().ok())
            .unwrap_or(default)
    };
    let boards = [number(1, 20), number(2, 10)];
    let threads = number(3, 2).max(1) as usize;
    let mut kinds = Vec::new();
    for (size, n) in [8, 10].into_iter().enumerate() {
        for holes in [0, 2] {
            let name = match holes {
                0 => format!("{n}×{n} open"),
                _ => format!("{n}×{n}, {holes} black cells"),
            };
            kinds.push(Kind {
                name,
                boards: study_kind(n, holes, boards[size], threads),
            });
        }
    }
    println!("# Line counts: a tier of colour counts on bands\n");
    println!(
        "{} boards of each kind of size 8 and {} of size 10, the boards of `lab study` (seed \
         {STUDY_SEED}); four attempts per puzzle.\n",
        boards[0], boards[1]
    );
    part_1(&kinds);
    part_2(&kinds);
    part_3(&kinds);
    part_4(&kinds);
    part_5(&kinds);
    part_6(&kinds);
    part_7(&kinds, threads);
}
