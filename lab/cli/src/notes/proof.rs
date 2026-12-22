//! The proof that the sentences of the steps are true.
//!
//! The steps of the samples and of generated puzzles of every variant are
//! played again on a board that is kept here: the clues of the puzzle, one
//! mark per side, and the solution. For every step the proof finds the case
//! by its own counting, checks on its board and on the solution what the
//! sentence of that case says, and compares the sentence shown with the step
//! against the one of the case, and the name the step goes by against the
//! name of the case. Nothing is asked of the `State` that the sentence was
//! written on.

use std::collections::BTreeMap;

use lab_core::{CellId, Clue, Dir, Grid, Loop, PointId, Puzzle, SideId};
use lab_engine::{Mark, Outcome, Rules, State, propagate_rounds};
use lab_rate::{Areas, Cap, Deduction, SubKind, Technique, all_steps};
use lab_variants::{OneWayProfile, Options, VariantId, thin_to};

use super::{
    Barred, Blocker, Door, Ends, Leaving, OneWayOnly, Tally, Verdict, Window, barred_ledge,
    colour_count, door, door_name, flow_bank, inside_outside_bank, interior_needs_all,
    interior_reached, junction_third_way, line_name, line_needs_all, line_reached, line_side,
    outline_needs_all, outline_reached, post_needs_all, post_reached, post_zero, shown_with,
    two_exits, what_if, window,
};
use crate::boards::{board, sample_board_seed, thin_seed};
use crate::samples::{LINE_PLAN, LINES, PLAN, Search, Tier, sample_file};
use crate::steps::{Step, Text, steps};
use crate::study::Scale;

/// A point of the frame. The frame is outside the loop.
const FRAME: PointId = 0;

/// What is known of the grid points: which lie on the same side of the loop
/// and which on different sides.
struct Banks {
    parent: Vec<PointId>,
    /// Whether a point lies on the other side than its parent.
    across: Vec<bool>,
}

impl Banks {
    /// Nothing is known but that the points of the frame are outside.
    fn new(grid: Grid) -> Banks {
        let mut banks = Banks {
            parent: (0..grid.n_points()).collect(),
            across: vec![false; grid.n_points()],
        };
        for point in 0..grid.n_points() {
            if grid.is_border_point(point) {
                banks.join(point, FRAME, false);
            }
        }
        banks
    }

    /// The first point of a point's class and whether the point lies on the
    /// other side than that one.
    fn find(&self, mut point: PointId) -> (PointId, bool) {
        let mut across = false;
        while self.parent[point] != point {
            across ^= self.across[point];
            point = self.parent[point];
        }
        (point, across)
    }

    /// Takes in that `p` and `q` lie on different sides of the loop
    /// (`differ`) or on the same one, and tells whether that was news.
    fn join(&mut self, p: PointId, q: PointId, differ: bool) -> bool {
        let ((root_p, across_p), (root_q, across_q)) = (self.find(p), self.find(q));
        if root_p == root_q {
            assert_eq!(
                across_p != across_q,
                differ,
                "the points {p} and {q} are known the other way"
            );
            return false;
        }
        // The class of the frame keeps its first point.
        let (child, root) = if root_p == FRAME {
            (root_q, root_p)
        } else {
            (root_p, root_q)
        };
        self.parent[child] = root;
        self.across[child] = across_p ^ across_q ^ differ;
        true
    }

    /// Whether two points are known to lie on different sides of the loop,
    /// on the same side, or neither.
    fn differ(&self, p: PointId, q: PointId) -> Option<bool> {
        let ((root_p, across_p), (root_q, across_q)) = (self.find(p), self.find(q));
        (root_p == root_q).then_some(across_p != across_q)
    }

    /// Whether a point is known to be inside the loop, or outside.
    fn inside(&self, point: PointId) -> Option<bool> {
        self.differ(point, FRAME)
    }
}

/// What a rule on the numbers of lines that leave a region from dark and
/// from light cells says of its open boundary sides, colour by colour:
/// lines if every choice that fits the rule crosses all of them, crosses if
/// every choice that fits crosses none. `lines` and `open` count the
/// boundary sides at dark and at light cells.
fn follows(lines: [i64; 2], open: [i64; 2], fits: impl Fn(i64, i64) -> bool) -> [Verdict; 2] {
    let mut choices = Vec::new();
    for dark in 0..=open[0] {
        for light in 0..=open[1] {
            if fits(lines[0] + dark, lines[1] + light) {
                choices.push([dark, light]);
            }
        }
    }
    assert!(!choices.is_empty(), "no way to cross the boundary fits");
    [0, 1].map(|colour| {
        if open[colour] == 0 {
            None
        } else if choices.iter().all(|choice| choice[colour] == open[colour]) {
            Some(Mark::Line)
        } else if choices.iter().all(|choice| choice[colour] == 0) {
            Some(Mark::Cross)
        } else {
            None
        }
    })
}

/// A puzzle with its solution and the marks a step is taken on.
struct Board<'a> {
    puzzle: &'a Puzzle,
    grid: Grid,
    /// Per side: whether the loop of the solution crosses it.
    solution: &'a [bool],
    marks: Vec<Mark>,
    /// The puzzle and the step the board stands at, for the messages.
    at: String,
}

