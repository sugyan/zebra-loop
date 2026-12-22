//! Boards as the frontier method sees them.

use zebra_loop_core::{CellId, Grid, Puzzle, SideId};

/// A board whose loops can be counted: black cells and a state per side.
///
/// A side is *free* (the loop may cross it), *forbidden* (the loop must not cross
/// it) or *forced* (the loop must cross it). A side of a black cell can never be
/// crossed, forbidden or not. Forbidding and forcing only add up: a side that is
/// forced but cannot be crossed, because it is forbidden as well or because it is a
/// side of a black cell, leaves the field without any loop.
///
/// Cells and sides are numbered as in [`Grid`].
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Field {
    grid: Grid,
    /// Per cell.
    black: Vec<bool>,
    /// Per side.
    forbidden: Vec<bool>,
    /// Per side.
    forced: Vec<bool>,
}

impl Field {
    /// A field without black cells whose sides are all free.
    ///
    /// # Panics
    /// If `n` is not in `2..=MAX_N`.
    pub fn open(n: usize) -> Field {
        Field::with_black(n, vec![false; Grid::new(n).n_cells()])
    }

    /// A field from one flag per cell, true if black. All sides are free.
    ///
    /// # Panics
    /// If `n` is not in `2..=MAX_N` or `black` does not have `n * n` entries.
    pub fn with_black(n: usize, black: Vec<bool>) -> Field {
        let grid = Grid::new(n);
        assert_eq!(black.len(), grid.n_cells(), "black must have n*n entries");
        Field {
            grid,
            black,
            forbidden: vec![false; grid.n_sides()],
            forced: vec![false; grid.n_sides()],
        }
    }

    /// The black cells of a puzzle, and its walls as forbidden sides. The line
    /// counts are ignored, so the loops of the field are a superset of the
    /// solutions of the puzzle.
    pub fn from_puzzle(puzzle: &Puzzle) -> Field {
        let mut field = Field::with_black(puzzle.n(), puzzle.black_flags().to_vec());
        for side in puzzle.walls() {
            field.forbid(side);
        }
        field
    }

    /// Forbids the loop to cross `side`.
    ///
    /// # Panics
    /// If the board has no such side.
    pub fn forbid(&mut self, side: SideId) {
        self.assert_side(side);
        self.forbidden[side] = true;
    }

    /// Makes the loop cross `side`.
    ///
    /// # Panics
    /// If the board has no such side.
    pub fn force(&mut self, side: SideId) {
        self.assert_side(side);
        self.forced[side] = true;
    }

    /// The board size.
    pub fn n(&self) -> usize {
        self.grid.n()
    }

    /// The ids of the board.
    pub fn grid(&self) -> Grid {
        self.grid
    }

    /// Whether `cell` is black: the loop may not enter it.
    pub fn is_black(&self, cell: CellId) -> bool {
        self.black[cell]
    }

    /// The black cells, ascending.
    pub fn black_cells(&self) -> impl Iterator<Item = CellId> {
        (0..self.black.len()).filter(|&cell| self.black[cell])
    }

    /// One flag per cell, true if black, as [`Field::with_black`] takes them.
    pub fn black_flags(&self) -> &[bool] {
        &self.black
    }

    /// The number of cells the loop has to visit.
    pub fn n_open(&self) -> usize {
        self.black.iter().filter(|&&black| !black).count()
    }

    /// Whether `side` has been forbidden. A side of a black cell is not forbidden
    /// by that alone.
    pub fn is_forbidden(&self, side: SideId) -> bool {
        self.forbidden[side]
    }

    /// Whether `side` has been forced.
    pub fn is_forced(&self, side: SideId) -> bool {
        self.forced[side]
    }

    /// Whether the loop could cross `side` at all: both of its cells are open and
    /// it is not forbidden.
    pub(crate) fn side_is_usable(&self, side: SideId) -> bool {
        let (a, b) = self.grid.side_cells(side);
        !self.forbidden[side] && !self.black[a] && !self.black[b]
    }

