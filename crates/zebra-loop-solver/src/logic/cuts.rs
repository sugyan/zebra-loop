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
//! - without a bridge, three sides that join three classes pairwise cut the graph
//!   in two together, no two of them do, and there are no other such cuts;
//! - the number of classes gives the number of parts of the graph, by Euler's
//!   formula.

use std::ops::Range;

use zebra_loop_core::{CellId, Grid, Mark, PointId, SideId};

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
            .map(|group| self.sides(group))
    }

    /// Every pair of sides that cuts the graph in two, ascending.
    pub fn pairs(&self) -> impl Iterator<Item = [SideId; 2]> + '_ {
        self.bundles().flat_map(|mut bundle| {
            std::iter::from_fn(move || {
                let low = bundle.next()?;
                Some(bundle.clone().map(move |high| [low, high]))
            })
            .flatten()
        })
    }

    /// Every three sides that cut the graph in two while no two of them do. The
    /// sides of each cut are ascending; the cuts are in no particular order.
    pub fn triples(&self) -> Vec<[SideId; 3]> {
        let mut triples = Vec::new();
        // Two groups with the same lower class, and the group that closes the
        // triangle. The groups are in the order of their classes.
        for (at, first) in self.groups.iter().enumerate() {
            let (a, b) = self.classes(first);
            let seconds = self.groups[at + 1..].iter();
            for second in seconds.take_while(|second| self.classes(second).0 == a) {
                let (_, c) = self.classes(second);
                let Ok(third) = self
                    .groups
                    .binary_search_by_key(&(b, c), |group| self.classes(group))
                else {
                    continue;
                };
                for x in self.sides(first) {
                    for y in self.sides(second) {
                        for z in self.sides(&self.groups[third]) {
                            let mut triple = [x, y, z];
                            triple.sort_unstable();
                            triples.push(triple);
                        }
                    }
                }
            }
        }
        triples
    }

    /// The two classes that the sides of a group join.
    fn classes(&self, group: &Range<usize>) -> (PointId, PointId) {
        let (low, high, _) = self.edges[group.start];
        (low, high)
    }

    /// The sides of a group, ascending.
    fn sides(&self, group: &Range<usize>) -> impl Iterator<Item = SideId> + Clone + '_ {
        self.edges[group.clone()].iter().map(|&(_, _, side)| side)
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

/// Finds the parts of cuts, one cut after the other.
pub(super) struct Splitter {
    /// Per cell: the turn in which it was last reached, two for each cut, one for
    /// either part.
    reached: Vec<usize>,
    turn: usize,
    /// The cells reached from the two sides of the current cut.
    parts: [Vec<CellId>; 2],
}

/// The smaller one of the two parts of a cut.
pub(super) struct Part<'a> {
    cells: &'a [CellId],
    reached: &'a [usize],
    turn: usize,
}

impl Splitter {
    pub fn new(grid: Grid) -> Splitter {
        Splitter {
            reached: vec![0; grid.n_cells()],
            turn: 0,
            parts: [Vec::new(), Vec::new()],
        }
    }

    /// The smaller one of the two parts of the graph that the sides of `cut` join;
    /// of two parts of one size the one with the first cell of the first side.
    ///
    /// Both parts are flooded in turns, a cell at a time, until one of them is
    /// complete. So the cost depends on the size of the smaller part only.
    pub fn smaller_part(&mut self, state: &State, cut: &[SideId]) -> Part<'_> {
        let grid = state.grid();
        let (a, b) = grid.side_cells(cut[0]);
        self.turn += 2;
        for (which, start) in [a, b].into_iter().enumerate() {
            self.parts[which].clear();
            self.parts[which].push(start);
            self.reached[start] = self.turn + which;
        }
        let mut at = 0;
        let smaller = 'flood: loop {
            for (which, part) in self.parts.iter_mut().enumerate() {
                let Some(&cell) = part.get(at) else {
                    break 'flood which;
                };
                for side in grid.cell_sides(cell).into_iter().flatten() {
                    if state.mark(side) == Mark::Cross || cut.contains(&side) {
                        continue;
                    }
                    let (a, b) = grid.side_cells(side);
                    let nbr = if a == cell { b } else { a };
                    if self.reached[nbr] != self.turn + which {
                        debug_assert!(self.reached[nbr] < self.turn, "the parts are joined");
                        self.reached[nbr] = self.turn + which;
                        part.push(nbr);
                    }
                }
            }
            at += 1;
        };
        Part {
            cells: &self.parts[smaller],
            reached: &self.reached,
            turn: self.turn + smaller,
        }
    }
}

impl Part<'_> {
    /// Its cells, in no particular order.
    pub fn cells(&self) -> &[CellId] {
        self.cells
    }

    pub fn contains(&self, cell: CellId) -> bool {
        self.reached[cell] == self.turn
    }

    /// Its cells, ascending.
    pub fn sorted(&self) -> Vec<CellId> {
        let mut cells = self.cells.to_vec();
        cells.sort_unstable();
        cells
    }
}