impl<'a> Board<'a> {
    /// The board before the first step: the sides of black cells and the
    /// walls have a cross, the side of an arrow is a line.
    fn new(puzzle: &'a Puzzle, solution: &'a [bool]) -> Board<'a> {
        let grid = puzzle.grid();
        let mut board = Board {
            puzzle,
            grid,
            solution,
            marks: vec![Mark::Unknown; grid.n_sides()],
            at: String::new(),
        };
        for side in 0..grid.n_sides() {
            if board.at_black_cell(side) || board.is_wall(side) {
                board.marks[side] = Mark::Cross;
            }
        }
        for clue in &puzzle.clues {
            if let Clue::Arrow { cell, dir } = *clue {
                let side = grid
                    .cell_side(cell, dir)
                    .expect("an arrow points at a side");
                board.marks[side] = Mark::Line;
            }
        }
        board
    }

    fn is_wall(&self, side: SideId) -> bool {
        self.puzzle.clues.contains(&Clue::Wall { side })
    }

    fn at_black_cell(&self, side: SideId) -> bool {
        let (a, b) = self.grid.side_cells(side);
        self.puzzle.blocked[a] || self.puzzle.blocked[b]
    }

    /// How many of `sides` are lines, and which of them are open, ascending.
    fn tally(&self, sides: &[SideId]) -> (usize, Vec<SideId>) {
        let has = |mark: Mark| {
            sides
                .iter()
                .copied()
                .filter(move |&side| self.marks[side] == mark)
        };
        let mut open: Vec<SideId> = has(Mark::Unknown).collect();
        open.sort_unstable();
        (has(Mark::Line).count(), open)
    }

    fn sides_of(&self, cell: CellId) -> Vec<SideId> {
        self.grid.cell_sides(cell).into_iter().flatten().collect()
    }

    fn lines_at(&self, cell: CellId) -> usize {
        self.tally(&self.sides_of(cell)).0
    }

    /// The sides between a cell of `cells` and a cell that is not one of
    /// them, and the sides between two of them; both ascending.
    fn sides_around(&self, cells: &[CellId]) -> (Vec<SideId>, Vec<SideId>) {
        let mut member = vec![false; self.grid.n_cells()];
        for &cell in cells {
            member[cell] = true;
        }
        let (mut outline, mut inner) = (Vec::new(), Vec::new());
        for side in 0..self.grid.n_sides() {
            let (a, b) = self.grid.side_cells(side);
            match (member[a], member[b]) {
                (true, true) => inner.push(side),
                (false, false) => {}
                _ => outline.push(side),
            }
        }
        (outline, inner)
    }

    /// Follows the line that ends at `cell`, a cell with one line or none:
    /// the cell at its other end and the number of its cells.
    fn path_from(&self, cell: CellId) -> (CellId, usize) {
        let (mut from, mut at, mut cells) = (None, cell, 1);
        loop {
            let next = Dir::ALL
                .into_iter()
                .filter(|&d| {
                    let side = self.grid.cell_side(at, d);
                    side.is_some_and(|side| self.marks[side] == Mark::Line)
                })
                .filter_map(|d| self.grid.neighbor(at, d))
                .find(|&next| Some(next) != from);
            let Some(next) = next else {
                return (at, cells);
            };
            (from, at, cells) = (Some(at), next, cells + 1);
            assert!(cells <= self.grid.n_cells(), "{}: a closed line", self.at);
        }
    }

    /// The step marks exactly `sides`, which are in ascending order, and
    /// all of them with `mark`.
    fn proves(&self, step: &lab_rate::Step, sides: &[SideId], mark: Mark) {
        let expected: Vec<Deduction> = sides.iter().map(|&side| Deduction { side, mark }).collect();
        assert_eq!(step.marks, expected, "{}", self.at);
    }

    // ----- the solution -----

    /// Whether a grid point lies inside the loop of the solution: going west
    /// from it along its grid line, one meets the loop an odd number of
    /// times.
    fn inside(&self, point: PointId) -> bool {
        let (pr, pc) = self.grid.point_rc(point);
        if pr == 0 || pr == self.grid.n() {
            return false;
        }
        let crossed = |&c: &usize| self.solution[self.grid.h_side(pr - 1, c)];
        (0..pc).filter(crossed).count() % 2 == 1
    }

    /// The end points of the side between two neighbouring cells that are on
    /// the right and on the left of someone who goes from `from` to `to`.
    fn hands(&self, from: CellId, to: CellId) -> (PointId, PointId) {
        let ((r0, c0), (r1, c1)) = (self.grid.cell_rc(from), self.grid.cell_rc(to));
        // Twice the row and the column of the middle of the side, and the
        // step across it. Rows grow downwards, so the right hand of a step
        // `(dr, dc)` points to `(dc, -dr)`.
        let (mid_r, mid_c) = ((r0 + r1 + 1) as isize, (c0 + c1 + 1) as isize);
        let (dr, dc) = (r1 as isize - r0 as isize, c1 as isize - c0 as isize);
        let point = |sign: isize| {
            let (r, c) = ((mid_r + sign * dc) / 2, (mid_c - sign * dr) / 2);
            self.grid.point(r as usize, c as usize)
        };
        (point(1), point(-1))
    }

    /// The crossing an arrow or a ledge allows: from which cell to which.
    fn allowed(&self, clue: &Clue) -> Option<(CellId, CellId)> {
        match *clue {
            Clue::OneWay { side, forward } => {
                let (first, second) = self.grid.side_cells(side);
                Some(if forward {
                    (first, second)
                } else {
                    (second, first)
                })
            }
            Clue::Arrow { cell, dir } => Some((cell, self.grid.neighbor(cell, dir)?)),
            _ => None,
        }
    }

    /// The crossings of the solution in the order and the direction of a
    /// loop that runs clockwise: from which cell to which.
    fn crossings(&self) -> Vec<(CellId, CellId)> {
        let n_cells = self.grid.n_cells();
        let start = (0..n_cells)
            .find(|&cell| self.puzzle.is_open(cell))
            .expect("an open cell");
        let mut cycle = vec![start];
        let (mut from, mut at) = (None, start);
        loop {
            let next = Dir::ALL
                .into_iter()
                .filter(|&d| {
                    let side = self.grid.cell_side(at, d);
                    side.is_some_and(|side| self.solution[side])
                })
                .filter_map(|d| self.grid.neighbor(at, d))
                .find(|&next| Some(next) != from)
                .expect("the loop goes on");
            if next == start {
                break;
            }
            cycle.push(next);
            (from, at) = (Some(at), next);
            assert!(cycle.len() <= n_cells, "{}: the loop never closes", self.at);
        }
        assert_eq!(cycle.len(), self.puzzle.n_open(), "{}", self.at);
        let steps = |cycle: &[CellId]| -> Vec<(CellId, CellId)> {
            let next = cycle.iter().cycle().skip(1);
            cycle.iter().copied().zip(next.copied()).collect()
        };
        // Twice the area the cycle goes round. With columns for x and rows,
        // which grow downwards, for y it is positive for a clockwise cycle.
        let area: isize = steps(&cycle)
            .into_iter()
            .map(|(a, b)| {
                let ((r0, c0), (r1, c1)) = (self.grid.cell_rc(a), self.grid.cell_rc(b));
                (c0 * r1) as isize - (c1 * r0) as isize
            })
            .sum();
        if area < 0 {
            cycle.reverse();
        }
        steps(&cycle)
    }

    /// What the sentences take for granted of every puzzle: the loop of the
    /// solution passes every open cell once, read clockwise it has its
    /// inside on the right and its outside on the left wherever it crosses a
    /// side, and it crosses every arrow, and every ledge it crosses, the
    /// allowed way.
    fn check_solution(&self) {
        let at = &self.at;
        let crossings = self.crossings();
        let crossed = self.solution.iter().filter(|&&line| line).count();
        assert_eq!(crossings.len(), crossed, "{at}: lines off the loop");
        for &(from, to) in &crossings {
            let (right, left) = self.hands(from, to);
            assert!(
                self.inside(right) && !self.inside(left),
                "{at}: {from} {to}"
            );
        }
        for clue in &self.puzzle.clues {
            let Some((from, to)) = self.allowed(clue) else {
                continue;
            };
            let side = self.grid.side_between(from, to).expect("neighbours");
            let arrow = matches!(clue, Clue::Arrow { .. });
            assert!(
                self.solution[side] || !arrow,
                "{at}: an arrow is not followed"
            );
            if self.solution[side] {
                assert!(crossings.contains(&(from, to)), "{at}: {clue:?}");
            }
        }
    }

    // ----- inside and outside -----

    /// What the bookkeeping of a label technique knows on this board, each
    /// bit of it checked against the solution.
    ///
    /// "flow": the two ends of a line lie on different sides of the loop,
    /// the two ends of a cross at a cell with two lines on the same side,
    /// and of a crossed arrow or ledge the end on the right of the allowed
    /// direction is inside and the other one outside. "inside-outside": the
    /// two ends of every cross lie on the same side. "corner-audit": when
    /// two opposite corners of a cell lie on the same side, the other two
    /// lie on different sides.
    fn banks(&self, technique: Technique) -> Banks {
        let mut banks = Banks::new(self.grid);
        let every_cross = technique != Technique::Flow;
        for side in 0..self.grid.n_sides() {
            let (p, q) = self.grid.side_points(side);
            let (a, b) = self.grid.side_cells(side);
            let full = || self.lines_at(a) == 2 || self.lines_at(b) == 2;
            match self.marks[side] {
                Mark::Line => banks.join(p, q, true),
                Mark::Cross if every_cross || full() => banks.join(p, q, false),
                _ => false,
            };
        }
        for clue in &self.puzzle.clues {
            let Some((from, to)) = self.allowed(clue) else {
                continue;
            };
            let side = self.grid.side_between(from, to).expect("neighbours");
            if self.marks[side] == Mark::Line {
                let (right, left) = self.hands(from, to);
                banks.join(right, FRAME, true);
                banks.join(left, FRAME, false);
            }
        }
        // The rule of "corner-audit" is applied until it tells nothing new.
        let mut news = technique == Technique::CornerAudit;
        while news {
            news = false;
            for cell in (0..self.grid.n_cells()).filter(|&cell| self.puzzle.is_open(cell)) {
                let [a, b, c, d] = self.grid.cell_points(cell);
                if banks.differ(a, c) == Some(false) {
                    news |= banks.join(b, d, true);
                }
                if banks.differ(b, d) == Some(false) {
                    news |= banks.join(a, c, true);
                }
            }
        }
        for point in 0..self.grid.n_points() {
            let (first, across) = banks.find(point);
            assert_eq!(
                self.inside(point) != self.inside(first),
                across,
                "{}: the points {point} and {first}",
                self.at
            );
        }
        banks
    }

    // ----- the cases -----

    /// Finds the case of `step` on this board, checks what the sentence of
    /// that case says, and returns the name of the case with its sentence.
    fn prove(&self, step: &lab_rate::Step) -> (String, Text) {
        if let Some(depth) = step.depth {
            return self.what_if(step, depth);
        }
        match (step.technique, step.kind) {
            (Technique::FullCell, None) => self.full_cell(step),
            (Technique::TwoExits, None) => self.two_exits(step),
            (Technique::EarlyLoop, None) => self.early_loop(step),
            (Technique::Count, Some(kind)) => self.count(step, kind),
            (Technique::Junction, None) => self.junction(step),
            (
                Technique::Flow | Technique::InsideOutside | Technique::CornerAudit,
                Some(SubKind::Bank),
            ) => self.bank(step),
            (
                Technique::Flow | Technique::InsideOutside | Technique::CornerAudit,
                Some(SubKind::OneWay),
            ) => self.barred_ledge(step),
            (Technique::TwoWaysIn, None) => self.two_ways_in(step),
            (Technique::ColourCount, Some(kind)) => self.colour_count(step, kind),
            (Technique::CellPatterns, None) => self.door(step).unwrap_or_else(|| self.window(step)),
            (Technique::BlockPatterns | Technique::WidePatterns, None) => self.window(step),
            other => panic!("{}: a step of an unknown shape, {other:?}", self.at),
        }
    }

    /// The assumption of a what-if is the opposite of what it proves, and
    /// the rules refute it after exactly as many rounds as the sentence
    /// says.
    fn what_if(&self, step: &lab_rate::Step, depth: u32) -> (String, Text) {
        let at = &self.at;
        let &[Deduction { side, mark }] = step.marks.as_slice() else {
            panic!("{at}: a what-if proves one mark");
        };
        assert_eq!(step.focus.sides, [side], "{at}: the marked side");
        let mut state = State::new(self.puzzle);
        for (side, &mark) in self.marks.iter().enumerate() {
            if mark != Mark::Unknown && state.mark(side) == Mark::Unknown {
                state.set(side, mark);
            }
        }
        state.set(side, mark.opposite());
        let sweep = propagate_rounds(&mut state, Rules::ALL | Rules::JUNCTION, u32::MAX);
        assert_eq!(
            (sweep.outcome, sweep.rounds),
            (Outcome::Contradiction, depth),
            "{at}"
        );
        ("what-if".into(), what_if(mark, depth))
    }

    fn full_cell(&self, step: &lab_rate::Step) -> (String, Text) {
        let &[cell] = step.focus.cells.as_slice() else {
            panic!("{}: one cell", self.at);
        };
        let (lines, open) = self.tally(&self.sides_of(cell));
        assert_eq!(lines, 2, "{}", self.at);
        self.proves(step, &open, Mark::Cross);
        explained(Technique::FullCell)
    }

    /// The loop can leave the cell two ways, the step makes lines of those
    /// that are open, and the sentence names what blocks the other two.
    fn two_exits(&self, step: &lab_rate::Step) -> (String, Text) {
        let at = &self.at;
        let &[cell] = step.focus.cells.as_slice() else {
            panic!("{at}: one cell");
        };
        let mut blockers = Vec::new();
        let mut ways = Vec::new();
        for d in Dir::ALL {
            match self.grid.cell_side(cell, d) {
                None => blockers.push(Blocker::Frame),
                Some(side) => match self.marks[side] {
                    Mark::Cross if self.at_black_cell(side) => blockers.push(Blocker::BlackCell),
                    Mark::Cross if self.is_wall(side) => blockers.push(Blocker::Wall),
                    Mark::Cross => blockers.push(Blocker::Cross),
                    _ => ways.push(side),
                },
            }
        }
        assert_eq!(ways.len(), 2, "{at}");
        self.proves(step, &self.tally(&ways).1, Mark::Line);
        blockers.sort_unstable();
        let blockers: [Blocker; 2] = blockers.try_into().expect("four directions");
        let name = |blocker: Blocker| match blocker {
            Blocker::Frame => "frame",
            Blocker::Wall => "wall",
            Blocker::BlackCell => "black cell",
            Blocker::Cross => "cross",
        };
        (
            format!("two-exits: {} + {}", name(blockers[0]), name(blockers[1])),
            two_exits(blockers),
        )
    }

    /// The side joins the two ends of one line that misses a cell.
    fn early_loop(&self, step: &lab_rate::Step) -> (String, Text) {
        let at = &self.at;
        let &[
            Deduction {
                side,
                mark: Mark::Cross,
            },
        ] = step.marks.as_slice()
        else {
            panic!("{at}: one cross");
        };
        let (a, b) = self.grid.side_cells(side);
        assert_eq!(self.lines_at(a), 1, "{at}");
        let (end, cells) = self.path_from(a);
        assert!(end == b && cells < self.puzzle.n_open(), "{at}");
        explained(Technique::EarlyLoop)
    }

    /// The sides of the clue are counted here: either it has its lines and
    /// what is open gets a cross, or the open sides are exactly as many as
    /// it still needs and all of them are lines. The sentence of a number
    /// that needs every open side quotes both counts.
    fn count(&self, step: &lab_rate::Step, kind: SubKind) -> (String, Text) {
        let at = &self.at;
        let &[clue] = step.focus.clues.as_slice() else {
            panic!("{at}: a count rests on one clue");
        };
        let (sides, needed) = match (kind, &self.puzzle.clues[clue]) {
            (SubKind::Post, &Clue::Post { point, n }) => {
                let sides = self.grid.point_sides(point);
                (sides.into_iter().flatten().collect(), usize::from(n))
            }
            (SubKind::LineCount, &Clue::LineCount { vertical, index, n }) => {
                (self.grid.line_sides(vertical, index), usize::from(n))
            }
            (SubKind::LakeOutline, Clue::Lake { cells }) => (self.sides_around(cells).0, 2),
            (SubKind::LakeInterior, Clue::Lake { cells }) => {
                (self.sides_around(cells).1, cells.len() - 1)
            }
            other => panic!("{at}: a count of an unknown shape, {other:?}"),
        };
        let (lines, open) = self.tally(&sides);
        assert!(!open.is_empty(), "{at}");
        let reached = lines == needed;
        // The crossings the clue is short of.
        let missing = needed.saturating_sub(lines);
        if reached {
            self.proves(step, &open, Mark::Cross);
        } else {
            assert_eq!(missing, open.len(), "{at}");
            self.proves(step, &open, Mark::Line);
        }
        // An open side is neither a wall nor the side of a black cell; the
        // sentence says why those do not count where the clue has some.
        let wall = sides.iter().any(|&side| self.is_wall(side));
        let black_cell = sides.iter().any(|&side| self.at_black_cell(side));
        for &side in &open {
            assert!(!self.is_wall(side) && !self.at_black_cell(side), "{at}");
        }
        let beside = match (wall, black_cell) {
            (false, false) => "",
            (true, false) => " beside a wall",
            (false, true) => " beside a black cell",
            (true, true) => " beside a wall and a black cell",
        };
        let cells = needed + 1;
        match (kind, reached) {
            (SubKind::Post, true) if needed == 0 => ("count/post: 0".into(), post_zero()),
            (SubKind::Post, true) => ("count/post: reached".into(), post_reached()),
            (SubKind::Post, false) => (
                format!("count/post: needs all{beside}"),
                post_needs_all(missing, open.len(), wall, black_cell),
            ),
            (SubKind::LineCount, true) => ("count/line-count: reached".into(), line_reached()),
            (SubKind::LineCount, false) => (
                format!("count/line-count: needs all{beside}"),
                line_needs_all(missing, open.len(), wall, black_cell),
            ),
            (SubKind::LakeOutline, true) => {
                ("count/lake-outline: reached".into(), outline_reached())
            }
            (SubKind::LakeOutline, false) => {
                ("count/lake-outline: needs all".into(), outline_needs_all())
            }
            (_, true) => (
                "count/lake-interior: reached".into(),
                interior_reached(cells),
            ),
            (_, false) => (
                "count/lake-interior: needs all".into(),
                interior_needs_all(cells),
            ),
        }
    }

    /// The cell has no line and three open sides. Two of them lead to the
    /// two ends of one line that misses a cell even with this one, and the
    /// step makes a line of the third. A step of any other shape keeps the
    /// explanation of the technique.
    fn junction(&self, step: &lab_rate::Step) -> (String, Text) {
        let at = &self.at;
        let &[cell] = step.focus.cells.as_slice() else {
            panic!("{at}: one cell");
        };
        let ways: Vec<(SideId, CellId)> = Dir::ALL
            .into_iter()
            .filter_map(|d| Some((self.grid.cell_side(cell, d)?, self.grid.neighbor(cell, d)?)))
            .filter(|&(side, _)| self.marks[side] == Mark::Unknown)
            .collect();
        let third = match step.marks.as_slice() {
            &[
                Deduction {
                    side,
                    mark: Mark::Line,
                },
            ] => side,
            _ => return explained(Technique::Junction),
        };
        let others: Vec<CellId> = ways
            .iter()
            .filter(|&&(side, _)| side != third)
            .map(|&(_, next)| next)
            .collect();
        let third_way = self.lines_at(cell) == 0
            && ways.len() == 3
            && others.len() == 2
            && self.lines_at(others[0]) == 1
            && {
                let (end, cells) = self.path_from(others[0]);
                end == others[1] && cells + 1 < self.puzzle.n_open()
            };
        if third_way {
            ("junction: third way".into(), junction_third_way())
        } else {
            explained(Technique::Junction)
        }
    }

    /// What the technique knows of the two ends of the side is the mark of
    /// the step, and it is so in the solution.
    fn bank(&self, step: &lab_rate::Step) -> (String, Text) {
        let at = &self.at;
        let &[Deduction { side, mark }] = step.marks.as_slice() else {
            panic!("{at}: one mark");
        };
        let (p, q) = self.grid.side_points(side);
        assert_eq!(step.focus.points, [p, q], "{at}");
        let banks = self.banks(step.technique);
        let Some(differ) = banks.differ(p, q) else {
            panic!("{at}: nothing is known of the two ends");
        };
        assert_eq!(mark == Mark::Line, differ, "{at}");
        assert_eq!(self.inside(p) != self.inside(q), differ, "{at}");
        let end = if differ { "line" } else { "cross" };
        // The sentences of "flow" and "inside-outside" say inside and
        // outside: the technique knows which of the two each end is, and
        // so it is on the loop of the solution.
        let labelled = banks.inside(p).is_some();
        let known = match (banks.inside(p), banks.inside(q)) {
            (Some(true), Some(true)) => Ends::Inside,
            (Some(false), Some(false)) => Ends::Outside,
            (Some(_), Some(_)) => Ends::Differ,
            _ if differ => Ends::Differ,
            _ => Ends::Same,
        };
        for point in [p, q] {
            let inside = banks.inside(point);
            assert!(
                inside.is_none_or(|inside| inside == self.inside(point)),
                "{at}"
            );
        }
        match step.technique {
            Technique::Flow => {
                assert!(
                    labelled,
                    "{at}: neither end is known to be inside or outside"
                );
                (format!("flow/bank: {end}"), flow_bank(known))
            }
            Technique::InsideOutside => {
                assert!(
                    labelled,
                    "{at}: neither end is known to be inside or outside"
                );
                let is_wall = |clue: &Clue| matches!(clue, Clue::Wall { .. });
                let walls = self.puzzle.clues.iter().any(is_wall);
                let black_cells = self.puzzle.blocked.contains(&true);
                let puzzle = match (walls, black_cells) {
                    (false, false) => "",
                    (true, false) => ", walls",
                    (false, true) => ", black cells",
                    (true, true) => ", walls and black cells",
                };
                (
                    format!("inside-outside/bank: {end}{puzzle}"),
                    inside_outside_bank(known, walls, black_cells),
                )
            }
            technique => (
                format!("{}/bank", technique.id()),
                technique.explanation().into(),
            ),
        }
    }

    /// The side is a ledge, and of its two ends the one on the right of the
    /// allowed direction is known to be outside or the one on the left to
    /// be inside.
    fn barred_ledge(&self, step: &lab_rate::Step) -> (String, Text) {
        let at = &self.at;
        let &[
            Deduction {
                side,
                mark: Mark::Cross,
            },
        ] = step.marks.as_slice()
        else {
            panic!("{at}: one cross");
        };
        let &[clue] = step.focus.clues.as_slice() else {
            panic!("{at}: one ledge");
        };
        let ledge = &self.puzzle.clues[clue];
        assert!(
            matches!(ledge, Clue::OneWay { side: on, .. } if *on == side),
            "{at}"
        );
        let (from, to) = self.allowed(ledge).expect("a ledge has a direction");
        let (right, left) = self.hands(from, to);
        let banks = self.banks(step.technique);
        // One end is known, and it is on the wrong hand; so it is on the
        // loop of the solution.
        let known = match (banks.inside(left), banks.inside(right)) {
            (Some(true), None) => {
                assert!(self.inside(left), "{at}");
                Barred::InsideOnLeft
            }
            (None, Some(false)) => {
                assert!(!self.inside(right), "{at}");
                Barred::OutsideOnRight
            }
            other => panic!("{at}: the ends of the ledge are known as {other:?}"),
        };
        (
            format!("{}/one-way", step.technique.id()),
            barred_ledge(known),
        )
    }

    /// The region is joined to the rest by two sides without a cross.
    fn two_ways_in(&self, step: &lab_rate::Step) -> (String, Text) {
        let at = &self.at;
        let cells = &step.focus.cells;
        assert!(
            !cells.is_empty() && cells.len() < self.puzzle.n_open(),
            "{at}"
        );
        let (outline, _) = self.sides_around(cells);
        let live: Vec<SideId> = outline
            .into_iter()
            .filter(|&side| self.marks[side] != Mark::Cross)
            .collect();
        assert_eq!(step.focus.sides, live, "{at}");
        assert_eq!(live.len(), 2, "{at}");
        self.proves(step, &self.tally(&live).1, Mark::Line);
        explained(Technique::TwoWaysIn)
    }

    /// The numbers of the sentence are counted on the cells of the region,
    /// what it says of the lines that leave the region holds in the
    /// solution, and its reasons leave no other way to mark the open
    /// boundary sides than the step does.
    fn colour_count(&self, step: &lab_rate::Step, kind: SubKind) -> (String, Text) {
        let at = &self.at;
        let cells = &step.focus.cells;
        assert!(
            !cells.is_empty() && cells.len() < self.puzzle.n_open(),
            "{at}"
        );
        let mut member = vec![false; self.grid.n_cells()];
        for &cell in cells {
            assert!(self.puzzle.is_open(cell), "{at}: a black cell in the count");
            member[cell] = true;
        }
        // The top left cell is dark.
        let light = |cell: CellId| {
            let (r, c) = self.grid.cell_rc(cell);
            (r + c) % 2 == 1
        };
        let n_light = cells.iter().filter(|&&cell| light(cell)).count();
        let n_dark = cells.len() - n_light;
        let surplus = n_dark as i64 - n_light as i64;

        // The boundary by the colour of its cell in the region, dark first:
        // the lines of the solution, the lines on the board, the open sides.
        let (outline, _) = self.sides_around(cells);
        let mut leaving = [0i64; 2];
        let mut lines = [0i64; 2];
        let mut open: [Vec<SideId>; 2] = [Vec::new(), Vec::new()];
        let mut live = Vec::new();
        for &side in &outline {
            let (a, b) = self.grid.side_cells(side);
            let colour = usize::from(light(if member[a] { a } else { b }));
            leaving[colour] += i64::from(self.solution[side]);
            match self.marks[side] {
                Mark::Line => lines[colour] += 1,
                Mark::Unknown => open[colour].push(side),
                Mark::Cross => continue,
            }
            live.push(side);
        }
        assert_eq!(step.focus.sides, live, "{at}");
        // The loop alternates between dark and light cells.
        assert_eq!(leaving[0] - leaving[1], 2 * surplus, "{at}");

        // The step marks the open sides of a colour all alike or not at all.
        let verdict = |colour: usize| -> Verdict {
            let marks = step.marks.iter();
            let marked: Vec<Mark> = marks
                .filter(|deduction| open[colour].contains(&deduction.side))
                .map(|deduction| deduction.mark)
                .collect();
            let &first = marked.first()?;
            let whole = marked.len() == open[colour].len();
            assert!(whole && marked.iter().all(|&mark| mark == first), "{at}");
            Some(first)
        };
        let verdicts = [verdict(0), verdict(1)];
        let on_boundary = |deduction: &&Deduction| {
            open[0].contains(&deduction.side) || open[1].contains(&deduction.side)
        };
        assert_eq!(
            step.marks.iter().filter(on_boundary).count(),
            step.marks.len(),
            "{at}"
        );

        let open = [open[0].len() as i64, open[1].len() as i64];
        let with = |fits: &dyn Fn(i64, i64) -> bool| {
            follows(lines, open, |dark, light| {
                dark - light == 2 * surplus && fits(dark, light)
            })
        };
        let total = leaving[0] + leaving[1];
        let (reason, name, how) = match (kind, step.focus.clues.as_slice()) {
            (SubKind::Lake, &[clue]) => {
                let Clue::Lake { cells: lake } = &self.puzzle.clues[clue] else {
                    panic!("{at}: not a tinted region");
                };
                let mut lake = lake.clone();
                lake.sort_unstable();
                assert_eq!(*cells, lake, "{at}");
                assert_eq!(total, 2, "{at}");
                assert_eq!(with(&|dark, light| dark + light == 2), verdicts, "{at}");
                (Leaving::Lake, "lake", "")
            }
            (SubKind::Band, &[_]) => {
                // All the cells on one side of one grid line: the number of
                // the line is split between the colours by twice the
                // surplus, and each colour's crossings are all drawn or
                // need all its open places.
                let [number] = self.band_numbers(cells, &outline, &step.focus.clues)[..] else {
                    unreachable!("one line count");
                };
                assert_eq!(total, number, "{at}");
                assert_eq!(
                    with(&|dark, light| dark + light == number),
                    verdicts,
                    "{at}"
                );
                let targets = [(number + 2 * surplus) / 2, (number - 2 * surplus) / 2];
                assert_eq!(targets, leaving, "{at}");
                assert!(targets.iter().all(|&target| target >= 0), "{at}");
                for colour in 0..2 {
                    match verdicts[colour] {
                        Some(Mark::Line) => {
                            assert_eq!(targets[colour] - lines[colour], open[colour], "{at}");
                        }
                        Some(_) => assert_eq!(targets[colour], lines[colour], "{at}"),
                        None => {}
                    }
                }
                let colours = if surplus == 0 { "equal" } else { "unequal" };
                let tally = Tally {
                    lines: lines.map(|sides| sides as usize),
                    open: open.map(|sides| sides as usize),
                };
                let from = leaving.map(|count| count as usize);
                let cells = [n_dark, n_light];
                let sentence = line_side(
                    number as usize,
                    cells,
                    from,
                    tally,
                    verdicts[0],
                    verdicts[1],
                );
                return (format!("colour-count/line: {colours} colours"), sentence);
            }
            (SubKind::Band, &[_, _]) => {
                let numbers = self.band_numbers(cells, &outline, &step.focus.clues);
                let sum: i64 = numbers.iter().sum();
                assert_eq!(total, sum, "{at}");
                assert_eq!(with(&|dark, light| dark + light == sum), verdicts, "{at}");
                let (first, second) = (numbers[0] as usize, numbers[1] as usize);
                (Leaving::Band(first, second), "band", ", two numbers")
            }
            (SubKind::Rectangle | SubKind::Band | SubKind::Cut, &[]) => {
                let name = match kind {
                    SubKind::Rectangle => "rectangle",
                    SubKind::Band => "band",
                    _ => "cut",
                };
                if with(&|_, _| true) == verdicts {
                    (Leaving::Difference, name, "")
                } else {
                    // The loop passes cells outside the region too.
                    assert_eq!(surplus, 0, "{at}");
                    assert!(leaving[0] >= 1 && leaving[1] >= 1, "{at}");
                    let fits = |dark: i64, light: i64| dark >= 1 && light >= 1;
                    assert_eq!(with(&fits), verdicts, "{at}");
                    (Leaving::AtLeastOnce, name, ", has to leave")
                }
            }
            other => panic!("{at}: a region of an unknown shape, {other:?}"),
        };
        let colours = if surplus == 0 { "equal" } else { "unequal" };
        // What the sentence counts on the boundary, as counted here, and
        // what it says of those counts.
        let line = Some(Mark::Line);
        let cross = Some(Mark::Cross);
        match reason {
            // Each colour has its number of lines: all open sides are
            // needed for it, or it is there already.
            Leaving::Lake | Leaving::Band(..) => {
                let targets = [(total + 2 * surplus) / 2, (total - 2 * surplus) / 2];
                assert_eq!(targets, leaving, "{at}");
                for colour in 0..2 {
                    match verdicts[colour] {
                        Some(Mark::Line) => {
                            assert_eq!(targets[colour] - lines[colour], open[colour], "{at}");
                        }
                        Some(_) => assert_eq!(targets[colour], lines[colour], "{at}"),
                        None => {}
                    }
                }
            }
            // No line leaves yet, one has to from each colour, and a colour
            // with one open side has to use it.
            Leaving::AtLeastOnce => {
                assert_eq!(lines, [0, 0], "{at}");
                for colour in 0..2 {
                    assert_ne!(verdicts[colour], cross, "{at}");
                    assert_eq!(verdicts[colour] == line, open[colour] == 1, "{at}");
                }
            }
            // The colour that is short needs every open side it has, and
            // the other colour can add none.
            Leaving::Difference => {
                let short = 2 * surplus - (lines[0] - lines[1]);
                if short == 0 {
                    let closed = usize::from(open[0] != 0);
                    assert_eq!(open[closed], 0, "{at}");
                    assert_eq!(verdicts[closed], None, "{at}");
                    assert_eq!(verdicts[1 - closed], cross, "{at}");
                } else {
                    let needy = usize::from(short < 0);
                    assert_eq!(open[needy], short.abs(), "{at}");
                    assert_eq!(verdicts[needy], line, "{at}");
                    let other = if open[1 - needy] > 0 { cross } else { None };
                    assert_eq!(verdicts[1 - needy], other, "{at}");
                }
            }
        }
        let tally = Tally {
            lines: lines.map(|sides| sides as usize),
            open: open.map(|sides| sides as usize),
        };
        (
            format!("colour-count/{name}: {colours} colours{how}"),
            colour_count(n_dark, n_light, reason, tally, verdicts[0], verdicts[1]),
        )
    }

    /// A step at one cell that is "one way in, one way out": the roles that
    /// the sides of the cell can still play are found here, from the ledges
    /// and arrows and from what this proof knows of the grid points, and the
    /// loop of the solution uses the sides as the sentence says. `None` for
    /// a step that is none of the cases.
    fn door(&self, step: &lab_rate::Step) -> Option<(String, Text)> {
        let at = &self.at;
        let &[cell] = step.focus.cells.as_slice() else {
            panic!("{at}: one cell");
        };
        let banks = self.banks(Technique::CornerAudit);
        // A side the loop may still use, the cell behind it, and whether
        // the loop can come in or leave through it; `clue` if it is a ledge
        // or an arrow that says no.
        struct Way {
            side: SideId,
            next: CellId,
            mark: Mark,
            can: [bool; 2],
            clue: [bool; 2],
        }
        let mut ways = Vec::new();
        for d in Dir::ALL {
            let Some(next) = self.grid.neighbor(cell, d) else {
                continue;
            };
            let side = self.grid.side_between(cell, next).expect("neighbours");
            if self.marks[side] == Mark::Cross {
                continue;
            }
            let fixed = self
                .puzzle
                .clues
                .iter()
                .filter_map(|clue| self.allowed(clue))
                .find(|&(from, to)| (from, to) == (cell, next) || (from, to) == (next, cell));
            let role = |from: CellId, to: CellId| {
                if fixed.is_some_and(|only| only != (from, to)) {
                    return (false, true);
                }
                let (right, left) = self.hands(from, to);
                let fits = banks.inside(right) != Some(false) && banks.inside(left) != Some(true);
                (fits, false)
            };
            let (way_in, way_out) = (role(next, cell), role(cell, next));
            ways.push(Way {
                side,
                next,
                mark: self.marks[side],
                can: [way_in.0, way_out.0],
                clue: [way_in.1, way_out.1],
            });
        }
        let marked = |way: &&Way| {
            step.marks
                .iter()
                .any(|deduction| deduction.side == way.side)
        };
        let drawn: Vec<&Way> = ways.iter().filter(|way| way.mark == Mark::Line).collect();
        let all = |mark: Mark| step.marks.iter().all(|deduction| deduction.mark == mark);
        let why = |sides: &[&Way], role: usize| OneWayOnly {
            ledge: sides.iter().any(|way| way.clue[role]),
            point: sides.iter().any(|way| !way.clue[role]),
        };
        let crossings = self.crossings();
        let goes = |from: CellId, to: CellId| crossings.contains(&(from, to));
        if step.marks.len() == 1 && all(Mark::Line) && drawn.len() <= 1 {
            let through = ways.iter().find(marked)?;
            let others: Vec<&Way> = ways
                .iter()
                .filter(|way| way.mark == Mark::Unknown && way.side != through.side)
                .collect();
            for (role, case, name) in [(0, Door::In, "way in"), (1, Door::Out, "way out")] {
                let only = through.can[role]
                    && !others.is_empty()
                    && others.iter().all(|way| !way.can[role])
                    && drawn.iter().all(|way| !way.can[role]);
                if !only {
                    continue;
                }
                // The loop does come in (leave) through the marked side, and
                // a line that is drawn plays the other role.
                let (from, to) = if role == 0 {
                    (through.next, cell)
                } else {
                    (cell, through.next)
                };
                assert!(goes(from, to), "{at}");
                for line in &drawn {
                    let (from, to) = if role == 0 {
                        (cell, line.next)
                    } else {
                        (line.next, cell)
                    };
                    assert!(goes(from, to), "{at}");
                }
                let with = if drawn.is_empty() {
                    ""
                } else {
                    ", a line drawn"
                };
                return Some((
                    format!("cell-patterns: the only {name}{with}"),
                    door(case, !drawn.is_empty(), 1, why(&others, role)),
                ));
            }
            None
        } else if all(Mark::Cross) {
            let &[line] = drawn.as_slice() else {
                return None;
            };
            let crossed: Vec<&Way> = ways.iter().filter(marked).collect();
            if crossed.len() != step.marks.len() {
                return None;
            }
            let cases = [(0, Door::OutTaken, "way out"), (1, Door::InTaken, "way in")];
            for (role, case, name) in cases {
                if line.can[role] || crossed.iter().any(|way| way.can[role]) {
                    continue;
                }
                // The line that is drawn does leave (come into) the cell.
                let (from, to) = if role == 0 {
                    (cell, line.next)
                } else {
                    (line.next, cell)
                };
                assert!(goes(from, to), "{at}");
                return Some((
                    format!("cell-patterns: the {name} is taken"),
                    door(case, true, crossed.len(), why(&crossed, role)),
                ));
            }
            None
        } else {
            None
        }
    }

    /// The cells of a pattern step are one cell, 2×2 cells or 2×3 cells
    /// either way, as its technique has them. The sentence names a number, a
    /// tinted region and a ledge exactly where the block has one: a number
    /// whose four sides are all sides of the block's cells, a region whose
    /// outline or whose inner sides are, a ledge on one of those sides. What
    /// the sentence holds every way to is true of the solution: two lines at
    /// every cell of the block that is not black, none at a black one. And
    /// the step marks sides of the block's cells only.
    fn window(&self, step: &lab_rate::Step) -> (String, Text) {
        let at = &self.at;
        let cells = &step.focus.cells;
        let mut member = vec![false; self.grid.n_cells()];
        for &cell in cells {
            member[cell] = true;
        }
        let places: Vec<(usize, usize)> =
            cells.iter().map(|&cell| self.grid.cell_rc(cell)).collect();
        let span = |of: fn(&(usize, usize)) -> usize| {
            let low = places.iter().map(of).min().expect("a cell");
            let high = places.iter().map(of).max().expect("a cell");
            (low, high - low + 1)
        };
        let ((top, rows), (left, columns)) = (span(|place| place.0), span(|place| place.1));
        let shapes: &[(usize, usize)] = match step.technique {
            Technique::CellPatterns => &[(1, 1)],
            Technique::BlockPatterns => &[(2, 2)],
            _ => &[(2, 3), (3, 2)],
        };
        assert!(shapes.contains(&(rows, columns)), "{at}");
        for r in top..top + rows {
            for c in left..left + columns {
                assert!(member[self.grid.cell(r, c)], "{at}");
            }
        }
        assert_eq!(cells.len(), rows * columns, "{at}");
        assert!(self.puzzle.n_open() > 6, "{at}");

        // A side of the block is a side of one of its cells.
        let mine = |side: &SideId| {
            let (a, b) = self.grid.side_cells(*side);
            member[a] || member[b]
        };
        let whole = |sides: &[SideId]| sides.len() >= 2 && sides.iter().all(mine);
        let (mut numbers, mut region, mut ledge) = (0, false, false);
        // The clues the sentence speaks of are the ones the step names.
        let mut named = Vec::new();
        for (index, clue) in self.puzzle.clues.iter().enumerate() {
            match clue {
                Clue::Post { point, .. } => {
                    let sides: Vec<SideId> = self
                        .grid
                        .point_sides(*point)
                        .into_iter()
                        .flatten()
                        .collect();
                    if whole(&sides) {
                        numbers += 1;
                        named.push(index);
                    }
                }
                Clue::Lake { cells } => {
                    let (outline, inner) = self.sides_around(cells);
                    if whole(&outline) || whole(&inner) {
                        region = true;
                        named.push(index);
                    }
                }
                Clue::OneWay { side, .. } => {
                    if mine(side) {
                        ledge = true;
                        named.push(index);
                    }
                }
                Clue::Wall { .. } | Clue::Arrow { .. } => {}
                Clue::LineCount {
                    vertical, index, ..
                } => {
                    assert!(!whole(&self.grid.line_sides(*vertical, *index)), "{at}");
                }
                Clue::Count { sides, .. } => assert!(!whole(sides), "{at}"),
            }
        }
        let black_cell = cells.iter().any(|&cell| self.puzzle.blocked[cell]);
        assert_eq!(step.focus.clues, named, "{at}");

        for &cell in cells {
            let sides = self.sides_of(cell);
            let lines = sides.iter().filter(|&&side| self.solution[side]).count();
            let needs = if self.puzzle.blocked[cell] { 0 } else { 2 };
            assert_eq!(lines, needs, "{at}");
        }
        for deduction in &step.marks {
            assert!(mine(&deduction.side), "{at}");
        }

        let mut with = Vec::new();
        match numbers {
            0 => {}
            1 => with.push("number"),
            _ => with.push("two numbers"),
        }
        if region {
            with.push("region");
        }
        if ledge {
            with.push("ledge");
        }
        if black_cell {
            with.push("black cell");
        }
        let id = step.technique.id();
        let case = if with.is_empty() {
            id.to_string()
        } else {
            format!("{id}: {}", with.join(", "))
        };
        let seen = Window {
            cells: cells.len(),
            black_cell,
            numbers,
            region,
            ledge,
        };
        let marked = |mark: Mark| {
            let marks = step.marks.iter();
            marks.filter(|deduction| deduction.mark == mark).count()
        };
        (case, window(seen, marked(Mark::Line), marked(Mark::Cross)))
    }

    /// For a band that names line counts: their numbers, in the order of
    /// the clues. The band is the open cells between the grid lines of the
    /// clues, or between the one line and the frame; nothing but those
    /// lines and black cells bounds it, and each line is crossed as often as
    /// its number says.
    fn band_numbers(&self, cells: &[CellId], outline: &[SideId], clues: &[usize]) -> Vec<i64> {
        let at = &self.at;
        let lines: Vec<(bool, usize, i64)> = clues
            .iter()
            .map(|&clue| match self.puzzle.clues[clue] {
                Clue::LineCount { vertical, index, n } => (vertical, index, i64::from(n)),
                ref other => panic!("{at}: a band rests on {other:?}"),
            })
            .collect();
        let vertical = lines[0].0;
        assert!(lines.iter().all(|line| line.0 == vertical), "{at}");
        let place = |cell: CellId| {
            let (r, c) = self.grid.cell_rc(cell);
            if vertical { c } else { r }
        };
        let mut indices: Vec<usize> = lines.iter().map(|line| line.1).collect();
        indices.sort_unstable();
        let between = match indices[..] {
            [only] if place(cells[0]) < only => 0..only,
            [only] => only..self.grid.n(),
            [first, second] => first..second,
            _ => unreachable!("one or two line counts"),
        };
        let band: Vec<CellId> = (0..self.grid.n_cells())
            .filter(|&cell| self.puzzle.is_open(cell) && between.contains(&place(cell)))
            .collect();
        assert_eq!(cells, band, "{at}");
        for &side in outline {
            let on_a_line = indices
                .iter()
                .any(|&index| self.grid.line_sides(vertical, index).contains(&side));
            assert!(on_a_line || self.at_black_cell(side), "{at}");
        }
        for &(_, index, number) in &lines {
            let sides = self.grid.line_sides(vertical, index);
            let crossed = sides.iter().filter(|&&side| self.solution[side]).count();
            assert_eq!(crossed as i64, number, "{at}");
        }
        lines.iter().map(|line| line.2).collect()
    }
}

