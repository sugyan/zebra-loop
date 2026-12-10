//! Properties that hold on boards too large for exhaustive search: the symmetries
//! of the square and the split of the loops by one side.

use lab_core::{CellId, Grid, Loop, Rng64, SideId, sub_seed};
use lab_frontier::{Board, LoopTable, count_loops, sample_blocked};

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

    fn board(self, board: &Board) -> Board {
        let grid = board.grid();
        Board {
            n: board.n,
            blocked: self.cells(grid, &board.blocked),
            forbidden: self.sides(grid, &board.forbidden),
            forced: self.sides(grid, &board.forced),
        }
    }

    fn lp(self, lp: &Loop) -> Loop {
        let grid = lp.grid();
        Loop {
            n: lp.n,
            blocked: self.cells(grid, &lp.blocked),
            lines: self.sides(grid, &lp.lines),
        }
    }
}

/// A board with plausible blocked cells, up to three forbidden sides and, if it
/// has a loop, up to three forced sides that leave it one.
fn random_board(n: usize, rng: &mut Rng64) -> Board {
    let k = n % 2 + 2 * rng.index(3);
    let blocked = sample_blocked(n, k, rng).expect("a few blocked cells fit");
    let mut board = Board::with_blocked(n, blocked);
    let n_sides = board.forbidden.len();
    for _ in 0..rng.index(4) {
        board.forbidden[rng.index(n_sides)] = true;
    }
    if let Some(lp) = LoopTable::new(&board).sample(rng) {
        let crossed: Vec<SideId> = (0..n_sides).filter(|&side| lp.lines[side]).collect();
        for _ in 0..rng.index(4) {
            board.forced[crossed[rng.index(crossed.len())]] = true;
        }
    }
    board
}

#[test]
fn counts_do_not_depend_on_the_orientation_of_the_board() {
    let mut with_loops = 0;
    for n in 5..=10 {
        for case in 0..12 {
            let mut rng = Rng64::new(sub_seed(n as u64, case));
            let board = random_board(n, &mut rng);
            let count = count_loops(&board);
            with_loops += usize::from(count > 0);
            for symmetry in Symmetry::all() {
                let image = symmetry.board(&board);
                assert_eq!(count_loops(&image), count, "{symmetry:?} of {board:?}");
            }
        }
    }
    assert!(with_loops >= 36, "{with_loops} boards with loops");
}

#[test]
fn loops_of_a_turned_board_are_the_turned_loops() {
    for n in [6, 7, 8, 9, 10] {
        let mut rng = Rng64::new(sub_seed(77, n as u64));
        let board = loop {
            let board = random_board(n, &mut rng);
            if count_loops(&board) > 0 {
                break board;
            }
        };
        let table = LoopTable::new(&board);
        let loops: Vec<Loop> = (0..30).map(|_| table.sample(&mut rng).unwrap()).collect();
        for symmetry in Symmetry::all() {
            let image = LoopTable::new(&symmetry.board(&board));
            assert_eq!(image.count(), table.count());
            for lp in &loops {
                let turned = symmetry.lp(lp);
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
            let board = random_board(n, &mut rng);
            let count = count_loops(&board);
            for _ in 0..4 {
                let side = rng.index(board.forced.len());
                let mut without = board.clone();
                without.forbidden[side] = true;
                let mut with = board.clone();
                with.forced[side] = true;
                assert_eq!(
                    count_loops(&without) + count_loops(&with),
                    count,
                    "side {side} of {board:?}"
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
            let board = if n >= 4 {
                random_board(n, &mut rng)
            } else {
                Board::open(n)
            };
            let table = LoopTable::new(&board);
            assert_eq!(table.count(), count_loops(&board), "{board:?}");
            assert_eq!(table.count() == 0, table.n_states() == 0);
        }
    }
}

#[test]
#[should_panic(expected = "forbidden must have one entry per side")]
fn counting_rejects_a_malformed_board() {
    let mut board = Board::open(4);
    board.forbidden.pop();
    count_loops(&board);
}

#[test]
#[should_panic(expected = "forced must have one entry per side")]
fn tables_reject_a_malformed_board() {
    let mut board = Board::open(4);
    board.forced.push(false);
    LoopTable::new(&board);
}

#[test]
#[should_panic(expected = "blocked must have n*n entries")]
fn counting_rejects_a_board_of_the_wrong_size() {
    let mut board = Board::open(4);
    board.n = 5;
    count_loops(&board);
}
