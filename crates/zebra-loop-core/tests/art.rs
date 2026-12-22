//! The art form of puzzles and solutions.

mod common;

use common::{EXAMPLE, example};
use zebra_loop_core::{
    ArtError, Expected, Grid, Line, Puzzle, PuzzleError, Rng64, Solution, SolutionError,
};

/// A text without what the parser ignores: white space at the end of a line, blank
/// lines before and after the art.
fn trimmed(text: &str) -> String {
    let lines: Vec<&str> = text.lines().map(str::trim_end).collect();
    lines.join("\n").trim_matches('\n').to_string()
}

/// `EXAMPLE` with `text` written over it at a line and column, both from 1.
fn edited(line: usize, column: usize, text: &str) -> String {
    let mut lines: Vec<String> = EXAMPLE.lines().map(str::to_string).collect();
    let start = column - 1;
    let row = &mut lines[line - 1];
    let padding = start.saturating_sub(row.len());
    row.extend(std::iter::repeat_n(' ', padding));
    let end = row.len().min(start + text.len());
    row.replace_range(start..end, text);
    lines.join("\n")
}

#[test]
fn the_example_is_drawn_to_the_letter() {
    assert_eq!(example().to_string(), EXAMPLE);
    assert_eq!(EXAMPLE.parse(), Ok(example()));
}

#[test]
fn random_puzzles_round_trip() {
    let puzzles = common::random_puzzles();
    assert!(puzzles.len() >= 400);
    for puzzle in puzzles {
        let art = puzzle.to_string();
        assert_eq!(art.parse().as_ref(), Ok(&puzzle), "\n{art}");
        // No spaces at the end of a line, no newline at the end.
        assert_eq!(trimmed(&art), art);
        let n = puzzle.n();
        let has_top = puzzle.counts().any(|(line, _)| line.vertical);
        assert_eq!(art.lines().count(), 2 * n + 1 + usize::from(has_top));
    }
}

#[test]
fn two_digit_counts_end_at_their_grid_line() {
    let mut vertical = [None; 9];
    let mut horizontal = [None; 9];
    (vertical[0], vertical[1], vertical[8]) = (Some(10), Some(8), Some(10));
    (horizontal[0], horizontal[1]) = (Some(10), Some(4));
    let puzzle = Puzzle::from_ids(10, &[], &[], &vertical, &horizontal).unwrap();
    let art = puzzle.to_string();
    let lines: Vec<&str> = art.lines().take(6).collect();
    assert_eq!(
        lines,
        [
            "      10   8                          10",
            "   +---+---+---+---+---+---+---+---+---+---+",
            "   | .   .   .   .   .   .   .   .   .   . |",
            "10 +   +   +   +   +   +   +   +   +   +   +",
            "   | .   .   .   .   .   .   .   .   .   . |",
            " 4 +   +   +   +   +   +   +   +   +   +   +",
        ]
    );
    // The last digits stand over the `+` of the lines 1, 2 and 9.
    for (end, index) in [(8, 1), (12, 2), (40, 9)] {
        assert_eq!(end - 1, 3 + 4 * index);
        assert!(lines[0].as_bytes()[end - 1].is_ascii_digit());
        assert_eq!(lines[1].as_bytes()[end - 1], b'+');
    }
    assert_eq!(art.parse(), Ok(puzzle));
}

#[test]
fn spaces_after_lines_and_blank_lines_around_do_not_matter() {
    let padded: String = EXAMPLE
        .lines()
        .map(|line| format!("{line}  \r\n"))
        .collect();
    let text = format!("\n   \n{padded}\n  \n");
    assert_eq!(text.parse(), Ok(example()));
}

#[test]
fn any_white_space_after_lines_does_not_matter() {
    for space in ["\t", "\u{a0}", "\r", "\u{3000}", " \t\u{a0}\r "] {
        let padded = |art: &str| -> String {
            let lines = art.lines().map(|line| format!("{line}{space}\n"));
            // A line of nothing else is blank.
            std::iter::once(format!("{space}\n")).chain(lines).collect()
        };
        assert_eq!(padded(EXAMPLE).parse(), Ok(example()), "{space:?}");
        assert_eq!(padded(SOLVED).parse(), Ok(solved()), "{space:?}");
        assert_eq!(space.parse::<Puzzle>(), Err(ArtError::Empty), "{space:?}");
    }
    // Before the end of a line only spaces are spaces.
    for (line, column) in [(1, 1), (3, 1), (3, 4), (5, 7), (6, 1), (6, 4)] {
        for space in ["\t", "\r", "\u{b}"] {
            let art = edited(line, column, space);
            assert!(art.parse::<Puzzle>().is_err(), "\n{art:?}");
        }
    }
}

