//! Loop counts that are known independently of this crate.

use lab_core::Grid;
use lab_frontier::{Board, ScanStats, count_loops, count_loops_with_stats};

/// An `n`×`n` board on which only a `rows`×`cols` rectangle is open, with its top
/// left cell at `(top, left)`.
fn rectangle(n: usize, rows: usize, cols: usize, top: usize, left: usize) -> Board {
    let grid = Grid::new(n);
    let blocked = (0..grid.n_cells())
        .map(|cell| {
            let (r, c) = grid.cell_rc(cell);
            !((top..top + rows).contains(&r) && (left..left + cols).contains(&c))
        })
        .collect();
    Board::with_blocked(n, blocked)
}

#[test]
fn open_boards_of_even_size() {
    let known: [(usize, u128); 7] = [
        (2, 1),
        (4, 6),
        (6, 1072),
        (8, 4_638_576),
        (10, 467_260_456_608),
        (12, 1_076_226_888_605_605_706),
        (14, 56_126_499_620_491_437_281_263_608),
    ];
    for (n, count) in known {
        assert_eq!(count_loops(&Board::open(n)), count, "{n}x{n}");
    }
}

#[test]
#[ignore = "takes a few seconds"]
fn open_board_of_size_16() {
    let count = 65_882_516_522_625_836_326_159_786_165_530_572;
    assert_eq!(count_loops(&Board::open(16)), count);
}

/// A loop alternates between dark and light cells, and an odd board has one more
/// dark cell than light cells.
#[test]
fn open_boards_of_odd_size_have_no_loop() {
    for n in [3, 5, 7, 9, 11, 13] {
        assert_eq!(count_loops(&Board::open(n)), 0, "{n}x{n}");
    }
}

#[test]
fn rectangles() {
    // (rows, cols, loops) with rows <= cols.
    let known: [(usize, usize, u128); 20] = [
        (2, 2, 1),
        (2, 3, 1),
        (2, 7, 1),
        (3, 3, 0),
        (3, 4, 2),
        (3, 5, 0),
        (3, 6, 4),
        (3, 8, 8),
        (3, 10, 16),
        (4, 4, 6),
        (4, 5, 14),
        (4, 6, 37),
        (4, 7, 92),
        (4, 8, 236),
        (5, 5, 0),
        (5, 6, 154),
        (5, 8, 1696),
        (6, 6, 1072),
        (6, 7, 5320),
        (6, 8, 32675),
    ];
    for (rows, cols, count) in known {
        // Every position of the rectangle and of its transpose in a board that is
        // one cell larger than it has to be.
        let n = cols + 1;
        for (rows, cols) in [(rows, cols), (cols, rows)] {
            for top in 0..=n - rows {
                for left in 0..=n - cols {
                    let board = rectangle(n, rows, cols, top, left);
                    assert_eq!(
                        count_loops(&board),
                        count,
                        "{rows}x{cols} at ({top}, {left})"
                    );
                }
            }
        }
    }
}

#[test]
fn boards_without_room_for_a_loop() {
    // No open cell at all, a single cell, a domino, a bent tromino.
    assert_eq!(count_loops(&Board::with_blocked(2, vec![true; 4])), 0);
    assert_eq!(count_loops(&rectangle(3, 1, 1, 1, 1)), 0);
    assert_eq!(count_loops(&rectangle(3, 1, 2, 1, 1)), 0);
    assert_eq!(
        count_loops(&Board::with_blocked(2, vec![false, false, false, true])),
        0
    );
    // A corridor of width one.
    assert_eq!(count_loops(&rectangle(5, 1, 5, 2, 0)), 0);
    // Two separate rings cannot be one loop.
    let grid = Grid::new(5);
    let two_rings = (0..25).map(|cell| grid.cell_rc(cell).1 == 2).collect();
    assert_eq!(count_loops(&Board::with_blocked(5, two_rings)), 0);
}

#[test]
fn statistics_describe_the_scan() {
    let (count, stats) = count_loops_with_stats(&Board::open(6));
    assert_eq!(count, 1072);
    assert_eq!(stats.layers, 36);
    assert!(stats.peak_states >= 2 && stats.peak_states as u64 * 36 >= stats.total_states);
    assert!(stats.total_states >= 36);

    // The scan ends at the last open cell.
    let (count, stats) = count_loops_with_stats(&rectangle(6, 4, 4, 0, 0));
    assert_eq!((count, stats.layers), (6, 22));
    // A board that is rejected before the scan starts.
    let (count, stats) = count_loops_with_stats(&Board::with_blocked(2, vec![true; 4]));
    assert_eq!((count, stats.layers, stats.total_states), (0, 0, 0));
}

/// The size of the automaton of an open board: the largest number of distinct
/// frontier states in front of one cell and their sum over all cells. Every
/// row-major frontier scan that pairs up the path ends finds these numbers.
#[test]
fn statistics_of_open_boards() {
    let known: [(usize, usize, u64); 5] = [
        (2, 1, 4),
        (4, 11, 77),
        (6, 59, 1119),
        (8, 341, 12_852),
        (10, 2120, 134_010),
    ];
    for (n, peak_states, total_states) in known {
        let (_, stats) = count_loops_with_stats(&Board::open(n));
        let expected = ScanStats {
            layers: n * n,
            peak_states,
            total_states,
        };
        assert_eq!(stats, expected, "{n}x{n}");
    }
}
