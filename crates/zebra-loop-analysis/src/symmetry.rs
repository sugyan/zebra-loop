//! Puzzles turned and mirrored.

use zebra_loop_core::{Grid, Line, Puzzle, SideId};

/// The puzzle with rows and columns exchanged. It is as hard for a person.
pub fn transposed(puzzle: &Puzzle) -> Puzzle {
    let grid: Grid = puzzle.grid();
    let turn = |cell| {
        let (r, c) = grid.cell_rc(cell);
        grid.cell(c, r)
    };
    let black = (0..grid.n_cells()).map(|cell| puzzle.is_black(turn(cell)));
    let wall = |side: SideId| {
        let (a, b) = grid.side_cells(side);
        let side = grid.side_between(turn(a), turn(b));
        puzzle.has_wall(side.expect("neighbours stay neighbours"))
    };
    let count = |line: Line| {
        puzzle.count(Line {
            vertical: !line.vertical,
            ..line
        })
    };
    Puzzle::new(
        grid.n(),
        black.collect(),
        (0..grid.n_sides()).map(wall).collect(),
        grid.lines().map(count).collect(),
    )
    .expect("the clues are those of a puzzle")
}

#[cfg(test)]
mod tests {
    use zebra_loop_generator::Params;

    use super::*;
    use crate::puzzles::rated;

    #[test]
    fn a_transposed_puzzle_is_the_same_twice_over() {
        let puzzles = rated(7, 4, None, &Params::default()).unwrap();
        for puzzle in puzzles.iter().map(|puzzle| &puzzle.found.puzzle) {
            let turned = transposed(puzzle);
            assert_ne!(&turned, puzzle);
            assert_eq!(&transposed(&turned), puzzle);
            assert_eq!(turned.n_open(), puzzle.n_open());
        }
    }
}
