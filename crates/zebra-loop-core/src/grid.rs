//! Ids for the cells, sides, points and grid lines of an `n`×`n` board.

use std::fmt;

/// `r * n + c`.
pub type CellId = usize;
/// Vertical sides first (`r * (n - 1) + c`), then horizontal ones
/// (`n * (n - 1) + r * n + c`).
pub type SideId = usize;
/// `pr * (n + 1) + pc`; point `(pr, pc)` is the top-left corner of cell `(pr, pc)`.
pub type PointId = usize;

/// Largest supported board size.
pub const MAX_N: usize = 16;

/// A compass direction on the board; rows grow to the south, columns to the east.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Dir {
    /// To the row above.
    N,
    /// To the next column.
    E,
    /// To the row below.
    S,
    /// To the column before.
    W,
}

impl Dir {
    /// The four directions, clockwise from north.
    pub const ALL: [Dir; 4] = [Dir::N, Dir::E, Dir::S, Dir::W];

    /// Position in [`Dir::ALL`].
    pub fn index(self) -> usize {
        match self {
            Dir::N => 0,
            Dir::E => 1,
            Dir::S => 2,
            Dir::W => 3,
        }
    }

    /// The direction that leads back.
    pub fn opposite(self) -> Dir {
        match self {
            Dir::N => Dir::S,
            Dir::E => Dir::W,
            Dir::S => Dir::N,
            Dir::W => Dir::E,
        }
    }

    /// `(row delta, column delta)`.
    pub fn delta(self) -> (isize, isize) {
        match self {
            Dir::N => (-1, 0),
            Dir::E => (0, 1),
            Dir::S => (1, 0),
            Dir::W => (0, -1),
        }
    }
}

/// A full grid line, from frame to frame, between two columns or two rows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(from = "crate::serde_forms::Object<crate::serde_forms::LineForm>")
)]
pub struct Line {
    /// True for a line between two columns, false for one between two rows.
    pub vertical: bool,
    /// In `1..n`: the line separates columns (or rows) `index - 1` and `index`.
    pub index: usize,
}

impl fmt::Display for Line {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let kind = if self.vertical {
            "vertical"
        } else {
            "horizontal"
        };
        write!(f, "{kind} line {}", self.index)
    }
}

/// The id arithmetic of an `n`×`n` board. Cheap to copy; holds no tables.
///
/// The functions that take the id of a cell, side or point, or a row and a
/// column, expect one that is on the board. Only builds with debug assertions
/// check that, and panic; in other builds the result for anything else means
/// nothing, though it can look like an id of the board. Three functions differ:
/// [`Grid::side_between`] has no side for a cell off the board, and
/// [`Grid::line_position`] and [`Grid::line_sides`] check their grid line in
/// every build.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Grid {
    n: usize,
}

impl Grid {
    /// The ids of a board of size `n`. For a size that comes from outside the
    /// program there is [`Grid::try_new`].
    ///
    /// # Panics
    /// If `n` is not in `2..=MAX_N`.
    pub fn new(n: usize) -> Grid {
        Grid::try_new(n).unwrap_or_else(|error| panic!("{error}"))
    }

    /// The ids of a board of size `n`, or an error if `n` is not in `2..=MAX_N`.
    pub fn try_new(n: usize) -> Result<Grid, SizeError> {
        if (2..=MAX_N).contains(&n) {
            Ok(Grid { n })
        } else {
            Err(SizeError(n))
        }
    }

    /// The board size: number of rows, and of columns.
    pub fn n(&self) -> usize {
        self.n
    }

    // ----- cells -----

    /// Number of cells.
    pub fn n_cells(&self) -> usize {
        self.n * self.n
    }

    /// The cell in row `r` and column `c`.
    pub fn cell(&self, r: usize, c: usize) -> CellId {
        debug_assert!(r < self.n && c < self.n);
        r * self.n + c
    }

    /// `(row, column)` of a cell.
    pub fn cell_rc(&self, cell: CellId) -> (usize, usize) {
        debug_assert!(cell < self.n_cells());
        (cell / self.n, cell % self.n)
    }

