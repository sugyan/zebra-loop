//! The region techniques: "two-ways-in" and "colour-count".
//!
//! # Cuts
//!
//! Both look at the graph `G` whose vertices are the open cells and whose
//! edges are the sides that are not `Cross`. Its small cuts are read off the
//! planar dual: the grid points are the faces of the full board, a `Cross`
//! side merges the faces at its two ends, and all frame points are the outer
//! face. [`Regions::scan`] builds these classes of points with a union-find.
//! Then
//!
//! - a side that is not `Cross` and has both end points in one class is a
//!   bridge of `G`;
//! - two sides that join the same two classes are a 2-edge cut;
//! - three sides that join three classes pairwise are a 3-edge cut;
//!
//! and there are no other cuts of two or three sides that split `G` in two
//! connected parts. Euler's formula gives the number of components of `G`
//! from the number of classes, so a disconnected `G` is noticed as well.
//!
//! # Regions
//!
//! For a region `R` of open cells, with `d` the number of its dark cells
//! minus the number of its light cells: every cell has two crossed sides, a
//! crossed side inside `R` counts once for a dark and once for a light cell,
//! and so the crossed boundary sides whose cell in `R` is dark, minus those
//! whose cell in `R` is light, number `2 d`. The loop enters and leaves a
//! region that is neither empty nor everything, so the crossed boundary sides
//! number at least two, and where a counting clue covers exactly the boundary
//! their number is known. [`infer`] solves these equations for the unknown
//! boundary sides of each colour.
//!
//! The loop alternates between dark and light cells all the way round, so a
//! board with more open cells of one colour has no loop, which "colour-count"
//! says before it looks at a region. On every other board the two sides of a
//! cut give the same equations; so one side of every cut is examined, the
//! smaller one, which a flood in lockstep from both sides finds at a cost
//! proportional to its own size.

use lab_core::{CellId, Clue, SideId};
use lab_engine::{Contradiction, Mark, State};

use crate::board::{NONE, Topo, sorted};
use crate::ladder::Technique;
use crate::step::{Deduction, Focus, Step, SubKind};

/// The regions that "colour-count" looks at.
///
/// Whatever the mode, "colour-count" keeps the equation of the whole board
/// and what it does for a cut of two sides: in bulk it makes both sides
/// lines, as "two-ways-in" does, and step by step it solves the equations
/// of one side of the cut. A trace whose cap has "two-ways-in" never comes
/// to such a step, since "two-ways-in" takes every 2-edge cut first. So in
/// such a trace every step of "colour-count" in the mode [`Areas::Bands`]
/// is on a band, in the mode [`Areas::NumberedBands`] on a numbered one, and
/// in the mode [`Areas::Lines`] on one side of a numbered grid line.
///
/// [`Areas::Lines`] and [`Areas::NumberedBands`] solve the same puzzles and
/// reach the same marks. The equations of the two sides of a numbered grid
/// line are the same, and each pins the number of crossings of that line
/// from its dark and from its light cells; a band between two numbered
/// lines adds nothing to that, because its equations are the difference of
/// those of the sides above (or left of) its two lines.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Areas {
    /// Every rectangle of cells, every lake, and one side of every cut of
    /// two or three sides.
    #[default]
    All,
    /// The rectangles that are bands: full rows or full columns, not the
    /// whole board.
    Bands,
    /// The bands every bounding grid line of which carries a line count, so
    /// that the number of their crossed boundary sides is known.
    NumberedBands,
    /// The bands at the frame that one grid line with a line count bounds:
    /// all the cells on one side of a numbered grid line, either side.
    Lines,
}

/// What is known about a region and its boundary.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Tally {
    /// Dark cells minus light cells of the region.
    pub d: i32,
    /// Boundary sides that are `Line`, by the colour of their cell in the
    /// region.
    pub line_dark: i32,
    pub line_light: i32,
    /// Boundary sides that are `Unknown`, likewise.
    pub unknown_dark: i32,
    pub unknown_light: i32,
}

/// What the equations of a region force: a mark for all unknown boundary
/// sides whose cell in the region is dark, and one for those whose cell is
/// light.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Verdict {
    pub dark: Option<Mark>,
    pub light: Option<Mark>,
}

impl Verdict {
    fn is_empty(self) -> bool {
        self.dark.is_none() && self.light.is_none()
    }

    fn of(self, dark: bool) -> Option<Mark> {
        if dark { self.dark } else { self.light }
    }
}

/// Solves the equations of a region that is neither empty nor everything.
/// `total` is the number of crossed boundary sides where a clue gives it.
///
/// With `x` and `y` the numbers of unknown boundary sides of the dark and of
/// the light kind that are crossed: `x - y = k` for
/// `k = 2 d - line_dark + line_light`, and the crossed boundary sides number
/// `2 (d + line_light + y)`, which is at least 2 or equal to `total`.
pub(crate) fn infer(tally: Tally, total: Option<i32>) -> Result<Verdict, Contradiction> {
    let k = 2 * tally.d - tally.line_dark + tally.line_light;
    // The range of `y`.
    let mut lo = 0.max(-k).max(1 - tally.d - tally.line_light);
    let mut hi = tally.unknown_light.min(tally.unknown_dark - k);
    if let Some(total) = total {
        if total % 2 != 0 {
            return Err(Contradiction);
        }
        let y = total / 2 - tally.d - tally.line_light;
        lo = lo.max(y);
        hi = hi.min(y);
    }
    if lo > hi {
        return Err(Contradiction);
    }
    let mut verdict = Verdict::default();
    if tally.unknown_light > 0 {
        if hi == 0 {
            verdict.light = Some(Mark::Cross);
        } else if lo == tally.unknown_light {
            verdict.light = Some(Mark::Line);
        }
    }
    if tally.unknown_dark > 0 {
        if hi + k == 0 {
            verdict.dark = Some(Mark::Cross);
        } else if lo + k == tally.unknown_dark {
            verdict.dark = Some(Mark::Line);
        }
    }
    Ok(verdict)
}

