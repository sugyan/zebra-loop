//! Random blocked cells and random solved boards.

use lab_core::{CellId, Dir, Grid, Loop, Rng64};

use crate::{Board, LoopTable};

/// How many candidate sets [`sample_blocked`] draws before it gives up.
const BLOCKED_TRIES: usize = 100_000;

/// How many plausible sets of blocked cells [`sample_board`] tries before it
/// gives up.
const BOARD_TRIES: usize = 1_000;

/// Draws `k` blocked cells on an `n`×`n` board such that a loop is not obviously
/// impossible:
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
/// open, and also if a large fixed number of random candidates all fail.
///
/// # Panics
/// If `n` is not in `2..=lab_core::MAX_N`.
pub fn sample_blocked(n: usize, k: usize, rng: &mut Rng64) -> Option<Vec<bool>> {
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
    for _ in 0..BLOCKED_TRIES {
        let mut blocked = vec![false; cells];
        for (pool, take) in [(&mut dark, k_dark), (&mut light, k_light)] {
            for i in 0..take {
                let j = i + rng.index(pool.len() - i);
                pool.swap(i, j);
                blocked[pool[i]] = true;
            }
        }
        if open_cells_are_plausible(grid, &blocked) {
            return Some(blocked);
        }
    }
    None
}

/// Whether every open cell has two open neighbours and the open cells form one
/// connected, non-empty group.
fn open_cells_are_plausible(grid: Grid, blocked: &[bool]) -> bool {
    let open_neighbors = |cell: CellId| {
        Dir::ALL
            .into_iter()
            .filter_map(move |d| grid.neighbor(cell, d))
            .filter(move |&other| !blocked[other])
    };
    let open: Vec<CellId> = (0..grid.n_cells()).filter(|&cell| !blocked[cell]).collect();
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

/// Draws a solved board with `k` blocked cells: blocked cells as from
/// [`sample_blocked`], redrawn until the board has at least one loop, then a loop
/// drawn uniformly from all loops of that board.
///
/// Every admissible set of blocked cells that has a loop is equally likely, and so
/// is every loop on the chosen set. To draw many loops on one board, build a
/// [`LoopTable`] once and call [`LoopTable::sample`] instead.
///
/// Every call builds the table of the board it draws. With `k == 0` no random
/// number goes into the blocked cells, so the result is exactly what
/// [`LoopTable::sample`] returns for the table of the open board and the same
/// generator; a caller that draws many open boards can keep that table.
///
/// Returns `None` where [`sample_blocked`] does, and also if a large fixed number
/// of blocked sets in a row have no loop.
///
/// # Panics
/// If `n` is not in `2..=lab_core::MAX_N`.
pub fn sample_board(n: usize, k: usize, rng: &mut Rng64) -> Option<Loop> {
    for _ in 0..BOARD_TRIES {
        let blocked = sample_blocked(n, k, rng)?;
        let table = LoopTable::new(&Board::with_blocked(n, blocked));
        if let Some(lp) = table.sample(rng) {
            return Some(lp);
        }
    }
    None
}