/// A technique whose steps are shown with its explanation.
fn explained(technique: Technique) -> (String, Text) {
    (technique.id().into(), technique.explanation().into())
}

/// A sentence keeps to the words of the rules: a clue is a number there and
/// a lake a tinted region, and ヒント is the button that shows the sentence.
/// To cross is what the loop does to a side, which is never called a
/// border, and the mark on a side it does not cross is written ×, never
/// called a cross.
pub(super) fn keeps_to_the_words_of_the_rules(note: &Text, at: &str) {
    for word in ["ヒント", "手がかり", "湖"] {
        assert!(!note.ja.contains(word), "{at}: {}", note.ja);
    }
    let en = note.en.to_lowercase();
    for word in ["hint", "clue", "lake"] {
        assert!(!en.contains(word), "{at}: {}", note.en);
    }
    let words: Vec<&str> = en
        .split(|c: char| !c.is_ascii_alphabetic())
        .filter(|word| !word.is_empty())
        .collect();
    let noun = words.windows(2).any(|pair| {
        matches!(pair[0], "a" | "the" | "with") && matches!(pair[1], "cross" | "crosses")
    });
    assert!(!noun && !en.contains("crosses block"), "{at}: {}", note.en);
    // What the loop crosses is a side, at a grid point as anywhere else.
    assert!(!en.contains("border"), "{at}: {}", note.en);
}

