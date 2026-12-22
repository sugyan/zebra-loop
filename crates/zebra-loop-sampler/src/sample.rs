//! Random black cells and random solved boards.

use zebra_loop_core::{CellId, Dir, Grid, Rng64, Solution};

use crate::{Field, LoopTable};

/// How many candidate sets [`sample_black`] draws before it gives up.
const BLACK_TRIES: usize = 100_000;

/// How many plausible sets of black cells [`sample_solution`] tries before it
/// gives up.
const SOLUTION_TRIES: usize = 1_000;

/// Draws `k` black cells on an `n`×`n` board, as one flag per cell, such that a
/// loop is not obviously impossible:
///
/// - the open cells contain equally many dark and light cells;
/// - every open cell has at least two open neighbours;
/// - the open cells are connected (and there are some).
///
/// Every set of `k` cells with these properties is equally likely. Such a board
/// may still have no loop.
///
/// Returns `None` if no such set exists for reasons of parity (`k` must be even
/// for even `n` and odd for odd `n`) or because fewer than four cells would stay
/// open. It also returns `None` if 100 000 random candidates all fail, which can
/// happen although suitable sets exist: they are rare where many cells are black.
/// The section "Random boards" of the README tells from which `k` on.
///
/// # Panics
/// If `n` is not in `2..=MAX_N`.
pub fn sample_black(n: usize, k: usize, rng: &mut Rng64) -> Option<Vec<bool>> {
    let grid = Grid::new(n);
    let cells = grid.n_cells();
    // A loop alternates between dark and light cells. An even board has as many
    // dark as light cells, an odd board has one more dark cell. A board has at
    // least four cells, so the subtraction cannot wrap, whatever `k` is.
    if k % 2 != n % 2 || k > cells - 4 {
        return None;
    }
    let (mut dark, mut light): (Vec<CellId>, Vec<CellId>) =
        (0..cells).partition(|&cell| grid.is_dark(cell));
    let k_dark = k.div_ceil(2);
    let k_light = k / 2;

    // Candidates are uniform among the sets with the right colour balance; the
    // other two properties are established by rejection.
    for _ in 0..BLACK_TRIES {
        let mut black = vec![false; cells];
        for (pool, take) in [(&mut dark, k_dark), (&mut light, k_light)] {
            for i in 0..take {
                let j = i + rng.index(pool.len() - i);
                pool.swap(i, j);
                black[pool[i]] = true;
            }
        }
        if open_cells_are_plausible(grid, &black) {
            return Some(black);
        }
    }
    None
}

/// Whether every open cell has two open neighbours and the open cells form one
/// connected, non-empty group.
fn open_cells_are_plausible(grid: Grid, black: &[bool]) -> bool {
    let open_neighbors = |cell: CellId| {
        Dir::ALL
            .into_iter()
            .filter_map(move |d| grid.neighbor(cell, d))
            .filter(move |&other| !black[other])
    };
    let open: Vec<CellId> = (0..grid.n_cells()).filter(|&cell| !black[cell]).collect();
    if open.iter().any(|&cell| open_neighbors(cell).count() < 2) {
        return false;
    }
    let Some(&start) = open.first() else {
        return false;
    };
    let mut seen = vec![false; grid.n_cells()];
    seen[start] = true;
    let mut stack = vec![start];
    let mut n_seen = 1;
    while let Some(cell) = stack.pop() {
        for other in open_neighbors(cell) {
            if !seen[other] {
                seen[other] = true;
                n_seen += 1;
                stack.push(other);
            }
        }
    }
    n_seen == open.len()
}

/// Draws a solved board with `k` black cells: the black cells as from
/// [`sample_black`], redrawn until the board has at least one loop, then a loop
/// drawn uniformly from all loops of that board.
///
/// Every admissible set of black cells that has a loop is equally likely, and so
/// is every loop on the chosen set. To draw many loops on one board, build a
/// [`LoopTable`] once and call [`LoopTable::sample`] instead.
///
/// Every call builds the table of the board it draws. With `k == 0` no random
/// number goes into the black cells, so the result is exactly what
/// [`LoopTable::sample`] returns for the table of the open board and the same
/// generator; a caller that draws many open boards can keep that table.
///
/// Returns `None` where [`sample_black`] does, and also if 1000 sets in a row have
/// no loop, although there may be sets that have one. With a `k` for which such
/// sets are rare, a call can take many seconds from size 10 on, whether it finds
/// one or not. The section "Random boards" of the README has numbers.
///
/// # Panics
/// If `n` is not in `2..=MAX_N`.
pub fn sample_solution(n: usize, k: usize, rng: &mut Rng64) -> Option<Solution> {
    for _ in 0..SOLUTION_TRIES {
        let black = sample_black(n, k, rng)?;
        let table = LoopTable::new(&Field::with_black(n, black));
        if let Some(solution) = table.sample(rng) {
            return Some(solution);
        }
    }
    None
}