    /// Chessboard colour: dark when `row + column` is even.
    pub fn is_dark(&self, cell: CellId) -> bool {
        let (r, c) = self.cell_rc(cell);
        (r + c) % 2 == 0
    }

    /// The neighbouring cell in direction `d`, if it is on the board.
    pub fn neighbor(&self, cell: CellId, d: Dir) -> Option<CellId> {
        let (r, c) = self.cell_rc(cell);
        match d {
            Dir::N => (r > 0).then(|| self.cell(r - 1, c)),
            Dir::E => (c + 1 < self.n).then(|| self.cell(r, c + 1)),
            Dir::S => (r + 1 < self.n).then(|| self.cell(r + 1, c)),
            Dir::W => (c > 0).then(|| self.cell(r, c - 1)),
        }
    }

    /// The side of `cell` in direction `d`; `None` on the outer frame.
    pub fn cell_side(&self, cell: CellId, d: Dir) -> Option<SideId> {
        let (r, c) = self.cell_rc(cell);
        match d {
            Dir::N => (r > 0).then(|| self.h_side(r - 1, c)),
            Dir::E => (c + 1 < self.n).then(|| self.v_side(r, c)),
            Dir::S => (r + 1 < self.n).then(|| self.h_side(r, c)),
            Dir::W => (c > 0).then(|| self.v_side(r, c - 1)),
        }
    }

    /// The up to four sides of `cell`, indexed like [`Dir::ALL`] (N, E, S, W).
    pub fn cell_sides(&self, cell: CellId) -> [Option<SideId>; 4] {
        Dir::ALL.map(|d| self.cell_side(cell, d))
    }

    /// The four corners of `cell`: NW, NE, SE, SW (clockwise from the top left).
    pub fn cell_points(&self, cell: CellId) -> [PointId; 4] {
        let (r, c) = self.cell_rc(cell);
        [
            self.point(r, c),
            self.point(r, c + 1),
            self.point(r + 1, c + 1),
            self.point(r + 1, c),
        ]
    }

    /// The side shared by two neighbouring cells; `None` if the cells are not
    /// neighbours or one of them is not on the board.
    pub fn side_between(&self, a: CellId, b: CellId) -> Option<SideId> {
        if a >= self.n_cells() {
            return None;
        }
        // Every neighbour of `a` is on the board, so a `b` off it matches none.
        Dir::ALL
            .into_iter()
            .find(|&d| self.neighbor(a, d) == Some(b))
            .and_then(|d| self.cell_side(a, d))
    }

    // ----- sides -----

    /// Number of sides.
    pub fn n_sides(&self) -> usize {
        2 * self.n * (self.n - 1)
    }

    /// Number of vertical sides, which is also the id of the first horizontal side.
    pub fn n_v_sides(&self) -> usize {
        self.n * (self.n - 1)
    }

    /// The vertical side between cells `(r, c)` and `(r, c + 1)`.
    pub fn v_side(&self, r: usize, c: usize) -> SideId {
        debug_assert!(r < self.n && c + 1 < self.n);
        r * (self.n - 1) + c
    }

    /// The horizontal side between cells `(r, c)` and `(r + 1, c)`.
    pub fn h_side(&self, r: usize, c: usize) -> SideId {
        debug_assert!(r + 1 < self.n && c < self.n);
        self.n_v_sides() + r * self.n + c
    }

    /// A vertical side separates two cells of one row (a horizontal step crosses it).
    pub fn is_v_side(&self, side: SideId) -> bool {
        debug_assert!(side < self.n_sides());
        side < self.n_v_sides()
    }

    /// `(is_vertical, r, c)` as passed to [`Grid::v_side`] or [`Grid::h_side`].
    pub fn side_rc(&self, side: SideId) -> (bool, usize, usize) {
        if self.is_v_side(side) {
            (true, side / (self.n - 1), side % (self.n - 1))
        } else {
            let k = side - self.n_v_sides();
            (false, k / self.n, k % self.n)
        }
    }