/// The most characters a sentence has, in Japanese and in English. A phone
/// shows the sentence with the board, and a longer one pushes the top of
/// the board out of its window. The colour counts are the longest
/// sentences, and these are the lengths they keep to.
const LONGEST: (usize, usize) = (185, 390);

/// A sentence is short enough to stand with the board on a phone.
fn fits_a_phone(note: &Text, at: &str) {
    let (ja, en) = (note.ja.chars().count(), note.en.chars().count());
    assert!(ja <= LONGEST.0, "{at}: {ja} characters, {}", note.ja);
    assert!(en <= LONGEST.1, "{at}: {en} characters, {}", note.en);
}

impl Board<'_> {
    /// The name a step goes by: that of its technique, that of "one way in,
    /// one way out" for a step of "cell-patterns" that this proof finds to
    /// be that argument, or that of the tips of one grid line for a step of
    /// "colour-count" on a band that rests on one line count.
    fn name_of(&self, step: &lab_rate::Step) -> Text {
        let door = step.technique == Technique::CellPatterns && self.door(step).is_some();
        let line = step.technique == Technique::ColourCount
            && step.kind == Some(SubKind::Band)
            && step.focus.clues.len() == 1;
        if door {
            door_name()
        } else if line {
            line_name()
        } else {
            step.technique.name().into()
        }
    }

    /// Proves the sentence `note` of a step that is taken on this board, and
    /// that the step marks open sides as the solution has them; `name` is
    /// what the step goes by. Returns the name of the case.
    fn case_of(&self, step: &lab_rate::Step, name: &Text, note: &Text) -> String {
        let at = &self.at;
        let (case, sentence) = self.prove(step);
        assert_eq!(*note, sentence, "{at}: {case}");
        assert_eq!(*name, self.name_of(step), "{at}: {case}");
        keeps_to_the_words_of_the_rules(note, at);
        fits_a_phone(note, at);
        for deduction in &step.marks {
            let side = deduction.side;
            assert_eq!(self.marks[side], Mark::Unknown, "{at}");
            assert_eq!(deduction.mark == Mark::Line, self.solution[side], "{at}");
        }
        case
    }
}

