//! The side-state of one puzzle: marks, tallies, paths, point labels and a trail.

use std::fmt;

use lab_core::{CellId, Clue, Directed, Grid, Loop, PointId, Puzzle, SideId};

use crate::rules::Rules;

/// "No such neighbour" in the id tables.
pub(crate) const NONE: u16 = u16::MAX;
/// The root of the class of frame points. Point 0 is a corner of the frame and
/// stays the root of that class for good, so a point is anchored exactly when
/// its root is `FRAME`, and its parity to the root is then its label.
pub(crate) const FRAME: usize = 0;

/// Bits of [`State::dir_flags`]: a crossing must go forward, must go backward.
pub(crate) const FORWARD: u8 = 1;
pub(crate) const BACKWARD: u8 = 2;

/// Bits of the per-item queue flags.
const IN_LABEL: u8 = 1;
const IN_MARK: u8 = 2;

/// What is known about one side.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Mark {
    /// Not decided yet.
    Unknown,
    /// The loop crosses the side: a segment joins its two cells.
    Line,
    /// The loop does not cross the side.
    Cross,
}

impl Mark {
    /// `Cross` for `Line` and `Line` for `Cross`; `Unknown` stays `Unknown`.
    pub fn opposite(self) -> Mark {
        match self {
            Mark::Unknown => Mark::Unknown,
            Mark::Line => Mark::Cross,
            Mark::Cross => Mark::Line,
        }
    }
}

/// The state admits no solution.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Contradiction;

impl fmt::Display for Contradiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("the state admits no solution")
    }
}

impl std::error::Error for Contradiction {}

/// A position of the trail to return to; see [`State::checkpoint`].
#[derive(Clone, Copy, Debug)]
pub struct Checkpoint {
    len: usize,
    watching: Rules,
    idle: bool,
}

/// One exact counter of the state: exactly `n` of `sides` are `Line`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Counter<'a> {
    /// Index into `Puzzle::clues` of the clue the counter came from.
    pub clue: usize,
    /// The sides the counter ranges over, as [`Clue::exact`] lists them.
    pub sides: &'a [SideId],
    /// The required number of `Line` sides.
    pub n: usize,
    /// How many entries of `sides` are `Line`.
    pub lines: usize,
    /// How many entries of `sides` are `Unknown`.
    pub unknown: usize,
}

/// A direction requirement and the index of the clue it came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Requirement {
    /// Index into `Puzzle::clues`.
    pub clue: usize,
    /// The side, the allowed direction and whether the side must be crossed.
    pub directed: Directed,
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
pub(crate) struct Topo {
    n: usize,
    pub(crate) side_cells: Vec<[u16; 2]>,
    pub(crate) side_points: Vec<[u16; 2]>,
    /// Per side: the end point on the right and on the left of a forward crossing.
    pub(crate) side_hands: Vec<[u16; 2]>,
    /// Per cell, indexed like `Dir::ALL`; `NONE` on the outer frame.
    pub(crate) cell_sides: Vec<[u16; 4]>,
    pub(crate) cell_nbrs: Vec<[u16; 4]>,
    /// Per cell: the corners NW, NE, SE, SW.
    pub(crate) cell_points: Vec<[u16; 4]>,
    pub(crate) point_sides: Vec<[u16; 4]>,
    pub(crate) point_cells: Vec<[u16; 4]>,
}

