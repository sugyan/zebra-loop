//! The side-state of one puzzle: marks, tallies, paths, point labels and a trail.

use std::fmt;
use std::ops::Range;

use zebra_loop_core::{Board, CellId, Dir, Grid, Line, Mark, PointId, Puzzle, SideId, Solution};

use super::rules::Rules;

/// "No such neighbour" in the id tables.
pub(super) const NONE: u16 = u16::MAX;
/// The root of the class of frame points. Point 0 is a corner of the frame and
/// stays the root of that class for good, so a point is anchored exactly when
/// its root is `FRAME`, and its parity to the root is then its label.
const FRAME: usize = 0;

/// Bits of the per-item queue flags.
const IN_LABEL: u8 = 1;
const IN_MARK: u8 = 2;

/// The state admits no solution.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Contradiction;

impl fmt::Display for Contradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("the state admits no solution")
    }
}

impl std::error::Error for Contradiction {}

/// A position of the trail to return to; see [`State::checkpoint`] for how long
/// it is good for.
#[derive(Clone, Copy, Debug)]
pub struct Checkpoint {
    len: usize,
    watching: Rules,
    idle: bool,
}

/// The counter of one line count: exactly `count` of `sides` are `Line`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Counter<'a> {
    /// The grid line that has the count.
    pub line: Line,
    /// The sides on it, as [`Grid::line_sides`] lists them.
    pub sides: &'a [SideId],
    /// The line count: the required number of `Line` sides.
    pub count: usize,
    /// How many of `sides` are `Line`.
    pub lines: usize,
    /// How many of `sides` are `Unknown`.
    pub unknown: usize,
}

/// How a `Line` mark changed the path bookkeeping.
#[derive(Clone, Copy, Debug)]
enum Link {
    /// Two different paths were joined end to end.
    Joined,
    /// The two ends of the path through every open cell were joined.
    Full,
    /// The two ends of a shorter path were joined.
    Early,
    /// Some cell had, or got, more than two `Line` sides; the paths are untouched.
    Loose,
}

/// One undoable change.
#[derive(Clone, Copy, Debug)]
enum Undo {
    Cross(u16),
    Line(u16, Link),
    /// The class with this root was attached below another root.
    Union(u16),
}

/// Neighbourhood tables of an `n`×`n` board.
#[derive(Clone, Debug, Default)]
pub(super) struct Topo {
    n: usize,
    pub(super) side_cells: Vec<[u16; 2]>,
    pub(super) side_points: Vec<[u16; 2]>,
    /// Per cell, indexed like `Dir::ALL`; `NONE` on the outer frame.
    pub(super) cell_sides: Vec<[u16; 4]>,
    pub(super) cell_nbrs: Vec<[u16; 4]>,
    /// Per cell: the corners NW, NE, SE, SW.
    pub(super) cell_points: Vec<[u16; 4]>,
    pub(super) point_sides: Vec<[u16; 4]>,
    pub(super) point_cells: Vec<[u16; 4]>,
}

impl Topo {
    fn build(&mut self, grid: Grid) {
        // Every id is below 2 * 16 * 15 (sides) or 17 * 17 (points).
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
        self.cell_points.clear();
        for cell in 0..grid.n_cells() {
            self.cell_sides.push(grid.cell_sides(cell).map(opt));
            self.cell_nbrs
                .push(Dir::ALL.map(|d| opt(grid.neighbor(cell, d))));
            self.cell_points.push(grid.cell_points(cell).map(id));
        }
        self.point_sides.clear();
        self.point_cells.clear();
        for point in 0..grid.n_points() {
            self.point_sides.push(grid.point_sides(point).map(opt));
            self.point_cells.push(grid.point_cells(point).map(opt));
        }
    }
}

/// The items that have to be looked at again, per kind of rule.
///
/// *Label* entries are consumed by the label bookkeeping, *mark* entries by the
/// rules that derive side marks. An item is in a list exactly when its flag bit
/// is set.
#[derive(Clone, Debug, Default)]
pub(super) struct Queues {
    side_flags: Vec<u8>,
    cell_flags: Vec<u8>,
    counter_flags: Vec<bool>,
    pub(super) label_sides: Vec<u16>,
    pub(super) label_cells: Vec<u16>,
    pub(super) mark_cells: Vec<u16>,
    pub(super) mark_sides: Vec<u16>,
    pub(super) mark_counters: Vec<u16>,
}

impl Queues {
    fn reset(&mut self, n_sides: usize, n_cells: usize, n_counters: usize) {
        self.side_flags.clear();
        self.side_flags.resize(n_sides, 0);
        self.cell_flags.clear();
        self.cell_flags.resize(n_cells, 0);
        self.counter_flags.clear();
        self.counter_flags.resize(n_counters, false);
        self.label_sides.clear();
        self.label_cells.clear();
        self.mark_cells.clear();
        self.mark_sides.clear();
        self.mark_counters.clear();
    }

    fn is_idle(&self) -> bool {
        self.label_sides.is_empty()
            && self.label_cells.is_empty()
            && self.mark_cells.is_empty()
            && self.mark_sides.is_empty()
            && self.mark_counters.is_empty()
    }

    /// Empties the three mark lists.
    pub(super) fn clear_marks(&mut self) {
        for s in self.mark_sides.drain(..) {
            self.side_flags[usize::from(s)] &= !IN_MARK;
        }
        for c in self.mark_cells.drain(..) {
            self.cell_flags[usize::from(c)] &= !IN_MARK;
        }
        for k in self.mark_counters.drain(..) {
            self.counter_flags[usize::from(k)] = false;
        }
    }

    /// Empties every list.
    pub(super) fn clear(&mut self) {
        self.clear_marks();
        for s in self.label_sides.drain(..) {
            self.side_flags[usize::from(s)] &= !IN_LABEL;
        }
        for c in self.label_cells.drain(..) {
            self.cell_flags[usize::from(c)] &= !IN_LABEL;
        }
    }

    fn push_label_side(&mut self, s: usize) {
        if self.side_flags[s] & IN_LABEL == 0 {
            self.side_flags[s] |= IN_LABEL;
            self.label_sides.push(s as u16);
        }
    }

    fn push_mark_side(&mut self, s: usize) {
        if self.side_flags[s] & IN_MARK == 0 {
            self.side_flags[s] |= IN_MARK;
            self.mark_sides.push(s as u16);
        }
    }

    fn push_label_cell(&mut self, c: usize) {
        if self.cell_flags[c] & IN_LABEL == 0 {
            self.cell_flags[c] |= IN_LABEL;
            self.label_cells.push(c as u16);
        }
    }

    fn push_mark_cell(&mut self, c: usize) {
        if self.cell_flags[c] & IN_MARK == 0 {
            self.cell_flags[c] |= IN_MARK;
            self.mark_cells.push(c as u16);
        }
    }

