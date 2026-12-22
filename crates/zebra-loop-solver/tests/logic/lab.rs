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

#[test]
fn techniques_reach_the_marks_that_those_of_the_lab_reach() {
    let lines = include_str!("../data/logic.txt").lines();
    let mut puzzles = 0;
    // Puzzles on which a set reaches more than the easy techniques alone.
    let mut more = [0; SETS.len()];
    for line in lines.filter(|line| !line.starts_with('#')) {
        let fields: Vec<&str> = line.split(' ').collect();
        assert_eq!(fields.len(), 2 + SETS.len());
        let puzzle = Puzzle::from_compact(fields[0]).unwrap();
        let start = match fields[1] {
            "-" => Board::new(&puzzle),
            marks => board_of(&puzzle, marks),
        };
        for (set, field) in fields[2..].iter().enumerate() {
            let techniques = [&EASY, SETS[set]].concat();
            let reached = reach(&puzzle, &start, &techniques);
            assert_eq!(
                draw(&puzzle, &reached),
                draw(&puzzle, &board_of(&puzzle, field)),
                "{techniques:?} from\n{}",
                draw(&puzzle, &start)
            );
            more[set] += usize::from(field != &fields[2]);
        }
        puzzles += 1;
    }
    assert_eq!(puzzles, 320);
    assert!(more[1..].iter().all(|&count| count >= 30), "{more:?}");
}