    fn assert_side(&self, side: SideId) {
        assert!(
            side < self.grid.n_sides(),
            "side {side} is not on a board of size {}",
            self.n()
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sides(field: &Field, has: impl Fn(&Field, SideId) -> bool) -> Vec<SideId> {
        (0..field.grid().n_sides())
            .filter(|&side| has(field, side))
            .collect()
    }

    #[test]
    fn open_fields_have_free_sides_only() {
        let field = Field::open(5);
        assert_eq!((field.n(), field.grid()), (5, Grid::new(5)));
        assert_eq!(field.n_open(), 25);
        assert!((0..25).all(|cell| !field.is_black(cell)));

        let mut black = vec![false; 9];
        black[4] = true;
        let field = Field::with_black(3, black);
        assert_eq!(field.n_open(), 8);
        assert!((0..9).all(|cell| field.is_black(cell) == (cell == 4)));
        assert_eq!(field.black_cells().collect::<Vec<_>>(), [4]);
        assert_eq!(field, Field::with_black(3, field.black_flags().to_vec()));
        assert_eq!(sides(&field, Field::is_forbidden), []);
        assert_eq!(sides(&field, Field::is_forced), []);
    }

    #[test]
    fn forbidding_and_forcing_add_up() {
        let mut field = Field::open(3);
        field.forbid(2);
        field.forbid(7);
        field.force(7);
        field.force(11);
        field.forbid(11);
        assert_eq!(sides(&field, Field::is_forbidden), [2, 7, 11]);
        assert_eq!(sides(&field, Field::is_forced), [7, 11]);
    }

    #[test]
    fn usable_sides_avoid_black_cells_and_forbidden_sides() {
        let grid = Grid::new(3);
        let mut black = vec![false; 9];
        black[grid.cell(1, 1)] = true;
        let mut field = Field::with_black(3, black);
        field.forbid(grid.v_side(0, 0));
        let expected = [
            grid.v_side(0, 1),
            grid.v_side(2, 0),
            grid.v_side(2, 1),
            grid.h_side(0, 0),
            grid.h_side(0, 2),
            grid.h_side(1, 0),
            grid.h_side(1, 2),
        ];
        assert_eq!(sides(&field, Field::side_is_usable), expected);
    }

    #[test]
    fn walls_are_forbidden_and_counts_are_ignored() {
        let grid = Grid::new(4);
        let black = [grid.cell(3, 0), grid.cell(3, 1)];
        let walls = [grid.v_side(1, 1), grid.h_side(0, 3)];
        let counts = [Some(2), None, Some(4)];
        let puzzle = Puzzle::from_ids(4, &black, &walls, &counts, &counts).unwrap();

        let field = Field::from_puzzle(&puzzle);
        assert_eq!((field.n(), field.n_open()), (4, 14));
        assert!((0..16).all(|cell| field.is_black(cell) == black.contains(&cell)));
        assert_eq!(sides(&field, Field::is_forbidden), walls);
        assert_eq!(sides(&field, Field::is_forced), []);
    }

    #[test]
    fn a_puzzle_without_clues_is_a_field_with_black_cells() {
        let puzzle = Puzzle::from_ids(5, &[7], &[], &[None; 4], &[None; 4]).unwrap();
        let mut black = vec![false; 25];
        black[7] = true;
        assert_eq!(Field::from_puzzle(&puzzle), Field::with_black(5, black));
    }

    #[test]
    #[should_panic(expected = "black must have n*n entries")]
    fn there_must_be_one_flag_per_cell() {
        Field::with_black(4, vec![false; 15]);
    }

    #[test]
    #[should_panic(expected = "board size 17 is not in 2..=16")]
    fn the_size_is_limited() {
        Field::open(17);
    }

    #[test]
    #[should_panic(expected = "side 24 is not on a board of size 4")]
    fn only_sides_of_the_board_can_be_forbidden() {
        Field::open(4).forbid(24);
    }

    #[test]
    #[should_panic(expected = "side 24 is not on a board of size 4")]
    fn only_sides_of_the_board_can_be_forced() {
        Field::open(4).force(24);
    }
}
