//! The frontier method against an independent depth-first enumeration of loops on
//! many small random boards.

use std::collections::BTreeSet;

use lab_core::{CellId, Dir, Grid, Loop, Rng64, SideId, sub_seed};
use lab_frontier::{Board, LoopTable, count_loops, sample_blocked};

/// Enumerates loops by growing one path from the first open cell, cell by cell,
/// and closing it once it has visited every open cell. Forced sides are left to
/// the caller. Shares nothing with the frontier method.
struct PathSearch<'a> {
    board: &'a Board,
    grid: Grid,
    start: CellId,
    n_open: usize,
    visited: Vec<bool>,
    lines: Vec<bool>,
    /// Closed paths found; every loop is found once per direction of travel.
    closed: usize,
    loops: BTreeSet<Vec<bool>>,
}

impl PathSearch<'_> {
    /// The open cells next to `cell` across a side that is not forbidden.
    fn neighbors(&self, cell: CellId) -> Vec<(CellId, SideId)> {
        Dir::ALL
            .into_iter()
            .filter_map(|d| Some((self.grid.neighbor(cell, d)?, self.grid.cell_side(cell, d)?)))
            .filter(|&(other, side)| !self.board.blocked[other] && !self.board.forbidden[side])
            .collect()
    }

    /// An unvisited cell needs two loop neighbours. Each of them is another
    /// unvisited cell, the head of the path or its start.
    fn can_still_be_visited(&self, cell: CellId, head: CellId) -> bool {
        let candidates = self
            .neighbors(cell)
            .into_iter()
            .filter(|&(other, _)| !self.visited[other] || other == head || other == self.start)
            .count();
        candidates >= 2
    }

    fn grow(&mut self, head: CellId, len: usize) {
        if len == self.n_open {
            for (other, side) in self.neighbors(head) {
                // A path of two cells would close over the side it came by.
                if other == self.start && !self.lines[side] {
                    self.lines[side] = true;
                    self.closed += 1;
                    self.loops.insert(self.lines.clone());
                    self.lines[side] = false;
                }
            }
            return;
        }
        for (next, side) in self.neighbors(head) {
            if self.visited[next] {
                continue;
            }
            self.visited[next] = true;
            self.lines[side] = true;
            // `head` is now inside the path and of no use to its other neighbours.
            let stranded = self
                .neighbors(head)
                .into_iter()
                .any(|(other, _)| !self.visited[other] && !self.can_still_be_visited(other, next));
            if !stranded {
                self.grow(next, len + 1);
            }
            self.visited[next] = false;
            self.lines[side] = false;
        }
    }
}

/// The `lines` vectors of all loops on `board` that respect its blocked cells and
/// forbidden sides, in lexicographic order. Forced sides are ignored.
fn loops_ignoring_forced(board: &Board) -> Vec<Vec<bool>> {
    let grid = board.grid();
    let Some(start) = board.blocked.iter().position(|&b| !b) else {
        return Vec::new();
    };
    let mut search = PathSearch {
        board,
        grid,
        start,
        n_open: board.n_open(),
        visited: vec![false; grid.n_cells()],
        lines: vec![false; grid.n_sides()],
        closed: 0,
        loops: BTreeSet::new(),
    };
    search.visited[start] = true;
    search.grow(start, 1);
    assert_eq!(search.closed, 2 * search.loops.len());
    for lines in &search.loops {
        Loop::new(board.n, board.blocked.clone(), lines.clone()).expect("the search found a loop");
    }
    search.loops.into_iter().collect()
}

fn crosses_all_forced(board: &Board, lines: &[bool]) -> bool {
    board
        .forced
        .iter()
        .zip(lines)
        .all(|(&forced, &line)| !forced || line)
}

