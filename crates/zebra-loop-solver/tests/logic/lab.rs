//! The marks that techniques reach against those of `lab-rate`, from which most
//! of them were ported.
//!
//! `tests/data/logic.txt` holds what `lab-rate` found. The product does not depend
//! on the lab, so the file is kept here; the binary `logic` of `lab-pins` writes it.
//! It has 320 puzzles of sizes 4 to 10 with walls, black cells and line
//! counts, all read off loops that `lab-frontier` drew uniformly, so every puzzle
//! has a solution. Half of them were thinned for as long as the last set of
//! techniques below solves them, the others have a random part of the clues.
//!
//! Every line that does not start with `#` is a puzzle, with fields separated by
//! spaces:
//!
//! 1. the puzzle in its compact form;
//! 2. the marks to start from, all of them right, or `-` for the givens;
//! 3. to 6. the marks that each of the four sets of techniques reaches from there,
//!    applied until none of them has a step.
//!
//! Marks are two bits per side, `10` for `Line`, `01` for `Cross` and `00` for
//! `Unknown`, in hexadecimal digits with the highest bit first.
//!
//! The sets are the lab's `full-cell`, `two-exits`, `early-loop` and `count` alone,
//! and with `junction`, with `colour-count`, and with `two-ways-in` and
//! `colour-count` on top. Of `colour-count` only the steps on all the cells on one
//! side of a counted grid line are taken. These are the steps of the lab's mode
//! `Areas::Lines`, which has steps on cuts of two sides besides. With `two-ways-in`
//! next to it these cuts say nothing new, and the marks of the last set from the
//! givens are those of the lab's `closure_in` in that mode.
//!
//! `tests/data/areas.txt`, which the binary `areas` writes, does the same for all of
//! `colour-count`: the steps of the lab's mode `Areas::All`, on every rectangle and on
//! one side of every cut of two or three sides. These are the places of `line-colours`
//! and of `area-colours`, and the bands that `area-colours` leaves out. The first two
//! fields are those above, for other puzzles. The others are the marks
//!
//! 3. of the start and every step that `colour-count` has there, all set at once;
//! 4. to 6. that are reached with the lab's `full-cell`, `two-exits`, `early-loop` and
//!    `count`, with these and `colour-count`, and with `two-ways-in` on top.

use zebra_loop_core::{Board, Mark, Puzzle};
use zebra_loop_solver::logic::{Technique, all_steps};

use crate::picture::draw;
use crate::support::take;

/// The same sets in the product.
const SETS: [&[Technique]; 4] = [
    &[],
    &[Technique::WaysThrough],
    &[Technique::LineColours],
    &[Technique::TwoWaysIn, Technique::LineColours],
];
const EASY: [Technique; 4] = [
    Technique::FullCell,
    Technique::TwoOpenSides,
    Technique::NoEarlyLoop,
    Technique::LineCount,
];

/// The board of `puzzle` with the marks of a field.
fn board_of(puzzle: &Puzzle, field: &str) -> Board {
    let mut board = Board::new(puzzle);
    let bits: Vec<bool> = field
        .chars()
        .map(|c| c.to_digit(16).unwrap())
        .flat_map(|digit| [8, 4, 2, 1].map(|bit| digit & bit != 0))
        .collect();
    assert_eq!(bits.len(), 2 * puzzle.grid().n_sides());
    for (side, bits) in bits.chunks(2).enumerate() {
        let mark = match bits {
            [true, false] => Mark::Line,
            [false, true] => Mark::Cross,
            [false, false] => Mark::Unknown,
            _ => panic!("side {side} is both"),
        };
        if !board.is_given(side) {
            board.set(side, mark).unwrap();
        } else {
            assert_eq!(mark, Mark::Cross);
        }
    }
    board
}

fn reach(puzzle: &Puzzle, start: &Board, techniques: &[Technique]) -> Board {
    let mut board = start.clone();
    let mut step = || {
        let first = |&technique| {
            let steps = all_steps(puzzle, &board, technique).expect("there is a solution");
            steps.into_iter().next()
        };
        let step = techniques.iter().find_map(first)?;
        take(&mut board, &step);
        Some(())
    };
    while step().is_some() {}
    board
}

/// Asserts that the marks of `reached` are those of a field.
fn assert_field(puzzle: &Puzzle, reached: &Board, field: &str, what: &str) {
    assert_eq!(
        draw(puzzle, reached),
        draw(puzzle, &board_of(puzzle, field)),
        "{what}"
    );
}

/// The cases of a file: the puzzle, the board to start from, and the other fields.
fn cases(file: &'static str) -> Vec<(Puzzle, Board, Vec<&'static str>)> {
    let lines = file.lines().filter(|line| !line.starts_with('#'));
    let case = |line: &'static str| {
        let fields: Vec<&str> = line.split(' ').collect();
        let puzzle = Puzzle::from_compact(fields[0]).unwrap();
        let start = match fields[1] {
            "-" => Board::new(&puzzle),
            marks => board_of(&puzzle, marks),
        };
        (puzzle, start, fields[2..].to_vec())
    };
    lines.map(case).collect()
}

#[test]
fn techniques_reach_the_marks_that_those_of_the_lab_reach() {
    let cases = cases(include_str!("../data/logic.txt"));
    assert_eq!(cases.len(), 320);
    // Puzzles on which a set reaches more than the easy techniques alone.
    let mut more = [0; SETS.len()];
    for (puzzle, start, fields) in &cases {
        assert_eq!(fields.len(), SETS.len());
        for (set, field) in fields.iter().enumerate() {
            let techniques = [&EASY, SETS[set]].concat();
            let reached = reach(puzzle, start, &techniques);
            let what = format!("{techniques:?} from\n{}", draw(puzzle, start));
            assert_field(puzzle, &reached, field, &what);
            more[set] += usize::from(field != &fields[0]);
        }
    }
    assert!(more[1..].iter().all(|&count| count >= 30), "{more:?}");
}

#[test]
fn colours_mark_what_the_colour_count_of_the_lab_marks() {
    const COLOURS: [Technique; 2] = [Technique::LineColours, Technique::AreaColours];
    let cases = cases(include_str!("../data/areas.txt"));
    assert_eq!(cases.len(), 320);
    // Puzzles on which a field has more than the marks of the easy techniques, and
    // more than there are without `area-colours`.
    let (mut more, mut areas) = ([0; 2], [0; 2]);
    for (puzzle, start, fields) in &cases {
        let context = draw(puzzle, start);
        let mut once = start.clone();
        for technique in COLOURS {
            for step in all_steps(puzzle, start, technique).expect("there is a solution") {
                for (side, mark) in step.marks {
                    once.set(side, mark).unwrap();
                }
            }
        }
        assert_field(puzzle, &once, fields[0], &format!("once from\n{context}"));
        assert_field(puzzle, &reach(puzzle, start, &EASY), fields[1], &context);
        for (at, with) in [&[][..], &[Technique::TwoWaysIn]].into_iter().enumerate() {
            let techniques = [&EASY, with, &COLOURS].concat();
            let reached = reach(puzzle, start, &techniques);
            let what = format!("{techniques:?} from\n{context}");
            assert_field(puzzle, &reached, fields[2 + at], &what);
            more[at] += usize::from(fields[2 + at] != fields[1]);
            let lines = [&EASY, with, &[Technique::LineColours]].concat();
            areas[at] += usize::from(reach(puzzle, start, &lines) != reached);
        }
    }
    assert!(
        more.iter().chain(&areas).all(|&count| count >= 30),
        "{more:?} {areas:?}"
    );
}
