//! Shared by the integration tests: random puzzles, every loop of a small board
//! found by brute force, and the test vectors of the compact form.

// Every test binary uses its own part of this module.
#![allow(dead_code)]

#[cfg(feature = "serde")]
pub mod vectors;

use zebra_loop_core::{CellId, Dir, Grid, Puzzle, Rng64, Solution};

/// The example of the crate's README, drawn.
pub const EXAMPLE: &str = "      2       4
  +---+---+---+---+
  | .   .   .   # |
  +   +   +   +   +
  | .   . | .   . |
2 +   +   +   +   +
  | .   .   .   . |
  +---+   +   +   +
  | .   .   .   . |
  +---+---+---+---+";

/// The same puzzle in the compact form.
pub const EXAMPLE_COMPACT: &str = "z1.4.EAA.CAAI.EAYBAA";

/// The same puzzle from its parts.
pub fn example() -> Puzzle {
    let grid = Grid::new(4);
    let walls = [grid.v_side(1, 1), grid.h_side(2, 0)];
    let black = [grid.cell(0, 3)];
    Puzzle::from_ids(
        4,
        &black,
        &walls,
        &[Some(2), None, Some(4)],
        &[None, Some(2), None],
    )
    .unwrap()
}

/// A puzzle of size `n` with random black cells, walls and counts; each kind is
/// anything from absent to everywhere. It need not have a solution.
pub fn random_puzzle(n: usize, rng: &mut Rng64) -> Puzzle {
    let grid = Grid::new(n);
    let [black, walls, counts] = std::array::from_fn(|_| rng.below(5));
    let black = (0..grid.n_cells()).map(|_| rng.chance(black, 4)).collect();
    let walls = (0..grid.n_sides()).map(|_| rng.chance(walls, 4)).collect();
    let counts = (0..grid.n_lines())
        .map(|_| {
            let count = 2 * rng.below(n as u64 / 2 + 1) as u8;
            rng.chance(counts, 4).then_some(count)
        })
        .collect();
    Puzzle::new(n, black, walls, counts).unwrap()
}

/// A few hundred random puzzles, the same number of each size.
pub fn random_puzzles() -> Vec<Puzzle> {
    let mut rng = Rng64::new(1);
    (0..30)
        .flat_map(|_| 2..=16)
        .map(|n| random_puzzle(n, &mut rng))
        .collect()
}

/// Every loop of a board: walks from the first open cell over all paths, and
/// keeps those that come back after all open cells. The walk starts to the east,
/// so that each loop is found in one direction only.
pub fn all_loops(n: usize, black: &[bool]) -> Vec<Solution> {
    let grid = Grid::new(n);
    let open = black.iter().filter(|&&black| !black).count();
    let mut loops = Vec::new();
    let Some(start) = black.iter().position(|&black| !black) else {
        return loops;
    };
    let Some(second) = grid.neighbor(start, Dir::E).filter(|&cell| !black[cell]) else {
        return loops;
    };
    let mut free: Vec<bool> = black.iter().map(|&black| !black).collect();
    free[start] = false;
    free[second] = false;
    let mut path = vec![start, second];
    extend(grid, open, &mut free, &mut path, &mut |path| {
        loops.push(Solution::from_cycle(n, black.to_vec(), path).unwrap());
    });
    loops
}

fn extend(
    grid: Grid,
    open: usize,
    free: &mut [bool],
    path: &mut Vec<CellId>,
    found: &mut impl FnMut(&[CellId]),
) {
    let last = path[path.len() - 1];
    if path.len() == open {
        if open > 2 && grid.side_between(last, path[0]).is_some() {
            found(path);
        }
        return;
    }
    for next in Dir::ALL.into_iter().filter_map(|d| grid.neighbor(last, d)) {
        if free[next] {
            free[next] = false;
            path.push(next);
            extend(grid, open, free, path, found);
            path.pop();
            free[next] = true;
        }
    }
}