/// Plays the steps of a puzzle again and proves the sentence of every one;
/// `shown` are the steps as the sample page gets them, of the trace with
/// "colour-count" on the regions of `areas`. Counts the cases in `seen`.
fn prove_puzzle(
    name: &str,
    puzzle: &Puzzle,
    areas: Areas,
    solution: &[bool],
    shown: &[Step],
    seen: &mut BTreeMap<String, usize>,
) {
    let trace = lab_rate::trace_in(puzzle, Cap::FULL, areas);
    assert!(trace.solved, "{name}");
    assert_eq!(trace.steps.len(), shown.len(), "{name}");
    let mut board = Board::new(puzzle, solution);
    board.at = name.to_string();
    let givens = State::new(puzzle);
    for side in 0..board.grid.n_sides() {
        assert_eq!(board.marks[side], givens.mark(side), "{name}: side {side}");
    }
    board.check_solution();
    for (number, (step, shown)) in trace.steps.iter().zip(shown).enumerate() {
        board.at = format!("{name}, step {number} ({})", step.technique.id());
        assert_eq!(shown.id, step.technique.id(), "{}", board.at);
        let case = board.case_of(step, &shown.technique, &shown.note);
        *seen.entry(case).or_default() += 1;
        for deduction in &step.marks {
            board.marks[deduction.side] = deduction.mark;
        }
    }
    let decided = board.marks.iter().all(|&mark| mark != Mark::Unknown);
    assert!(decided, "{name}");
}