#[test]
fn a_blank_text_is_refused() {
    for text in ["", "\n", "  \n \n"] {
        assert_eq!(text.parse::<Puzzle>(), Err(ArtError::Empty));
        assert_eq!(text.parse::<Solution>(), Err(ArtError::Empty));
    }
}

#[test]
fn malformed_art_is_refused_with_its_place() {
    use Expected::*;
    let cases = [
        // Counts above the frame.
        (edited(1, 7, " 2"), 1, 8, Count),
        (edited(1, 6, "02"), 1, 6, Count),
        (edited(1, 3, "2"), 1, 3, Count),
        (edited(1, 19, "2"), 1, 16, EndOfLine),
        (edited(1, 7, "x"), 1, 7, Frame),
        // The top of the frame.
        (edited(2, 5, " "), 2, 5, Frame),
        (edited(2, 3, "    "), 2, 3, Frame),
        (edited(2, 1, "+---+---+---+---+  "), 2, 1, Space),
        (edited(2, 19, "+ +"), 2, 20, Frame),
        // Rows of cells.
        (edited(3, 3, " "), 3, 3, FrameSide),
        (edited(3, 1, "2"), 3, 1, Space),
        (edited(3, 5, "o"), 3, 5, Cell),
        (edited(3, 5, " "), 3, 5, Cell),
        (edited(3, 4, "."), 3, 4, Space),
        (edited(3, 6, "|"), 3, 6, Space),
        (edited(5, 11, "+"), 5, 11, VerticalSide),
        (edited(5, 19, "."), 5, 19, FrameSide),
        (edited(5, 19, "| 2"), 5, 20, EndOfLine),
        // Rows of grid lines.
        (edited(6, 1, " 2"), 6, 2, Space),
        (edited(6, 1, "x"), 6, 1, Count),
        (edited(6, 7, "|"), 6, 7, Corner),
        (edited(6, 4, "--"), 6, 6, HorizontalSide),
        (edited(6, 5, "-"), 6, 5, HorizontalSide),
        (edited(6, 19, "+ ."), 6, 20, EndOfLine),
        // The bottom of the frame.
        (edited(10, 4, "   "), 10, 4, Frame),
        (edited(10, 1, "2"), 10, 1, Space),
        (format!("{EXAMPLE}\nmore"), 11, 1, EndOfArt),
        (format!("{EXAMPLE}\n\n{EXAMPLE}"), 12, 1, EndOfArt),
    ];
    for (art, line, column, expected) in cases {
        let error = ArtError::Unexpected {
            line,
            column,
            expected,
        };
        assert_eq!(art.parse::<Puzzle>(), Err(error), "\n{art}");
    }
}

#[test]
fn an_art_that_stops_early_is_refused() {
    let lines: Vec<&str> = EXAMPLE.lines().collect();
    for kept in 1..lines.len() {
        let expected = match kept {
            1 | 9 => Expected::Frame,
            _ if kept % 2 == 0 => Expected::CellRow,
            _ => Expected::LineRow,
        };
        let error = ArtError::Unexpected {
            line: kept + 1,
            column: 1,
            expected,
        };
        let cut = lines[..kept].join("\n");
        assert_eq!(cut.parse::<Puzzle>(), Err(error.clone()), "\n{cut}");
        // A blank line in the middle is a missing one.
        let (before, after) = (lines[..kept].join("\n"), lines[kept..].join("\n"));
        let split = format!("{before}\n\n{after}");
        assert_eq!(split.parse::<Puzzle>(), Err(error), "\n{split}");
    }
}

#[test]
fn unsupported_sizes_are_refused() {
    for n in [1, 17, 40] {
        let art = format!("\n  +{}\n", "---+".repeat(n));
        assert_eq!(art.parse::<Puzzle>(), Err(ArtError::Size { line: 2, n }));
    }
}

#[test]
fn counts_that_no_loop_can_have_are_refused_with_their_line() {
    let line = |vertical, index| Line { vertical, index };
    let cases = [
        (
            edited(1, 7, "3"),
            1,
            PuzzleError::OddCount {
                line: line(true, 1),
                count: 3,
            },
        ),
        (
            edited(6, 1, "1"),
            6,
            PuzzleError::OddCount {
                line: line(false, 2),
                count: 1,
            },
        ),
        (
            edited(8, 1, "6"),
            8,
            PuzzleError::CountTooLarge {
                line: line(false, 3),
                count: 6,
                n: 4,
            },
        ),
        (
            edited(1, 14, "12"),
            1,
            PuzzleError::CountTooLarge {
                line: line(true, 3),
                count: 12,
                n: 4,
            },
        ),
    ];
    for (art, line, error) in cases {
        let error = Err(ArtError::Count { line, error });
        assert_eq!(art.parse::<Puzzle>(), error, "\n{art}");
    }
}