/// The four tallies of a run of boundary sides, one byte each: `Line` sides
/// with a dark and with a light inner cell, `Unknown` sides likewise.
type Packed = u32;
const LINE_DARK: Packed = 1;
const LINE_LIGHT: Packed = 1 << 8;
const UNKNOWN_DARK: Packed = 1 << 16;
const UNKNOWN_LIGHT: Packed = 1 << 24;

/// The same tallies seen from the cells on the other side.
fn flipped(packed: Packed) -> Packed {
    ((packed & 0x00ff_00ff) << 8) | ((packed >> 8) & 0x00ff_00ff)
}

/// A lake and its outline.
#[derive(Clone, Debug)]
struct Lake {
    clue: usize,
    /// The open cells of the lake.
    cells: Vec<CellId>,
    /// Dark minus light among them.
    d: i32,
    /// The outline sides with a flag: the lake cell of the side is dark.
    outline: Vec<(SideId, bool)>,
}

/// A region the equations say something about, in step mode.
struct Candidate {
    /// The canonical order: number of cells, then family, then a key.
    order: (usize, u8, [usize; 4]),
    step: Step,
}

/// The workspace of the region techniques.
#[derive(Clone, Debug, Default)]
pub(crate) struct Regions {
    n: usize,
    /// Per cell: +1 for a dark open cell, -1 for a light one, 0 for a blocked
    /// cell.
    colour: Vec<i8>,
    n_open: usize,
    /// Dark open cells minus light open cells of the whole board.
    surplus: i32,
    /// Per horizontal and per vertical grid line `1..n`: the number of the
    /// line count on it, if it has one.
    h_total: Vec<Option<i32>>,
    v_total: Vec<Option<i32>>,
    /// Per grid line with a line count: the index of that clue.
    h_clue: Vec<usize>,
    v_clue: Vec<usize>,
    lakes: Vec<Lake>,

    // The dual, see `scan`.
    parent: Vec<u16>,
    /// The sides that are not `Cross` as `[class, class, side]`, the lower
    /// class first, in ascending order.
    edges: Vec<[u16; 3]>,
    /// The runs of `edges` between the same two classes.
    groups: Vec<(usize, usize)>,

    // The flood, see `split`.
    stamp: Vec<u32>,
    clock: u32,
    near: Vec<u16>,
    far: Vec<u16>,

    // Prefix sums for the rectangles, see `sum_up`.
    cell_sum: Vec<i32>,
    cell_count: Vec<i32>,
    h_run: Vec<Packed>,
    v_run: Vec<Packed>,
}

fn find(parent: &mut [u16], point: u16) -> u16 {
    let mut x = point;
    while parent[usize::from(x)] != x {
        let up = parent[usize::from(x)];
        parent[usize::from(x)] = parent[usize::from(up)];
        x = up;
    }
    x
}

impl Regions {
    /// Reads the fixed facts of the puzzle of `state`.
    pub fn prepare(&mut self, state: &State) {
        let grid = state.grid();
        let puzzle = state.puzzle();
        let n = grid.n();
        self.n = n;
        self.colour.clear();
        self.colour.extend((0..grid.n_cells()).map(|cell| {
            if !puzzle.is_open(cell) {
                0
            } else if grid.is_dark(cell) {
                1
            } else {
                -1
            }
        }));
        self.n_open = state.n_open();
        self.surplus = self.colour.iter().map(|&colour| i32::from(colour)).sum();
        self.h_total.clear();
        self.h_total.resize(n + 1, None);
        self.v_total.clear();
        self.v_total.resize(n + 1, None);
        self.h_clue.clear();
        self.h_clue.resize(n + 1, 0);
        self.v_clue.clear();
        self.v_clue.resize(n + 1, 0);
        self.lakes.clear();
        let mut counter = 0;
        for (index, clue) in puzzle.clues.iter().enumerate() {
            match clue {
                Clue::LineCount {
                    vertical,
                    index: line,
                    n: count,
                } => {
                    let (totals, clues) = if *vertical {
                        (&mut self.v_total, &mut self.v_clue)
                    } else {
                        (&mut self.h_total, &mut self.h_clue)
                    };
                    // Two counts on one line agree or the puzzle has no
                    // solution; the first one stands.
                    if totals[*line].is_none() {
                        totals[*line] = Some(i32::from(*count));
                        clues[*line] = index;
                    }
                }
                Clue::Lake { cells } => {
                    let mut member = vec![false; grid.n_cells()];
                    for &cell in cells {
                        member[cell] = true;
                    }
                    let open: Vec<CellId> = sorted(
                        cells
                            .iter()
                            .copied()
                            .filter(|&cell| puzzle.is_open(cell))
                            .collect(),
                    );
                    let outline = state
                        .counter(counter)
                        .sides
                        .iter()
                        .map(|&side| {
                            let (a, b) = grid.side_cells(side);
                            (side, grid.is_dark(if member[a] { a } else { b }))
                        })
                        .collect();
                    self.lakes.push(Lake {
                        clue: index,
                        d: open.iter().map(|&cell| i32::from(self.colour[cell])).sum(),
                        cells: open,
                        outline,
                    });
                }
                _ => {}
            }
            while counter < state.n_counters() && state.counter(counter).clue == index {
                counter += 1;
            }
        }
        self.stamp.clear();
        self.stamp.resize(grid.n_cells(), 0);
        self.clock = 0;
    }