    fn push_mark_counter(&mut self, k: usize) {
        if !self.counter_flags[k] {
            self.counter_flags[k] = true;
            self.mark_counters.push(k as u16);
        }
    }

    pub(super) fn pop_label_side(&mut self) -> Option<usize> {
        let s = usize::from(self.label_sides.pop()?);
        self.side_flags[s] &= !IN_LABEL;
        Some(s)
    }

    pub(super) fn pop_label_cell(&mut self) -> Option<usize> {
        let c = usize::from(self.label_cells.pop()?);
        self.cell_flags[c] &= !IN_LABEL;
        Some(c)
    }
}

/// Everything the engine knows about one puzzle at one moment.
///
/// The functions that take the id of a side, cell or point expect one of the
/// puzzle's board and may panic for any other.
///
/// - **Sides.** Every side is [`Mark::Unknown`], [`Mark::Line`] or
///   [`Mark::Cross`]. Sides that are decided by the board itself (the *givens*)
///   are set when the state is built and can never be undone: the sides of
///   black cells and the walls are `Cross`.
/// - **Cells.** Per cell the number of `Line` and of `Unknown` sides.
/// - **Paths.** The `Line` sides form paths. For every cell at the end of a
///   path (a cell without `Line` sides is a path of one cell) the other end and
///   the length in cells are known, so a side that would close a loop is
///   recognised in constant time. The paths are followed as long as no cell
///   has more than two `Line` sides.
/// - **Counters.** One per line count, with its tallies of `Line` and `Unknown`
///   sides.
/// - **Point labels.** Every grid point is inside or outside the loop. The
///   state keeps classes of points whose labels are known relative to each
///   other; the class of the frame points is *anchored* (its labels are known
///   outright, the frame being outside), every other class is *floating*.
///
/// Every change goes on a trail: [`State::checkpoint`] and [`State::rollback`]
/// undo any sequence of [`State::set`], [`State::relate`] and propagation.
///
/// The state also remembers which items changed since the last propagation, so
/// that [`propagate`](super::propagate()) only looks at those. This is invisible
/// apart from speed.
#[derive(Clone, Debug)]
pub struct State {
    puzzle: Puzzle,
    grid: Grid,
    pub(super) topo: Topo,
    pub(super) open: Vec<bool>,
    pub(super) n_open: u16,

    pub(super) marks: Vec<Mark>,
    n_unknown: u16,
    pub(super) cell_line: Vec<u8>,
    pub(super) cell_unknown: Vec<u8>,
    /// For a cell at the end of a path: the other end. A cell without `Line`
    /// sides is its own other end. Stale for cells inside a path.
    pub(super) other_end: Vec<u16>,
    /// For a cell at the end of a path: the number of cells of the path.
    pub(super) path_len: Vec<u16>,
    /// Number of cells with more than two `Line` sides. The path bookkeeping
    /// is exact while this is zero.
    pub(super) overfull: u16,
    /// Number of closed loops that miss an open cell.
    pub(super) early_loops: u16,

    /// Per counter: the grid line it belongs to, in the order of [`Grid::lines`].
    counter_grid_line: Vec<Line>,
    pub(super) counter_count: Vec<u8>,
    pub(super) counter_line: Vec<u8>,
    pub(super) counter_unknown: Vec<u8>,
    /// The sides of all counters, `n` for each; see [`State::counter_range`].
    pub(super) counter_sides: Vec<SideId>,
    /// Per side: the counter of its grid line, or `NONE`.
    side_counter: Vec<u16>,

    /// Union-find over the points, without path compression so that a union is
    /// undone by detaching the attached root again.
    parent: Vec<u16>,
    /// Whether the label of a point differs from the label of its parent.
    parity: Vec<bool>,
    size: Vec<u16>,
    /// The points of each class as a circular list.
    next: Vec<u16>,

    trail: Vec<Undo>,

    /// The rules the queues are kept for. Invariant: every application of one
    /// of these rules that the state enables, and every contradiction one of
    /// them would report, involves a queued item. The set counts as a whole:
    /// where `LABEL_CROSS` is in it, `LABEL_FULL` is served through the sides
    /// queued for `LABEL_CROSS`, not through cells of its own.
    pub(super) watching: Rules,
    pub(super) queues: Queues,
    /// The side marks derived in the current round, see `propagate`.
    pub(super) pending: Vec<u16>,
    pub(super) pending_mark: Vec<Mark>,
}

/// Whether `rules` apply `LABEL_FULL` without `LABEL_CROSS`. Only then does
/// `LABEL_FULL` derive anything of its own, and only then are cells queued
/// for it.
fn full_alone(rules: Rules) -> bool {
    rules.contains(Rules::LABEL_FULL) && !rules.contains(Rules::LABEL_CROSS)
}

impl State {
    /// The initial state of `puzzle`: the givens are set, nothing else is.
    pub fn new(puzzle: &Puzzle) -> State {
        let mut state = State {
            puzzle: puzzle.clone(),
            grid: puzzle.grid(),
            topo: Topo::default(),
            open: Vec::new(),
            n_open: 0,
            marks: Vec::new(),
            n_unknown: 0,
            cell_line: Vec::new(),
            cell_unknown: Vec::new(),
            other_end: Vec::new(),
            path_len: Vec::new(),
            overfull: 0,
            early_loops: 0,
            counter_grid_line: Vec::new(),
            counter_count: Vec::new(),
            counter_line: Vec::new(),
            counter_unknown: Vec::new(),
            counter_sides: Vec::new(),
            side_counter: Vec::new(),
            parent: Vec::new(),
            parity: Vec::new(),
            size: Vec::new(),
            next: Vec::new(),
            trail: Vec::new(),
            watching: Rules::NONE,
            queues: Queues::default(),
            pending: Vec::new(),
            pending_mark: Vec::new(),
        };
        state.init(puzzle);
        state
    }

    /// The state of `puzzle` with the marks of a player: those of `board` are set
    /// besides the givens and, like them, can never be undone.
    ///
    /// The marks may be wrong, and they may even contradict each other or the
    /// counts. The state accepts them, as [`State::set`] does; it is for
    /// [`propagate`](super::propagate()) to report a [`Contradiction`].
    ///
    /// # Panics
    /// If `board` is not a board of `puzzle`: its size or its givens differ.
    pub fn with_board(puzzle: &Puzzle, board: &Board) -> State {
        let mut state = State::new(puzzle);
        let n_sides = state.n_sides();
        let same_givens = || (0..n_sides).all(|s| board.is_given(s) != puzzle.side_is_open(s));
        assert!(
            board.grid() == state.grid && same_givens(),
            "the board belongs to another puzzle"
        );
        for side in 0..n_sides {
            let mark = board.get(side);
            if mark != Mark::Unknown && !board.is_given(side) {
                state.set_raw(side, mark);
            }
        }
        state.trail.clear();
        state
    }

