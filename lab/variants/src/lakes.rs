//! Lakes: groups of cells that the loop visits in one go.
//!
//! A lake is cut out of the solved loop as a stretch of consecutive cells. A
//! stretch whose cells can be walked through in only one way (a straight run,
//! an L) would hand its segments to the solver for free, so a stretch is kept
//! only if its cells admit several walks.

use lab_core::{CellId, Dir, Grid, Loop, Rng64};

/// The knobs of [`cut_lakes`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct LakeOptions {
    /// Smallest and largest number of cells of a lake.
    pub min_cells: usize,
    pub max_cells: usize,
    /// After a lake, up to this many cells of the loop are skipped.
    pub max_gap: usize,
    /// A stretch is kept only if its cells admit at least this many walks
    /// through all of them (see [`stroke_count`]).
    pub min_strokes: u32,
}

impl Default for LakeOptions {
    fn default() -> LakeOptions {
        LakeOptions {
            min_cells: 4,
            max_cells: 8,
            max_gap: 2,
            min_strokes: 2,
        }
    }
}

/// The number of ways to walk through all of `cells` exactly once, moving
/// between neighbouring cells of the group: the Hamiltonian paths of the
/// induced grid graph, a path and its reverse counted once. Counting stops at
/// `cap`.
///
/// # Panics
/// If there are more than 32 cells.
pub fn stroke_count(grid: Grid, cells: &[CellId], cap: u32) -> u32 {
    let k = cells.len();
    assert!(k <= 32, "stroke_count handles at most 32 cells");
    if k <= 1 {
        return (k as u32).min(cap);
    }
    let adjacent: Vec<u32> = cells
        .iter()
        .map(|&a| {
            let mut mask = 0;
            for d in Dir::ALL {
                if let Some(b) = grid.neighbor(a, d) {
                    if let Some(j) = cells.iter().position(|&c| c == b) {
                        mask |= 1 << j;
                    }
                }
            }
            mask
        })
        .collect();
    let full = if k == 32 { u32::MAX } else { (1u32 << k) - 1 };
    // Every walk is found from both of its ends.
    let limit = cap.saturating_mul(2);
    let mut directed = 0;
    for start in 0..k {
        extend(&adjacent, full, 1 << start, start, limit, &mut directed);
        if directed >= limit {
            break;
        }
    }
    (directed / 2).min(cap)
}

fn extend(adjacent: &[u32], full: u32, visited: u32, last: usize, limit: u32, found: &mut u32) {
    if visited == full {
        *found += 1;
        return;
    }
    let mut next = adjacent[last] & !visited;
    while next != 0 && *found < limit {
        let j = next.trailing_zeros() as usize;
        next &= next - 1;
        extend(adjacent, full, visited | (1 << j), j, limit, found);
    }
}

/// Cuts disjoint lakes out of the loop: starting at a random cell and walking
/// clockwise, each lake is a stretch of consecutive cells of a random length
/// that passes the [`LakeOptions::min_strokes`] test, followed by a random gap.
/// Where no length passes, the walk moves on by one cell. Each lake is returned
/// with its cells sorted.
pub fn cut_lakes(lp: &Loop, opts: &LakeOptions, rng: &mut Rng64) -> Vec<Vec<CellId>> {
    let grid = lp.grid();
    let cycle = lp.cycle();
    let m = cycle.len();
    let start = rng.index(m);
    let mut lakes = Vec::new();
    let mut pos = 0;
    while pos + opts.min_cells <= m {
        let mut lengths: Vec<usize> = (opts.min_cells..=opts.max_cells)
            .filter(|&len| pos + len <= m)
            .collect();
        rng.shuffle(&mut lengths);
        let lake = lengths.into_iter().find_map(|len| {
            let cells: Vec<CellId> = (0..len).map(|i| cycle[(start + pos + i) % m]).collect();
            (stroke_count(grid, &cells, opts.min_strokes) >= opts.min_strokes).then_some(cells)
        });
        match lake {
            Some(mut cells) => {
                pos += cells.len() + rng.index(opts.max_gap + 1);
                cells.sort_unstable();
                lakes.push(cells);
            }
            None => pos += 1,
        }
    }
    lakes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn straight_runs_and_bends_have_one_stroke() {
        let grid = Grid::new(4);
        let row: Vec<CellId> = (0..4).map(|c| grid.cell(1, c)).collect();
        assert_eq!(stroke_count(grid, &row, 10), 1);
        let bend = [
            grid.cell(0, 0),
            grid.cell(0, 1),
            grid.cell(1, 1),
            grid.cell(2, 1),
        ];
        assert_eq!(stroke_count(grid, &bend, 10), 1);
        assert_eq!(stroke_count(grid, &[grid.cell(2, 2)], 10), 1);
        assert_eq!(stroke_count(grid, &[], 10), 0);
    }

    #[test]
    fn a_square_has_four_strokes() {
        let grid = Grid::new(4);
        let square = [
            grid.cell(1, 1),
            grid.cell(1, 2),
            grid.cell(2, 1),
            grid.cell(2, 2),
        ];
        assert_eq!(stroke_count(grid, &square, 10), 4);
        assert_eq!(stroke_count(grid, &square, 3), 3);
    }

    #[test]
    fn groups_without_a_walk_have_none() {
        let grid = Grid::new(4);
        // A T: no walk through all four cells.
        let tee = [
            grid.cell(0, 0),
            grid.cell(0, 1),
            grid.cell(0, 2),
            grid.cell(1, 1),
        ];
        assert_eq!(stroke_count(grid, &tee, 10), 0);
        // Two cells that do not touch.
        assert_eq!(
            stroke_count(grid, &[grid.cell(0, 0), grid.cell(2, 2)], 10),
            0
        );
    }
}