    // ----- cuts -----

    /// Builds the dual of the graph of sides that are not `Cross`. Reports a
    /// bridge and a graph of several parts as contradictions.
    pub fn scan(&mut self, state: &State, topo: &Topo) -> Result<(), Contradiction> {
        let n = self.n;
        let width = n + 1;
        self.parent.clear();
        for pr in 0..=n {
            for pc in 0..=n {
                let frame = pr == 0 || pc == 0 || pr == n || pc == n;
                self.parent
                    .push(if frame { 0 } else { (pr * width + pc) as u16 });
            }
        }
        let n_sides = topo.side_points.len();
        self.edges.clear();
        for side in 0..n_sides {
            if state.mark(side) == Mark::Cross {
                let [p, q] = topo.side_points[side];
                let (a, b) = (find(&mut self.parent, p), find(&mut self.parent, q));
                // The lowest point stays the root, the frame before all.
                self.parent[usize::from(a.max(b))] = a.min(b);
            }
        }
        for side in 0..n_sides {
            if state.mark(side) != Mark::Cross {
                let [p, q] = topo.side_points[side];
                let (a, b) = (find(&mut self.parent, p), find(&mut self.parent, q));
                if a == b {
                    return Err(Contradiction);
                }
                self.edges.push([a.min(b), a.max(b), side as u16]);
            }
        }
        let classes = (0..self.parent.len())
            .filter(|&point| usize::from(self.parent[point]) == point)
            .count();
        // Euler: cells - sides + faces = 1 + parts.
        if self.n_open + classes != self.edges.len() + 2 {
            return Err(Contradiction);
        }
        self.edges.sort_unstable();
        self.groups.clear();
        let mut start = 0;
        for end in 1..=self.edges.len() {
            if end == self.edges.len() || self.edges[end][..2] != self.edges[start][..2] {
                self.groups.push((start, end));
                start = end;
            }
        }
        Ok(())
    }

    /// The sides of the group that joins classes `a` and `b`, if any.
    fn group_between(&self, a: u16, b: u16) -> Option<(usize, usize)> {
        let at = self
            .groups
            .binary_search_by(|&(start, _)| {
                let edge = self.edges[start];
                (edge[0], edge[1]).cmp(&(a, b))
            })
            .ok()?;
        Some(self.groups[at])
    }

    /// Calls `visit` with every 3-edge cut that is worth a look: one side
    /// from each of three groups that join three classes pairwise. A group of
    /// several sides that are all `Line` is represented by its lowest side:
    /// the regions of its other sides differ by regions between two of those
    /// lines, whose own equations make up for the difference.
    fn triangles(
        &self,
        state: &State,
        mut visit: impl FnMut([u16; 3]) -> Result<(), Contradiction>,
    ) -> Result<(), Contradiction> {
        let choices = |(start, end): (usize, usize)| {
            let settled = end - start > 1
                && self.edges[start..end]
                    .iter()
                    .all(|edge| state.mark(usize::from(edge[2])) == Mark::Line);
            let end = if settled { start + 1 } else { end };
            self.edges[start..end].iter().map(|edge| edge[2])
        };
        let mut first = 0;
        while first < self.groups.len() {
            // The groups of one lower class are consecutive.
            let a = self.edges[self.groups[first].0][0];
            let mut last = first;
            while last < self.groups.len() && self.edges[self.groups[last].0][0] == a {
                last += 1;
            }
            for i in first..last {
                for j in i + 1..last {
                    let b = self.edges[self.groups[i].0][1];
                    let c = self.edges[self.groups[j].0][1];
                    let Some(third) = self.group_between(b, c) else {
                        continue;
                    };
                    for e in choices(self.groups[i]) {
                        for f in choices(self.groups[j]) {
                            for g in choices(third) {
                                let mut cut = [e, f, g];
                                cut.sort_unstable();
                                let open = cut
                                    .iter()
                                    .any(|&side| state.mark(usize::from(side)) == Mark::Unknown);
                                if open {
                                    visit(cut)?;
                                }
                            }
                        }
                    }
                }
            }
            first = last;
        }
        Ok(())
    }