    /// The two cells a side separates: `(west, east)` or `(north, south)`.
    /// The first one is where the side's *forward* direction starts.
    pub fn side_cells(&self, side: SideId) -> (CellId, CellId) {
        match self.side_rc(side) {
            (true, r, c) => (self.cell(r, c), self.cell(r, c + 1)),
            (false, r, c) => (self.cell(r, c), self.cell(r + 1, c)),
        }
    }

    /// The two end points of a side: `(top, bottom)` for a vertical side,
    /// `(left, right)` for a horizontal one.
    pub fn side_points(&self, side: SideId) -> (PointId, PointId) {
        match self.side_rc(side) {
            (true, r, c) => (self.point(r, c + 1), self.point(r + 1, c + 1)),
            (false, r, c) => (self.point(r + 1, c), self.point(r + 1, c + 1)),
        }
    }

    /// Of a side's two end points, the one that is **inside** the loop when the
    /// loop crosses the side in the forward direction (clockwise reading: the
    /// inside is on the right of the direction of travel). The other end point is
    /// then outside. For a backward crossing the roles are swapped.
    pub fn side_right_point(&self, side: SideId) -> PointId {
        let (a, b) = self.side_points(side);
        // Going east across a vertical side the right hand points south (bottom);
        // going south across a horizontal side it points west (left).
        if self.is_v_side(side) { b } else { a }
    }

    /// The end point of `side` that is not [`Grid::side_right_point`].
    pub fn side_left_point(&self, side: SideId) -> PointId {
        let (a, b) = self.side_points(side);
        if self.is_v_side(side) { a } else { b }
    }

    // ----- grid lines -----

    /// Number of grid lines, `n - 1` vertical and `n - 1` horizontal ones.
    pub fn n_lines(&self) -> usize {
        2 * (self.n - 1)
    }

    /// All grid lines: the vertical ones by index, then the horizontal ones.
    pub fn lines(&self) -> impl Iterator<Item = Line> + use<> {
        let n = self.n;
        [true, false]
            .into_iter()
            .flat_map(move |vertical| (1..n).map(move |index| Line { vertical, index }))
    }

    /// The position of `line` in [`Grid::lines`].
    ///
    /// # Panics
    /// If the board has no such line.
    pub fn line_position(&self, line: Line) -> usize {
        self.assert_line(line);
        let first = if line.vertical { 0 } else { self.n - 1 };
        first + line.index - 1
    }

    /// The `n` sides lying on `line`, from top to bottom or from left to right.
    ///
    /// # Panics
    /// If the board has no such line.
    pub fn line_sides(&self, line: Line) -> impl Iterator<Item = SideId> + use<> {
        self.assert_line(line);
        let grid = *self;
        (0..grid.n).map(move |k| {
            if line.vertical {
                grid.v_side(k, line.index - 1)
            } else {
                grid.h_side(line.index - 1, k)
            }
        })
    }

    fn assert_line(&self, line: Line) {
        assert!(
            (1..self.n).contains(&line.index),
            "{line} is not on a board of size {}",
            self.n
        );
    }

    // ----- points -----

    /// Number of points.
    pub fn n_points(&self) -> usize {
        (self.n + 1) * (self.n + 1)
    }

    /// The point in row `pr` and column `pc`, both in `0..=n`.
    pub fn point(&self, pr: usize, pc: usize) -> PointId {
        debug_assert!(pr <= self.n && pc <= self.n);
        pr * (self.n + 1) + pc
    }

    /// `(row, column)` of a point, both in `0..=n`.
    pub fn point_rc(&self, point: PointId) -> (usize, usize) {
        debug_assert!(point < self.n_points());
        (point / (self.n + 1), point % (self.n + 1))
    }

    /// Points on the outer frame are always outside the loop.
    pub fn is_border_point(&self, point: PointId) -> bool {
        let (pr, pc) = self.point_rc(point);
        pr == 0 || pc == 0 || pr == self.n || pc == self.n
    }