/// The cases with the number of their steps, one to a line.
fn table(seen: &BTreeMap<String, usize>) -> String {
    let lines: Vec<String> = seen
        .iter()
        .map(|(case, steps)| format!("{steps:>6}  {case}"))
        .collect();
    lines.join("\n")
}

/// A generated puzzle with its solution, and the regions of "colour-count"
/// in its tier.
struct Made {
    name: String,
    puzzle: Puzzle,
    areas: Areas,
    solution: Vec<bool>,
}

/// Puzzles of every variant on boards of 6, 8 and 10 cells a side, open and
/// with black cells, `boards` of each kind, thinned for every rung of the
/// ladder, and those of line counts for the tier [`LINES`] as well. One-way
/// puzzles of the first rung come in both profiles, with arrows and
/// without.
fn generated(boards: u64) -> Vec<Made> {
    const KINDS: [(usize, usize); 6] = [(6, 0), (6, 2), (8, 0), (8, 2), (10, 0), (10, 4)];
    // Not the seed of the samples.
    const MASTER: u64 = 2;
    let mut made = Vec::new();
    for variant in VariantId::ALL {
        let mut caps = Scale::Named.caps(variant);
        for (n, holes) in KINDS {
            for index in 0..boards {
                let seed = sample_board_seed(MASTER, variant, 0, n, holes, index);
                let lp = board(seed, n, holes).expect("a board");
                for target in 0..caps.len() {
                    let first_one_way = variant == VariantId::OneWay && target == 0;
                    let profiles: &[OneWayProfile] = if first_one_way {
                        &[OneWayProfile::Standard, OneWayProfile::Tutorial]
                    } else {
                        &[OneWayProfile::Standard]
                    };
                    for &oneway_profile in profiles {
                        let options = Options {
                            oneway_profile,
                            ..Options::default()
                        };
                        let seed = thin_seed(seed, variant, target);
                        let thinned = thin_to(variant, &lp, &options, &mut caps, target, seed, 2);
                        made.push(Made {
                            name: format!(
                                "{} {n}x{n} with {holes} black cells, board {index}, rung \
                                 {target}, {oneway_profile:?}",
                                variant.id()
                            ),
                            puzzle: thinned.puzzle,
                            areas: Areas::All,
                            solution: lp.lines.clone(),
                        });
                    }
                }
                if variant == VariantId::Fords {
                    // The tier of lines, above the rungs basic and local.
                    let tiers = [Tier::of_rung(0), Tier::of_rung(1), LINES];
                    let mut caps: Vec<lab_variants::Cap> = tiers
                        .into_iter()
                        .map(|tier| -> lab_variants::Cap {
                            Box::new(move |puzzle: &Puzzle| tier.solves(puzzle))
                        })
                        .collect();
                    let seed = thin_seed(seed, variant, 2);
                    let thinned = thin_to(variant, &lp, &Options::default(), &mut caps, 2, seed, 2);
                    made.push(Made {
                        name: format!(
                            "{} {n}x{n} with {holes} black cells, board {index}, tier {}",
                            variant.id(),
                            LINES.id
                        ),
                        puzzle: thinned.puzzle,
                        areas: LINES.areas,
                        solution: lp.lines.clone(),
                    });
                }
            }
        }
    }
    made
}