    /// Floods the graph without the sides of `cut` from the two cells of its
    /// first side, in lockstep, until one flood has nowhere to go. Returns
    /// the stamp of that flood, whose cells are a whole side of the cut and
    /// are left in `self.near`; on equal sizes it is the side of the first
    /// cell. `None` if the sides do not cut the graph.
    fn split(&mut self, state: &State, topo: &Topo, cut: &[u16]) -> Option<u32> {
        if self.clock > u32::MAX - 4 {
            self.stamp.fill(0);
            self.clock = 0;
        }
        self.clock += 2;
        let stamps = [self.clock, self.clock + 1];
        let [u, v] = topo.side_cells[usize::from(cut[0])];
        self.near.clear();
        self.far.clear();
        self.near.push(u);
        self.far.push(v);
        self.stamp[usize::from(u)] = stamps[0];
        self.stamp[usize::from(v)] = stamps[1];
        let mut done = [0, 0];
        loop {
            for which in 0..2 {
                let queue = if which == 0 {
                    &mut self.near
                } else {
                    &mut self.far
                };
                if done[which] == queue.len() {
                    if which == 1 {
                        std::mem::swap(&mut self.near, &mut self.far);
                    }
                    return Some(stamps[which]);
                }
                let cell = usize::from(queue[done[which]]);
                done[which] += 1;
                for i in 0..4 {
                    let side = topo.cell_sides[cell][i];
                    if side == NONE
                        || state.mark(usize::from(side)) == Mark::Cross
                        || cut.contains(&side)
                    {
                        continue;
                    }
                    let nbr = topo.cell_nbrs[cell][i];
                    let seen = self.stamp[usize::from(nbr)];
                    if seen == stamps[1 - which] {
                        return None;
                    }
                    if seen != stamps[which] {
                        self.stamp[usize::from(nbr)] = stamps[which];
                        queue.push(nbr);
                    }
                }
            }
        }
    }

    /// The tally of the region that [`Regions::split`] left in `self.near`.
    fn cut_tally(&self, state: &State, topo: &Topo, cut: &[u16], stamp: u32) -> Tally {
        let mut tally = Tally {
            d: self
                .near
                .iter()
                .map(|&cell| i32::from(self.colour[usize::from(cell)]))
                .sum(),
            ..Tally::default()
        };
        for &side in cut {
            let dark = self.cut_side_is_dark(topo, side, stamp);
            match (state.mark(usize::from(side)), dark) {
                (Mark::Line, true) => tally.line_dark += 1,
                (Mark::Line, false) => tally.line_light += 1,
                (Mark::Unknown, true) => tally.unknown_dark += 1,
                (Mark::Unknown, false) => tally.unknown_light += 1,
                (Mark::Cross, _) => {}
            }
        }
        tally
    }

    /// Whether the cell of `side` in the region with `stamp` is dark.
    fn cut_side_is_dark(&self, topo: &Topo, side: u16, stamp: u32) -> bool {
        let [a, b] = topo.side_cells[usize::from(side)];
        let inner = if self.stamp[usize::from(a)] == stamp {
            a
        } else {
            b
        };
        self.colour[usize::from(inner)] > 0
    }

    // ----- two-ways-in -----

    /// Sets every side of a 2-edge cut to `Line`. Returns whether a side was
    /// set.
    pub fn apply_two_ways_in(
        &mut self,
        state: &mut State,
        topo: &Topo,
    ) -> Result<bool, Contradiction> {
        self.scan(state, topo)?;
        let mut progress = false;
        for &(start, end) in &self.groups {
            if end - start < 2 {
                continue;
            }
            for edge in &self.edges[start..end] {
                let side = usize::from(edge[2]);
                if state.mark(side) == Mark::Unknown {
                    state.set(side, Mark::Line);
                    progress = true;
                }
            }
        }
        Ok(progress)
    }

    /// The 2-edge cuts with an `Unknown` side, as pairs of sides in ascending
    /// order.
    fn open_pairs(&self, state: &State) -> Vec<[u16; 2]> {
        let unknown = |edge: &[u16; 3]| state.mark(usize::from(edge[2])) == Mark::Unknown;
        let mut pairs = Vec::new();
        for &(start, end) in &self.groups {
            let group = &self.edges[start..end];
            if group.len() < 2 || !group.iter().any(unknown) {
                continue;
            }
            for (i, e) in group.iter().enumerate() {
                for f in &group[i + 1..] {
                    if unknown(e) || unknown(f) {
                        pairs.push([e[2], f[2]]);
                    }
                }
            }
        }
        pairs.sort_unstable();
        pairs
    }

    /// The steps of "two-ways-in".
    ///
    /// Places: the 2-edge cuts as pairs of sides, in ascending order.
    pub fn two_ways_in_steps(
        &mut self,
        state: &State,
        topo: &Topo,
        all: bool,
        out: &mut Vec<Step>,
    ) -> Result<(), Contradiction> {
        self.scan(state, topo)?;
        let mut pairs = self.open_pairs(state);
        if !all {
            pairs.truncate(1);
        }
        for pair in pairs {
            let marks = pair
                .iter()
                .map(|&side| usize::from(side))
                .filter(|&side| state.mark(side) == Mark::Unknown)
                .map(|side| Deduction {
                    side,
                    mark: Mark::Line,
                })
                .collect();
            if self.split(state, topo, &pair).is_none() {
                debug_assert!(false, "a cut read off the dual does not split the graph");
                continue;
            }
            out.push(Step {
                technique: Technique::TwoWaysIn,
                kind: None,
                marks,
                focus: self.cut_focus(&pair),
                depth: None,
            });
        }
        Ok(())
    }

