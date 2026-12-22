//! Hand-built positions in which one technique is the cheapest with a step.

use zebra_loop_core::Mark;
use zebra_loop_sampler::{Field, LoopTable};
use zebra_loop_solver::logic::{
    Boundary, Case, Colour, Half, LADDER, Reason, Technique, all_steps, next_step,
};

use Mark::{Cross, Line as Drawn};

use crate::common::{horizontal, vertical};
use crate::picture::read;
use crate::support::agrees;

/// A vertical side, between the cells `(r, c)` and `(r, c + 1)`.
const V: bool = true;
/// A horizontal side, between the cells `(r, c)` and `(r + 1, c)`.
const H: bool = false;

/// Checks that no technique before that of `reason` has a step on `picture`, that
/// the next step is the one described, and that it holds in every solution that
/// agrees with the marks, of which there is one at least.
fn expect(
    picture: &str,
    technique: Technique,
    reason: Reason,
    marks: &[(bool, usize, usize, Mark)],
) {
    let (puzzle, board) = read(picture);
    for rung in &LADDER[..technique.position()] {
        let steps = all_steps(&puzzle, &board, rung.technique);
        assert_eq!(steps, Ok(Vec::new()), "{}", rung.id);
    }
    let step = next_step(&puzzle, &board).unwrap().expect("a step");
    assert_eq!((step.technique, &step.reason), (technique, &reason));
    let grid = puzzle.grid();
    let mut expected: Vec<(usize, Mark)> = marks
        .iter()
        .map(|&(vertical, r, c, mark)| {
            let side = if vertical {
                grid.v_side(r, c)
            } else {
                grid.h_side(r, c)
            };
            (side, mark)
        })
        .collect();
    expected.sort_by_key(|&(side, _)| side);
    assert_eq!(step.marks, expected);

    let table = LoopTable::new(&Field::from_puzzle(&puzzle));
    let mut solutions = 0;
    for lp in (0..table.count()).map(|index| table.nth(index)) {
        if lp.satisfies(&puzzle) && agrees(&board, &lp) {
            solutions += 1;
            for &(side, mark) in &expected {
                assert_eq!(lp.has_line(side), mark == Drawn, "side {side} in\n{lp}");
            }
        }
    }
    assert!(solutions > 0, "the position has no solution");
}

// ----- one position per technique -----

/// The loop passes straight through the second cell of the second row.
const FULL_CELL: &str = "
  +---+---+---+---+
  | .   .   .   . |
  +   +   +   +   +
  | .---.---.   . |
  +   +   +   +   +
  | .   .   .   . |
  +   +   +   +   +
  | .   .   .   . |
  +---+---+---+---+";

#[test]
fn full_cell() {
    let reason = Reason::FullCell { cell: 5 };
    let marks = [(H, 0, 1, Cross), (H, 1, 1, Cross)];
    expect(FULL_CELL, Technique::FullCell, reason, &marks);
}

/// A corner has two sides only.
const TWO_OPEN_SIDES: &str = "
  +---+---+---+---+
  | .   .   .   . |
  +   +   +   +   +
  | .   .   .   . |
  +   +   +   +   +
  | .   .   .   . |
  +   +   +   +   +
  | .   .   .   . |
  +---+---+---+---+";

#[test]
fn two_open_sides() {
    let reason = Reason::TwoOpenSides { cell: 0 };
    let marks = [(V, 0, 0, Drawn), (H, 0, 0, Drawn)];
    expect(TWO_OPEN_SIDES, Technique::TwoOpenSides, reason, &marks);
}

#[test]
fn two_open_sides_of_which_one_is_a_line() {
    // The second cell has a line on its left and a wall on its right.
    let picture = "
  +---+---+---+---+
  | .---. | .---. |
  + | +   +   + | +
  | .   .   .   . |
  +   +   +   +   +
  | .   .   .   . |
  + | +   +   + | +
  | .---.   .---. |
  +---+---+---+---+";
    let reason = Reason::TwoOpenSides { cell: 1 };
    let marks = [(H, 0, 1, Drawn)];
    expect(picture, Technique::TwoOpenSides, reason, &marks);
}

/// The four cells in the upper left must not close a loop by themselves.
const NO_EARLY_LOOP: &str = "
  +---+---+---+---+
  | .---. x .---. |
  + | + | + | + | +
  | .   .   .   . |
  +   +   +   +   +
  | .   .   .   . |
  + | +   +   + | +
  | .---.   .---. |
  +---+---+---+---+";