    /// Makes `self` the initial state of `puzzle`, exactly as [`State::new`]
    /// would, but reusing the tables of the board and most allocations.
    /// Checkpoints taken before are void.
    pub fn reset(&mut self, puzzle: &Puzzle) {
        self.puzzle.clone_from(puzzle);
        self.init(puzzle);
    }

    fn init(&mut self, puzzle: &Puzzle) {
        let grid = puzzle.grid();
        let (n_cells, n_sides, n_points) = (grid.n_cells(), grid.n_sides(), grid.n_points());
        self.grid = grid;
        if self.topo.n != grid.n() {
            self.topo.build(grid);
        }
        self.open.clear();
        self.open
            .extend((0..n_cells).map(|cell| puzzle.is_open(cell)));
        self.n_open = puzzle.n_open() as u16;

        self.marks.clear();
        self.marks.resize(n_sides, Mark::Unknown);
        self.n_unknown = n_sides as u16;
        self.cell_line.clear();
        self.cell_line.resize(n_cells, 0);
        self.cell_unknown.clear();
        self.cell_unknown.extend(
            self.topo
                .cell_sides
                .iter()
                .map(|sides| sides.iter().filter(|&&s| s != NONE).count() as u8),
        );
        self.other_end.clear();
        self.other_end.extend(0..n_cells as u16);
        self.path_len.clear();
        self.path_len.resize(n_cells, 1);
        self.overfull = 0;
        self.early_loops = 0;

        self.init_counters(puzzle);

        self.parent.clear();
        self.parent.extend(0..n_points as u16);
        self.parity.clear();
        self.parity.resize(n_points, false);
        self.size.clear();
        self.size.resize(n_points, 1);
        self.next.clear();
        self.next.extend(0..n_points as u16);
        let mut last = FRAME;
        for point in FRAME + 1..n_points {
            if grid.is_border_point(point) {
                self.parent[point] = FRAME as u16;
                self.size[FRAME] += 1;
                self.next[last] = point as u16;
                last = point;
            }
        }
        self.next[last] = FRAME as u16;

        self.trail.clear();
        self.watching = Rules::NONE;
        self.queues
            .reset(n_sides, n_cells, self.counter_count.len());
        self.pending.clear();
        self.pending_mark.clear();
        self.pending_mark.resize(n_sides, Mark::Unknown);

        // The givens. Nothing is watching yet, so no queue entries arise, and
        // the trail is emptied afterwards: givens cannot be undone.
        for side in 0..n_sides {
            if !puzzle.side_is_open(side) {
                self.set_raw(side, Mark::Cross);
            }
        }
        self.trail.clear();
    }

    /// Builds the counters and their per-side index.
    fn init_counters(&mut self, puzzle: &Puzzle) {
        let grid = puzzle.grid();
        self.counter_grid_line.clear();
        self.counter_count.clear();
        self.counter_sides.clear();
        self.side_counter.clear();
        self.side_counter.resize(grid.n_sides(), NONE);
        for (k, (line, count)) in puzzle.counts().enumerate() {
            self.counter_grid_line.push(line);
            self.counter_count.push(count);
            for side in grid.line_sides(line) {
                self.counter_sides.push(side);
                self.side_counter[side] = k as u16;
            }
        }
        let n_counters = self.counter_count.len();
        self.counter_line.clear();
        self.counter_line.resize(n_counters, 0);
        self.counter_unknown.clear();
        self.counter_unknown.resize(n_counters, grid.n() as u8);
    }

    /// Where the sides of counter `k` are in `counter_sides`: every grid line
    /// has `n` of them.
    pub(super) fn counter_range(&self, k: usize) -> Range<usize> {
        let n = self.grid.n();
        k * n..(k + 1) * n
    }

    // ----- board -----

    /// The puzzle the state was built from.
    pub fn puzzle(&self) -> &Puzzle {
        &self.puzzle
    }

    /// The ids of the board.
    pub fn grid(&self) -> Grid {
        self.grid
    }

    /// Number of open cells.
    pub fn n_open(&self) -> usize {
        usize::from(self.n_open)
    }

    // ----- sides -----

    /// The mark of `side`.
    pub fn mark(&self, side: SideId) -> Mark {
        self.marks[side]
    }

    /// Marks an `Unknown` side as `Line` or `Cross`. The state accepts any such
    /// mark; whether it is consistent is for
    /// [`propagate`](super::propagate()) to find out.
    ///
    /// # Panics
    /// If the side is not `Unknown`, or `mark` is `Unknown`.
    pub fn set(&mut self, side: SideId, mark: Mark) {
        assert!(
            self.marks[side] == Mark::Unknown,
            "side {side} is already decided"
        );
        assert!(mark != Mark::Unknown, "a side cannot be set to Unknown");
        self.set_raw(side, mark);
    }

    /// Number of `Unknown` sides.
    pub fn n_unknown(&self) -> usize {
        usize::from(self.n_unknown)
    }

