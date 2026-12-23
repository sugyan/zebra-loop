//! Drawing a board that is not solved yet, and naming its sides.

use zebra_loop_core::{Board, Dir, Grid, Mark, Puzzle, SideId};

/// The glyph of an open cell by the directions of its lines: the bit
/// `Dir::index` is set for a line in that direction.
const GLYPHS: [char; 16] = [
    '.', '╵', '╶', '└', '╷', '│', '┌', '├', '╴', '┘', '─', '┴', '┐', '┤', '┬', '┼',
];

const CROSS: char = 'x';

/// The art of `puzzle` with the marks of `board`: the lines are drawn in the cells
/// that they lead to, and a cross that is not a given stands on its side.
pub fn board_art(puzzle: &Puzzle, board: &Board) -> String {
    let grid = puzzle.grid();
    let art = puzzle.to_string();
    let mut rows: Vec<Vec<char>> = art.lines().map(|row| row.chars().collect()).collect();
    // The counts of the vertical grid lines may stand above the frame, those of the
    // horizontal ones stand left of it.
    let (top, left) = rows
        .iter()
        .enumerate()
        .find_map(|(top, row)| Some((top, row.iter().position(|&glyph| glyph == '+')?)))
        .expect("the art has a frame");
    let place = |r: usize, c: usize| (top + 1 + 2 * r, left + 2 + 4 * c);

    for cell in (0..grid.n_cells()).filter(|&cell| puzzle.is_open(cell)) {
        let lines: usize = Dir::ALL
            .into_iter()
            .filter(|&d| {
                let side = grid.cell_side(cell, d);
                side.is_some_and(|side| board.get(side) == Mark::Line)
            })
            .map(|d| 1 << d.index())
            .sum();
        let (r, c) = grid.cell_rc(cell);
        let (row, column) = place(r, c);
        rows[row][column] = GLYPHS[lines];
    }
    for side in board.marks().crosses {
        let (vertical, r, c) = grid.side_rc(side);
        let (row, column) = place(r, c);
        if vertical {
            rows[row][column + 2] = CROSS;
        } else {
            rows[row + 1][column] = CROSS;
        }
    }
    let rows: Vec<String> = rows.into_iter().map(String::from_iter).collect();
    rows.join("\n")
}

/// A side by its two cells, as the sentences of the solver name them.
pub fn side_name(grid: Grid, side: SideId) -> String {
    let (a, b) = grid.side_cells(side);
    let cell = |id| {
        let (r, c) = grid.cell_rc(id);
        format!("r{}c{}", r + 1, c + 1)
    };
    format!("between {} and {}", cell(a), cell(b))
}

#[cfg(test)]
mod tests {
    use zebra_loop_core::Marks;

    use super::*;

    fn art(puzzle: &str, lines: &[SideId], crosses: &[SideId]) -> String {
        let puzzle: Puzzle = puzzle.parse().unwrap();
        let marks = Marks {
            lines: lines.to_vec(),
            crosses: crosses.to_vec(),
        };
        board_art(&puzzle, &Board::from_marks(&puzzle, &marks).unwrap())
    }

    const PUZZLE: &str = "      2
  +---+---+---+
  | .   .   . |
2 +   +   +---+
  | . | #   . |
  +   +   +   +
  | .   .   . |
  +---+---+---+";

    #[test]
    fn a_board_without_marks_is_its_puzzle() {
        assert_eq!(art(PUZZLE, &[], &[]), PUZZLE);
    }

    #[test]
    fn marks_are_drawn_where_they_are() {
        // Lines from r1c1 to the east and south and from r2c3 to the south; crosses
        // right of r1c2, right of r3c1 and below r2c1.
        assert_eq!(
            art(PUZZLE, &[0, 6, 11], &[1, 4, 9]),
            "      2
  +---+---+---+
  | ┌   ╴ x . |
2 +   +   +---+
  | ╵ | #   ╷ |
  + x +   +   +
  | . x .   ╵ |
  +---+---+---+"
        );
    }

    #[test]
    fn every_set_of_lines_has_its_glyph() {
        // The centre of an open 3×3 board with every set of lines. The glyph of each
        // set of directions is the one that reaches into just these directions.
        let open = Puzzle::from_ids(3, &[], &[], &[None; 2], &[None; 2]).unwrap();
        let sides = open.grid().cell_sides(4).map(Option::unwrap);
        for (directions, glyph) in [
            (vec![], '.'),
            (vec![0], '╵'),
            (vec![1], '╶'),
            (vec![2], '╷'),
            (vec![3], '╴'),
            (vec![0, 1], '└'),
            (vec![0, 2], '│'),
            (vec![0, 3], '┘'),
            (vec![1, 2], '┌'),
            (vec![1, 3], '─'),
            (vec![2, 3], '┐'),
            (vec![0, 1, 2], '├'),
            (vec![0, 1, 3], '┴'),
            (vec![0, 2, 3], '┤'),
            (vec![1, 2, 3], '┬'),
            (vec![0, 1, 2, 3], '┼'),
        ] {
            let lines: Vec<SideId> = directions.iter().map(|&d| sides[d]).collect();
            let drawn = art(&open.to_string(), &lines, &[]);
            let centre = drawn.lines().nth(3).unwrap().chars().nth(8);
            assert_eq!(centre, Some(glyph), "{directions:?}");
        }
    }

    #[test]
    fn a_wide_margin_is_kept() {
        // Boards from size 10 up have three columns left of the frame.
        let mut counts = [None; 9];
        counts[4] = Some(10);
        let puzzle = Puzzle::from_ids(10, &[], &[], &counts, &counts).unwrap();
        let grid = puzzle.grid();
        let art = art(
            &puzzle.to_string(),
            &[grid.v_side(9, 8)],
            &[grid.h_side(4, 9)],
        );
        let rows: Vec<&str> = art.lines().collect();
        // One row of counts, the frame, and two rows for each row of cells.
        let last_cells: String = rows[20].chars().skip(37).collect();
        assert_eq!(last_cells, "╶   ╴ |");
        assert!(rows[11].starts_with("10 +") && rows[11].ends_with("+ x +"));
    }

    #[test]
    fn a_side_is_named_by_its_cells() {
        let grid = Grid::new(4);
        assert_eq!(side_name(grid, grid.v_side(1, 2)), "between r2c3 and r2c4");
        assert_eq!(side_name(grid, grid.h_side(2, 0)), "between r3c1 and r4c1");
    }
}