/// The cases of the steps of `boards` generated puzzles of each kind.
fn seen_in_generated(boards: u64) -> BTreeMap<String, usize> {
    let mut seen = BTreeMap::new();
    let puzzles = generated(boards);
    for made in &puzzles {
        let (shown, _) = steps(&made.puzzle, made.areas);
        prove_puzzle(
            &made.name,
            &made.puzzle,
            made.areas,
            &made.solution,
            &shown,
            &mut seen,
        );
    }
    println!("{} generated puzzles:\n{}", puzzles.len(), table(&seen));
    seen
}

/// Every case that a step of the generated puzzles is.
///
/// Each step of "two-exits", "count", "junction" and "colour-count", each
/// step of "flow" and "inside-outside" and each step of the pattern
/// techniques has the sentence of a case: none of them falls back on the
/// explanation of its technique. The what-ifs have their own sentence, and
/// the steps of "full-cell", "early-loop" and "two-ways-in" the explanation
/// of the technique.
///
/// What these traces do not have is proved on boards made by hand below:
/// "corner-audit" takes no step in them; no number stands beside a black
/// cell, where the generator puts none; the inner sides of a tinted region
/// never get a cross from its count, because "early-loop" is there first;
/// and that only two sides of an outline are left is rare.
const ON_A_TRACE: [&str; 65] = [
    "block-patterns",
    "block-patterns: ledge",
    "block-patterns: ledge, black cell",
    "block-patterns: number",
    "block-patterns: region",
    "cell-patterns: ledge",
    "cell-patterns: the only way in",
    "cell-patterns: the only way out",
    "cell-patterns: the way in is taken",
    "cell-patterns: the way out is taken",
    "colour-count/band: equal colours, has to leave",
    "colour-count/band: equal colours, two numbers",
    "colour-count/band: unequal colours, two numbers",
    "colour-count/cut: equal colours, has to leave",
    "colour-count/lake: equal colours",
    "colour-count/lake: unequal colours",
    "colour-count/line: equal colours",
    "colour-count/line: unequal colours",
    "colour-count/rectangle: equal colours",
    "colour-count/rectangle: equal colours, has to leave",
    "colour-count/rectangle: unequal colours",
    "count/lake-interior: needs all",
    "count/lake-outline: reached",
    "count/line-count: needs all",
    "count/line-count: needs all beside a black cell",
    "count/line-count: needs all beside a wall",
    "count/line-count: needs all beside a wall and a black cell",
    "count/line-count: reached",
    "count/post: 0",
    "count/post: needs all",
    "count/post: needs all beside a wall",
    "count/post: reached",
    "early-loop",
    "flow/bank: cross",
    "flow/bank: line",
    "flow/one-way",
    "full-cell",
    "inside-outside/bank: cross",
    "inside-outside/bank: cross, black cells",
    "inside-outside/bank: cross, walls",
    "inside-outside/bank: cross, walls and black cells",
    "inside-outside/bank: line",
    "inside-outside/bank: line, black cells",
    "inside-outside/bank: line, walls",
    "inside-outside/bank: line, walls and black cells",
    "inside-outside/one-way",
    "junction: third way",
    "two-exits: black cell + black cell",
    "two-exits: black cell + cross",
    "two-exits: cross + cross",
    "two-exits: frame + black cell",
    "two-exits: frame + cross",
    "two-exits: frame + frame",
    "two-exits: frame + wall",
    "two-exits: wall + black cell",
    "two-exits: wall + cross",
    "two-exits: wall + wall",
    "two-ways-in",
    "what-if",
    "wide-patterns",
    "wide-patterns: ledge",
    "wide-patterns: number",
    "wide-patterns: region",
    "wide-patterns: region, black cell",
    "wide-patterns: two numbers",
];