    /// The focus of a cut whose region is in `self.near`.
    fn cut_focus(&self, cut: &[u16]) -> Focus {
        let cells = self.near.iter().map(|&cell| usize::from(cell)).collect();
        let sides = cut.iter().map(|&side| usize::from(side)).collect();
        focus_of(cells, sides)
    }

    // ----- colour-count -----

    /// The equation of the whole board: no line leaves it, so it has as many
    /// dark as light open cells or no loop.
    fn check_board(&self) -> Result<(), Contradiction> {
        if self.surplus == 0 {
            Ok(())
        } else {
            Err(Contradiction)
        }
    }

    /// The prefix sums over the board that give the tally of a rectangle in
    /// constant time.
    fn sum_up(&mut self, state: &State) {
        let n = self.n;
        let width = n + 1;
        self.cell_sum.clear();
        self.cell_sum.resize(width * width, 0);
        self.cell_count.clear();
        self.cell_count.resize(width * width, 0);
        for r in 0..n {
            for c in 0..n {
                let colour = i32::from(self.colour[r * n + c]);
                let at = (r + 1) * width + c + 1;
                self.cell_sum[at] = colour + self.cell_sum[at - 1] + self.cell_sum[at - width]
                    - self.cell_sum[at - width - 1];
                self.cell_count[at] =
                    colour.abs() + self.cell_count[at - 1] + self.cell_count[at - width]
                        - self.cell_count[at - width - 1];
            }
        }
        // A side's tallies, seen from its first cell (north or west).
        let packed = |side: usize, first_cell: usize| -> Packed {
            let dark = self.colour[first_cell] > 0;
            match (state.mark(side), dark) {
                (Mark::Line, true) => LINE_DARK,
                (Mark::Line, false) => LINE_LIGHT,
                (Mark::Unknown, true) => UNKNOWN_DARK,
                (Mark::Unknown, false) => UNKNOWN_LIGHT,
                (Mark::Cross, _) => 0,
            }
        };
        // Row `r` of `h_run`: the horizontal sides below cell row `r`, summed
        // over the columns before `c`.
        self.h_run.clear();
        self.h_run.resize(n * width, 0);
        // Row `c` of `v_run`: the vertical sides right of cell column `c`,
        // summed over the rows before `r`.
        self.v_run.clear();
        self.v_run.resize(n * width, 0);
        for line in 0..n - 1 {
            for k in 0..n {
                let h = n * (n - 1) + line * n + k;
                self.h_run[line * width + k + 1] =
                    self.h_run[line * width + k] + packed(h, line * n + k);
                let v = k * (n - 1) + line;
                self.v_run[line * width + k + 1] =
                    self.v_run[line * width + k] + packed(v, k * n + line);
            }
        }
    }

    /// The tally and the number of open cells of the rectangle of the cell
    /// rows `r1..=r2` and columns `c1..=c2`.
    fn rectangle(&self, r1: usize, c1: usize, r2: usize, c2: usize) -> (Tally, usize) {
        let n = self.n;
        let width = n + 1;
        let area = |sums: &[i32]| {
            sums[(r2 + 1) * width + c2 + 1]
                - sums[r1 * width + c2 + 1]
                - sums[(r2 + 1) * width + c1]
                + sums[r1 * width + c1]
        };
        let run = |runs: &[Packed], line: usize, from: usize, to: usize| {
            runs[line * width + to + 1] - runs[line * width + from]
        };
        let mut packed = 0;
        if r1 > 0 {
            packed += flipped(run(&self.h_run, r1 - 1, c1, c2));
        }
        if r2 + 1 < n {
            packed += run(&self.h_run, r2, c1, c2);
        }
        if c1 > 0 {
            packed += flipped(run(&self.v_run, c1 - 1, r1, r2));
        }
        if c2 + 1 < n {
            packed += run(&self.v_run, c2, r1, r2);
        }
        let byte = |shift: u32| (packed >> shift & 0xff) as i32;
        let tally = Tally {
            d: area(&self.cell_sum),
            line_dark: byte(0),
            line_light: byte(8),
            unknown_dark: byte(16),
            unknown_light: byte(24),
        };
        (tally, area(&self.cell_count) as usize)
    }

    /// For a rectangle that is a band of full rows or full columns: whether
    /// the grid lines along it are vertical, and its first and last row or
    /// column. The lines `first` and `last + 1` bound it where they are on
    /// the board.
    fn band(&self, r1: usize, c1: usize, r2: usize, c2: usize) -> Option<(bool, usize, usize)> {
        let n = self.n;
        if c1 == 0 && c2 + 1 == n {
            Some((false, r1, r2))
        } else if r1 == 0 && r2 + 1 == n {
            Some((true, c1, c2))
        } else {
            None
        }
    }

    /// The number of crossed boundary sides of a band of full rows or full
    /// columns, if line counts give it.
    fn band_total(&self, r1: usize, c1: usize, r2: usize, c2: usize) -> Option<i32> {
        let (vertical, first, last) = self.band(r1, c1, r2, c2)?;
        let totals = if vertical {
            &self.v_total
        } else {
            &self.h_total
        };
        let mut total = 0;
        if first > 0 {
            total += totals[first]?;
        }
        if last + 1 < self.n {
            total += totals[last + 1]?;
        }
        Some(total)
    }

