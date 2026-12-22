//! Properties that hold on boards too large for exhaustive search: the symmetries
//! of the square and the split of the loops by one side.

mod common;

use common::{black_in, black_of, lines_of};
use zebra_loop_core::{CellId, Grid, Rng64, SideId, Solution, sub_seed};
use zebra_loop_sampler::{Field, LoopTable, count_loops, sample_black};

/// One of the eight symmetries of the square, as a map on `(row, column)`.
#[derive(Clone, Copy, Debug)]
struct Symmetry {
    transpose: bool,
    flip_rows: bool,
    flip_columns: bool,
}

impl Symmetry {
    fn all() -> Vec<Symmetry> {
        let mut all = Vec::new();
        for transpose in [false, true] {
            for flip_rows in [false, true] {
                for flip_columns in [false, true] {
                    all.push(Symmetry {
                        transpose,
                        flip_rows,
                        flip_columns,
                    });
                }
            }
        }
        all
    }

    fn cell(self, grid: Grid, cell: CellId) -> CellId {
        let n = grid.n();
        let (mut r, mut c) = grid.cell_rc(cell);
        if self.transpose {
            (r, c) = (c, r);
        }
        if self.flip_rows {
            r = n - 1 - r;
        }
        if self.flip_columns {
            c = n - 1 - c;
        }
        grid.cell(r, c)
    }

    fn side(self, grid: Grid, side: SideId) -> SideId {
        let (a, b) = grid.side_cells(side);
        grid.side_between(self.cell(grid, a), self.cell(grid, b))
            .expect("neighbours stay neighbours")
    }

    fn cells(self, grid: Grid, flags: &[bool]) -> Vec<bool> {
        let mut image = vec![false; flags.len()];
        for (cell, &flag) in flags.iter().enumerate() {
            image[self.cell(grid, cell)] = flag;
        }
        image
    }

    fn sides(self, grid: Grid, flags: &[bool]) -> Vec<bool> {
        let mut image = vec![false; flags.len()];
        for (side, &flag) in flags.iter().enumerate() {
            image[self.side(grid, side)] = flag;
        }
        image
    }

    fn field(self, field: &Field) -> Field {
        let grid = field.grid();
        let mut image = Field::with_black(field.n(), self.cells(grid, &black_of(field)));
        for side in 0..grid.n_sides() {
            if field.is_forbidden(side) {
                image.forbid(self.side(grid, side));
            }
            if field.is_forced(side) {
                image.force(self.side(grid, side));
            }
        }
        image
    }

    fn solution(self, solution: &Solution) -> Solution {
        let grid = solution.grid();
        let black = self.cells(grid, &black_in(solution));
        let lines = self.sides(grid, &lines_of(solution));
        Solution::new(solution.n(), black, lines).expect("a turned loop is a loop")
    }
}

/// A field with plausible black cells, up to three forbidden sides and, if it
/// has a loop, up to three forced sides that leave it one.
fn random_field(n: usize, rng: &mut Rng64) -> Field {
    let k = n % 2 + 2 * rng.index(3);
    let black = sample_black(n, k, rng).expect("a few black cells fit");
    let mut field = Field::with_black(n, black);
    let n_sides = field.grid().n_sides();
    for _ in 0..rng.index(4) {
        field.forbid(rng.index(n_sides));
    }
    if let Some(lp) = LoopTable::new(&field).sample(rng) {
        let crossed: Vec<SideId> = lp.lines().collect();
        for _ in 0..rng.index(4) {
            field.force(crossed[rng.index(crossed.len())]);
        }
    }
    field
}

#[test]
fn counts_do_not_depend_on_the_orientation_of_the_board() {
    let mut with_loops = 0;
    for n in 5..=10 {
        for case in 0..12 {
            let mut rng = Rng64::new(sub_seed(n as u64, case));
            let field = random_field(n, &mut rng);
            let count = count_loops(&field);
            with_loops += usize::from(count > 0);
            for symmetry in Symmetry::all() {
                let image = symmetry.field(&field);
                assert_eq!(count_loops(&image), count, "{symmetry:?} of {field:?}");
            }
        }
    }
    assert!(with_loops >= 36, "{with_loops} fields with loops");
}

#[test]
fn loops_of_a_turned_board_are_the_turned_loops() {
    for n in [6, 7, 8, 9, 10] {
        let mut rng = Rng64::new(sub_seed(77, n as u64));
        let field = loop {
            let field = random_field(n, &mut rng);
            if count_loops(&field) > 0 {
                break field;
            }
        };
        let table = LoopTable::new(&field);
        let loops: Vec<Solution> = (0..30).map(|_| table.sample(&mut rng).unwrap()).collect();
        for symmetry in Symmetry::all() {
            let image = LoopTable::new(&symmetry.field(&field));
            assert_eq!(image.count(), table.count());
            for lp in &loops {
                let turned = symmetry.solution(lp);
                let rank = image.rank(&turned).expect("a loop of the turned board");
                assert_eq!(image.nth(rank), turned);
            }
        }
    }
}

#[test]
fn every_loop_either_crosses_a_side_or_does_not() {
    for n in 4..=10 {
        for case in 0..10 {
            let mut rng = Rng64::new(sub_seed(1000 + n as u64, case));
            let field = random_field(n, &mut rng);
            let count = count_loops(&field);
            for _ in 0..4 {
                let side = rng.index(field.grid().n_sides());
                let mut without = field.clone();
                without.forbid(side);
                let mut with = field.clone();
                with.force(side);
                assert_eq!(
                    count_loops(&without) + count_loops(&with),
                    count,
                    "side {side} of {field:?}"
                );
            }
        }
    }
}

#[test]
fn tables_and_counts_agree() {
    for n in 2..=11 {
        for case in 0..6 {
            let mut rng = Rng64::new(sub_seed(2000 + n as u64, case));
            let field = if n >= 4 {
                random_field(n, &mut rng)
            } else {
                Field::open(n)
            };
            let table = LoopTable::new(&field);
            assert_eq!(table.count(), count_loops(&field), "{field:?}");
            assert_eq!(table.count() == 0, table.n_states() == 0);
        }
    }
}