    /// The `Unknown` sides in ascending order.
    pub fn unknown_sides(&self) -> impl Iterator<Item = SideId> + '_ {
        self.marks
            .iter()
            .enumerate()
            .filter(|&(_, &mark)| mark == Mark::Unknown)
            .map(|(side, _)| side)
    }

    /// True if no side is `Unknown`.
    pub fn is_decided(&self) -> bool {
        self.n_unknown == 0
    }

    /// The loop a fully decided state describes, if it is a solution of the
    /// puzzle: one closed loop through every open cell ([`Solution::new`]) that
    /// meets every count ([`Solution::satisfies`]). `None` if a side is still
    /// `Unknown` or the marks are not a solution.
    pub fn to_solution(&self) -> Option<Solution> {
        if !self.is_decided() {
            return None;
        }
        let black = self.open.iter().map(|&open| !open).collect();
        let lines = self.marks.iter().map(|&m| m == Mark::Line).collect();
        let solution = Solution::new(self.grid.n(), black, lines).ok()?;
        solution.satisfies(&self.puzzle).then_some(solution)
    }

    // ----- cells and paths -----

    /// Number of `Line` sides of a cell.
    pub fn cell_lines(&self, cell: CellId) -> usize {
        usize::from(self.cell_line[cell])
    }

    /// Number of `Unknown` sides of a cell.
    pub fn cell_unknown(&self, cell: CellId) -> usize {
        usize::from(self.cell_unknown[cell])
    }

    /// For an open cell at the end of a path: the cell at the other end and the
    /// number of cells of the path. A cell without `Line` sides is a path of
    /// one cell, `Some((cell, 1))`.
    ///
    /// `None` for black cells and for cells with two `Line` sides. Also
    /// `None` for every cell while some cell has more than two `Line` sides:
    /// such a state admits no solution and its paths are not followed.
    pub fn path_end(&self, cell: CellId) -> Option<(CellId, usize)> {
        (self.overfull == 0 && self.open[cell] && self.cell_line[cell] < 2).then(|| {
            (
                usize::from(self.other_end[cell]),
                usize::from(self.path_len[cell]),
            )
        })
    }

    /// True if the `Line` sides close a loop that misses an open cell. False
    /// while some cell has more than two `Line` sides: the paths are not followed
    /// then.
    pub(crate) fn has_early_loop(&self) -> bool {
        self.overfull == 0 && self.early_loops > 0
    }

    // ----- counters -----

    /// Number of counters, one per line count.
    pub fn n_counters(&self) -> usize {
        self.counter_count.len()
    }

    /// The `index`-th counter. Counters are in the order of [`Puzzle::counts`].
    pub fn counter(&self, index: usize) -> Counter<'_> {
        Counter {
            line: self.counter_grid_line[index],
            sides: &self.counter_sides[self.counter_range(index)],
            count: usize::from(self.counter_count[index]),
            lines: usize::from(self.counter_line[index]),
            unknown: usize::from(self.counter_unknown[index]),
        }
    }

    /// Every counter, in index order.
    pub fn counters(&self) -> impl Iterator<Item = Counter<'_>> {
        (0..self.n_counters()).map(|index| self.counter(index))
    }

    // ----- point labels -----

    /// `Some(true)` if the point is known to be inside the loop, `Some(false)`
    /// if it is known to be outside, `None` if its class is floating.
    pub fn label(&self, point: PointId) -> Option<bool> {
        let (root, parity) = self.find(point);
        (root == FRAME).then_some(parity)
    }

    /// Whether the two points are known to **differ**, that is, to lie on different
    /// sides of the loop:
    ///
    /// - `Some(true)`: one is inside the loop and the other outside. If they are the
    ///   end points of a side, the loop crosses it.
    /// - `Some(false)`: both are inside or both outside. The loop does not cross a
    ///   side between them.
    /// - `None`: neither is known; the points are in different classes.
    ///
    /// The value is what [`State::relate`] takes as `differ`.
    pub fn relation(&self, p: PointId, q: PointId) -> Option<bool> {
        let (root_p, parity_p) = self.find(p);
        let (root_q, parity_q) = self.find(q);
        (root_p == root_q).then_some(parity_p != parity_q)
    }

    /// Records that `p` and `q` have different (`differ`) or equal labels.
    /// Returns whether this was new information; a relation that contradicts
    /// what is known is refused and leaves the state unchanged.
    ///
    /// To state a label outright, relate the point to any frame point (for
    /// example point 0), which is outside.
    pub fn relate(&mut self, p: PointId, q: PointId, differ: bool) -> Result<bool, Contradiction> {
        let (root_p, parity_p) = self.find(p);
        let (root_q, parity_q) = self.find(q);
        if root_p == root_q {
            return if (parity_p != parity_q) == differ {
                Ok(false)
            } else {
                Err(Contradiction)
            };
        }
        // The frame root is never attached. Otherwise the smaller class goes
        // below the larger one, which keeps the trees shallow.
        let keep_p = if root_p == FRAME {
            true
        } else if root_q == FRAME {
            false
        } else {
            (self.size[root_p], root_q) > (self.size[root_q], root_p)
        };
        let (keep, child) = if keep_p {
            (root_p, root_q)
        } else {
            (root_q, root_p)
        };
        self.queue_class(child);
        self.parent[child] = keep as u16;
        self.parity[child] = parity_p ^ parity_q ^ differ;
        self.size[keep] += self.size[child];
        self.next.swap(keep, child);
        self.trail.push(Undo::Union(child as u16));
        Ok(true)
    }

    // ----- trail -----

    /// The current position of the trail, for [`State::rollback`].
    ///
    /// The checkpoint can be used any number of times, until the state is rolled
    /// back to an earlier one or reset. From then on it is void, also when the
    /// trail has grown again: the changes it stood for are gone.
    pub fn checkpoint(&self) -> Checkpoint {
        Checkpoint {
            len: self.trail.len(),
            watching: self.watching,
            idle: self.queues.is_idle(),
        }
    }

    /// Undoes everything that happened since `checkpoint` was taken, restoring
    /// every observable property of the state.
    ///
    /// The checkpoint must be one of this state that is not void; see
    /// [`State::checkpoint`]. A void one is noticed only while the trail is shorter
    /// than it was at the checkpoint. Once the trail is as long again, the rollback
    /// goes through and leaves some of the later changes in place. The state then
    /// matches no earlier moment, and [`propagate`](super::propagate()) can take it
    /// for a fixpoint that it is not.
    ///
    /// # Panics
    /// If the trail is shorter than it was at the checkpoint.
    pub fn rollback(&mut self, checkpoint: Checkpoint) {
        assert!(
            checkpoint.len <= self.trail.len(),
            "stale checkpoint: the state has been rolled back past it"
        );
        while self.trail.len() > checkpoint.len {
            let entry = self.trail.pop().expect("the trail is longer than the mark");
            self.undo(entry);
        }
        self.queues.clear();
        // The queues were empty at the checkpoint, so the state is again the
        // fixpoint it was then. Otherwise their content is lost and the next
        // propagation starts from scratch.
        self.watching = if checkpoint.idle {
            checkpoint.watching
        } else {
            Rules::NONE
        };
    }

    pub(super) fn trail_len(&self) -> usize {
        self.trail.len()
    }

    // ----- internals -----

    pub(super) fn n_sides(&self) -> usize {
        self.marks.len()
    }

    /// Sets an `Unknown` side and queues what has to be looked at again.
    pub(super) fn set_raw(&mut self, s: usize, mark: Mark) {
        debug_assert!(self.marks[s] == Mark::Unknown && mark != Mark::Unknown);
        let [u, v] = self.topo.side_cells[s];
        let (u, v) = (usize::from(u), usize::from(v));
        let line = mark == Mark::Line;
        let watching = self.watching;
        self.marks[s] = mark;
        self.n_unknown -= 1;
        self.cell_unknown[u] -= 1;
        self.cell_unknown[v] -= 1;
        let counter = self.side_counter[s];
        if counter != NONE {
            let k = usize::from(counter);
            self.counter_unknown[k] -= 1;
            self.counter_line[k] += u8::from(line);
            if watching.contains(Rules::EXACT) {
                self.queues.push_mark_counter(k);
            }
        }
        if line {
            let link = self.link(u, v);
            self.trail.push(Undo::Line(s as u16, link));
        } else {
            self.trail.push(Undo::Cross(s as u16));
        }
        if watching.intersects(Rules::WATCH_LABEL_SIDES) {
            self.queues.push_label_side(s);
        }
        // LABEL_CROSS relates the end points of every Cross side by itself, so
        // next to it LABEL_FULL needs no cells; `watch` knows about this.
        if full_alone(watching) {
            self.queues.push_label_cell(u);
            self.queues.push_label_cell(v);
        }
        if watching.intersects(Rules::WATCH_MARK_CELLS) {
            self.queues.push_mark_cell(u);
            self.queues.push_mark_cell(v);
        }
    }

    /// Updates the cell tallies and the paths for a new `Line` between `u` and `v`.
    fn link(&mut self, u: usize, v: usize) -> Link {
        let (lu, lv) = (self.cell_line[u], self.cell_line[v]);
        // Once a cell is overfull the paths are left alone until the trail is
        // back below that point. So every `Line` that is present while
        // `overfull` is zero has been linked, and the paths are exact then.
        let loose = self.overfull > 0 || lu >= 2 || lv >= 2;
        self.cell_line[u] = lu + 1;
        self.cell_line[v] = lv + 1;
        self.overfull += u16::from(lu == 2) + u16::from(lv == 2);
        let watch_ends = self.watching.intersects(Rules::LOOP | Rules::JUNCTION);
        let watch_nbrs = self.watching.contains(Rules::JUNCTION);
        let link = if loose {
            Link::Loose
        } else if usize::from(self.other_end[u]) == v {
            if self.path_len[u] == self.n_open {
                Link::Full
            } else {
                self.early_loops += 1;
                Link::Early
            }
        } else {
            // `a .. u` and `v .. b` become one path `a .. b`. The entries of `u`
            // and `v` stay as they are unless the cell is its own end; undoing
            // the link relies on that.
            let (a, b) = (
                usize::from(self.other_end[u]),
                usize::from(self.other_end[v]),
            );
            let len = self.path_len[u] + self.path_len[v];
            self.other_end[a] = b as u16;
            self.other_end[b] = a as u16;
            self.path_len[a] = len;
            self.path_len[b] = len;
            if watch_ends {
                self.queues.push_mark_cell(a);
                self.queues.push_mark_cell(b);
            }
            if watch_nbrs {
                self.push_mark_nbrs(a);
                self.push_mark_nbrs(b);
            }
            Link::Joined
        };
        if watch_nbrs {
            self.push_mark_nbrs(u);
            self.push_mark_nbrs(v);
        }
        link
    }

    fn push_mark_nbrs(&mut self, cell: usize) {
        for nbr in self.topo.cell_nbrs[cell] {
            if nbr != NONE && self.open[usize::from(nbr)] {
                self.queues.push_mark_cell(usize::from(nbr));
            }
        }
    }

    fn undo(&mut self, entry: Undo) {
        match entry {
            Undo::Cross(s) => self.unmark(usize::from(s), None),
            Undo::Line(s, link) => self.unmark(usize::from(s), Some(link)),
            Undo::Union(child) => {
                let child = usize::from(child);
                let keep = usize::from(self.parent[child]);
                // Swapping the same two successors again splits the circular
                // list back into the two classes.
                self.next.swap(keep, child);
                self.size[keep] -= self.size[child];
                self.parent[child] = child as u16;
                self.parity[child] = false;
            }
        }
    }

    /// Turns a decided side back to `Unknown`; `link` is `Some` for a `Line`.
    fn unmark(&mut self, s: usize, link: Option<Link>) {
        let [u, v] = self.topo.side_cells[s];
        let (u, v) = (usize::from(u), usize::from(v));
        self.marks[s] = Mark::Unknown;
        self.n_unknown += 1;
        self.cell_unknown[u] += 1;
        self.cell_unknown[v] += 1;
        let counter = self.side_counter[s];
        if counter != NONE {
            let k = usize::from(counter);
            self.counter_unknown[k] += 1;
            self.counter_line[k] -= u8::from(link.is_some());
        }
        let Some(link) = link else { return };
        self.overfull -= u16::from(self.cell_line[u] == 3) + u16::from(self.cell_line[v] == 3);
        self.cell_line[u] -= 1;
        self.cell_line[v] -= 1;
        match link {
            Link::Joined => {
                for x in [u, v] {
                    // A cell without `Line` sides was its own end; otherwise its
                    // entries still describe the path it was the end of.
                    if self.cell_line[x] == 0 {
                        self.other_end[x] = x as u16;
                        self.path_len[x] = 1;
                    } else {
                        let end = usize::from(self.other_end[x]);
                        self.other_end[end] = x as u16;
                        self.path_len[end] = self.path_len[x];
                    }
                }
            }
            Link::Early => self.early_loops -= 1,
            Link::Full | Link::Loose => {}
        }
    }

    /// The root of the class of `point` and the parity of `point` to that root.
    fn find(&self, mut point: usize) -> (usize, bool) {
        let mut parity = false;
        loop {
            let up = usize::from(self.parent[point]);
            if up == point {
                return (point, parity);
            }
            parity ^= self.parity[point];
            point = up;
        }
    }

    /// Queues what depends on the labels of the class with root `root`, which
    /// is about to be attached to another class: every new relation, and every
    /// newly known label, involves one of its points.
    fn queue_class(&mut self, root: usize) {
        let mark_sides = self.watching.contains(Rules::BANK);
        let label_cells = self.watching.contains(Rules::LABEL_DIAG);
        if !mark_sides && !label_cells {
            return;
        }
        let mut point = root;
        loop {
            if mark_sides {
                for side in self.topo.point_sides[point] {
                    if side != NONE {
                        self.queues.push_mark_side(usize::from(side));
                    }
                }
            }
            if label_cells {
                for cell in self.topo.point_cells[point] {
                    if cell != NONE && self.open[usize::from(cell)] {
                        self.queues.push_label_cell(usize::from(cell));
                    }
                }
            }
            point = usize::from(self.next[point]);
            if point == root {
                break;
            }
        }
    }

    /// Makes the queues valid for `rules`. Queues that were kept for a set
    /// containing `rules` are valid as they are, with one exception: they hold
    /// no cells for `LABEL_FULL` if they were kept for `LABEL_CROSS` as well,
    /// which `rules` may lack. In every other case the queues are rebuilt from
    /// everything the rules could act on.
    pub(super) fn watch(&mut self, rules: Rules) {
        let valid =
            self.watching.contains(rules) && (!full_alone(rules) || full_alone(self.watching));
        if !valid {
            self.queues.clear();
            let label_sides = rules.intersects(Rules::WATCH_LABEL_SIDES);
            let mark_sides = rules.contains(Rules::BANK);
            if label_sides || mark_sides {
                for side in 0..self.n_sides() {
                    if label_sides {
                        self.queues.push_label_side(side);
                    }
                    if mark_sides {
                        self.queues.push_mark_side(side);
                    }
                }
            }
            let label_cells = rules.intersects(Rules::LABEL_FULL | Rules::LABEL_DIAG);
            let mark_cells = rules.intersects(Rules::WATCH_MARK_CELLS);
            if label_cells || mark_cells {
                for cell in 0..self.open.len() {
                    if self.open[cell] {
                        if label_cells {
                            self.queues.push_label_cell(cell);
                        }
                        if mark_cells {
                            self.queues.push_mark_cell(cell);
                        }
                    }
                }
            }
            if rules.contains(Rules::EXACT) {
                for k in 0..self.counter_count.len() {
                    self.queues.push_mark_counter(k);
                }
            }
        }
        self.watching = rules;
    }

    /// Forgets the queues after a contradiction; the next propagation starts
    /// from scratch unless the state is rolled back first.
    pub(super) fn unwatch(&mut self) {
        self.queues.clear();
        self.watching = Rules::NONE;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use zebra_loop_core::Rng64;

    fn open(n: usize) -> Puzzle {
        puzzle(n, &[], &[], &[])
    }

    fn puzzle(n: usize, black: &[CellId], walls: &[SideId], counts: &[(Line, u8)]) -> Puzzle {
        let mut lines = vec![None; 2 * (n - 1)];
        for &(line, count) in counts {
            lines[Grid::new(n).line_position(line)] = Some(count);
        }
        let (vertical, horizontal) = lines.split_at(n - 1);
        Puzzle::from_ids(n, black, walls, vertical, horizontal).unwrap()
    }

    fn vertical(index: usize) -> Line {
        let vertical = true;
        Line { vertical, index }
    }

    fn horizontal(index: usize) -> Line {
        let vertical = false;
        Line { vertical, index }
    }

    /// Random black cells, walls and counts; most such puzzles have no loop.
    fn random_puzzle(n: usize, rng: &mut Rng64) -> Puzzle {
        let grid = Grid::new(n);
        let black = (0..grid.n_cells()).map(|_| rng.chance(1, 8)).collect();
        let walls = (0..grid.n_sides()).map(|_| rng.chance(1, 8)).collect();
        let counts = (0..grid.n_lines())
            .map(|_| {
                let count = 2 * rng.below(n as u64 / 2 + 1) as u8;
                rng.chance(1, 2).then_some(count)
            })
            .collect();
        Puzzle::new(n, black, walls, counts).unwrap()
    }

    #[test]
    fn fresh_state_counts() {
        let state = State::new(&open(4));
        assert_eq!(state.n_unknown(), 24);
        assert_eq!(state.n_open(), 16);
        assert!(!state.is_decided());
        assert_eq!(state.cell_unknown(0), 2);
        assert_eq!(state.cell_unknown(1), 3);
        assert_eq!(state.cell_unknown(5), 4);
        assert_eq!(state.cell_lines(5), 0);
        assert_eq!(state.path_end(5), Some((5, 1)));
        assert_eq!(state.unknown_sides().count(), 24);
        assert_eq!(state.n_counters(), 0);
    }

    #[test]
    fn givens_are_set_and_permanent() {
        let g = Grid::new(4);
        // One wall between open cells, and one beside the black cell.
        let walls = [g.v_side(0, 0), g.v_side(3, 2)];
        let puzzle = puzzle(4, &[g.cell(3, 3)], &walls, &[(vertical(1), 2)]);
        let mut state = State::new(&puzzle);
        let given = [g.v_side(0, 0), g.v_side(3, 2), g.h_side(2, 3)];
        for side in 0..g.n_sides() {
            let mark = if given.contains(&side) {
                Mark::Cross
            } else {
                Mark::Unknown
            };
            assert_eq!(state.mark(side), mark, "side {side}");
        }
        assert_eq!((state.n_unknown(), state.n_open()), (24 - 3, 15));
        assert_eq!(state.path_end(g.cell(3, 3)), None);
        // The wall counts as a decided side of its grid line.
        let counter = state.counter(0);
        assert_eq!((counter.lines, counter.unknown), (0, 3));
        // Rolling back to the very first checkpoint keeps the givens.
        let start = state.checkpoint();
        state.set(g.v_side(1, 1), Mark::Line);
        state.rollback(start);
        assert_eq!(state.mark(g.v_side(0, 0)), Mark::Cross);
        assert_eq!(state.n_unknown(), 21);
    }

    #[test]
    fn the_marks_of_a_board_are_set_and_permanent() {
        let g = Grid::new(4);
        let puzzle = puzzle(4, &[g.cell(3, 3)], &[g.v_side(0, 0)], &[(vertical(2), 4)]);
        let mut board = Board::new(&puzzle);
        assert_eq!(
            format!("{:?}", State::with_board(&puzzle, &board)),
            format!("{:?}", State::new(&puzzle)),
            "a board without marks adds nothing"
        );
        board.set(g.v_side(1, 1), Mark::Line).unwrap();
        board.set(g.h_side(0, 1), Mark::Line).unwrap();
        board.set(g.v_side(2, 1), Mark::Cross).unwrap();
        let mut state = State::with_board(&puzzle, &board);
        for side in 0..g.n_sides() {
            assert_eq!(state.mark(side), board.get(side), "side {side}");
        }
        assert_eq!(
            state.path_end(g.cell(0, 1)),
            Some((g.cell(1, 2), 3)),
            "the lines of the board form paths"
        );
        let counter = state.counter(0);
        assert_eq!((counter.lines, counter.unknown), (1, 2));
        assert_consistent(&state);
        let start = state.checkpoint();
        state.set(g.v_side(0, 1), Mark::Line);
        state.rollback(start);
        assert!((0..g.n_sides()).all(|side| state.mark(side) == board.get(side)));
    }

    #[test]
    #[should_panic(expected = "another puzzle")]
    fn a_board_of_another_puzzle_panics() {
        let board = Board::new(&puzzle(4, &[], &[3], &[]));
        let _ = State::with_board(&open(4), &board);
    }

    #[test]
    #[should_panic(expected = "another puzzle")]
    fn a_board_of_another_size_panics() {
        let _ = State::with_board(&open(4), &Board::new(&open(5)));
    }

    #[test]
    fn paths_join_and_split() {
        let g = Grid::new(4);
        let mut state = State::new(&open(4));
        let start = state.checkpoint();
        // Top row, left to right, in a scrambled order.
        state.set(g.v_side(0, 0), Mark::Line);
        state.set(g.v_side(0, 2), Mark::Line);
        assert_eq!(state.path_end(0), Some((1, 2)));
        assert_eq!(state.path_end(3), Some((2, 2)));
        let middle = state.checkpoint();
        state.set(g.v_side(0, 1), Mark::Line);
        assert_eq!(state.path_end(0), Some((3, 4)));
        assert_eq!(state.path_end(3), Some((0, 4)));
        assert_eq!(state.path_end(1), None);
        assert_eq!(state.cell_lines(1), 2);
        state.rollback(middle);
        assert_eq!(state.path_end(0), Some((1, 2)));
        assert_eq!(state.path_end(1), Some((0, 2)));
        assert_eq!(state.path_end(2), Some((3, 2)));
        assert_eq!(state.path_end(3), Some((2, 2)));
        state.rollback(start);
        for cell in 0..16 {
            assert_eq!(state.path_end(cell), Some((cell, 1)));
        }
    }

    #[test]
    fn early_and_full_loops_are_told_apart() {
        // The four sides of the 2x2 board are the full loop.
        let mut state = State::new(&open(2));
        for side in 0..4 {
            state.set(side, Mark::Line);
        }
        assert_eq!(state.early_loops, 0);
        assert!(state.to_solution().is_some());

        // The same ring in a corner of the 4x4 board misses twelve cells.
        let g = Grid::new(4);
        let mut state = State::new(&open(4));
        let start = state.checkpoint();
        for side in [
            g.v_side(0, 0),
            g.v_side(1, 0),
            g.h_side(0, 0),
            g.h_side(0, 1),
        ] {
            state.set(side, Mark::Line);
        }
        assert_eq!(state.early_loops, 1);
        assert_eq!(state.to_solution(), None);
        state.rollback(start);
        assert_eq!(state.early_loops, 0);
    }

    /// The other end and the length of the path that starts at `start`, found
    /// by walking along the `Line` sides.
    fn walk(state: &State, start: CellId) -> (CellId, usize) {
        let (mut prev, mut cur, mut len) = (usize::MAX, start, 1);
        loop {
            let next = (0..4).find_map(|i| {
                let side = state.topo.cell_sides[cur][i];
                let nbr = usize::from(state.topo.cell_nbrs[cur][i]);
                let line = side != NONE && state.marks[usize::from(side)] == Mark::Line;
                (line && nbr != prev).then_some(nbr)
            });
            let Some(next) = next else {
                return (cur, len);
            };
            (prev, cur, len) = (cur, next, len + 1);
        }
    }

    /// Asserts that the tallies and paths match a recount from the marks.
    fn assert_consistent(state: &State) {
        let grid = state.grid();
        let count =
            |sides: &[SideId], mark: Mark| sides.iter().filter(|&&s| state.mark(s) == mark).count();
        for cell in 0..grid.n_cells() {
            let sides: Vec<SideId> = grid.cell_sides(cell).into_iter().flatten().collect();
            assert_eq!(state.cell_lines(cell), count(&sides, Mark::Line));
            assert_eq!(state.cell_unknown(cell), count(&sides, Mark::Unknown));
        }
        for counter in state.counters() {
            assert_eq!(counter.lines, count(counter.sides, Mark::Line));
            assert_eq!(counter.unknown, count(counter.sides, Mark::Unknown));
        }
        assert_eq!(state.n_unknown(), state.unknown_sides().count());
        let overfull = (0..grid.n_cells())
            .filter(|&cell| state.cell_lines(cell) > 2)
            .count();
        assert_eq!(usize::from(state.overfull), overfull);
        for cell in 0..grid.n_cells() {
            let is_end = overfull == 0 && state.open[cell] && state.cell_lines(cell) < 2;
            let end = state.path_end(cell);
            assert_eq!(end, is_end.then(|| walk(state, cell)), "path of {cell}");
        }
    }

    #[test]
    fn random_marks_and_rollbacks_restore_the_state_exactly() {
        let mut rng = Rng64::new(11);
        for round in 0..300 {
            let n = 3 + rng.index(3);
            let grid = Grid::new(n);
            let puzzle = random_puzzle(n, &mut rng);
            let mut state = State::new(&puzzle);
            let mut saved: Vec<(Checkpoint, String)> = Vec::new();
            for _ in 0..150 {
                match rng.below(8) {
                    0 | 1 => saved.push((state.checkpoint(), format!("{state:?}"))),
                    2 => {
                        if let Some((checkpoint, before)) = saved.pop() {
                            state.rollback(checkpoint);
                            assert_eq!(format!("{state:?}"), before, "round {round}");
                        }
                    }
                    3 => {
                        let (p, q) = (rng.index(grid.n_points()), rng.index(grid.n_points()));
                        let _ = state.relate(p, q, rng.chance(1, 2));
                    }
                    _ => {
                        // Mostly lines, so that cells overfill and loops close.
                        let unknown: Vec<SideId> = state.unknown_sides().collect();
                        if !unknown.is_empty() {
                            let side = unknown[rng.index(unknown.len())];
                            let line = rng.chance(2, 3);
                            state.set(side, if line { Mark::Line } else { Mark::Cross });
                        }
                    }
                }
                assert_consistent(&state);
            }
        }
    }

    #[test]
    fn overfull_cells_leave_the_paths_alone() {
        let g = Grid::new(3);
        let centre = g.cell(1, 1);
        let mut state = State::new(&open(3));
        state.set(g.cell_side(centre, Dir::N).unwrap(), Mark::Line);
        state.set(g.cell_side(centre, Dir::S).unwrap(), Mark::Line);
        let two = state.checkpoint();
        assert_eq!(state.path_end(g.cell(0, 1)), Some((g.cell(2, 1), 3)));
        state.set(g.cell_side(centre, Dir::E).unwrap(), Mark::Line);
        assert_eq!(state.overfull, 1);
        assert_eq!(state.cell_lines(centre), 3);
        // No path is reported while a cell is overfull ...
        assert_eq!(state.path_end(g.cell(0, 1)), None);
        assert_eq!(state.path_end(g.cell(2, 2)), None);
        state.set(g.cell_side(centre, Dir::W).unwrap(), Mark::Line);
        assert_eq!(state.overfull, 1);
        // ... and lines elsewhere do not touch the bookkeeping either.
        state.set(g.v_side(0, 0), Mark::Line);
        assert_eq!(usize::from(state.other_end[g.cell(0, 0)]), g.cell(0, 0));
        assert_eq!(state.path_len[g.cell(0, 0)], 1);
        state.rollback(two);
        assert_eq!(state.overfull, 0);
        assert_eq!(state.path_end(g.cell(0, 1)), Some((g.cell(2, 1), 3)));
        assert_eq!(state.path_end(g.cell(1, 2)), Some((g.cell(1, 2), 1)));
    }

    #[test]
    fn counters_are_those_of_the_puzzle() {
        let mut rng = Rng64::new(21);
        for n in [2, 3, 5, 8, 16] {
            for _ in 0..50 {
                let puzzle = random_puzzle(n, &mut rng);
                let state = State::new(&puzzle);
                assert_eq!(state.n_counters(), puzzle.counts().count());
                for (counter, (line, count)) in state.counters().zip(puzzle.counts()) {
                    assert_eq!(counter.line, line);
                    assert_eq!(counter.count, usize::from(count), "{line}");
                    let sides: Vec<SideId> = puzzle.grid().line_sides(line).collect();
                    assert_eq!(counter.sides, sides, "{line}");
                }
                assert_consistent(&state);
            }
        }
    }

    #[test]
    fn counters_follow_the_marks() {
        let g = Grid::new(4);
        let counts = [(vertical(2), 2), (horizontal(1), 0), (horizontal(3), 4)];
        let mut state = State::new(&puzzle(4, &[], &[], &counts));
        assert_eq!(state.n_counters(), 3);
        let tallies = |state: &State| -> Vec<(usize, usize)> {
            state.counters().map(|c| (c.lines, c.unknown)).collect()
        };
        assert_eq!(tallies(&state), [(0, 4), (0, 4), (0, 4)]);
        let start = state.checkpoint();
        state.set(g.v_side(0, 1), Mark::Line);
        state.set(g.v_side(3, 1), Mark::Cross);
        state.set(g.h_side(0, 2), Mark::Cross);
        state.set(g.h_side(2, 0), Mark::Line);
        // Two grid lines without a count.
        state.set(g.v_side(0, 0), Mark::Line);
        state.set(g.h_side(1, 0), Mark::Cross);
        assert_eq!(tallies(&state), [(1, 2), (0, 3), (1, 3)]);
        state.rollback(start);
        assert_eq!(tallies(&state), [(0, 4), (0, 4), (0, 4)]);
    }

    #[test]
    fn frame_points_are_outside() {
        let g = Grid::new(4);
        let state = State::new(&open(4));
        for point in 0..g.n_points() {
            let expect = g.is_border_point(point).then_some(false);
            assert_eq!(state.label(point), expect, "point {point}");
        }
        assert_eq!(
            state.relation(g.point(0, 3), g.point(4, 1)),
            Some(false),
            "frame points are in one class"
        );
        assert_eq!(state.relation(g.point(1, 1), g.point(2, 2)), None);
        assert_eq!(state.relation(g.point(1, 1), g.point(1, 1)), Some(false));
    }

    #[test]
    fn labels_relate_anchor_and_roll_back() {
        let g = Grid::new(5);
        let (a, b, c, d) = (g.point(1, 1), g.point(1, 2), g.point(2, 2), g.point(3, 3));
        let mut state = State::new(&open(5));
        let start = state.checkpoint();
        assert_eq!(state.relate(a, b, true), Ok(true));
        assert_eq!(state.relate(b, c, true), Ok(true));
        assert_eq!(state.relate(a, b, true), Ok(false));
        assert_eq!(state.relation(a, c), Some(false));
        assert_eq!(state.relation(a, b), Some(true));
        assert_eq!(state.label(a), None, "the class is floating");
        // A contradicting relation is refused and changes nothing.
        assert_eq!(state.relate(c, a, true), Err(Contradiction));
        assert_eq!(state.relation(a, c), Some(false));
        let floating = state.checkpoint();
        // Anchoring one point fixes the whole class.
        assert_eq!(state.relate(b, g.point(0, 4), false), Ok(true));
        assert_eq!(state.label(b), Some(false));
        assert_eq!(state.label(a), Some(true));
        assert_eq!(state.label(c), Some(true));
        assert_eq!(state.label(d), None);
        assert_eq!(state.relate(c, g.point(5, 5), false), Err(Contradiction));
        state.rollback(floating);
        assert_eq!(state.label(a), None);
        assert_eq!(state.relation(a, c), Some(false));
        state.rollback(start);
        assert_eq!(state.relation(a, b), None);
        assert_eq!(state.relation(a, c), None);
    }

    #[test]
    fn large_floating_class_is_attached_below_the_frame() {
        // The frame class of a 2x2 board has 8 points; on a 6x6 board a
        // floating class can outgrow the 24 frame points.
        let g = Grid::new(6);
        let mut state = State::new(&open(6));
        let inner: Vec<PointId> = (1..6)
            .flat_map(|pr| (1..6).map(move |pc| (pr, pc)))
            .map(|(pr, pc)| g.point(pr, pc))
            .collect();
        for pair in inner.windows(2) {
            state.relate(pair[0], pair[1], true).unwrap();
        }
        assert_eq!(state.label(inner[0]), None);
        state.relate(inner[7], g.point(0, 0), true).unwrap();
        for (i, &point) in inner.iter().enumerate() {
            assert_eq!(state.label(point), Some(i % 2 == 1), "inner point {i}");
        }
        assert_eq!(state.label(g.point(6, 3)), Some(false));
    }

    #[test]
    fn reset_equals_new() {
        let g = Grid::new(5);
        let first = puzzle(4, &[], &[], &[(horizontal(2), 2)]);
        let second = puzzle(
            5,
            &[g.cell(2, 2)],
            &[g.h_side(0, 0)],
            &[(vertical(2), 2), (vertical(3), 4)],
        );
        let mut state = State::new(&first);
        state.set(3, Mark::Line);
        state.set(4, Mark::Cross);
        state.relate(6, 7, true).unwrap();
        state.reset(&second);
        assert_eq!(
            format!("{state:?}"),
            format!("{:?}", State::new(&second)),
            "a reset state is indistinguishable from a new one"
        );
        state.reset(&first);
        assert_eq!(format!("{state:?}"), format!("{:?}", State::new(&first)));
    }

    #[test]
    #[should_panic(expected = "a side cannot be set to Unknown")]
    fn setting_a_side_to_unknown_panics() {
        State::new(&open(3)).set(0, Mark::Unknown);
    }

    #[test]
    #[should_panic(expected = "stale checkpoint")]
    fn rolling_back_to_a_later_moment_panics() {
        let mut state = State::new(&open(3));
        let start = state.checkpoint();
        state.set(0, Mark::Line);
        let late = state.checkpoint();
        state.rollback(start);
        state.rollback(late);
    }

    #[test]
    #[should_panic(expected = "stale checkpoint")]
    fn rolling_back_to_a_moment_before_a_reset_panics() {
        let mut state = State::new(&open(3));
        state.set(0, Mark::Line);
        let late = state.checkpoint();
        state.reset(&open(3));
        state.rollback(late);
    }

    #[test]
    #[should_panic(expected = "already decided")]
    fn setting_a_decided_side_panics() {
        let mut state = State::new(&open(3));
        state.set(0, Mark::Line);
        state.set(0, Mark::Cross);
    }
}