    /// The line counts that a verdict on a band rests on: the clues that
    /// give [`Regions::band_total`], if the equations force less without
    /// that number. In ascending order; empty for every other rectangle.
    fn band_clues(&self, [r1, c1, r2, c2]: [usize; 4], verdict: Verdict) -> Vec<usize> {
        let Some((vertical, first, last)) = self.band(r1, c1, r2, c2) else {
            return Vec::new();
        };
        if self.band_total(r1, c1, r2, c2).is_none() {
            return Vec::new();
        }
        let (tally, _) = self.rectangle(r1, c1, r2, c2);
        if infer(tally, None) == Ok(verdict) {
            return Vec::new();
        }
        let clues = if vertical { &self.v_clue } else { &self.h_clue };
        let mut used = Vec::new();
        if first > 0 {
            used.push(clues[first]);
        }
        if last + 1 < self.n {
            used.push(clues[last + 1]);
        }
        sorted(used)
    }

    /// Calls `visit` with every boundary side of a rectangle that is not on
    /// the frame, and whether its cell in the rectangle is dark.
    fn rectangle_boundary(
        &self,
        r1: usize,
        c1: usize,
        r2: usize,
        c2: usize,
        mut visit: impl FnMut(SideId, bool),
    ) {
        let n = self.n;
        let dark = |r: usize, c: usize| (r + c) % 2 == 0;
        for c in c1..=c2 {
            if r1 > 0 {
                visit(n * (n - 1) + (r1 - 1) * n + c, dark(r1, c));
            }
            if r2 + 1 < n {
                visit(n * (n - 1) + r2 * n + c, dark(r2, c));
            }
        }
        for r in r1..=r2 {
            if c1 > 0 {
                visit(r * (n - 1) + c1 - 1, dark(r, c1));
            }
            if c2 + 1 < n {
                visit(r * (n - 1) + c2, dark(r, c2));
            }
        }
    }

    /// Whether `areas` takes in the rectangle of the cell rows `r1..=r2` and
    /// columns `c1..=c2`.
    fn admits(&self, areas: Areas, r1: usize, c1: usize, r2: usize, c2: usize) -> bool {
        match areas {
            Areas::All => true,
            Areas::Bands => self.band(r1, c1, r2, c2).is_some(),
            Areas::NumberedBands => self.band_total(r1, c1, r2, c2).is_some(),
            Areas::Lines => {
                self.band(r1, c1, r2, c2)
                    .is_some_and(|(_, first, last)| (first == 0) != (last + 1 == self.n))
                    && self.band_total(r1, c1, r2, c2).is_some()
            }
        }
    }

    /// Calls `visit` with every rectangle that `areas` takes in, that is a
    /// region (it has an open cell and misses one) and whose equations force
    /// something.
    fn rectangles(
        &self,
        areas: Areas,
        mut visit: impl FnMut([usize; 4], usize, Verdict),
    ) -> Result<(), Contradiction> {
        let n = self.n;
        for r1 in 0..n {
            for r2 in r1..n {
                for c1 in 0..n {
                    for c2 in c1..n {
                        if !self.admits(areas, r1, c1, r2, c2) {
                            continue;
                        }
                        let (tally, cells) = self.rectangle(r1, c1, r2, c2);
                        if cells == 0 || cells == self.n_open {
                            continue;
                        }
                        let verdict = infer(tally, self.band_total(r1, c1, r2, c2))?;
                        if !verdict.is_empty() {
                            visit([r1, c1, r2, c2], cells, verdict);
                        }
                    }
                }
            }
        }
        Ok(())
    }

    /// The lakes that `areas` takes in.
    fn lakes_in(&self, areas: Areas) -> &[Lake] {
        if areas == Areas::All {
            &self.lakes
        } else {
            &[]
        }
    }

    /// The tally of a lake.
    fn lake_tally(state: &State, lake: &Lake) -> Tally {
        let mut tally = Tally {
            d: lake.d,
            ..Tally::default()
        };
        for &(side, dark) in &lake.outline {
            match (state.mark(side), dark) {
                (Mark::Line, true) => tally.line_dark += 1,
                (Mark::Line, false) => tally.line_light += 1,
                (Mark::Unknown, true) => tally.unknown_dark += 1,
                (Mark::Unknown, false) => tally.unknown_light += 1,
                (Mark::Cross, _) => {}
            }
        }
        tally
    }

