//! The small cuts of a board.
//!
//! The open cells, joined by the sides that are not `Cross`, form a graph, which
//! the loop runs through. The graph is drawn in the plane, so its cuts can be
//! read off its dual: the grid points, where a `Cross` side merges the points at
//! its two ends and all points of the frame are one. In terms of these classes
//! of points,
//!
//! - a side that is not `Cross` and has both ends in one class is a bridge: the
//!   graph falls apart without it;
//! - two sides that join the same two classes cut the graph in two together, and
//!   without a bridge there are no other cuts of two sides;
//! - the number of classes gives the number of parts of the graph, by Euler's
//!   formula.

use std::ops::Range;

use zebra_loop_core::{CellId, Mark, PointId, SideId};

use crate::engine::{Contradiction, State};

/// The dual of the graph of a state.
pub(super) struct Cuts {
    /// The sides that are not `Cross`, each with the classes that it joins, the
    /// lower class first; ascending.
    edges: Vec<(PointId, PointId, SideId)>,
    /// The runs of `edges` between the same two classes.
    groups: Vec<Range<usize>>,
}

impl Cuts {
    /// Reads the cuts of the marks of `state`. The loop does not get across a
    /// bridge and back, nor from one part of the graph to another, so either is a
    /// contradiction.
    pub fn of(state: &State) -> Result<Cuts, Contradiction> {
        let grid = state.grid();
        let sides = 0..grid.n_sides();
        // The lowest point of a class stands for it; that of the frame is 0.
        let mut parent: Vec<PointId> = (0..grid.n_points())
            .map(|point| {
                if grid.is_border_point(point) {
                    0
                } else {
                    point
                }
            })
            .collect();
        for side in sides.clone() {
            if state.mark(side) == Mark::Cross {
                let (p, q) = grid.side_points(side);
                let (p, q) = (class_of(&mut parent, p), class_of(&mut parent, q));
                parent[p.max(q)] = p.min(q);
            }
        }
        let mut edges = Vec::with_capacity(grid.n_sides());
        for side in sides {
            if state.mark(side) != Mark::Cross {
                let (p, q) = grid.side_points(side);
                let (p, q) = (class_of(&mut parent, p), class_of(&mut parent, q));
                if p == q {
                    return Err(Contradiction);
                }
                edges.push((p.min(q), p.max(q), side));
            }
        }
        let classes = (0..parent.len())
            .filter(|&point| parent[point] == point)
            .count();
        // Euler: cells - sides + classes = 1 + parts.
        if state.n_open() + classes != edges.len() + 2 {
            return Err(Contradiction);
        }
        edges.sort_unstable();
        let mut groups = Vec::new();
        let mut start = 0;
        for end in 1..=edges.len() {
            let ends_here = edges
                .get(end)
                .is_none_or(|next| (next.0, next.1) != (edges[start].0, edges[start].1));
            if ends_here {
                groups.push(start..end);
                start = end;
            }
        }
        Ok(Cuts { edges, groups })
    }

    /// The largest sets of two or more sides any two of which cut the graph in
    /// two. The sides of each are ascending.
    pub fn bundles(&self) -> impl Iterator<Item = impl Iterator<Item = SideId> + Clone + '_> {
        self.groups
            .iter()
            .filter(|group| group.len() > 1)
            .map(|group| self.edges[group.clone()].iter().map(|&(_, _, side)| side))
    }
}

/// The class of `point`: the root of its tree.
fn class_of(parent: &mut [PointId], mut point: PointId) -> PointId {
    while parent[point] != point {
        parent[point] = parent[parent[point]];
        point = parent[point];
    }
    point
}

/// The smaller one of the two parts of the graph that the sides of `cut` join,
/// ascending; of two parts of one size the one with the first cell of the first
/// side.
pub(super) fn smaller_part(state: &State, cut: &[SideId]) -> Vec<CellId> {
    let grid = state.grid();
    let (start, _) = grid.side_cells(cut[0]);
    let mut inside = vec![false; grid.n_cells()];
    inside[start] = true;
    let mut size = 1;
    let mut stack = vec![start];
    while let Some(cell) = stack.pop() {
        for side in grid.cell_sides(cell).into_iter().flatten() {
            if state.mark(side) == Mark::Cross || cut.contains(&side) {
                continue;
            }
            let (a, b) = grid.side_cells(side);
            let nbr = if a == cell { b } else { a };
            if !std::mem::replace(&mut inside[nbr], true) {
                size += 1;
                stack.push(nbr);
            }
        }
    }
    let wanted = 2 * size <= state.n_open();
    (0..grid.n_cells())
        .filter(|&cell| state.puzzle().is_open(cell) && inside[cell] == wanted)
        .collect()
}