/// Checks counting, listing and ranking on `board` against the loops it should
/// have, given in lexicographic order.
fn check(board: &Board, expected: &[Vec<bool>]) {
    let count = expected.len() as u128;
    assert_eq!(count_loops(board), count, "count on {board:?}");
    let table = LoopTable::new(board);
    assert_eq!(table.count(), count, "table count on {board:?}");

    let mut listed = BTreeSet::new();
    for (index, lines) in expected.iter().enumerate() {
        let lp = table.nth(index as u128);
        assert_eq!(lp.n, board.n);
        assert_eq!(lp.blocked, board.blocked);
        assert_eq!(lp.validate(), Ok(()));
        for side in 0..lp.lines.len() {
            assert!(
                !(board.forbidden[side] && lp.lines[side]),
                "forbidden side {side}"
            );
            assert!(!board.forced[side] || lp.lines[side], "forced side {side}");
        }
        // The canonical order is the lexicographic order of the lines.
        assert_eq!(&lp.lines, lines, "loop {index} on {board:?}");
        assert_eq!(table.rank(&lp), Some(index as u128));
        listed.insert(lp.lines);
    }
    // All distinct, and exactly the expected set.
    assert_eq!(listed.len(), expected.len());
    assert!(listed.iter().eq(expected.iter()));
}

/// Each side with probability `num / den`.
fn random_sides(grid: Grid, rng: &mut Rng64, num: u64, den: u64) -> Vec<bool> {
    (0..grid.n_sides()).map(|_| rng.chance(num, den)).collect()
}

/// What one board size contributed to the comparison.
#[derive(Debug, Default)]
struct Tally {
    boards: usize,
    with_loops: usize,
    with_many_loops: usize,
    loops: usize,
}

impl Tally {
    fn check(&mut self, board: &Board, expected: &[Vec<bool>]) {
        check(board, expected);
        self.boards += 1;
        self.with_loops += usize::from(!expected.is_empty());
        self.with_many_loops += usize::from(expected.len() >= 10);
        self.loops += expected.len();
    }
}

impl Tally {
    /// Checks `board`, which has no forced sides yet, and then the same board with
    /// forced sides: first some that one of its loops crosses, so that a loop
    /// remains, then arbitrary ones on top, which may be forbidden, touch a blocked
    /// cell or contradict the others.
    fn check_with_forced_sides(&mut self, mut board: Board, rng: &mut Rng64) {
        let n_sides = board.forced.len();
        let base = loops_ignoring_forced(&board);
        self.check(&board, &base);

        if !base.is_empty() {
            let model = &base[rng.index(base.len())];
            let mut crossed: Vec<SideId> = (0..n_sides).filter(|&side| model[side]).collect();
            rng.shuffle(&mut crossed);
            for &side in crossed.iter().take(1 + rng.index(4)) {
                board.forced[side] = true;
            }
            let expected: Vec<_> = base
                .iter()
                .filter(|lines| crosses_all_forced(&board, lines))
                .cloned()
                .collect();
            assert!(expected.contains(model));
            self.check(&board, &expected);
        }

        for _ in 0..1 + rng.index(2) {
            board.forced[rng.index(n_sides)] = true;
        }
        let expected: Vec<_> = base
            .iter()
            .filter(|lines| crosses_all_forced(&board, lines))
            .cloned()
            .collect();
        self.check(&board, &expected);
    }
}

fn compare_on_random_boards(n: usize, cases: u64) -> Tally {
    let grid = Grid::new(n);
    let mut tally = Tally::default();
    for case in 0..cases {
        let mut rng = Rng64::new(sub_seed(n as u64, case));

        // Blocked cells: plausible ones, few of them, or completely random ones
        // that may leave no loop at all.
        let blocked = match case % 3 {
            0 => {
                let k = n % 2 + 2 * rng.index(n / 2 + 1);
                sample_blocked(n, k, &mut rng)
            }
            1 => {
                let k = n % 2 + 2 * rng.index(2);
                sample_blocked(n, k, &mut rng)
            }
            _ => Some((0..grid.n_cells()).map(|_| rng.chance(1, 7)).collect()),
        };
        let mut board = Board::with_blocked(n, blocked.expect("these counts are easy to place"));

        // Forbidden sides: none, a few or many.
        let (num, den) = [(0, 1), (1, 12), (1, 5)][rng.index(3)];
        board.forbidden = random_sides(grid, &mut rng, num, den);

        tally.check_with_forced_sides(board, &mut rng);
    }
    tally
}

#[test]
fn random_boards_of_size_3() {
    let tally = compare_on_random_boards(3, 600);
    assert!(tally.with_loops >= 300, "{tally:?}");
}