    /// Applies "colour-count" to every region of `areas` once and sets what
    /// it proves. Returns whether a side was set.
    ///
    /// The two sides of a 2-edge cut become lines whatever the colours of the
    /// cut's region, as "two-ways-in" sets them in a trace: the bulk path
    /// takes this technique only together with that one. A trace without
    /// "two-ways-in" comes to such a cut by the equations of its region and
    /// ends where they have no solution.
    ///
    /// The tallies of the rectangles are those of the marks at the start;
    /// what they prove still holds for the sides that are `Unknown` when it
    /// is applied.
    pub fn apply_colour_count(
        &mut self,
        state: &mut State,
        topo: &Topo,
        areas: Areas,
    ) -> Result<bool, Contradiction> {
        self.check_board()?;
        let mut progress = false;
        let mut set = |state: &mut State, side: SideId, mark: Option<Mark>| {
            if let (Some(mark), Mark::Unknown) = (mark, state.mark(side)) {
                state.set(side, mark);
                progress = true;
            }
        };

        self.sum_up(state);
        let mut hits = Vec::new();
        self.rectangles(areas, |rectangle, _, verdict| {
            hits.push((rectangle, verdict))
        })?;
        for ([r1, c1, r2, c2], verdict) in hits {
            self.rectangle_boundary(r1, c1, r2, c2, |side, dark| {
                set(state, side, verdict.of(dark));
            });
        }

        for lake in self.lakes_in(areas) {
            if lake.cells.is_empty() || lake.cells.len() == self.n_open {
                continue;
            }
            let verdict = infer(Self::lake_tally(state, lake), Some(2))?;
            for &(side, dark) in &lake.outline {
                set(state, side, verdict.of(dark));
            }
        }

        self.scan(state, topo)?;
        for at in 0..self.groups.len() {
            let (start, end) = self.groups[at];
            if end - start < 2 {
                continue;
            }
            for edge in &self.edges[start..end] {
                set(state, usize::from(edge[2]), Some(Mark::Line));
            }
        }
        let mut cuts = Vec::new();
        if areas == Areas::All {
            self.triangles(state, |cut| {
                cuts.push(cut);
                Ok(())
            })?;
        }
        for cut in cuts {
            let Some(stamp) = self.split(state, topo, &cut) else {
                continue;
            };
            let verdict = infer(self.cut_tally(state, topo, &cut, stamp), None)?;
            for side in cut {
                let dark = self.cut_side_is_dark(topo, side, stamp);
                set(state, usize::from(side), verdict.of(dark));
            }
        }
        Ok(progress)
    }

    /// The steps of "colour-count" on the regions of `areas`.
    ///
    /// Places: the regions by their number of open cells; among regions of
    /// one size the rectangles (bands included) by top row, left column,
    /// bottom row and right column, then the lakes in clue order, then the
    /// cuts by their sides. The two sides of a grid line give the same
    /// marks, so of the two the step is on the side with fewer open cells,
    /// and on the side above or to the left where both have as many.
    pub fn colour_count_steps(
        &mut self,
        state: &State,
        topo: &Topo,
        areas: Areas,
        all: bool,
        out: &mut Vec<Step>,
    ) -> Result<(), Contradiction> {
        self.check_board()?;
        let n = self.n;
        let mut candidates: Vec<Candidate> = Vec::new();
        let marks_of = |sides: &[(SideId, bool)], verdict: Verdict| -> Vec<Deduction> {
            let mut marks: Vec<Deduction> = sides
                .iter()
                .filter(|&&(side, _)| state.mark(side) == Mark::Unknown)
                .filter_map(|&(side, dark)| Some((side, verdict.of(dark)?)))
                .map(|(side, mark)| Deduction { side, mark })
                .collect();
            marks.sort_unstable_by_key(|deduction| deduction.side);
            marks
        };
        let live = |sides: &[(SideId, bool)]| -> Vec<SideId> {
            sides
                .iter()
                .map(|&(side, _)| side)
                .filter(|&side| state.mark(side) != Mark::Cross)
                .collect()
        };

        self.sum_up(state);
        let mut hits = Vec::new();
        self.rectangles(areas, |rectangle, cells, verdict| {
            hits.push((rectangle, cells, verdict));
        })?;
        for ([r1, c1, r2, c2], n_cells, verdict) in hits {
            let mut boundary = Vec::new();
            self.rectangle_boundary(r1, c1, r2, c2, |side, dark| boundary.push((side, dark)));
            let cells = (r1..=r2)
                .flat_map(|r| (c1..=c2).map(move |c| r * n + c))
                .filter(|&cell| self.colour[cell] != 0)
                .collect();
            let band = self.band(r1, c1, r2, c2).is_some();
            let mut focus = focus_of(cells, live(&boundary));
            focus.clues = self.band_clues([r1, c1, r2, c2], verdict);
            candidates.push(Candidate {
                order: (n_cells, 0, [r1, c1, r2, c2]),
                step: Step {
                    technique: Technique::ColourCount,
                    kind: Some(if band {
                        SubKind::Band
                    } else {
                        SubKind::Rectangle
                    }),
                    marks: marks_of(&boundary, verdict),
                    focus,
                    depth: None,
                },
            });
        }

        for lake in self.lakes_in(areas) {
            if lake.cells.is_empty() || lake.cells.len() == self.n_open {
                continue;
            }
            let verdict = infer(Self::lake_tally(state, lake), Some(2))?;
            if verdict.is_empty() {
                continue;
            }
            let mut focus = focus_of(lake.cells.clone(), live(&lake.outline));
            focus.clues = vec![lake.clue];
            candidates.push(Candidate {
                order: (lake.cells.len(), 1, [lake.clue, 0, 0, 0]),
                step: Step {
                    technique: Technique::ColourCount,
                    kind: Some(SubKind::Lake),
                    marks: marks_of(&lake.outline, verdict),
                    focus,
                    depth: None,
                },
            });
        }

        self.scan(state, topo)?;
        let mut cuts: Vec<Vec<u16>> = self
            .open_pairs(state)
            .into_iter()
            .map(|pair| pair.to_vec())
            .collect();
        if areas == Areas::All {
            self.triangles(state, |cut| {
                cuts.push(cut.to_vec());
                Ok(())
            })?;
        }
        for cut in cuts {
            let Some(stamp) = self.split(state, topo, &cut) else {
                debug_assert!(false, "a cut read off the dual does not split the graph");
                continue;
            };
            let verdict = infer(self.cut_tally(state, topo, &cut, stamp), None)?;
            if verdict.is_empty() {
                continue;
            }
            let boundary: Vec<(SideId, bool)> = cut
                .iter()
                .map(|&side| (usize::from(side), self.cut_side_is_dark(topo, side, stamp)))
                .collect();
            let mut key = [usize::MAX; 4];
            for (slot, &side) in key.iter_mut().zip(&cut) {
                *slot = usize::from(side);
            }
            candidates.push(Candidate {
                order: (self.near.len(), 2, key),
                step: Step {
                    technique: Technique::ColourCount,
                    kind: Some(SubKind::Cut),
                    marks: marks_of(&boundary, verdict),
                    focus: self.cut_focus(&cut),
                    depth: None,
                },
            });
        }

        candidates.sort_by_key(|candidate| candidate.order);
        if !all {
            candidates.truncate(1);
        }
        out.extend(candidates.into_iter().map(|candidate| candidate.step));
        Ok(())
    }
}