    /// The up to four sides that meet at `point`, indexed like [`Dir::ALL`]: the
    /// side running north from the point, then east, south and west. Segments of
    /// the outer frame are `None`.
    pub fn point_sides(&self, point: PointId) -> [Option<SideId>; 4] {
        let (pr, pc) = self.point_rc(point);
        let n = self.n;
        let col_inner = pc >= 1 && pc < n;
        let row_inner = pr >= 1 && pr < n;
        [
            (col_inner && pr >= 1).then(|| self.v_side(pr - 1, pc - 1)),
            (row_inner && pc < n).then(|| self.h_side(pr - 1, pc)),
            (col_inner && pr < n).then(|| self.v_side(pr, pc - 1)),
            (row_inner && pc >= 1).then(|| self.h_side(pr - 1, pc - 1)),
        ]
    }

    /// The neighbouring point in direction `d` along the grid lines.
    pub fn point_neighbor(&self, point: PointId, d: Dir) -> Option<PointId> {
        let (pr, pc) = self.point_rc(point);
        match d {
            Dir::N => (pr > 0).then(|| self.point(pr - 1, pc)),
            Dir::E => (pc < self.n).then(|| self.point(pr, pc + 1)),
            Dir::S => (pr < self.n).then(|| self.point(pr + 1, pc)),
            Dir::W => (pc > 0).then(|| self.point(pr, pc - 1)),
        }
    }

    /// The up to four cells around `point`: NW, NE, SE, SW.
    pub fn point_cells(&self, point: PointId) -> [Option<CellId>; 4] {
        let (pr, pc) = self.point_rc(point);
        let n = self.n;
        [
            (pr >= 1 && pc >= 1).then(|| self.cell(pr - 1, pc - 1)),
            (pr >= 1 && pc < n).then(|| self.cell(pr - 1, pc)),
            (pr < n && pc < n).then(|| self.cell(pr, pc)),
            (pr < n && pc >= 1).then(|| self.cell(pr, pc - 1)),
        ]
    }
}

/// The number is not a board size: it is not in `2..=MAX_N`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SizeError(pub usize);

impl fmt::Display for SizeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "board size {} is not in 2..={MAX_N}", self.0)
    }
}