#[test]
fn no_early_loop() {
    let reason = Reason::NoEarlyLoop {
        side: 3,
        ends: [4, 5],
        chain: vec![4, 0, 1, 5],
    };
    expect(
        NO_EARLY_LOOP,
        Technique::NoEarlyLoop,
        reason,
        &[(V, 1, 0, Cross)],
    );
}

/// The two corners have the two crossings of the first vertical line.
const LINE_COUNT: &str = "
      2
  +---+---+---+---+
  | .---.   .---. |
  + | +   +   + | +
  | .   .   .   . |
  +   +   +   +   +
  | .   .   .   . |
  + | +   +   + | +
  | .---.   .---. |
  +---+---+---+---+";

#[test]
fn line_count_that_is_reached() {
    let reason = Reason::LineCount {
        line: vertical(1),
        count: 2,
        drawn: 2,
        open: 2,
        case: Case::Reached,
    };
    let marks = [(V, 1, 0, Cross), (V, 2, 0, Cross)];
    expect(LINE_COUNT, Technique::LineCount, reason, &marks);
}

#[test]
fn line_count_that_needs_all() {
    let picture = LINE_COUNT.replace("      2", "      4");
    let reason = Reason::LineCount {
        line: vertical(1),
        count: 4,
        drawn: 2,
        open: 2,
        case: Case::NeedsAll,
    };
    let marks = [(V, 1, 0, Drawn), (V, 2, 0, Drawn)];
    expect(&picture, Technique::LineCount, reason, &marks);
}

/// The loop crosses the third row four times, over its two boundaries, so its six
/// cells are joined by four lines. One of the five places for them is taken.
const ROW_COUNT: &str = "
  +---+---+---+---+---+---+
  | .---.   .   .   .---. |
  + | +   +   +   +   + | +
  | . x .   .   .   .   . |
2 + | +   +   +   +   +   +
  | . x .   .   .   .   . |
2 + | +   +   +   +   +   +
  | . x .   .   .   .   . |
  + | +   +   +   +   +   +
  | . x .   .   .   .   . |
  + | +   +   +   +   + | +
  | .---.   .   .   .---. |
  +---+---+---+---+---+---+";

#[test]
fn row_count_that_needs_all() {
    let reason = Reason::RowCount {
        column: false,
        index: 2,
        cells: 6,
        before: Boundary::Crossed(2),
        after: Boundary::Crossed(2),
        joins: 4,
        drawn: 0,
        open: 4,
        case: Case::NeedsAll,
    };
    let marks = [1, 2, 3, 4].map(|c| (V, 2, c, Drawn));
    expect(ROW_COUNT, Technique::RowCount, reason, &marks);
}

#[test]
fn row_count_of_a_column_that_is_reached() {
    // Of the six cells of the third column two pairs are joined, and there is no
    // third pair: the other two cells are passed from left to right.
    let picture = "
          4   4
  +---+---+---+---+---+---+
  | .---.   .   .   .---. |
  + | +   + | +   +   + | +
  | .   .   .   .   .   . |
  +   +   +   +   +   +   +
  | .   .   .   .   .   . |
  +   +   +   +   +   +   +
  | .   .   .   .   .   . |
  +   +   +   +   +   +   +
  | .   .   .   .   .   . |
  + | +   + | +   +   + | +
  | .---.   .   .   .---. |
  +---+---+---+---+---+---+";
    let reason = Reason::RowCount {
        column: true,
        index: 2,
        cells: 6,
        before: Boundary::Crossed(4),
        after: Boundary::Crossed(4),
        joins: 2,
        drawn: 2,
        open: 3,
        case: Case::Reached,
    };
    let marks = [1, 2, 3].map(|r| (H, r, 2, Cross));
    expect(picture, Technique::RowCount, reason, &marks);
}

/// The second cell of the third row cannot go left and down: with the corner
/// that would be a loop of four cells. So it goes up.
const WAYS_THROUGH: &str = "
  +---+---+---+---+
  | .---.   .---. |
  + | +   +   + | +
  | .   .   .   . |
  +   +   +   +   +
  | .   . | .   . |
  + | +   +   + | +
  | .---.   .---. |
  +---+---+---+---+";

#[test]
fn ways_through() {
    let reason = Reason::WaysThrough {
        cell: 9,
        side: 17,
        ends: [8, 13],
        chain: vec![8, 12, 13],
    };
    expect(
        WAYS_THROUGH,
        Technique::WaysThrough,
        reason,
        &[(H, 1, 1, Drawn)],
    );
}