#[test]
fn random_boards_of_size_4() {
    let tally = compare_on_random_boards(4, 900);
    assert!(tally.with_loops >= 400 && tally.loops >= 800, "{tally:?}");
}

#[test]
fn random_boards_of_size_5() {
    let tally = compare_on_random_boards(5, 900);
    assert!(
        tally.with_loops >= 250 && tally.with_many_loops >= 70,
        "{tally:?}"
    );
}

#[test]
fn random_boards_of_size_6() {
    let tally = compare_on_random_boards(6, 600);
    assert!(
        tally.with_loops >= 200 && tally.with_many_loops >= 150,
        "{tally:?}"
    );
}

#[test]
fn open_boards() {
    for (n, count) in [(2, 1), (3, 0), (4, 6), (5, 0), (6, 1072)] {
        let board = Board::open(n);
        let loops = loops_ignoring_forced(&board);
        assert_eq!(loops.len(), count, "{n}x{n}");
        check(&board, &loops);
    }
}

/// Every board of size 2: each set of blocked cells with each of the four sides
/// free, forbidden, forced, or forbidden and forced at once.
#[test]
fn every_board_of_size_2() {
    let mut tally = Tally::default();
    for cells in 0u32..1 << 4 {
        for sides in 0u32..1 << 8 {
            let blocked = (0..4).map(|cell| cells >> cell & 1 == 1).collect();
            let mut board = Board::with_blocked(2, blocked);
            for side in 0..4 {
                board.forbidden[side] = sides >> (2 * side) & 1 == 1;
                board.forced[side] = sides >> (2 * side + 1) & 1 == 1;
            }
            let expected: Vec<_> = loops_ignoring_forced(&board)
                .into_iter()
                .filter(|lines| crosses_all_forced(&board, lines))
                .collect();
            tally.check(&board, &expected);
        }
    }
    // The ring on the open board is the only loop. Any of its sides may be forced,
    // none may be forbidden.
    assert_eq!(
        (tally.boards, tally.with_loops, tally.loops),
        (4096, 16, 16)
    );
}

/// Every set of blocked cells on the boards of size 3 and 4.
#[test]
fn every_set_of_blocked_cells_on_small_boards() {
    // On 3×3 the sets with a loop leave a ring, the board without one corner, a
    // 2×3 block or a 2×2 block open, each with one loop.
    for (n, with_loops, loops) in [(3, 13, 13), (4, 196, 213)] {
        let mut tally = Tally::default();
        for cells in 0u32..1 << (n * n) {
            let blocked = (0..n * n).map(|cell| cells >> cell & 1 == 1).collect();
            let board = Board::with_blocked(n, blocked);
            tally.check(&board, &loops_ignoring_forced(&board));
        }
        assert_eq!(
            (tally.with_loops, tally.loops),
            (with_loops, loops),
            "{n}x{n}"
        );
    }
}

/// Wider frontiers than an open board would allow the search to handle: a band of
/// open rows or columns in a larger board.
#[test]
fn bands_of_larger_boards() {
    let mut tally = Tally::default();
    let bands = [
        (7, 2),
        (7, 4),
        (8, 3),
        (8, 4),
        (8, 5),
        (9, 4),
        (10, 3),
        (10, 4),
        (12, 3),
        (16, 2),
    ];
    for (n, width) in bands {
        let grid = Grid::new(n);
        for case in 0..6 {
            let mut rng = Rng64::new(sub_seed((100 * n + width) as u64, case));
            let first = rng.index(n - width + 1);
            let rows = case % 2 == 0;
            let blocked = (0..grid.n_cells())
                .map(|cell| {
                    let (r, c) = grid.cell_rc(cell);
                    !(first..first + width).contains(if rows { &r } else { &c })
                })
                .collect();
            let mut board = Board::with_blocked(n, blocked);
            let (num, den) = [(0, 1), (1, 20)][rng.index(2)];
            board.forbidden = random_sides(grid, &mut rng, num, den);
            tally.check_with_forced_sides(board, &mut rng);
        }
    }
    assert!(tally.with_loops >= 60 && tally.loops >= 5000, "{tally:?}");
}