impl std::error::Error for SizeError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts() {
        let g = Grid::new(6);
        assert_eq!(g.n_cells(), 36);
        assert_eq!(g.n_sides(), 60);
        assert_eq!(g.n_points(), 49);
        assert_eq!(g.n_lines(), 10);
    }

    #[test]
    fn side_ids_round_trip() {
        for n in 2..=8 {
            let g = Grid::new(n);
            let mut seen = vec![false; g.n_sides()];
            for r in 0..n {
                for c in 0..n - 1 {
                    let s = g.v_side(r, c);
                    assert_eq!(g.side_rc(s), (true, r, c));
                    assert_eq!(g.side_cells(s), (g.cell(r, c), g.cell(r, c + 1)));
                    assert!(!std::mem::replace(&mut seen[s], true));
                }
            }
            for r in 0..n - 1 {
                for c in 0..n {
                    let s = g.h_side(r, c);
                    assert_eq!(g.side_rc(s), (false, r, c));
                    assert_eq!(g.side_cells(s), (g.cell(r, c), g.cell(r + 1, c)));
                    assert!(!std::mem::replace(&mut seen[s], true));
                }
            }
            assert!(seen.into_iter().all(|x| x));
        }
    }

    #[test]
    fn cell_sides_match_neighbors() {
        let g = Grid::new(5);
        for cell in 0..g.n_cells() {
            for d in Dir::ALL {
                match (g.neighbor(cell, d), g.cell_side(cell, d)) {
                    (Some(other), Some(side)) => {
                        let (a, b) = g.side_cells(side);
                        assert!((a, b) == (cell, other) || (a, b) == (other, cell));
                        assert_eq!(g.side_between(cell, other), Some(side));
                        assert_eq!(g.cell_side(other, d.opposite()), Some(side));
                        // Both end points of the side are corners of both cells.
                        let (p, q) = g.side_points(side);
                        for x in [cell, other] {
                            let corners = g.cell_points(x);
                            assert!(corners.contains(&p) && corners.contains(&q));
                        }
                    }
                    (None, None) => {}
                    other => panic!("mismatch at cell {cell} {d:?}: {other:?}"),
                }
            }
        }
    }

    #[test]
    fn a_cell_off_the_board_shares_no_side() {
        let g = Grid::new(4);
        // Cell 16 would be below cell 12.
        for off in [16, 17, usize::MAX] {
            for cell in [0, 12, 15, off] {
                assert_eq!(g.side_between(cell, off), None, "{cell} and {off}");
                assert_eq!(g.side_between(off, cell), None, "{off} and {cell}");
            }
        }
    }

    #[test]
    fn directions_agree_with_each_other() {
        for (index, d) in Dir::ALL.into_iter().enumerate() {
            assert_eq!(d.index(), index);
            // Clockwise: the opposite direction is two further on.
            assert_eq!(d.opposite(), Dir::ALL[(index + 2) % 4]);
        }
        let g = Grid::new(4);
        for cell in 0..g.n_cells() {
            let (r, c) = g.cell_rc(cell);
            assert_eq!(g.cell(r, c), cell);
            assert_eq!(g.cell_sides(cell), Dir::ALL.map(|d| g.cell_side(cell, d)));
            for d in Dir::ALL {
                let (dr, dc) = d.delta();
                let on_board = |x: usize, dx| x.checked_add_signed(dx).filter(|&x| x < 4);
                let next = on_board(r, dr).zip(on_board(c, dc));
                assert_eq!(g.neighbor(cell, d), next.map(|(r, c)| g.cell(r, c)));
            }
        }
    }

    #[test]
    fn points_have_no_neighbours_beyond_the_frame() {
        let g = Grid::new(3);
        let around = |pr, pc| Dir::ALL.map(|d| g.point_neighbor(g.point(pr, pc), d));
        let at = |pr, pc| Some(g.point(pr, pc));
        assert_eq!(around(0, 0), [None, at(0, 1), at(1, 0), None]);
        assert_eq!(around(3, 3), [at(2, 3), None, None, at(3, 2)]);
    }

    #[test]
    fn points_on_the_frame_are_border_points() {
        let g = Grid::new(3);
        let inner: Vec<PointId> = (0..g.n_points())
            .filter(|&p| !g.is_border_point(p))
            .collect();
        assert_eq!(inner, [5, 6, 9, 10]);
    }

    #[test]
    fn point_sides_match_side_points() {
        for n in 2..=7 {
            let g = Grid::new(n);
            let mut uses = vec![0; g.n_sides()];
            for p in 0..g.n_points() {
                for d in Dir::ALL {
                    if let Some(s) = g.point_sides(p)[d.index()] {
                        uses[s] += 1;
                        let (a, b) = g.side_points(s);
                        let other = if a == p { b } else { a };
                        assert!(a == p || b == p);
                        assert_eq!(g.point_neighbor(p, d), Some(other));
                        // Seen from the other end, the same side lies the opposite way.
                        assert_eq!(g.point_sides(other)[d.opposite().index()], Some(s));
                        // A north/south side is vertical, an east/west side horizontal.
                        assert_eq!(g.is_v_side(s), matches!(d, Dir::N | Dir::S));
                    }
                }
            }
            assert!(uses.into_iter().all(|u| u == 2));
            // Interior points have all four sides; frame corners have none.
            assert!(g.point_sides(g.point(1, 1)).iter().all(Option::is_some));
            assert!(g.point_sides(g.point(0, 0)).iter().all(Option::is_none));
        }
    }

    #[test]
    fn point_cells_and_cell_points_agree() {
        let g = Grid::new(4);
        for cell in 0..g.n_cells() {
            let corners = g.cell_points(cell);
            // NW corner sees the cell to its south-east, and so on round the cell.
            assert_eq!(g.point_cells(corners[0])[2], Some(cell));
            assert_eq!(g.point_cells(corners[1])[3], Some(cell));
            assert_eq!(g.point_cells(corners[2])[0], Some(cell));
            assert_eq!(g.point_cells(corners[3])[1], Some(cell));
        }
    }

    #[test]
    fn left_and_right_points() {
        let g = Grid::new(3);
        // Going east across the side between (0,0) and (0,1): right hand is south.
        let s = g.v_side(0, 0);
        assert_eq!(g.side_right_point(s), g.point(1, 1));
        assert_eq!(g.side_left_point(s), g.point(0, 1));
        // Going south across the side between (0,0) and (1,0): right hand is west.
        let s = g.h_side(0, 0);
        assert_eq!(g.side_right_point(s), g.point(1, 0));
        assert_eq!(g.side_left_point(s), g.point(1, 1));
    }

    #[test]
    fn line_sides_cover_each_side_once() {
        for n in 2..=MAX_N {
            let g = Grid::new(n);
            let mut uses = vec![0; g.n_sides()];
            for line in g.lines() {
                let sides: Vec<SideId> = g.line_sides(line).collect();
                assert_eq!(sides.len(), n);
                assert!(sides.is_sorted());
                for s in sides {
                    let (vertical, r, c) = g.side_rc(s);
                    assert_eq!(vertical, line.vertical);
                    // The line runs just after the first cell of each of its sides.
                    assert_eq!(if vertical { c } else { r } + 1, line.index);
                    uses[s] += 1;
                }
            }
            assert!(uses.into_iter().all(|u| u == 1));
        }
    }

    #[test]
    fn lines_are_listed_vertical_first() {
        let g = Grid::new(4);
        let names: Vec<String> = g.lines().map(|line| line.to_string()).collect();
        assert_eq!(
            names,
            [
                "vertical line 1",
                "vertical line 2",
                "vertical line 3",
                "horizontal line 1",
                "horizontal line 2",
                "horizontal line 3",
            ]
        );
        for n in 2..=MAX_N {
            let g = Grid::new(n);
            assert_eq!(g.lines().count(), g.n_lines());
            for (position, line) in g.lines().enumerate() {
                assert_eq!(g.line_position(line), position);
            }
        }
    }

    #[test]
    #[should_panic(expected = "vertical line 4 is not on a board of size 4")]
    fn a_line_off_the_board_has_no_position() {
        // Without the check it would be taken for the first horizontal line.
        Grid::new(4).line_position(Line {
            vertical: true,
            index: 4,
        });
    }

    #[test]
    #[should_panic(expected = "horizontal line 0 is not on a board of size 4")]
    fn a_line_off_the_board_has_no_sides() {
        let _ = Grid::new(4).line_sides(Line {
            vertical: false,
            index: 0,
        });
    }

    #[test]
    fn cells_are_dark_where_row_and_column_add_up_to_an_even_number() {
        let g = Grid::new(3);
        let dark: Vec<CellId> = (0..9).filter(|&c| g.is_dark(c)).collect();
        assert_eq!(dark, [0, 2, 4, 6, 8]);
    }

    #[test]
    fn a_size_can_be_tried() {
        for n in 2..=16 {
            assert_eq!(Grid::try_new(n), Ok(Grid::new(n)));
            assert_eq!(Grid::new(n).n(), n);
        }
        for n in [0, 1, 17, usize::MAX] {
            assert_eq!(Grid::try_new(n), Err(SizeError(n)));
        }
        assert_eq!(SizeError(17).to_string(), "board size 17 is not in 2..=16");
    }

    #[test]
    #[should_panic(expected = "board size 17 is not in 2..=16")]
    fn boards_have_a_largest_size() {
        Grid::new(17);
    }

    #[test]
    #[should_panic(expected = "board size 1 is not in 2..=16")]
    fn boards_have_a_smallest_size() {
        Grid::new(1);
    }
}