/// The six cells in the lower right are joined to the rest by two sides.
const TWO_WAYS_IN: &str = "
  +---+---+---+---+---+---+
  | .---.   .   .   .---. |
  + | +   +   +   +   + | +
  | .   .   .   .   .   . |
  +   +   +   +   +   +   +
  | .   .   .   .   .   . |
  +   +   +   +   + x +   +
  | .   .   .   . x .---. |
  +   +   +   +   + | +   +
  | .   .   .   . x .   . |
  + | +   +   +   +   + | +
  | .---.   .   .   .---. |
  +---+---+---+---+---+---+";

#[test]
fn two_ways_in() {
    let reason = Reason::TwoWaysIn {
        sides: [28, 47],
        part: vec![22, 23, 28, 29, 34, 35],
    };
    let marks = [(V, 5, 3, Drawn), (H, 2, 5, Drawn)];
    expect(TWO_WAYS_IN, Technique::TwoWaysIn, reason, &marks);
}

#[test]
fn two_ways_in_between_halves_shows_the_first_one() {
    let picture = "
  +---+---+---+---+
  | .---.   .---. |
  + | +   +   + | +
  | .   . | .   . |
  +   + | + | +   +
  | .   . | .   . |
  + | +   +   + | +
  | .---.   .---. |
  +---+---+---+---+";
    let reason = Reason::TwoWaysIn {
        sides: [1, 10],
        part: vec![0, 1, 4, 5, 8, 9, 12, 13],
    };
    let marks = [(V, 0, 1, Drawn), (V, 3, 1, Drawn)];
    expect(picture, Technique::TwoWaysIn, reason, &marks);
}

/// The left half has as many dark as light cells, so of the two crossings of the
/// middle line one is at a light cell. The wall leaves one place for it.
const LINE_COLOURS: &str = "
          2
  +---+---+---+---+
  | .---.   .---. |
  + | +   +   + | +
  | .   .   .   . |
  +   + | + | +   +
  | .   . | .   . |
  + | +   +   + | +
  | .---.   .---. |
  +---+---+---+---+";

#[test]
fn line_colours_that_need_all() {
    let reason = Reason::LineColours {
        line: vertical(2),
        count: 2,
        half: Half::Before,
        dark: 4,
        light: 4,
        colour: Colour::Light,
        need: 1,
        drawn: 0,
        open: 1,
        case: Case::NeedsAll,
    };
    expect(
        LINE_COLOURS,
        Technique::LineColours,
        reason,
        &[(V, 0, 1, Drawn)],
    );
}

#[test]
fn line_colours_that_are_reached() {
    let picture = "
  +---+---+---+---+
  | .---.   .---. |
  + | +   +   + | +
  | . x .   .   . |
2 + | +   +   +   +
  | . | .   .   . |
  + | +   +   + | +
  | .---.   .---. |
  +---+---+---+---+";
    let reason = Reason::LineColours {
        line: horizontal(2),
        count: 2,
        half: Half::Before,
        dark: 4,
        light: 4,
        colour: Colour::Light,
        need: 1,
        drawn: 1,
        open: 1,
        case: Case::Reached,
    };
    expect(picture, Technique::LineColours, reason, &[(H, 1, 2, Cross)]);
}

#[test]
fn line_colours_with_a_black_cell_on_the_smaller_side() {
    // The last column has one dark cell more than light ones, so three of the
    // four crossings are at its dark cells. The lines and crosses keep the easier
    // techniques from having a step.
    let picture = "
                      4
  +---+---+---+---+---+---+
  | .---.---.   .---.   # |
  + | +   +   +   + | +   +
  | .   #   .   . x .---. |
  + | +   + | + | + x + | +
  | . x .---. x .---.   . |
  + | + | +---+---+   +   +
  | . x .   .   .   .   . |
  + | +   +   +   +   +   +
  | . x .   .   .   .   . |
  + | +   +   +   +   + | +
  | .---.   .   .   .---. |
  +---+---+---+---+---+---+";
    let reason = Reason::LineColours {
        line: vertical(5),
        count: 4,
        half: Half::After,
        dark: 3,
        light: 2,
        colour: Colour::Dark,
        need: 3,
        drawn: 2,
        open: 1,
        case: Case::NeedsAll,
    };
    expect(picture, Technique::LineColours, reason, &[(V, 3, 4, Drawn)]);
}
