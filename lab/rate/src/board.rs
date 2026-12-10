//! Id tables of a board and helpers shared by the techniques.

use lab_core::{CellId, Dir, Grid};
use lab_engine::{Mark, State};

use crate::step::Deduction;

/// "No such side" or "no such cell" in the id tables.
pub(crate) const NONE: u16 = u16::MAX;

/// Bits of the per-side direction flags: a crossing must go forward, must go
/// backward.
pub(crate) const FORWARD: u8 = 1;
pub(crate) const BACKWARD: u8 = 2;

/// Neighbourhood tables of an `n`×`n` board, for the loops that cannot afford
/// the divisions of [`Grid`]. Every id fits in 16 bits.
#[derive(Clone, Debug, Default)]
pub(crate) struct Topo {
    n: usize,
    pub side_cells: Vec<[u16; 2]>,
    pub side_points: Vec<[u16; 2]>,
    /// Per cell, indexed like `Dir::ALL`; `NONE` on the outer frame.
    pub cell_sides: Vec<[u16; 4]>,
    pub cell_nbrs: Vec<[u16; 4]>,
}

impl Topo {
    /// Makes the tables those of `grid`; nothing to do if they already are.
    pub fn build(&mut self, grid: Grid) {
        if self.n == grid.n() {
            return;
        }
        let id = |x: usize| x as u16;
        let opt = |x: Option<usize>| x.map_or(NONE, id);
        self.n = grid.n();
        self.side_cells.clear();
        self.side_points.clear();
        for side in 0..grid.n_sides() {
            let (a, b) = grid.side_cells(side);
            self.side_cells.push([id(a), id(b)]);
            let (p, q) = grid.side_points(side);
            self.side_points.push([id(p), id(q)]);
        }
        self.cell_sides.clear();
        self.cell_nbrs.clear();
        for cell in 0..grid.n_cells() {
            self.cell_sides.push(grid.cell_sides(cell).map(opt));
            self.cell_nbrs
                .push(Dir::ALL.map(|d| opt(grid.neighbor(cell, d))));
        }
    }
}

/// Fills `dir` with the direction flags of every side of `state`.
pub(crate) fn direction_flags(state: &State, dir: &mut Vec<u8>) {
    dir.clear();
    dir.resize(state.grid().n_sides(), 0);
    for requirement in state.requirements() {
        let directed = requirement.directed;
        dir[directed.side] |= if directed.forward { FORWARD } else { BACKWARD };
    }
}

/// The marks of every side of a state.
pub(crate) fn marks_of(state: &State) -> Vec<Mark> {
    (0..state.grid().n_sides())
        .map(|side| state.mark(side))
        .collect()
}

/// The `Unknown` sides of `cell`, each with `mark`.
pub(crate) fn unknown_sides_of(state: &State, cell: CellId, mark: Mark) -> Vec<Deduction> {
    let mut marks: Vec<Deduction> = state
        .grid()
        .cell_sides(cell)
        .into_iter()
        .flatten()
        .filter(|&side| state.mark(side) == Mark::Unknown)
        .map(|side| Deduction { side, mark })
        .collect();
    marks.sort_unstable_by_key(|deduction| deduction.side);
    marks
}

/// The cells of the path that ends in `from`, in travel order.
pub(crate) fn path_cells(state: &State, from: CellId) -> Vec<CellId> {
    let grid = state.grid();
    let mut cells = vec![from];
    let (mut prev, mut cur) = (usize::MAX, from);
    // A path has at most one cell per open cell; the bound also ends the walk
    // on a closed loop.
    for _ in 0..grid.n_cells() {
        let next = Dir::ALL.into_iter().find_map(|d| {
            let side = grid.cell_side(cur, d)?;
            let nbr = grid.neighbor(cur, d)?;
            (state.mark(side) == Mark::Line && nbr != prev).then_some(nbr)
        });
        match next {
            Some(next) if next != from => {
                cells.push(next);
                (prev, cur) = (cur, next);
            }
            _ => break,
        }
    }
    cells
}

/// Sorted and without repeats.
pub(crate) fn sorted<T: Ord>(mut items: Vec<T>) -> Vec<T> {
    items.sort_unstable();
    items.dedup();
    items
}