/// The cases that the larger sample has next to those of [`ON_A_TRACE`].
const RARE: [&str; 4] = [
    "block-patterns: black cell",
    "count/lake-outline: needs all",
    "wide-patterns: ledge, black cell",
    "wide-patterns: number, black cell",
];

#[test]
fn the_sentences_of_the_samples_are_true() {
    let (file, missing) = sample_file(&VariantId::ALL, &PLAN, &LINE_PLAN, &Search::default());
    assert_eq!(missing, Vec::<String>::new());
    let mut seen = BTreeMap::new();
    for sample in &file.samples {
        let tier = Tier::from_id(sample.meta.tier).expect("a tier of the lab");
        prove_puzzle(
            &sample.id,
            &sample.puzzle,
            tier.areas,
            &sample.solution,
            &sample.steps,
            &mut seen,
        );
    }
    println!("{} samples:\n{}", file.samples.len(), table(&seen));
    for case in seen.keys() {
        assert!(ON_A_TRACE.contains(&case.as_str()), "{case}");
    }
}

#[test]
fn the_sentences_of_generated_puzzles_are_true() {
    let seen = seen_in_generated(3);
    let cases: Vec<&str> = seen.keys().map(String::as_str).collect();
    assert_eq!(cases, ON_A_TRACE);
}

#[test]
#[ignore = "a larger sample of the same checks; about a minute"]
fn the_sentences_of_more_generated_puzzles_are_true() {
    let seen = seen_in_generated(24);
    let cases: Vec<&str> = seen.keys().map(String::as_str).collect();
    let mut expected = ON_A_TRACE.to_vec();
    expected.extend(RARE);
    expected.sort_unstable();
    assert_eq!(cases, expected);
    // The sentence of one side of a numbered grid line, with as many cells
    // of each colour and with more of one.
    for colours in ["equal", "unequal"] {
        let case = format!("colour-count/line: {colours} colours");
        assert!(seen[&case] > 0, "{case}");
    }
}

/// The loop of the boards made by hand: it turns round the grid point in
/// the middle of each corner block but the lower ones, where it dips in.
const LOOP: &str = "
    ┌┐┌┐
    │└┘│
    │┌┐│
    └┘└┘";

/// The cases of the steps that one technique has on a board made by hand:
/// `art` draws the loop of the solution, and `marks` are on the board next
/// to the givens. Every step is proved like a step of a trace.
fn asked_alone(
    art: &str,
    clues: Vec<Clue>,
    marks: &[(SideId, Mark)],
    technique: Technique,
) -> Vec<String> {
    let lp = Loop::from_ascii(art).expect("a loop");
    let mut puzzle = Puzzle::new(lp.n, lp.blocked.clone());
    puzzle.clues = clues;
    assert!(lp.satisfies_all(&puzzle), "the loop breaks a clue");
    let mut board = Board::new(&puzzle, &lp.lines);
    let mut state = State::new(&puzzle);
    for &(side, mark) in marks {
        board.marks[side] = mark;
        state.set(side, mark);
    }
    board.at = format!("{technique} alone");
    board.check_solution();
    let steps = all_steps(&puzzle, &board.marks, technique).expect("no clash");
    steps
        .iter()
        .map(|step| {
            let shown = shown_with(&state, step);
            board.case_of(step, &shown.technique, &shown.note)
        })
        .collect()
}

#[test]
fn the_counts_of_a_tinted_region_that_the_traces_miss_are_true() {
    // The region is the 2×2 block in the top left corner. The loop comes
    // into it from below on the left and leaves it to the right.
    let grid = Grid::new(4);
    let region = vec![Clue::Lake {
        cells: vec![0, 1, 4, 5],
    }];
    // Its three lines are drawn; the inner side that is left would close
    // them into a loop.
    let inner = [grid.h_side(0, 0), grid.v_side(0, 0), grid.h_side(0, 1)];
    let lines = inner.map(|side| (side, Mark::Line));
    assert_eq!(
        asked_alone(LOOP, region.clone(), &lines, Technique::Count),
        ["count/lake-interior: reached"]
    );
    // Two of the four sides of its outline have a cross.
    let crosses = [grid.v_side(0, 1), grid.h_side(1, 1)].map(|side| (side, Mark::Cross));
    assert_eq!(
        asked_alone(LOOP, region, &crosses, Technique::Count),
        ["count/lake-outline: needs all"]
    );
}

#[test]
fn a_number_beside_a_black_cell_says_why_fewer_sides_are_open() {
    // Both numbers are 1, each with one open side: the other sides at the
    // first are sides of the black cells, and so are two at the second,
    // whose last one is a wall.
    let grid = Grid::new(4);
    let art = "
        ##┌┐
        ┌┐││
        │└┘│
        └──┘";
    let clues = vec![
        Clue::Post {
            point: grid.point(1, 1),
            n: 1,
        },
        Clue::Post {
            point: grid.point(1, 2),
            n: 1,
        },
        Clue::Wall {
            side: grid.v_side(1, 1),
        },
    ];
    assert_eq!(
        asked_alone(art, clues, &[], Technique::Count),
        [
            "count/post: needs all beside a black cell",
            "count/post: needs all beside a wall and a black cell"
        ]
    );
}

#[test]
fn corner_audit_bars_a_ledge_with_the_sentence_of_the_other_two() {
    // The loop turns round the grid point (1, 1) in the top left corner, so
    // that point is inside. Before a line is drawn only the rule of
    // "corner-audit" knows it: two opposite corners of the corner cell are on
    // the frame. Going east over the ledge would have the point on the left.
    let grid = Grid::new(4);
    let ledge = vec![Clue::OneWay {
        side: grid.v_side(1, 0),
        forward: true,
    }];
    for technique in [Technique::Flow, Technique::InsideOutside] {
        assert!(asked_alone(LOOP, ledge.clone(), &[], technique).is_empty());
    }
    let cases = asked_alone(LOOP, ledge, &[], Technique::CornerAudit);
    let barred = cases.iter().filter(|case| *case == "corner-audit/one-way");
    assert_eq!(barred.count(), 1, "{cases:?}");
    // Its other steps are lines between an inside point and the frame.
    let banks = cases.iter().filter(|case| *case == "corner-audit/bank");
    assert_eq!(banks.count(), cases.len() - 1, "{cases:?}");
}
