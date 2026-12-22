//! Positions as text: the art of the puzzle with the marks drawn in.
//!
//! Between two cells of a row stands `---` for a line and ` x ` for a cross, as a
//! wall is ` | ` there. Between two cells of a column a line is ` | ` and a cross
//! ` x `, as a wall is `---`. The givens are not drawn as crosses.

use zebra_loop_core::{Board, Mark, Puzzle, SideId};

/// The marks that a picture shows between two cells.
fn glyphs(vertical: bool) -> [(Mark, &'static str); 2] {
    let line = if vertical { "---" } else { " | " };
    [(Mark::Line, line), (Mark::Cross, " x ")]
}

/// The rows of the art without the counts above it, and where its frame starts.
fn frame_of(rows: &[String]) -> (usize, usize) {
    let top = rows
        .iter()
        .position(|row| row.contains('+'))
        .expect("a frame");
    (top, rows[top].find('+').expect("a frame"))
}

/// The row and the column of the three characters of `side`.
fn place(puzzle: &Puzzle, side: SideId, (top, left): (usize, usize)) -> (usize, usize) {
    let (vertical, r, c) = puzzle.grid().side_rc(side);
    if vertical {
        (top + 2 * r + 1, left + 4 * c + 3)
    } else {
        (top + 2 * r + 2, left + 4 * c + 1)
    }
}

/// Reads a picture.
pub fn read(picture: &str) -> (Puzzle, Board) {
    let rows: Vec<String> = picture
        .lines()
        .skip_while(|row| row.trim().is_empty())
        .map(|row| format!("{row:<80}"))
        .collect();
    let corner = frame_of(&rows);
    // The puzzle is what is left without the marks. Where they stand depends on
    // the size only, so the first look is at a board without anything on it.
    let n = rows[corner.0].matches('+').count() - 1;
    let none = vec![None; n - 1];
    let bare = Puzzle::from_ids(n, &[], &[], &none, &none).unwrap();
    let mut art = rows.clone();
    let mut marks = Vec::new();
    for side in 0..bare.grid().n_sides() {
        let (row, column) = place(&bare, side, corner);
        for (mark, glyph) in glyphs(bare.grid().is_v_side(side)) {
            if &rows[row][column..column + 3] == glyph {
                art[row].replace_range(column..column + 3, "   ");
                marks.push((side, mark));
            }
        }
    }
    let puzzle: Puzzle = art.join("\n").parse().expect("the art of a puzzle");
    let mut board = Board::new(&puzzle);
    for (side, mark) in marks {
        board.set(side, mark).expect("no mark on a given");
    }
    (puzzle, board)
}

/// The picture of a position.
pub fn draw(puzzle: &Puzzle, board: &Board) -> String {
    let mut rows: Vec<String> = puzzle.to_string().lines().map(String::from).collect();
    let corner = frame_of(&rows);
    for side in 0..puzzle.grid().n_sides() {
        let (row, column) = place(puzzle, side, corner);
        for (mark, glyph) in glyphs(puzzle.grid().is_v_side(side)) {
            if board.get(side) == mark && !board.is_given(side) {
                rows[row].replace_range(column..column + 3, glyph);
            }
        }
    }
    rows.join("\n")
}

#[test]
fn a_picture_is_what_was_drawn() {
    let picture = "
      2       4
  +---+---+---+---+
  | .---.   .   # |
  +   + | + x +   +
  | .   . | . x . |
2 +   +   +   +   +
  | .   .   .---. |
  +---+   +   + | +
  | .   .   .   . |
  +---+---+---+---+";
    let (puzzle, board) = read(picture);
    let grid = puzzle.grid();
    assert_eq!(puzzle.black_cells().collect::<Vec<_>>(), [3]);
    assert_eq!(
        puzzle.walls().collect::<Vec<_>>(),
        [grid.v_side(1, 1), grid.h_side(2, 0)]
    );
    assert_eq!(
        puzzle.counts().map(|(_, count)| count).collect::<Vec<_>>(),
        [2, 4, 2]
    );
    let marks = board.marks();
    assert_eq!(
        marks.lines,
        [
            grid.v_side(0, 0),
            grid.v_side(2, 2),
            grid.h_side(0, 1),
            grid.h_side(2, 3)
        ]
    );
    assert_eq!(marks.crosses, [grid.v_side(1, 2), grid.h_side(0, 2)]);
    assert_eq!(draw(&puzzle, &board), picture.trim_start_matches('\n'));
}
