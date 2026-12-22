//! Shared by the integration tests: fields and loops from flags, ids and drawings.

// Every test binary uses its own part of this module.
#![allow(dead_code)]

use zebra_loop_core::{CellId, Dir, Grid, SideId, Solution};
use zebra_loop_sampler::Field;

/// A field of size `n` with the given black cells and free sides.
pub fn field_with(n: usize, black: &[CellId]) -> Field {
    let black = (0..n * n).map(|cell| black.contains(&cell)).collect();
    Field::with_black(n, black)
}

/// An `n`×`n` field on which only a `rows`×`cols` rectangle is open, with its top
/// left cell at `(top, left)`.
pub fn rectangle(n: usize, rows: usize, cols: usize, top: usize, left: usize) -> Field {
    let grid = Grid::new(n);
    let black = (0..grid.n_cells())
        .map(|cell| {
            let (r, c) = grid.cell_rc(cell);
            !((top..top + rows).contains(&r) && (left..left + cols).contains(&c))
        })
        .collect();
    Field::with_black(n, black)
}

/// Per cell: true if black.
pub fn black_of(field: &Field) -> Vec<bool> {
    (0..field.grid().n_cells())
        .map(|cell| field.is_black(cell))
        .collect()
}

/// Per cell: true if black.
pub fn black_in(solution: &Solution) -> Vec<bool> {
    (0..solution.grid().n_cells())
        .map(|cell| solution.is_black(cell))
        .collect()
}

/// Per side: true if the loop crosses it. The canonical order of loops is the
/// lexicographic order of these vectors.
pub fn lines_of(solution: &Solution) -> Vec<bool> {
    (0..solution.grid().n_sides())
        .map(|side| solution.has_line(side))
        .collect()
}

/// Whether the loop could be one of `field`: same black cells, no forbidden side
/// crossed, every forced side crossed.
pub fn fits(solution: &Solution, field: &Field) -> bool {
    solution.grid() == field.grid()
        && black_in(solution) == black_of(field)
        && (0..field.grid().n_sides()).all(|side: SideId| {
            if solution.has_line(side) {
                !field.is_forbidden(side)
            } else {
                !field.is_forced(side)
            }
        })
}

/// A loop from its rows, separated by spaces or slashes, with one glyph per cell:
/// `#` for a black cell and one of `─│┌┐└┘` for an open one.
pub fn drawn(rows: &str) -> Solution {
    let rows: Vec<Vec<char>> = rows
        .split(|glyph: char| glyph == '/' || glyph.is_whitespace())
        .filter(|row| !row.is_empty())
        .map(|row| row.chars().collect())
        .collect();
    let n = rows.len();
    let grid = Grid::new(n);
    let mut black = vec![false; grid.n_cells()];
    let mut ends = vec![0; grid.n_sides()];
    for cell in 0..grid.n_cells() {
        let (r, c) = grid.cell_rc(cell);
        assert_eq!(rows[r].len(), n, "row {r} of a drawing of size {n}");
        let dirs = match rows[r][c] {
            '─' => [Dir::E, Dir::W],
            '│' => [Dir::N, Dir::S],
            '┌' => [Dir::E, Dir::S],
            '┐' => [Dir::S, Dir::W],
            '└' => [Dir::N, Dir::E],
            '┘' => [Dir::N, Dir::W],
            '#' => {
                black[cell] = true;
                continue;
            }
            other => panic!("unknown glyph {other:?}"),
        };
        for dir in dirs {
            ends[grid.cell_side(cell, dir).expect("the loop stays inside")] += 1;
        }
    }
    // A line is drawn from both of its cells.
    assert!(ends.iter().all(|&ends| ends != 1), "a line ends nowhere");
    let lines = ends.iter().map(|&ends| ends == 2).collect();
    Solution::new(n, black, lines).expect("a drawing of one loop")
}
