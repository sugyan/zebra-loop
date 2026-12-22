//! Hand-built positions in which one technique is the cheapest with a step, the
//! order of the places of each technique, and what each of them objects to.

use zebra_loop_core::{CellId, Line, Mark};
use zebra_loop_sampler::{Field, LoopTable};
use zebra_loop_solver::logic::{
    Area, Boundary, Case, Colour, Conflict, Consequence, Contradiction, Crossings, Half, LADDER,
    Reason, Technique, all_steps, next_step,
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
pub const FULL_CELL: &str = "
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
pub const TWO_OPEN_SIDES: &str = "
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
pub const NO_EARLY_LOOP: &str = "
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
pub const LINE_COUNT: &str = "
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
pub const ROW_COUNT: &str = "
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
pub const WAYS_THROUGH: &str = "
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
pub const TWO_WAYS_IN: &str = "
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
pub const LINE_COLOURS: &str = "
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

/// The six cells in the lower left have as many dark as light ones, so the loop
/// leaves them at a light cell as often as at a dark one, and that is once at
/// least. The wall leaves one light cell for it.
pub const AREA_COLOURS: &str = "
  +---+---+---+---+---+---+
  | .---.   .   .   .---. |
  + | +   +   +   +   + | +
  | .   .   .   .   .   . |
  +   +   +   +   +   +   +
  | .   .   .   .   .   . |
  +   +   +   +   +   +   +
  | .   .   .   .   .   . |
  +   + | +   +   +   +   +
  | .   . | .   .   .   . |
  + | +   +   +   +   + | +
  | .---.   .   .   .---. |
  +---+---+---+---+---+---+";

/// The sides on the outline of an area at the cells of one colour.
fn crossings(need: usize, drawn: usize, open: usize, case: Option<Case>) -> Crossings {
    Crossings {
        need,
        drawn,
        open,
        case,
    }
}

#[test]
fn area_colours_of_a_balanced_rectangle() {
    let reason = Reason::AreaColours {
        area: Area::Rectangle {
            top: 3,
            left: 0,
            bottom: 5,
            right: 1,
        },
        dark: 3,
        light: 3,
        at_dark: crossings(1, 0, 3, None),
        at_light: crossings(1, 0, 1, Some(Case::NeedsAll)),
    };
    let marks = [(H, 2, 0, Drawn)];
    expect(AREA_COLOURS, Technique::AreaColours, reason, &marks);
}

#[test]
fn area_colours_that_decide_both_colours() {
    // Five dark cells and four light ones in the upper left. The line at a light
    // one makes three at dark ones, for which there are three places.
    let picture = "
  +---+---+---+---+---+---+
  | .---.   .   .   .---. |
  + | +   +   +   +   + | +
  | .   .   .---.   .   . |
  +   +   +   +   +   +   +
  | .   .   .   #   .   . |
  +   +   +   +   +   +   +
  | .   .   .   #   .   . |
  +   +   +   +   +   +   +
  | .   .   .   .   .   . |
  + | +   +   +   +   + | +
  | .---.   .   .   .---. |
  +---+---+---+---+---+---+";
    let reason = Reason::AreaColours {
        area: Area::Rectangle {
            top: 0,
            left: 0,
            bottom: 2,
            right: 2,
        },
        dark: 5,
        light: 4,
        at_dark: crossings(3, 0, 3, Some(Case::NeedsAll)),
        at_light: crossings(1, 1, 1, Some(Case::Reached)),
    };
    let marks = [
        (V, 0, 2, Drawn),
        (H, 2, 0, Drawn),
        (H, 2, 1, Cross),
        (H, 2, 2, Drawn),
    ];
    expect(picture, Technique::AreaColours, reason, &marks);
}

#[test]
fn area_colours_of_a_part_behind_three_sides() {
    // The black cells and the crosses leave three ways between the cells on the
    // left and the others, one of them at a light cell on the left.
    let picture = "
  +---+---+---+---+---+---+
  | .---.---.   #   .---. |
  + | + x + | +   + | + | +
  | .   .   .   .   . x . |
  +   + | +   +   +   + | +
  | .   .   #   .   .   . |
  + | +   +   +   +   +   +
  | .   .   .   .   .   . |
  +   + | +   +   +   +   +
  | .   . x .   .   .   . |
  + | +   +   +   +   + | +
  | .---.   .   .   .---. |
  +---+---+---+---+---+---+";
    let reason = Reason::AreaColours {
        area: Area::Cells(vec![0, 1, 2, 6, 7, 8, 12, 13, 18, 19, 24, 25, 30, 31]),
        dark: 7,
        light: 7,
        at_dark: crossings(1, 0, 2, None),
        at_light: crossings(1, 0, 1, Some(Case::NeedsAll)),
    };
    let marks = [(V, 1, 2, Drawn)];
    expect(picture, Technique::AreaColours, reason, &marks);
}

/// The marks of a round, all by one technique.
fn round(technique: Technique, marks: &[(usize, Mark)]) -> Vec<Consequence> {
    let consequence = |&(side, mark)| Consequence {
        side,
        mark,
        technique,
    };
    marks.iter().map(consequence).collect()
}

/// With a line from above, the fifth cell of the fourth row would have both of its
/// lines. The cells beside it would both have to go down then, over a grid line
/// that has three of its four lines already.
pub const WHAT_IF: &str = "
  +---+---+---+---+---+---+
  | .---.   .   .   .---. |
  + | +   +   +   +   + | +
  | .   .   .   .   .   . |
  +   +   +   +   +   +   +
  | .   .   #   .   .   . |
  +   +   +   + | +   +   +
  | .   .   #   .   .   . |
4 + | + | +   +   + | +   +
  | . x .   .   .   .   . |
  + | +   +   +   +   + | +
  | .---.   .   .   .---. |
  +---+---+---+---+---+---+";

#[test]
fn what_if_a_count_is_exceeded() {
    let reason = Reason::WhatIf {
        side: 46,
        assumed: Drawn,
        rounds: vec![
            round(Technique::FullCell, &[(18, Cross), (19, Cross)]),
            // The line on the side 47 follows as well, but nothing rests on it.
            round(Technique::TwoOpenSides, &[(51, Drawn), (53, Drawn)]),
        ],
        conflict: Conflict::CountExceeded {
            line: horizontal(4),
            count: 4,
            drawn: 5,
        },
    };
    expect(WHAT_IF, Technique::WhatIf, reason, &[(H, 2, 4, Cross)]);
}

/// Without a line down from the second cell of the second row the eight cells in the
/// upper left close a loop. It takes three rounds to see that, and nothing else is
/// seen in two.
pub const DEEP_WHAT_IF: &str = "
  +---+---+---+---+---+---+
  | .---.---.   .   .---. |
  + | + x +   + | +   + | +
  | .   .   .   .   .   . |
  +   +   +   +   +   +   +
  | .   .   #   #   .   . |
  +   +   +   +   +   +   +
  | .   .   .   .   .   . |
  +   +   +   +   +   +   +
  | .   .   .   .   .   . |
  + | +   +   +   +   + | +
  | .---.   .   .   .---. |
  +---+---+---+---+---+---+";

#[test]
fn deep_what_if_a_loop_is_closed() {
    let reason = Reason::WhatIf {
        side: 37,
        assumed: Cross,
        rounds: vec![
            round(Technique::TwoOpenSides, &[(5, Drawn), (6, Drawn)]),
            round(Technique::NoEarlyLoop, &[(32, Cross)]),
            round(Technique::TwoOpenSides, &[(2, Drawn), (7, Drawn)]),
        ],
        conflict: Conflict::EarlyLoop {
            cells: vec![0, 1, 2, 3, 9, 8, 7, 6],
        },
    };
    let marks = [(H, 1, 1, Drawn)];
    expect(DEEP_WHAT_IF, Technique::DeepWhatIf, reason, &marks);
}

#[test]
fn deep_what_if_takes_four_rounds() {
    // A line between the last two cells of the fifth row makes a chain with the corner
    // below. Its other end has to go left, and in the end eight cells close a loop.
    let picture = "
  +---+---+---+---+---+---+
  | .---.   .   .---.---. |
  + | +   +   +   +   + | +
  | .   .   .   .   #   . |
  +   +   +   +   +   + | +
  | .   .   .   .   .   . |
  +   +   +   +   +   +   +
  | .   .   .   #   .   . |
  +   +   +   +   +   +   +
  | .   .   .   .   .   . |
4 + | +   +   +   +   + | +
  | .---.   .---.   .---. |
  +---+---+---+---+---+---+";
    let reason = Reason::WhatIf {
        side: 24,
        assumed: Drawn,
        rounds: vec![
            round(Technique::NoEarlyLoop, &[(58, Cross)]),
            round(Technique::TwoOpenSides, &[(28, Drawn)]),
            round(Technique::FullCell, &[(57, Cross)]),
            [
                round(Technique::TwoOpenSides, &[(22, Drawn), (23, Drawn)]),
                round(Technique::LineCount, &[(56, Drawn)]),
            ]
            .concat(),
        ],
        conflict: Conflict::EarlyLoop {
            cells: vec![26, 27, 28, 29, 35, 34, 33, 32],
        },
    };
    let marks = [(V, 4, 4, Cross)];
    expect(picture, Technique::DeepWhatIf, reason, &marks);
}

#[test]
fn what_if_a_loop_is_closed() {
    // With a line between the second and the third cell of the first row the eight
    // cells in the upper left close a loop.
    let picture = "
  +---+---+---+---+---+---+
  | .---.   .---.   .---. |
4 + | +   +   +   +   + | +
  | .   .---.   .   .   . |
  +   +---+---+   +   +   +
  | .   .   .   .   .   . |
  +   +   +   +   +   +   +
  | .   .   .   .   .   . |
  +   +   +   +   +   +   +
  | .   .   .   .   .   . |
  + | +   +   +   +   + | +
  | .---.   .   .   .---. |
  +---+---+---+---+---+---+";
    let reason = Reason::WhatIf {
        side: 1,
        assumed: Drawn,
        rounds: vec![
            round(Technique::FullCell, &[(31, Cross), (32, Cross)]),
            [
                round(Technique::TwoOpenSides, &[(5, Drawn), (7, Drawn)]),
                round(Technique::LineCount, &[(33, Drawn)]),
            ]
            .concat(),
        ],
        conflict: Conflict::EarlyLoop {
            cells: vec![0, 1, 2, 3, 9, 8, 7, 6],
        },
    };
    expect(picture, Technique::WhatIf, reason, &[(V, 0, 1, Cross)]);
}

#[test]
fn what_if_a_cell_gets_three_lines() {
    let picture = "
  +---+---+---+---+---+---+
  | .---.   .   .   .---. |
  + | +   +   +   +   + | +
  | .   .   .   .   .   . |
  +   +   +   +   +   +   +
  | .   .   .   .   .   . |
  +   +   +   +   +   +   +
  | .   .   .   .   .   . |
  +   +   +   +   +   + | +
  | .   .---.   .---. | . |
4 + | +   +   +   +   + | +
  | .---.   .   .   .---. |
  +---+---+---+---+---+---+";
    let reason = Reason::WhatIf {
        side: 22,
        assumed: Drawn,
        rounds: vec![
            round(Technique::FullCell, &[(56, Cross), (57, Cross)]),
            [
                round(Technique::TwoOpenSides, &[(26, Drawn)]),
                round(Technique::LineCount, &[(55, Drawn)]),
            ]
            .concat(),
        ],
        conflict: Conflict::TooManyLines { cell: 31, lines: 3 },
    };
    expect(picture, Technique::WhatIf, reason, &[(V, 4, 2, Cross)]);
}

#[test]
fn what_if_a_cell_or_a_count_runs_out_of_sides() {
    let picture = "
  +---+---+---+---+---+---+
  | .---.---.---.---.---. |
  + | + x + x +   + x + | +
  | .---.---.   #   .---. |
  + x + x + | +   + | +   +
  | .---.   .   .   .   # |
  + | +   +   + | +   +   +
  | .   .   .---. x .---. |
  +   +   +   + x +   + | +
  | .   .   .   .---. x . |
  + | +   +   +   +   + | +
  | .---.   .---.   .---. |
  +---+---+---+---+---+---+";
    let reason = Reason::WhatIf {
        side: 44,
        assumed: Drawn,
        rounds: vec![
            [
                round(Technique::FullCell, &[(12, Cross)]),
                round(Technique::NoEarlyLoop, &[(13, Cross)]),
            ]
            .concat(),
        ],
        conflict: Conflict::TooFewSides { cell: 15, left: 1 },
    };
    expect(picture, Technique::WhatIf, reason, &[(H, 2, 2, Cross)]);
    let picture = "
  +---+---+---+---+---+---+
  | .---.   .   .   .---. |
  + | +   +   +   +   + | +
  | .   .   .   .   .   . |
  +   +   +   +   +   +   +
  | .   .   #   #   .   . |
  + | + | +   +   + | + | +
  | .   . x .---.   . x . |
4 +   +   + | +   +   + | +
  | .   .---. x .   . x . |
  + | +---+ x + | + | + | +
  | .---.---.---. x .---. |
  +---+---+---+---+---+---+";
    let reason = Reason::WhatIf {
        side: 20,
        assumed: Drawn,
        rounds: vec![
            [
                round(Technique::FullCell, &[(48, Cross), (49, Cross)]),
                round(Technique::NoEarlyLoop, &[(51, Cross)]),
            ]
            .concat(),
        ],
        conflict: Conflict::CountOutOfReach {
            line: horizontal(4),
            count: 4,
            drawn: 2,
            open: 1,
        },
    };
    expect(picture, Technique::WhatIf, reason, &[(V, 4, 0, Cross)]);
}

// ----- the order of the places -----

/// The reasons of every step of `technique`, in the order of its places.
fn reasons(picture: &str, technique: Technique) -> Vec<Reason> {
    let (puzzle, board) = read(picture);
    let steps = all_steps(&puzzle, &board, technique).unwrap();
    steps.into_iter().map(|step| step.reason).collect()
}

fn cells(reasons: Vec<Reason>) -> Vec<CellId> {
    let cell = |reason| match reason {
        Reason::FullCell { cell }
        | Reason::TwoOpenSides { cell }
        | Reason::WaysThrough { cell, .. } => cell,
        _ => panic!("{reason:?}"),
    };
    reasons.into_iter().map(cell).collect()
}

fn lines(reasons: Vec<Reason>) -> Vec<Line> {
    let line = |reason| match reason {
        Reason::LineCount { line, .. } => line,
        _ => panic!("{reason:?}"),
    };
    reasons.into_iter().map(line).collect()
}

#[test]
fn cells_come_in_ascending_order() {
    let full = "
  +---+---+---+---+
  | .   .---.---. |
  +   +   +   + | +
  | .   .   .   . |
  +   +   +   + | +
  | .   .   .   . |
  +   +   +   +   +
  | .---.---.   . |
  +---+---+---+---+";
    assert_eq!(cells(reasons(full, Technique::FullCell)), [2, 7, 13]);
    let corners = reasons(TWO_OPEN_SIDES, Technique::TwoOpenSides);
    assert_eq!(cells(corners), [0, 3, 12, 15]);
    // The wall is in the way of two cells.
    assert_eq!(
        cells(reasons(WAYS_THROUGH, Technique::WaysThrough)),
        [9, 10]
    );
}

#[test]
fn early_loops_come_by_the_side_that_closes_them() {
    // The chain in the lower right is closed by a vertical side, which has a lower
    // id than the horizontal one that closes the chain in the upper left.
    let picture = "
  +---+---+---+---+
  | .---.   .   . |
  +   + | +   +   +
  | .---.   .   . |
  +   +   +   +   +
  | .   .   .   . |
  +   +   + | + | +
  | .   .   .---. |
  +---+---+---+---+";
    let expected = [
        Reason::NoEarlyLoop {
            side: 8,
            ends: [10, 11],
            chain: vec![10, 14, 15, 11],
        },
        Reason::NoEarlyLoop {
            side: 12,
            ends: [0, 4],
            chain: vec![0, 1, 5, 4],
        },
    ];
    assert_eq!(reasons(picture, Technique::NoEarlyLoop), expected);
}

#[test]
fn a_chain_that_misses_one_cell_is_not_closed() {
    // This can only happen on a board that has no loop at all, because the cells
    // of the loop that would be closed and the one that it misses are an odd number.
    let picture = "
  +---+---+---+
  | .   .---. |
  + | +   + | +
  | .   .   . |
  + | +   + | +
  | .---.---. |
  +---+---+---+";
    let expected = [Reason::NoEarlyLoop {
        side: 0,
        ends: [0, 1],
        chain: vec![0, 3, 6, 7, 8, 5, 2, 1],
    }];
    assert_eq!(reasons(picture, Technique::NoEarlyLoop), expected);
    let picture = "
  +---+---+---+
  | .---.---. |
  +   +   + | +
  | .   .   . |
  +   +   + | +
  | .---.---. |
  +---+---+---+";
    let expected = [Reason::WaysThrough {
        cell: 3,
        side: 2,
        ends: [0, 6],
        chain: vec![0, 1, 2, 5, 8, 7, 6],
    }];
    assert_eq!(reasons(picture, Technique::WaysThrough), expected);
}

#[test]
fn counted_lines_come_vertical_first() {
    let picture = "
      4       4
  +---+---+---+---+
  | .   .   .   . |
4 +   +   +   +   +
  | .   .   .   . |
  +   +   +   +   +
  | .   .   .   . |
0 +   +   +   +   +
  | .   .   .   . |
  +---+---+---+---+";
    let expected = [vertical(1), vertical(3), horizontal(1), horizontal(3)];
    assert_eq!(lines(reasons(picture, Technique::LineCount)), expected);
}

#[test]
fn rows_come_before_columns() {
    // The boundaries of the first and the last row and column are known. The
    // lower one of the first row has no count, but all its marks.
    let picture = "
      2       2
  +---+---+---+---+
  | .   .   .   . |
  + | + x + x + | +
  | .   .   .   . |
  +   +   +   +   +
  | .   .   .   . |
2 +   +   +   +   +
  | .   .   .   . |
  +---+---+---+---+";
    let rows: Vec<(bool, usize, Boundary, Boundary)> = reasons(picture, Technique::RowCount)
        .into_iter()
        .map(|reason| match reason {
            Reason::RowCount {
                column,
                index,
                before,
                after,
                ..
            } => (column, index, before, after),
            _ => panic!("{reason:?}"),
        })
        .collect();
    let (frame, two) = (Boundary::Frame, Boundary::Crossed(2));
    let expected = [
        (false, 0, frame, two),
        (false, 3, two, frame),
        (true, 0, frame, two),
        (true, 3, two, frame),
    ];
    assert_eq!(rows, expected);
}

#[test]
fn pairs_of_sides_come_by_the_lower_one() {
    // A corner is a part that the loop enters and leaves by two sides. The cells of
    // the last column hang together like a chain: any two of its five sides cut it.
    let picture = "
  +---+---+---+---+
  | .   .   .   . |
  +   +   +   +   +
  | .   .   . | . |
  +   +   +   +   +
  | .   .   . | . |
  +   +   +   +   +
  | .   .   .   . |
  +---+---+---+---+";
    let sides: Vec<[usize; 2]> = reasons(picture, Technique::TwoWaysIn)
        .into_iter()
        .map(|reason| match reason {
            Reason::TwoWaysIn { sides, .. } => sides,
            _ => panic!("{reason:?}"),
        })
        .collect();
    let expected = [
        [0, 12],
        [2, 11],
        [2, 15],
        [2, 19],
        [2, 23],
        [9, 20],
        [11, 15],
        [11, 19],
        [11, 23],
        [15, 19],
        [15, 23],
        [19, 23],
    ];
    assert_eq!(sides, expected);
}

#[test]
fn dark_cells_come_before_light_ones() {
    // Every place of either colour is needed on the line in the middle. The first
    // horizontal line has its one crossing at a light cell already.
    let picture = "
          4
  +---+---+---+---+
  | .   .   .   . |
2 +   + x +   + | +
  | .   .   .   . |
  +   +   +   +   +
  | .   .   .   . |
  +   +   +   +   +
  | .   .   .   . |
  +---+---+---+---+";
    let places: Vec<(Line, Colour, Case)> = reasons(picture, Technique::LineColours)
        .into_iter()
        .map(|reason| match reason {
            Reason::LineColours {
                line, colour, case, ..
            } => (line, colour, case),
            _ => panic!("{reason:?}"),
        })
        .collect();
    let expected = [
        (vertical(2), Colour::Dark, Case::NeedsAll),
        (vertical(2), Colour::Light, Case::NeedsAll),
    ];
    assert_eq!(places, expected);
}

/// The areas of the steps, `None` for a cut.
fn areas(reasons: Vec<Reason>) -> Vec<Option<[usize; 4]>> {
    let area = |reason| match reason {
        Reason::AreaColours { area, .. } => match area {
            Area::Rectangle {
                top,
                left,
                bottom,
                right,
            } => Some([top, left, bottom, right]),
            Area::Cells(_) => None,
        },
        _ => panic!("{reason:?}"),
    };
    reasons.into_iter().map(area).collect()
}

#[test]
fn small_areas_come_first_and_rectangles_before_cuts() {
    let picture = "
  +---+---+---+---+
  | .   .   .   . |
  +   +   +   +   +
  | .   .   .   . |
  +   +   +   +   +
  | .   . | .   . |
  +   +   +   +   +
  | .   . | .   . |
  +---+---+---+---+";
    // Six single cells, first as rectangles and then as cuts, and so on.
    let found = areas(reasons(picture, Technique::AreaColours));
    let cells = [[0, 0], [0, 3], [3, 0], [3, 1], [3, 2], [3, 3]];
    let cells = cells.map(|[r, c]| Some([r, c, r, c]));
    let pairs = [
        [0, 0, 0, 1],
        [0, 0, 1, 0],
        [0, 2, 0, 3],
        [0, 3, 1, 3],
        [2, 0, 3, 0],
        [2, 1, 3, 1],
        [2, 2, 3, 2],
        [2, 3, 3, 3],
        [3, 0, 3, 1],
        [3, 2, 3, 3],
    ]
    .map(Some);
    let expected = [&cells[..], &[None; 6], &pairs, &[None; 10]].concat();
    assert_eq!(found[..expected.len()], expected);
}

#[test]
fn quick_refutations_come_first() {
    let picture = "
  +---+---+---+---+
  | .   .   .   . |
  +   +   + | +   +
  | .   .   .   . |
  +   +   +   +   +
  | .   .   .   . |
  +   + | +   +   +
  | .   .   .   . |
  +---+---+---+---+";
    let places = |technique| -> Vec<(usize, usize, Mark)> {
        reasons(picture, technique)
            .into_iter()
            .map(|reason| match reason {
                Reason::WhatIf {
                    side,
                    assumed,
                    rounds,
                    ..
                } => (rounds.len(), side, assumed),
                _ => panic!("{reason:?}"),
            })
            .collect()
    };
    let rounds = |rounds: usize, marks: &[(usize, Mark)]| {
        let place = |&(side, mark)| (rounds, side, mark);
        marks.iter().map(place).collect::<Vec<_>>()
    };
    let expected = [
        rounds(0, &[0, 2, 9, 11, 12, 15, 20, 23].map(|side| (side, Cross))),
        rounds(
            1,
            &[
                (1, Drawn),
                (5, Drawn),
                (6, Drawn),
                (10, Drawn),
                (13, Cross),
                (16, Cross),
                (19, Cross),
                (22, Cross),
            ],
        ),
        rounds(2, &[(3, Drawn), (8, Drawn)]),
    ]
    .concat();
    assert_eq!(places(Technique::WhatIf), expected);
    let expected = rounds(3, &[(4, Cross), (7, Cross), (17, Drawn), (18, Drawn)]);
    assert_eq!(places(Technique::DeepWhatIf), expected);
}

#[test]
fn a_line_is_supposed_before_a_cross() {
    // No solution agrees with these marks. Either mark on side 32 is refuted in
    // three rounds, and on no side before it is a mark refuted as soon.
    let picture = "
      4   2   4   4
  +---+---+---+---+---+---+
  | .---.---.   .---.---. |
  + | + x +   +   + x + | +
  | .---. x .   .   .---. |
  + x + | + | +   +   +---+
  | .---. x .---.   .---. |
2 + | + x + x + x + x + | +
  | . | .---.   .   .---. |
4 + | + | +   + | +   + x +
  | . x . x .   .   .---. |
  + | + | + | + x + x + | +
  | .---. x .---.---.---. |
  +---+---+---+---+---+---+";
    let (puzzle, board) = read(picture);
    let step = next_step(&puzzle, &board).unwrap().expect("a step");
    assert_eq!(step.technique, Technique::DeepWhatIf);
    match step.reason {
        Reason::WhatIf {
            side: 32,
            assumed,
            rounds,
            ..
        } => assert_eq!((assumed, rounds.len()), (Drawn, 3)),
        reason => panic!("{reason:?}"),
    }
    refuses(Technique::DeepWhatIf, picture);
}

// ----- what the techniques object to -----

fn refuses(technique: Technique, picture: &str) {
    let (puzzle, board) = read(picture);
    let steps = all_steps(&puzzle, &board, technique);
    assert_eq!(steps, Err(Contradiction), "{technique} on{picture}");
}

#[test]
fn contradictions_of_the_easy_techniques() {
    // Three lines in one cell.
    let picture = "
  +---+---+---+
  | .---.---. |
  +   + | +   +
  | .   .   . |
  +   +   +   +
  | .   .   . |
  +---+---+---+";
    refuses(Technique::FullCell, picture);
    // A corner with a cross.
    let picture = "
  +---+---+---+
  | .   .   . |
  +   +   + x +
  | .   #   . |
  +   +   +   +
  | .   .   . |
  +---+---+---+";
    refuses(Technique::TwoOpenSides, picture);
    // A loop of four cells.
    let picture = "
  +---+---+---+---+
  | .   .   .   . |
  +   +   +   +   +
  | .   .---.   . |
  +   + | + | +   +
  | .   .---.   . |
  +   +   +   +   +
  | .   .   .   . |
  +---+---+---+---+";
    refuses(Technique::NoEarlyLoop, picture);
    // The second count has one place left; then the first one is exceeded.
    let picture = "
  +---+---+---+
  | .   .   . |
2 + | +   + | +
  | .   #   . |
2 +   +   + x +
  | .   .   . |
  +---+---+---+";
    refuses(Technique::LineCount, picture);
    let picture = picture.replace(" x ", "   ").replacen('2', "0", 1);
    refuses(Technique::LineCount, &picture);
}

#[test]
fn contradictions_of_the_medium_techniques() {
    // The first row is crossed twice, so its four cells have three lines.
    let picture = "
  +---+---+---+---+
  | .   . x .   . |
2 +   +   +   +   +
  | .   .   .   . |
  +   +   +   +   +
  | .   .   .   . |
4 +   +   +   +   +
  | .   .---.   . |
  +---+---+---+---+";
    refuses(Technique::RowCount, picture);
    // With four crossings they have two. The last row has one line too many then.
    let picture = picture
        .replacen('2', "4", 1)
        .replace(".   .---.   .", ".---.---.---.");
    refuses(Technique::RowCount, &picture);
    // An odd number of crossings.
    let picture = "
  +---+---+---+---+
  | .   .   .   . |
  + | + x + x + x +
  | .   .   .   . |
  +   +   +   +   +
  | .   .   .   . |
  +   +   +   +   +
  | .   .   .   . |
  +---+---+---+---+";
    refuses(Technique::RowCount, picture);
    // The fourth cell of a square has only the two ways that close it.
    let picture = "
  +---+---+---+---+
  | .---.   .   . |
  + | +   +   +   +
  | .   . | .   . |
  +   +---+   +   +
  | .   .   .   . |
  +   +   +   +   +
  | .   .   .   . |
  +---+---+---+---+";
    refuses(Technique::WaysThrough, picture);
    // One way between the halves, and none.
    let picture = "
  +---+---+---+---+
  | .   . | .   . |
  +   +   +   +   +
  | .   . | .   . |
  +   +   +   +   +
  | .   . x .   . |
  +   +   +   +   +
  | .   .   .   . |
  +---+---+---+---+";
    refuses(Technique::TwoWaysIn, picture);
    refuses(
        Technique::TwoWaysIn,
        &picture.replace(".   .   .   .", ".   . | .   ."),
    );
}

#[test]
fn contradictions_of_line_colours() {
    // The two crossings at light cells of the left half are one too many.
    let picture = "
          2
  +---+---+---+---+
  | .   .---.   . |
  +   +   +   +   +
  | .   .   .   . |
  +   +   +   +   +
  | .   .---.   . |
  +   +   +   +   +
  | .   .   .   . |
  +---+---+---+---+";
    refuses(Technique::LineColours, picture);
    // The first column has two dark cells more than light ones, so it is crossed
    // twice as a minimum.
    let picture = "
      0
  +---+---+---+---+
  | .   .   .   . |
  +   +   +   +   +
  | #   .   .   . |
  +   +   +   +   +
  | .   .   .   . |
  +   +   +   +   +
  | #   .   .   . |
  +---+---+---+---+";
    refuses(Technique::LineColours, picture);
}

#[test]
fn contradictions_of_area_colours() {
    // Two light cells more than dark ones on the whole board.
    let picture = "
  +---+---+---+---+
  | #   .   .   . |
  +   +   +   +   +
  | .   .   .   . |
  +   +   +   +   +
  | .   .   .   . |
  +   +   +   +   +
  | .   .   .   # |
  +---+---+---+---+";
    refuses(Technique::AreaColours, picture);
    // The four cells in the middle have ways out at the light ones only.
    let picture = "
  +---+---+---+---+
  | .   .   .   . |
  +   +---+   +   +
  | . | .   .   . |
  +   +   +   +   +
  | .   .   . | . |
  +   +   +---+   +
  | .   .   .   . |
  +---+---+---+---+";
    refuses(Technique::AreaColours, picture);
    // A single side between two parts.
    let picture = "
  +---+---+---+---+
  | .   . | .   . |
  +   +   +   +   +
  | .   . | .   . |
  +   +   +   +   +
  | .   . x .   . |
  +   +   +   +   +
  | .   .   .   . |
  +---+---+---+---+";
    refuses(Technique::AreaColours, picture);
}

#[test]
fn contradictions_of_what_if() {
    // The corners need all their sides. That fills the other cells along the frame,
    // and nothing is left for the cell in the middle. The longer what-if objects as
    // well, although it leaves the marks that take two rounds or fewer to the other.
    let picture = "
  +---+---+---+
  | .   .   . |
  +   +   +   +
  | .   .   . |
  +   +   +   +
  | .   .   . |
  +---+---+---+";
    refuses(Technique::WhatIf, picture);
    refuses(Technique::DeepWhatIf, picture);
}