#[test]
fn errors_name_the_line_and_what_was_expected() {
    let message = |art: String| art.parse::<Puzzle>().unwrap_err().to_string();
    assert_eq!(
        message(edited(5, 5, "x")),
        "line 5, column 5: expected a cell `.` or `#`"
    );
    // Lines are counted in the text as given.
    assert_eq!(
        message(format!("\n\n{}", edited(5, 11, "x"))),
        "line 7, column 11: expected a wall `|` or a space"
    );
    assert_eq!(
        message(edited(6, 1, "3")),
        "line 6: the count 3 of horizontal line 2 is odd"
    );
}

#[test]
fn error_messages() {
    let (line, column) = (4, 7);
    let count = PuzzleError::OddCount {
        line: Line {
            vertical: true,
            index: 3,
        },
        count: 5,
    };
    let cases = [
        (ArtError::Empty, "the text is blank"),
        (
            ArtError::Unexpected {
                line,
                column,
                expected: Expected::Corner,
            },
            "line 4, column 7: expected `+`",
        ),
        (
            ArtError::Size { line, n: 17 },
            "line 4: expected a frame of 2 to 16 cells, found 17",
        ),
        (
            ArtError::Count { line, error: count },
            "line 4: the count 5 of vertical line 3 is odd",
        ),
        (
            ArtError::Solution {
                line,
                error: SolutionError::NoOpenCell,
            },
            "line 4: the board has no open cell",
        ),
    ];
    for (error, message) in cases {
        assert_eq!(error.to_string(), message);
    }

    let expected = [
        (Expected::Frame, "the frame `+---+...---+`"),
        (Expected::CellRow, "a row of cells `| ... |`"),
        (Expected::LineRow, "a row of a grid line `+   +...   +`"),
        (
            Expected::Count,
            "spaces or a count that ends at its grid line",
        ),
        (Expected::Cell, "a cell `.` or `#`"),
        (
            Expected::LoopCell,
            "a cell `─`, `│`, `┌`, `┐`, `└`, `┘` or `#`",
        ),
        (
            Expected::LineOnBoard,
            "a piece of the loop that stays on the board",
        ),
        (Expected::VerticalSide, "a wall `|` or a space"),
        (Expected::HorizontalSide, "a wall `---` or three spaces"),
        (Expected::Space, "a space"),
        (Expected::Corner, "`+`"),
        (Expected::FrameSide, "`|`"),
        (Expected::EndOfLine, "the end of the line"),
        (Expected::EndOfArt, "nothing after the frame"),
    ];
    for (expected, message) in expected {
        assert_eq!(expected.to_string(), message);
    }
}

/// Whatever is read is the art of what it is read as: no edit of one character
/// is overlooked.
#[test]
fn no_edit_is_overlooked() {
    let mut read = 0;
    for line in 1..=EXAMPLE.lines().count() {
        let width = EXAMPLE.lines().nth(line - 1).unwrap().len();
        for column in 1..=width {
            for text in [" ", ".", "#", "|", "-", "+", "0", "1", "2", "4", "8", "x"] {
                let art = edited(line, column, text);
                if let Ok(puzzle) = art.parse::<Puzzle>() {
                    assert_eq!(puzzle.to_string(), trimmed(&art));
                    read += 1;
                }
            }
        }
    }
    // At least the ways to change a cell, a vertical side and a count.
    assert!(read > EXAMPLE.len(), "{read}");
}

// ----- solutions -----

const SOLVED: &str = "  +---+---+---+---+
  | ┌   ─   ┐   # |
  +   +   +   +   +
  | └   ┐   └   ┐ |
  +   +   +   +   +
  | ┌   ┘   ┌   ┘ |
  +   +   +   +   +
  | └   ─   ┘   # |
  +---+---+---+---+";

fn solved() -> Solution {
    let mut black = vec![false; 16];
    black[3] = true;
    black[15] = true;
    let cycle = [0, 1, 2, 6, 7, 11, 10, 14, 13, 12, 8, 9, 5, 4];
    Solution::from_cycle(4, black, &cycle).unwrap()
}