impl Topo {
    fn build(&mut self, grid: Grid) {
        // Every id is below 2 * 16 * 15 (sides) or 17 * 17 (points).
        let id = |x: usize| x as u16;
        let opt = |x: Option<usize>| x.map_or(NONE, id);
        self.n = grid.n();
        self.side_cells.clear();
        self.side_points.clear();
        self.side_hands.clear();
        for side in 0..grid.n_sides() {
            let (a, b) = grid.side_cells(side);
            self.side_cells.push([id(a), id(b)]);
            let (p, q) = grid.side_points(side);
            self.side_points.push([id(p), id(q)]);
            self.side_hands.push([
                id(grid.side_right_point(side)),
                id(grid.side_left_point(side)),
            ]);
        }
        self.cell_sides.clear();
        self.cell_nbrs.clear();
        self.cell_points.clear();
        for cell in 0..grid.n_cells() {
            self.cell_sides.push(grid.cell_sides(cell).map(opt));
            self.cell_nbrs
                .push(lab_core::Dir::ALL.map(|d| opt(grid.neighbor(cell, d))));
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
pub(crate) struct Queues {
    side_flags: Vec<u8>,
    cell_flags: Vec<u8>,
    counter_flags: Vec<bool>,
    pub(crate) label_sides: Vec<u16>,
    pub(crate) label_cells: Vec<u16>,
    pub(crate) mark_cells: Vec<u16>,
    pub(crate) mark_sides: Vec<u16>,
    pub(crate) mark_counters: Vec<u32>,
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
    pub(crate) fn clear_marks(&mut self) {
        for s in self.mark_sides.drain(..) {
            self.side_flags[usize::from(s)] &= !IN_MARK;
        }
        for c in self.mark_cells.drain(..) {
            self.cell_flags[usize::from(c)] &= !IN_MARK;
        }
        for k in self.mark_counters.drain(..) {
            self.counter_flags[k as usize] = false;
        }
    }

    /// Empties every list.
    pub(crate) fn clear(&mut self) {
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
            self.mark_counters.push(k as u32);
        }
    }

    pub(crate) fn pop_label_side(&mut self) -> Option<usize> {
        let s = usize::from(self.label_sides.pop()?);
        self.side_flags[s] &= !IN_LABEL;
        Some(s)
    }

    pub(crate) fn pop_label_cell(&mut self) -> Option<usize> {
        let c = usize::from(self.label_cells.pop()?);
        self.cell_flags[c] &= !IN_LABEL;
        Some(c)
    }
}

/// Everything the engine knows about one puzzle at one moment.
///
/// - **Sides.** Every side is [`Mark::Unknown`], [`Mark::Line`] or
///   [`Mark::Cross`]. Sides that are decided by the board itself (the *givens*)
///   are set when the state is built and can never be undone: the sides of
///   blocked cells and the sides of `Wall` clues are `Cross`, the exit side of
///   an `Arrow` clue is `Line`. Where two givens disagree the first one stands
///   and the disagreement shows up as a violated counter.
/// - **Cells.** Per cell the number of `Line` and of `Unknown` sides.
/// - **Paths.** The `Line` sides form paths. For every cell at the end of a
///   path (a cell without `Line` sides is a path of one cell) the other end and
///   the length in cells are known, so a side that would close a loop is
///   recognised in constant time. The paths are followed as long as no cell
///   has more than two `Line` sides.
/// - **Counters.** One exact counter per entry of [`Clue::exact`], with its
///   tallies of `Line` and `Unknown` sides.
/// - **Point labels.** Every grid point is inside or outside the loop. The
///   state keeps classes of points whose labels are known relative to each
///   other; the class of the frame points is *anchored* (its labels are known
///   outright, the frame being outside), every other class is *floating*.
/// - **Direction requirements.** One per entry of [`Clue::directed`].
///
/// Every change goes on a trail: [`State::checkpoint`] and [`State::rollback`]
/// undo any sequence of [`State::set`], [`State::relate`] and propagation.
///
/// The state also remembers which items changed since the last propagation, so
/// that [`crate::propagate()`] only looks at those. This is invisible apart from
/// speed.
#[derive(Clone, Debug)]
pub struct State {
    puzzle: Puzzle,
    grid: Grid,
    pub(crate) topo: Topo,
    pub(crate) open: Vec<bool>,
    pub(crate) n_open: u16,

    pub(crate) marks: Vec<Mark>,
    n_unknown: u16,
    pub(crate) cell_line: Vec<u8>,
    pub(crate) cell_unknown: Vec<u8>,
    /// For a cell at the end of a path: the other end. A cell without `Line`
    /// sides is its own other end. Stale for cells inside a path.
    pub(crate) other_end: Vec<u16>,
    /// For a cell at the end of a path: the number of cells of the path.
    pub(crate) path_len: Vec<u16>,
    /// Number of cells with more than two `Line` sides. The path bookkeeping
    /// is exact while this is zero.
    pub(crate) overfull: u16,
    /// Number of closed loops that miss an open cell.
    pub(crate) early_loops: u16,

    counter_clue: Vec<u32>,
    pub(crate) counter_n: Vec<u32>,
    pub(crate) counter_line: Vec<u32>,
    pub(crate) counter_unknown: Vec<u32>,
    /// Counter `k` ranges over `counter_sides[counter_start[k]..counter_start[k + 1]]`.
    pub(crate) counter_start: Vec<u32>,
    pub(crate) counter_sides: Vec<SideId>,
    /// Side `s` occurs in the counters
    /// `side_counters[side_counter_start[s]..side_counter_start[s + 1]]`, once per
    /// occurrence.
    side_counter_start: Vec<u32>,
    side_counters: Vec<u32>,

    requirements: Vec<Requirement>,
    /// Per side: the `FORWARD` and `BACKWARD` bits of its requirements.
    pub(crate) dir_flags: Vec<u8>,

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
    pub(crate) watching: Rules,
    pub(crate) queues: Queues,
    /// The side marks derived in the current round, see `propagate`.
    pub(crate) pending: Vec<u16>,
    pub(crate) pending_mark: Vec<Mark>,
}

/// Whether `rules` apply `LABEL_FULL` without `LABEL_CROSS`. Only then does
/// `LABEL_FULL` derive anything of its own, and only then are cells queued
/// for it.
fn full_alone(rules: Rules) -> bool {
    rules.contains(Rules::LABEL_FULL) && !rules.contains(Rules::LABEL_CROSS)
}

impl State {
    /// The initial state of `puzzle`: the givens are set, nothing else is.
    ///
    /// # Panics
    /// If the puzzle is malformed: a board size outside `2..=MAX_N`, a `blocked`
    /// vector of the wrong length, or a clue that names a side off the board.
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
            counter_clue: Vec::new(),
            counter_n: Vec::new(),
            counter_line: Vec::new(),
            counter_unknown: Vec::new(),
            counter_start: Vec::new(),
            counter_sides: Vec::new(),
            side_counter_start: Vec::new(),
            side_counters: Vec::new(),
            requirements: Vec::new(),
            dir_flags: Vec::new(),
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

    /// Makes `self` the initial state of `puzzle`, exactly as [`State::new`]
    /// would, but reusing the allocations. Checkpoints taken before are void.
    ///
    /// # Panics
    /// As [`State::new`].
    pub fn reset(&mut self, puzzle: &Puzzle) {
        // Field by field, so that the vectors keep their buffers.
        self.puzzle.n = puzzle.n;
        self.puzzle.blocked.clone_from(&puzzle.blocked);
        self.puzzle.clues.clone_from(&puzzle.clues);
        self.init(puzzle);
    }

    fn init(&mut self, puzzle: &Puzzle) {
        let grid = puzzle.grid();
        let (n_cells, n_sides, n_points) = (grid.n_cells(), grid.n_sides(), grid.n_points());
        assert_eq!(
            puzzle.blocked.len(),
            n_cells,
            "blocked must have n*n entries"
        );
        self.grid = grid;
        if self.topo.n != grid.n() {
            self.topo.build(grid);
        }
        self.open.clear();
        self.open.extend(puzzle.blocked.iter().map(|&b| !b));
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

        self.init_clues(puzzle, grid);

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
        self.queues.reset(n_sides, n_cells, self.counter_n.len());
        self.pending.clear();
        self.pending_mark.clear();
        self.pending_mark.resize(n_sides, Mark::Unknown);

        // The givens. Nothing is watching yet, so no queue entries arise, and
        // the trail is emptied afterwards: givens cannot be undone.
        for side in 0..n_sides {
            let [a, b] = self.topo.side_cells[side];
            if !self.open[usize::from(a)] || !self.open[usize::from(b)] {
                self.set_raw(side, Mark::Cross);
            }
        }
        for clue in &puzzle.clues {
            let (side, mark) = match clue {
                Clue::Wall { side } => (*side, Mark::Cross),
                Clue::Arrow { .. } => match clue.directed(grid) {
                    Some(directed) => (directed.side, Mark::Line),
                    None => continue,
                },
                _ => continue,
            };
            if self.marks[side] == Mark::Unknown {
                self.set_raw(side, mark);
            }
        }
        self.trail.clear();
    }

    /// Builds the counters, their per-side index and the direction requirements.
    fn init_clues(&mut self, puzzle: &Puzzle, grid: Grid) {
        let n_sides = grid.n_sides();
        self.counter_clue.clear();
        self.counter_n.clear();
        self.counter_line.clear();
        self.counter_unknown.clear();
        self.counter_start.clear();
        self.counter_start.push(0);
        self.counter_sides.clear();
        self.requirements.clear();
        self.dir_flags.clear();
        self.dir_flags.resize(n_sides, 0);
        self.side_counter_start.clear();
        self.side_counter_start.resize(n_sides + 1, 0);
        for (index, clue) in puzzle.clues.iter().enumerate() {
            let first = self.counter_n.len();
            // `Clue::exact` is the reference. The kinds that make up the bulk
            // of most puzzles are expanded here in the same way, but without
            // the vectors it returns.
            match clue {
                Clue::Wall { side } => self.push_counter(index, 0, [*side]),
                Clue::Post { point, n } => {
                    let sides = grid.point_sides(*point).into_iter().flatten();
                    self.push_counter(index, *n, sides);
                }
                Clue::OneWay { .. } => {}
                Clue::Arrow { cell, dir } => {
                    self.push_counter(index, 1, grid.cell_side(*cell, *dir));
                }
                Clue::Count { sides, n } => self.push_counter(index, *n, sides.iter().copied()),
                _ => {
                    for exact in clue.exact(grid) {
                        self.push_counter(index, exact.n, exact.sides);
                    }
                }
            }
            debug_assert!(
                self.counters_match(first, &clue.exact(grid)),
                "clue {index} is not expanded as Clue::exact expands it"
            );
            if let Some(directed) = clue.directed(grid) {
                assert!(
                    directed.side < n_sides,
                    "clue {index} names side {}, which is not on the board",
                    directed.side
                );
                self.requirements.push(Requirement {
                    clue: index,
                    directed,
                });
                self.dir_flags[directed.side] |= if directed.forward { FORWARD } else { BACKWARD };
            }
        }
        // Counting sort of the (side, counter) incidences. After the prefix sums
        // `side_counter_start[s + 1]` is the start of side `s`; filling moves it
        // up to the end of side `s`, which is the start of side `s + 1`.
        let mut total = 0;
        for start in &mut self.side_counter_start[1..] {
            let count = *start;
            *start = total;
            total += count;
        }
        self.side_counters.clear();
        self.side_counters.resize(total as usize, 0);
        for k in 0..self.counter_n.len() {
            for i in self.counter_start[k] as usize..self.counter_start[k + 1] as usize {
                let slot = &mut self.side_counter_start[self.counter_sides[i] + 1];
                self.side_counters[*slot as usize] = k as u32;
                *slot += 1;
            }
        }
    }

    /// Appends a counter: exactly `n` of `sides` are `Line`.
    fn push_counter(&mut self, clue: usize, n: u8, sides: impl IntoIterator<Item = SideId>) {
        let n_sides = self.side_counter_start.len() - 1;
        let start = self.counter_sides.len();
        for side in sides {
            assert!(
                side < n_sides,
                "clue {clue} names side {side}, which is not on the board"
            );
            self.side_counter_start[side + 1] += 1;
            self.counter_sides.push(side);
        }
        self.counter_clue.push(clue as u32);
        self.counter_n.push(u32::from(n));
        self.counter_line.push(0);
        self.counter_unknown
            .push((self.counter_sides.len() - start) as u32);
        self.counter_start.push(self.counter_sides.len() as u32);
    }

    /// True if the counters from `first` on are exactly `expected`.
    fn counters_match(&self, first: usize, expected: &[lab_core::Exact]) -> bool {
        self.counter_n.len() == first + expected.len()
            && expected.iter().enumerate().all(|(i, exact)| {
                let k = first + i;
                let range = self.counter_start[k] as usize..self.counter_start[k + 1] as usize;
                self.counter_n[k] == u32::from(exact.n) && self.counter_sides[range] == exact.sides
            })
    }

    // ----- board -----

    /// The puzzle the state was built from.
    pub fn puzzle(&self) -> &Puzzle {
        &self.puzzle
    }

    pub fn grid(&self) -> Grid {
        self.grid
    }

    /// Number of open cells.
    pub fn n_open(&self) -> usize {
        usize::from(self.n_open)
    }

    // ----- sides -----

    pub fn mark(&self, side: SideId) -> Mark {
        self.marks[side]
    }

    /// Marks an `Unknown` side as `Line` or `Cross`. The state accepts any such
    /// mark; whether it is consistent is for [`crate::propagate()`] to find out.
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
    /// puzzle: one closed loop through every open cell
    /// ([`Loop::new`]) that satisfies every clue ([`Loop::satisfies_all`]).
    /// `None` if a side is still `Unknown` or the marks are not a solution.
    pub fn to_loop(&self) -> Option<Loop> {
        if !self.is_decided() {
            return None;
        }
        let lines = self.marks.iter().map(|&m| m == Mark::Line).collect();
        let lp = Loop::new(self.puzzle.n, self.puzzle.blocked.clone(), lines).ok()?;
        lp.satisfies_all(&self.puzzle).then_some(lp)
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
    /// `None` for blocked cells and for cells with two `Line` sides. Also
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

    // ----- counters and requirements -----

    /// Number of exact counters.
    pub fn n_counters(&self) -> usize {
        self.counter_n.len()
    }

    /// The `index`-th exact counter. Counters are numbered in clue order; a
    /// clue with two counters (a lake) lists the outline first.
    pub fn counter(&self, index: usize) -> Counter<'_> {
        let range = self.counter_start[index] as usize..self.counter_start[index + 1] as usize;
        Counter {
            clue: self.counter_clue[index] as usize,
            sides: &self.counter_sides[range],
            n: self.counter_n[index] as usize,
            lines: self.counter_line[index] as usize,
            unknown: self.counter_unknown[index] as usize,
        }
    }

    /// Every exact counter, in index order.
    pub fn counters(&self) -> impl Iterator<Item = Counter<'_>> {
        (0..self.n_counters()).map(|index| self.counter(index))
    }

    /// The direction requirements, in clue order.
    pub fn requirements(&self) -> &[Requirement] {
        &self.requirements
    }

    // ----- point labels -----

    /// `Some(true)` if the point is known to be inside the loop, `Some(false)`
    /// if it is known to be outside, `None` if its class is floating.
    pub fn label(&self, point: PointId) -> Option<bool> {
        self.label_raw(point)
    }

    /// `Some(true)` if the two points are known to have different labels,
    /// `Some(false)` if they are known to have the same label, `None` if they
    /// are in different classes.
    pub fn relation(&self, p: PointId, q: PointId) -> Option<bool> {
        self.relation_raw(p, q)
    }

    /// Records that `p` and `q` have different (`differ`) or equal labels.
    /// Returns whether this was new information; a relation that contradicts
    /// what is known is refused and leaves the state unchanged.
    ///
    /// To state a label outright, relate the point to any frame point (for
    /// example point 0), which is outside.
    pub fn relate(&mut self, p: PointId, q: PointId, differ: bool) -> Result<bool, Contradiction> {
        self.unite(p, q, differ)
    }

    // ----- trail -----

    /// The current position of the trail.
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
    /// # Panics
    /// If the trail is shorter than it was at the checkpoint, which means the
    /// checkpoint belongs to a state that has been rolled back further or reset.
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

    pub(crate) fn trail_len(&self) -> usize {
        self.trail.len()
    }

    // ----- internals -----

    pub(crate) fn n_sides(&self) -> usize {
        self.marks.len()
    }

    /// Sets an `Unknown` side and queues what has to be looked at again.
    pub(crate) fn set_raw(&mut self, s: usize, mark: Mark) {
        debug_assert!(self.marks[s] == Mark::Unknown && mark != Mark::Unknown);
        let [u, v] = self.topo.side_cells[s];
        let (u, v) = (usize::from(u), usize::from(v));
        let line = mark == Mark::Line;
        let watching = self.watching;
        self.marks[s] = mark;
        self.n_unknown -= 1;
        self.cell_unknown[u] -= 1;
        self.cell_unknown[v] -= 1;
        for i in self.side_counter_start[s] as usize..self.side_counter_start[s + 1] as usize {
            let k = self.side_counters[i] as usize;
            self.counter_unknown[k] -= 1;
            self.counter_line[k] += u32::from(line);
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
        for i in self.side_counter_start[s] as usize..self.side_counter_start[s + 1] as usize {
            let k = self.side_counters[i] as usize;
            self.counter_unknown[k] += 1;
            self.counter_line[k] -= u32::from(link.is_some());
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

    pub(crate) fn label_raw(&self, point: usize) -> Option<bool> {
        let (root, parity) = self.find(point);
        (root == FRAME).then_some(parity)
    }

    pub(crate) fn relation_raw(&self, p: usize, q: usize) -> Option<bool> {
        let (root_p, parity_p) = self.find(p);
        let (root_q, parity_q) = self.find(q);
        (root_p == root_q).then_some(parity_p != parity_q)
    }

    /// Merges the classes of `p` and `q` so that their labels differ (`differ`)
    /// or agree. `Ok(false)` if that was known already.
    pub(crate) fn unite(
        &mut self,
        p: usize,
        q: usize,
        differ: bool,
    ) -> Result<bool, Contradiction> {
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

    /// Queues what depends on the labels of the class with root `root`, which
    /// is about to be attached to another class: every new relation, and every
    /// newly known label, involves one of its points.
    fn queue_class(&mut self, root: usize) {
        let mark_sides = self.watching.intersects(Rules::WATCH_MARK_SIDES);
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
    pub(crate) fn watch(&mut self, rules: Rules) {
        let valid =
            self.watching.contains(rules) && (!full_alone(rules) || full_alone(self.watching));
        if !valid {
            self.queues.clear();
            let label_sides = rules.intersects(Rules::WATCH_LABEL_SIDES);
            let mark_sides = rules.intersects(Rules::WATCH_MARK_SIDES);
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
                for k in 0..self.counter_n.len() {
                    self.queues.push_mark_counter(k);
                }
            }
        }
        self.watching = rules;
    }

    /// Forgets the queues after a contradiction; the next propagation starts
    /// from scratch unless the state is rolled back first.
    pub(crate) fn unwatch(&mut self) {
        self.queues.clear();
        self.watching = Rules::NONE;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lab_core::Dir;

    fn open(n: usize) -> Puzzle {
        Puzzle::new(n, vec![false; n * n])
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
        assert!(state.requirements().is_empty());
    }

    #[test]
    fn givens_are_set_and_permanent() {
        let g = Grid::new(4);
        let mut puzzle = open(4);
        puzzle.blocked[g.cell(3, 3)] = true;
        puzzle.clues.push(Clue::Wall {
            side: g.v_side(0, 0),
        });
        puzzle.clues.push(Clue::Arrow {
            cell: g.cell(1, 1),
            dir: Dir::S,
        });
        let mut state = State::new(&puzzle);
        assert_eq!(state.mark(g.v_side(0, 0)), Mark::Cross);
        assert_eq!(state.mark(g.h_side(1, 1)), Mark::Line);
        assert_eq!(state.mark(g.v_side(3, 2)), Mark::Cross);
        assert_eq!(state.mark(g.h_side(2, 3)), Mark::Cross);
        assert_eq!(state.n_unknown(), 24 - 4);
        assert_eq!(state.path_end(g.cell(1, 1)), Some((g.cell(2, 1), 2)));
        // Rolling back to the very first checkpoint keeps the givens.
        let start = state.checkpoint();
        state.set(g.v_side(1, 1), Mark::Line);
        state.rollback(start);
        assert_eq!(state.mark(g.h_side(1, 1)), Mark::Line);
        assert_eq!(state.n_unknown(), 20);
        // The wall and the arrow each own a counter; the arrow also a requirement.
        assert_eq!(state.n_counters(), 2);
        let wall = state.counter(0);
        assert_eq!((wall.clue, wall.n, wall.lines, wall.unknown), (0, 0, 0, 0));
        let arrow = state.counter(1);
        assert_eq!(
            (arrow.clue, arrow.n, arrow.lines, arrow.unknown),
            (1, 1, 1, 0)
        );
        assert_eq!(state.requirements().len(), 1);
        assert_eq!(state.requirements()[0].clue, 1);
        assert!(state.requirements()[0].directed.must_cross);
    }

    #[test]
    fn conflicting_givens_keep_the_first() {
        let g = Grid::new(3);
        let side = g.v_side(1, 0);
        let mut puzzle = open(3);
        puzzle.clues.push(Clue::Arrow {
            cell: g.cell(1, 0),
            dir: Dir::E,
        });
        puzzle.clues.push(Clue::Wall { side });
        let state = State::new(&puzzle);
        assert_eq!(state.mark(side), Mark::Line);
        // The wall's counter is violated.
        let wall = state.counter(1);
        assert_eq!((wall.n, wall.lines), (0, 1));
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
        assert!(state.to_loop().is_some());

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
        assert_eq!(state.to_loop(), None);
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
        let mut rng = lab_core::Rng64::new(11);
        for round in 0..300 {
            let n = 3 + rng.index(3);
            let grid = Grid::new(n);
            let mut puzzle = open(n);
            if rng.chance(1, 2) {
                puzzle.blocked[rng.index(n * n)] = true;
            }
            let mut sides: Vec<SideId> = (0..grid.n_sides()).collect();
            rng.shuffle(&mut sides);
            sides.truncate(6);
            sides.push(sides[0]);
            puzzle.clues.push(Clue::Count { sides, n: 3 });
            puzzle.clues.push(Clue::Post {
                point: grid.point(1, 1),
                n: 2,
            });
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
    fn counters_and_requirements_are_those_of_the_clues() {
        // Every kind of clue, the awkward cases included: arrows that point
        // off the board, posts on the frame, counts with repeated sides and
        // without any side, a lake of one cell.
        let mut rng = lab_core::Rng64::new(21);
        for n in [2, 3, 5, 8] {
            let g = Grid::new(n);
            let mut puzzle = open(n);
            for _ in 0..200 {
                let cell = rng.index(g.n_cells());
                let side = rng.index(g.n_sides());
                let clue = match rng.below(7) {
                    0 => Clue::Wall { side },
                    1 => Clue::Post {
                        point: rng.index(g.n_points()),
                        n: rng.below(5) as u8,
                    },
                    2 => Clue::OneWay {
                        side,
                        forward: rng.chance(1, 2),
                    },
                    3 => Clue::Arrow {
                        cell,
                        dir: Dir::ALL[rng.index(4)],
                    },
                    4 => Clue::Count {
                        sides: (0..rng.index(6)).map(|_| rng.index(g.n_sides())).collect(),
                        n: rng.below(4) as u8,
                    },
                    5 => Clue::LineCount {
                        vertical: rng.chance(1, 2),
                        index: 1 + rng.index(n - 1),
                        n: rng.below(4) as u8,
                    },
                    _ => {
                        let mut cells = vec![cell];
                        for dir in Dir::ALL {
                            let next = g.neighbor(cells[cells.len() - 1], dir);
                            cells.extend(next.filter(|c| !cells.contains(c) && rng.chance(1, 2)));
                        }
                        Clue::Lake { cells }
                    }
                };
                puzzle.clues.push(clue);
            }
            let state = State::new(&puzzle);
            let mut counters = state.counters();
            let mut requirements = state.requirements().iter();
            for (index, clue) in puzzle.clues.iter().enumerate() {
                for exact in clue.exact(g) {
                    let counter = counters.next().expect("a counter per exact requirement");
                    assert_eq!(counter.clue, index);
                    assert_eq!(counter.sides, exact.sides, "{clue:?}");
                    assert_eq!(counter.n, usize::from(exact.n), "{clue:?}");
                    let tally = |mark| {
                        exact
                            .sides
                            .iter()
                            .filter(|&&s| state.mark(s) == mark)
                            .count()
                    };
                    assert_eq!(counter.lines, tally(Mark::Line), "{clue:?}");
                    assert_eq!(counter.unknown, tally(Mark::Unknown), "{clue:?}");
                }
                if let Some(directed) = clue.directed(g) {
                    let requirement = requirements.next().expect("one per directed clue");
                    assert_eq!((requirement.clue, requirement.directed), (index, directed));
                }
            }
            assert!(counters.next().is_none() && requirements.next().is_none());
        }
    }

    #[test]
    fn counters_follow_the_marks() {
        let g = Grid::new(4);
        let mut puzzle = open(4);
        puzzle.clues.push(Clue::Post {
            point: g.point(2, 2),
            n: 3,
        });
        puzzle.clues.push(Clue::Lake {
            cells: vec![g.cell(0, 0), g.cell(0, 1)],
        });
        // The same side twice: tallies count occurrences.
        puzzle.clues.push(Clue::Count {
            sides: vec![g.v_side(1, 1), g.v_side(1, 1), g.v_side(0, 0)],
            n: 2,
        });
        let mut state = State::new(&puzzle);
        assert_eq!(state.n_counters(), 4);
        let clues: Vec<usize> = state.counters().map(|c| c.clue).collect();
        assert_eq!(clues, [0, 1, 1, 2]);
        assert_eq!(state.counter(1).sides.len(), 3); // outline of the lake
        assert_eq!(state.counter(2).sides, [g.v_side(0, 0)]); // inside the lake
        let start = state.checkpoint();
        state.set(g.v_side(1, 1), Mark::Line);
        state.set(g.v_side(0, 0), Mark::Cross);
        let post = state.counter(0);
        assert_eq!((post.n, post.lines, post.unknown), (3, 1, 3));
        let count = state.counter(3);
        assert_eq!((count.n, count.lines, count.unknown), (2, 2, 0));
        let inner = state.counter(2);
        assert_eq!((inner.n, inner.lines, inner.unknown), (1, 0, 0));
        state.rollback(start);
        let count = state.counter(3);
        assert_eq!((count.lines, count.unknown), (0, 3));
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
        let mut first = open(4);
        first.clues.push(Clue::Post { point: 6, n: 2 });
        let mut second = open(5);
        second.blocked[g.cell(2, 2)] = true;
        second.clues.push(Clue::OneWay {
            side: g.h_side(0, 0),
            forward: false,
        });
        second.clues.push(Clue::LineCount {
            vertical: true,
            index: 2,
            n: 2,
        });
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
    #[should_panic(expected = "already decided")]
    fn setting_a_decided_side_panics() {
        let mut state = State::new(&open(3));
        state.set(0, Mark::Line);
        state.set(0, Mark::Cross);
    }

    #[test]
    #[should_panic(expected = "not on the board")]
    fn clue_off_the_board_panics() {
        let mut puzzle = open(3);
        puzzle.clues.push(Clue::Count {
            sides: vec![99],
            n: 1,
        });
        let _ = State::new(&puzzle);
    }
}
