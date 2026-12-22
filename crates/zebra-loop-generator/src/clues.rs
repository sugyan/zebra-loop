//! The clues of a puzzle: all of them, then as few as will do.

use zebra_loop_core::{Difficulty, Puzzle, Rng64, SideId, Solution};
use zebra_loop_solver::logic::solvable;

/// Every clue that the loop allows: the count of every grid line, and a wall on
/// every side between two open cells that the loop does not cross.
pub fn full_clues(solution: &Solution) -> Puzzle {
    let grid = solution.grid();
    let black = (0..grid.n_cells())
        .map(|cell| solution.is_black(cell))
        .collect();
    let walls = (0..grid.n_sides())
        .map(|side| {
            let (a, b) = grid.side_cells(side);
            !solution.has_line(side) && !solution.is_black(a) && !solution.is_black(b)
        })
        .collect();
    let counts = grid
        .lines()
        .map(|line| Some(solution.crossings(line)))
        .collect();
    Puzzle::new(solution.n(), black, walls, counts)
        .expect("a loop has counts that a puzzle can have")
}

/// Tries every clue of `puzzle` once and leaves it out if the techniques up to
/// `cap` solve the puzzle without it: first the walls in a random order, then the
/// counts in a random order. The walls go first so that the numbers carry the
/// puzzle.
///
/// If the techniques solve `puzzle`, they solve the result, and no single wall or
/// count of the result can be left out. If they do not, the result is `puzzle`.
///
/// The random draws are a shuffle of the walls, ascending before it, and one of the
/// counts, in the order of [`Grid::lines`](zebra_loop_core::Grid::lines) before it.
pub fn thin(puzzle: &Puzzle, cap: Difficulty, rng: &mut Rng64) -> Puzzle {
    let grid = puzzle.grid();
    let black: Vec<bool> = (0..grid.n_cells())
        .map(|cell| puzzle.is_black(cell))
        .collect();
    let mut walls: Vec<bool> = (0..grid.n_sides())
        .map(|side| puzzle.has_wall(side))
        .collect();
    let mut counts: Vec<Option<u8>> = grid.lines().map(|line| puzzle.count(line)).collect();
    let with = |walls: &[bool], counts: &[Option<u8>]| {
        Puzzle::new(puzzle.n(), black.clone(), walls.to_vec(), counts.to_vec())
            .expect("a puzzle stays one without some of its clues")
    };

    let mut order: Vec<SideId> = puzzle.walls().collect();
    rng.shuffle(&mut order);
    for side in order {
        walls[side] = false;
        walls[side] = !solvable(&with(&walls, &counts), cap);
    }
    let mut order: Vec<usize> = (0..counts.len())
        .filter(|&position| counts[position].is_some())
        .collect();
    rng.shuffle(&mut order);
    for position in order {
        let count = counts[position].take();
        if !solvable(&with(&walls, &counts), cap) {
            counts[position] = count;
        }
    }
    with(&walls, &counts)
}