/// The focus of a region: its cells and its boundary sides that are not
/// `Cross`.
fn focus_of(cells: Vec<CellId>, sides: Vec<SideId>) -> Focus {
    Focus {
        cells: sorted(cells),
        sides: sorted(sides),
        ..Focus::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tally(d: i32, lines: (i32, i32), unknown: (i32, i32)) -> Tally {
        Tally {
            d,
            line_dark: lines.0,
            line_light: lines.1,
            unknown_dark: unknown.0,
            unknown_light: unknown.1,
        }
    }

    #[test]
    fn one_cell_is_the_cell_rule() {
        // A dark cell with three open sides: two of them are lines, which
        // says nothing about any one of them.
        assert_eq!(
            infer(tally(1, (0, 0), (3, 0)), None),
            Ok(Verdict::default())
        );
        // Two sides left: both.
        let both = infer(tally(1, (0, 0), (2, 0)), None).unwrap();
        assert_eq!(both.dark, Some(Mark::Line));
        // Two lines already: the third side is a cross.
        let full = infer(tally(1, (2, 0), (1, 0)), None).unwrap();
        assert_eq!(full.dark, Some(Mark::Cross));
        // One side left for two lines.
        assert_eq!(infer(tally(1, (0, 0), (1, 0)), None), Err(Contradiction));
        // A light cell mirrors it.
        let light = infer(tally(-1, (0, 0), (0, 2)), None).unwrap();
        assert_eq!(light.light, Some(Mark::Line));
    }

    #[test]
    fn balanced_regions_leave_by_both_colours() {
        // As many dark as light cells, one dark and two light ways out: the
        // loop has to use the dark one.
        let verdict = infer(tally(0, (0, 0), (1, 2)), None).unwrap();
        assert_eq!((verdict.dark, verdict.light), (Some(Mark::Line), None));
        // Only dark ways out: none of them can be used, and the region
        // cannot be left at all.
        assert_eq!(infer(tally(0, (0, 0), (3, 0)), None), Err(Contradiction));
        // One light line is known: the dark side follows, and the other
        // light side would be one too many.
        let verdict = infer(tally(0, (0, 1), (1, 1)), None).unwrap();
        assert_eq!(
            (verdict.dark, verdict.light),
            (Some(Mark::Line), Some(Mark::Cross))
        );
    }

    #[test]
    fn a_surplus_of_one_colour_fixes_both_ends() {
        // One dark cell more, crossed exactly twice (a lake): both crossings
        // are at dark cells.
        let verdict = infer(tally(1, (0, 0), (3, 2)), Some(2)).unwrap();
        assert_eq!((verdict.dark, verdict.light), (None, Some(Mark::Cross)));
        // Without the total a third dark and a light crossing are possible.
        assert_eq!(
            infer(tally(1, (0, 0), (3, 2)), None),
            Ok(Verdict::default())
        );
        // A surplus of two cannot be crossed only twice.
        assert_eq!(infer(tally(2, (0, 0), (4, 2)), Some(2)), Err(Contradiction));
        // An odd total is impossible.
        assert_eq!(infer(tally(0, (0, 0), (2, 2)), Some(3)), Err(Contradiction));
    }

    #[test]
    fn totals_fix_the_split() {
        // A balanced band crossed four times: two dark and two light.
        let verdict = infer(tally(0, (0, 0), (2, 3)), Some(4)).unwrap();
        assert_eq!((verdict.dark, verdict.light), (Some(Mark::Line), None));
        let verdict = infer(tally(0, (1, 1), (1, 1)), Some(2)).unwrap();
        assert_eq!(
            (verdict.dark, verdict.light),
            (Some(Mark::Cross), Some(Mark::Cross))
        );
    }

    #[test]
    fn packed_tallies_flip() {
        let packed = LINE_DARK + 2 * LINE_LIGHT + 3 * UNKNOWN_DARK + 4 * UNKNOWN_LIGHT;
        assert_eq!(
            flipped(packed),
            2 * LINE_DARK + LINE_LIGHT + 4 * UNKNOWN_DARK + 3 * UNKNOWN_LIGHT
        );
    }
}
