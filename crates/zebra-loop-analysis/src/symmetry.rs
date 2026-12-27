//! Puzzles turned and mirrored.

use zebra_loop_core::{CellId, Grid, Line, Puzzle, SideId};

/// The puzzle with rows and columns exchanged. It is as hard for a person.
pub fn transposed(puzzle: &Puzzle) -> Puzzle {
    let grid = puzzle.grid();
    let cell = |cell| {
        let (r, c) = grid.cell_rc(cell);
        grid.cell(c, r)
    };
    let line = |line: Line| Line {
        vertical: !line.vertical,
        ..line
    };
    moved(puzzle, cell, line)
}

/// The mirror image of the puzzle: its columns in reverse order.
pub fn mirrored(puzzle: &Puzzle) -> Puzzle {
    let grid = puzzle.grid();
    let cell = |cell| {
        let (r, c) = grid.cell_rc(cell);
        grid.cell(r, grid.n() - 1 - c)
    };
    let line = |line: Line| Line {
        index: if line.vertical {
            grid.n() - line.index
        } else {
            line.index
        },
        ..line
    };
    moved(puzzle, cell, line)
}

/// The puzzle that has at each cell and at each grid line what `puzzle` has where `cell`
/// and `line` lead from there.
fn moved(puzzle: &Puzzle, cell: impl Fn(CellId) -> CellId, line: impl Fn(Line) -> Line) -> Puzzle {
    let grid: Grid = puzzle.grid();
    let black = (0..grid.n_cells()).map(|here| puzzle.is_black(cell(here)));
    let wall = |side: SideId| {
        let (a, b) = grid.side_cells(side);
        let side = grid.side_between(cell(a), cell(b));
        puzzle.has_wall(side.expect("neighbours stay neighbours"))
    };
    let count = |here| puzzle.count(line(here));
    Puzzle::new(
        grid.n(),
        black.collect(),
        (0..grid.n_sides()).map(wall).collect(),
        grid.lines().map(count).collect(),
    )
    .expect("the clues are those of a puzzle")
}

/// The different puzzles that turning and mirroring make of `puzzle`, itself the first:
/// eight, or four, two or one if it has symmetries of its own.
pub fn images(puzzle: &Puzzle) -> Vec<Puzzle> {
    let mut images = vec![puzzle.clone()];
    let mut next = 0;
    while next < images.len() {
        for image in [transposed(&images[next]), mirrored(&images[next])] {
            if !images.contains(&image) {
                images.push(image);
            }
        }
        next += 1;
    }
    images
}

/// The smallest compact form among the [`images`] of `puzzle`. Two puzzles have the same
/// one exactly if they are turned or mirrored copies of each other.
pub fn canonical(puzzle: &Puzzle) -> String {
    let forms = images(puzzle).into_iter().map(|image| image.to_compact());
    forms.min().expect("a puzzle is an image of itself")
}

#[cfg(test)]
mod tests {
    use zebra_loop_core::Difficulty;
    use zebra_loop_generator::Params;
    use zebra_loop_solver::exact::unique_solution;

    use super::*;
    use crate::puzzles::rated;

    /// Puzzles of three sizes, an odd one among them, and of every difficulty.
    fn generated() -> Vec<Puzzle> {
        let mut puzzles = Vec::new();
        for n in [6, 7, 8] {
            for difficulty in Difficulty::ALL {
                let made = rated(n, 4, Some(difficulty), &Params::default()).unwrap();
                puzzles.extend(made.into_iter().map(|puzzle| puzzle.found.puzzle));
            }
        }
        puzzles
    }

    /// A 4×4 board without black cells.
    fn small(walls: &[SideId], vertical: [Option<u8>; 3], horizontal: [Option<u8>; 3]) -> Puzzle {
        Puzzle::from_ids(4, &[], walls, &vertical, &horizontal).unwrap()
    }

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

    #[test]
    fn a_mirrored_puzzle_is_the_same_twice_over() {
        for puzzle in generated() {
            assert_eq!(mirrored(&mirrored(&puzzle)), puzzle);
        }
    }

    #[test]
    fn a_mirror_image_has_everything_on_the_other_side() {
        let grid = Grid::new(4);
        let puzzle = |black, wall, vertical: [Option<u8>; 3]| {
            let horizontal = [Some(4), None, None];
            Puzzle::from_ids(4, &[black], &[wall], &vertical, &horizontal).unwrap()
        };
        assert_eq!(
            mirrored(&puzzle(
                grid.cell(1, 0),
                grid.v_side(3, 0),
                [Some(2), None, None]
            )),
            puzzle(grid.cell(1, 3), grid.v_side(3, 2), [None, None, Some(2)]),
        );
        assert_eq!(
            mirrored(&puzzle(grid.cell(0, 1), grid.h_side(2, 3), [None; 3])),
            puzzle(grid.cell(0, 2), grid.h_side(2, 0), [None; 3]),
        );
    }

    #[test]
    fn every_image_is_as_good_a_puzzle() {
        let puzzles = generated();
        assert!(puzzles.iter().any(|p| p.n_open() < p.grid().n_cells()));
        assert!(puzzles.iter().any(|p| p.walls().count() > 0));
        for puzzle in puzzles {
            for image in images(&puzzle) {
                assert_eq!(image.n_open(), puzzle.n_open());
                assert_eq!(image.walls().count(), puzzle.walls().count());
                assert_eq!(image.counts().count(), puzzle.counts().count());
                assert!(unique_solution(&image).is_ok(), "{image}");
            }
        }
    }

    #[test]
    fn a_puzzle_without_symmetry_has_eight_images() {
        let grid = Grid::new(4);
        // One wall at a corner. It can be at either side of each of the four corners.
        let images = images(&small(&[grid.v_side(0, 0)], [None; 3], [None; 3]));
        let mut walls: Vec<SideId> = images.iter().flat_map(Puzzle::walls).collect();
        walls.sort_unstable();
        let mut expected = Vec::new();
        for far in [0, 3] {
            expected.extend([0, 2].map(|c| grid.v_side(far, c)));
            expected.extend([0, 2].map(|r| grid.h_side(r, far)));
        }
        expected.sort_unstable();
        assert_eq!(images.len(), 8);
        assert_eq!(walls, expected);
        for image in &images {
            assert_eq!(canonical(image), canonical(&images[0]));
        }
        // Next to the middle of the frame it is another puzzle.
        let other = small(&[grid.v_side(0, 1)], [None; 3], [None; 3]);
        assert_ne!(canonical(&other), canonical(&images[0]));
    }

    #[test]
    fn a_puzzle_with_symmetry_has_fewer_images() {
        let own_mirror_image = small(&[], [Some(2), None, Some(2)], [Some(2), None, None]);
        assert_eq!(mirrored(&own_mirror_image), own_mirror_image);
        assert_eq!(images(&own_mirror_image).len(), 4);
        let in_both_directions = small(&[], [Some(2), None, Some(2)], [None; 3]);
        assert_eq!(images(&in_both_directions).len(), 2);
        assert_eq!(images(&small(&[], [None; 3], [None; 3])).len(), 1);
    }
}