#[test]
fn a_solution_is_drawn_alone_and_over_its_puzzle() {
    let solution = solved();
    assert_eq!(solution.to_string(), SOLVED);
    assert_eq!(SOLVED.parse(), Ok(solution.clone()));

    let grid = Grid::new(4);
    let walls = [grid.v_side(1, 1), grid.h_side(1, 0)];
    let vertical = [Some(4), None, Some(2)];
    let puzzle = Puzzle::from_ids(4, &[3, 15], &walls, &vertical, &[None, Some(4), None]).unwrap();
    assert_eq!(
        solution.over(&puzzle).to_string(),
        "      4       2
  +---+---+---+---+
  | ┌   ─   ┐   # |
  +   +   +   +   +
  | └   ┐ | └   ┐ |
4 +---+   +   +   +
  | ┌   ┘   ┌   ┘ |
  +   +   +   +   +
  | └   ─   ┘   # |
  +---+---+---+---+"
    );
}

#[test]
fn a_loop_can_be_drawn_over_a_puzzle_it_does_not_solve() {
    let walls = [0];
    let puzzle = Puzzle::from_ids(4, &[3, 15], &walls, &[None; 3], &[None; 3]).unwrap();
    assert!(!solved().satisfies(&puzzle));
    let art = solved().over(&puzzle).to_string();
    assert_eq!(art.lines().nth(1), Some("  | ┌ | ─   ┐   # |"));
}

#[test]
#[should_panic(expected = "the solution is not one of the puzzle's board")]
fn a_loop_is_not_drawn_over_another_board() {
    let _ = solved().over(&example());
}

#[test]
fn loops_round_trip() {
    let mut rng = Rng64::new(2);
    let mut loops = common::all_loops(4, &[false; 16]);
    loops.extend(common::all_loops(6, &[false; 36]));
    for _ in 0..20 {
        let mut black = [false; 36];
        for _ in 0..4 {
            black[rng.index(36)] = true;
        }
        loops.extend(common::all_loops(6, &black));
    }
    for solution in loops {
        let art = solution.to_string();
        assert_eq!(art.parse(), Ok(solution), "\n{art}");
    }
}

#[test]
fn art_without_a_single_loop_is_refused() {
    let unexpected = |line, column, expected| ArtError::Unexpected {
        line,
        column,
        expected,
    };
    let cases = [
        (
            SOLVED.replacen('┌', ".", 1),
            unexpected(2, 5, Expected::LoopCell),
        ),
        (
            SOLVED.replacen('┌', "│", 1),
            unexpected(2, 5, Expected::LineOnBoard),
        ),
        // Walls and counts belong to a puzzle.
        (
            SOLVED.replacen("┌   ─", "┌ | ─", 1),
            unexpected(2, 7, Expected::Space),
        ),
        (
            SOLVED.replacen("+   +", "+---+", 1),
            unexpected(3, 4, Expected::Space),
        ),
        (
            SOLVED.replacen("\n  +   ", "\n2 +   ", 1),
            unexpected(3, 1, Expected::Space),
        ),
        (
            format!("      2\n{SOLVED}"),
            unexpected(1, 7, Expected::Frame),
        ),
    ];
    for (art, error) in cases {
        assert_eq!(art.parse::<Solution>(), Err(error), "\n{art}");
    }
    // A cell that does not join its neighbours.
    let art = SOLVED.replacen("┌   ─   ┐", "┌   ┐   ┐", 1);
    let error = art.parse::<Solution>().unwrap_err();
    assert!(
        matches!(error, ArtError::Solution { line: 1, .. }),
        "{error}"
    );
}

/// From size 10 on the margin is wider, and with it the column of every cell.
#[test]
fn a_line_off_a_board_is_refused_with_its_place() {
    for (n, margin) in [(4, 2), (9, 2), (10, 3), (16, 3)] {
        // The ring along the frame.
        let last = n - 1;
        let down = (1..n).map(|r| r * n + last);
        let left = (0..last).rev().map(|c| last * n + c);
        let up = (1..last).rev().map(|r| r * n);
        let cycle: Vec<usize> = (0..n).chain(down).chain(left).chain(up).collect();
        let black = (0..n * n).map(|cell| !cycle.contains(&cell)).collect();
        let art = Solution::from_cycle(n, black, &cycle).unwrap().to_string();

        // Each corner of the ring, made to lead over the frame.
        let (first_row, last_row) = (2, 2 * n);
        let (first_column, last_column) = (margin + 3, margin + 3 + 4 * last);
        for (corner, line, column) in [
            ('┌', first_row, first_column),
            ('┐', first_row, last_column),
            ('└', last_row, first_column),
            ('┘', last_row, last_column),
        ] {
            let art = art.replacen(corner, "│", 1);
            assert_eq!(
                art.parse::<Solution>(),
                Err(ArtError::Unexpected {
                    line,
                    column,
                    expected: Expected::LineOnBoard,
                }),
                "\n{art}"
            );
            // It is the column of the character itself.
            let row = art.lines().nth(line - 1).unwrap();
            assert_eq!(row.chars().nth(column - 1), Some('│'));
        }
    }
}
