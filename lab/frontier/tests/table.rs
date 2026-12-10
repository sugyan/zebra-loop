//! Unranking, ranking and the canonical order of a `LoopTable`.

use lab_core::{Dir, Grid, Loop, Rng64};
use lab_frontier::{Board, LoopTable, count_loops};

/// A board of size `n` that has at least one loop, with `dominoes` pairs of
/// neighbouring blocked cells (and one more blocked cell if `n` is odd) and a few
/// forbidden sides.
fn random_board(n: usize, dominoes: usize, rng: &mut Rng64) -> Board {
    let grid = Grid::new(n);
    loop {
        let mut board = Board::open(n);
        if n % 2 == 1 {
            // An odd board has one dark cell too many for a loop.
            let dark: Vec<_> = (0..grid.n_cells()).filter(|&c| grid.is_dark(c)).collect();
            board.blocked[dark[rng.index(dark.len())]] = true;
        }
        for _ in 0..dominoes {
            let cell = rng.index(grid.n_cells());
            let dir = [Dir::E, Dir::S][rng.index(2)];
            if let Some(other) = grid.neighbor(cell, dir) {
                board.blocked[cell] = true;
                board.blocked[other] = true;
            }
        }
        for side in 0..board.forbidden.len() {
            board.forbidden[side] = rng.chance(1, 40);
        }
        if count_loops(&board) > 0 {
            return board;
        }
    }
}

#[test]
fn the_order_is_lexicographic_in_the_lines() {
    let table = LoopTable::new(&Board::open(6));
    assert_eq!(table.count(), 1072);
    let loops: Vec<Loop> = (0..1072).map(|index| table.nth(index)).collect();
    for pair in loops.windows(2) {
        assert!(pair[0].lines < pair[1].lines);
    }
    // The vertical sides alone, which come first, already decide the order.
    let n_vertical = Grid::new(6).n_v_sides();
    for pair in loops.windows(2) {
        assert!(pair[0].lines[..n_vertical] < pair[1].lines[..n_vertical]);
    }
    for (index, lp) in loops.iter().enumerate() {
        assert_eq!(lp.validate(), Ok(()));
        assert_eq!(table.rank(lp), Some(index as u128));
    }
}

/// Pins the canonical order: loops stored by index or by seed stay reproducible
/// only as long as these do not move.
#[test]
fn golden_loops() {
    let table = LoopTable::new(&Board::open(6));
    let golden = [
        (
            0,
            "
            ┌┐┌┐┌┐
            ││││││
            ││││││
            ││││││
            │└┘└┘│
            └────┘",
        ),
        (
            535,
            "
            ┌──┐┌┐
            │┌┐└┘│
            └┘│┌┐│
            ┌─┘│└┘
            │┌┐└─┐
            └┘└──┘",
        ),
        (
            1071,
            "
            ┌────┐
            └───┐│
            ┌───┘│
            └───┐│
            ┌───┘│
            └────┘",
        ),
    ];
    for (index, art) in golden {
        assert_eq!(table.nth(index), Loop::from_ascii(art).unwrap(), "{index}");
    }

    let mut blocked = vec![false; 25];
    blocked[12] = true;
    let table = LoopTable::new(&Board::with_blocked(5, blocked));
    assert_eq!(table.count(), 10);
    let golden = [
        (0, "┌┐┌─┐\n││└┐│\n││#││\n│└─┘│\n└───┘\n"),
        (1, "┌┐┌─┐\n│└┘┌┘\n└┐#└┐\n┌┘┌┐│\n└─┘└┘\n"),
        (9, "┌───┐\n└──┐│\n┌┐#││\n│└─┘│\n└───┘\n"),
    ];
    for (index, art) in golden {
        assert_eq!(table.nth(index).to_ascii(), art, "{index}");
    }
}

#[test]
fn larger_boards_unrank_to_valid_loops() {
    let mut rng = Rng64::new(11);
    for (n, dominoes) in [
        (7, 0),
        (8, 0),
        (8, 1),
        (9, 1),
        (10, 0),
        (10, 1),
        (11, 2),
        (12, 1),
    ] {
        let board = random_board(n, dominoes, &mut rng);
        let table = LoopTable::new(&board);
        let count = table.count();
        assert_eq!(count, count_loops(&board), "{board:?}");
        let mut indices: Vec<u128> = (0..200).map(|_| rng.below_u128(count)).collect();
        indices.extend([0, count - 1]);
        indices.sort_unstable();
        indices.dedup();
        let loops: Vec<Loop> = indices.iter().map(|&index| table.nth(index)).collect();
        for (lp, &index) in loops.iter().zip(&indices) {
            assert_eq!(lp.validate(), Ok(()));
            assert_eq!((lp.n, &lp.blocked), (n, &board.blocked));
            assert!(
                lp.lines
                    .iter()
                    .zip(&board.forbidden)
                    .all(|(&l, &f)| !(l && f))
            );
            assert_eq!(table.rank(lp), Some(index));
        }
        for pair in loops.windows(2) {
            assert!(pair[0].lines < pair[1].lines);
        }
    }
}

/// The scan stops at the last open cell; blocked rows and columns around the open
/// part of the board must not confuse the walk through the table.
#[test]
fn tables_of_boards_with_blocked_borders() {
    let n = 7;
    let grid = Grid::new(n);
    for (top, left, rows, cols, count) in [
        (0, 0, 4, 5, 14),
        (3, 2, 4, 5, 14),
        (1, 1, 5, 4, 14),
        (2, 0, 5, 6, 154),
        (1, 3, 6, 4, 37),
        (0, 0, 6, 7, 5320),
    ] {
        let blocked = (0..grid.n_cells())
            .map(|cell| {
                let (r, c) = grid.cell_rc(cell);
                !((top..top + rows).contains(&r) && (left..left + cols).contains(&c))
            })
            .collect();
        let board = Board::with_blocked(n, blocked);
        let table = LoopTable::new(&board);
        assert_eq!(table.count(), count);
        let mut previous: Option<Loop> = None;
        for index in 0..count {
            let lp = table.nth(index);
            assert_eq!(lp.validate(), Ok(()));
            assert_eq!(lp.blocked, board.blocked);
            assert_eq!(table.rank(&lp), Some(index));
            assert!(previous.is_none_or(|before| before.lines < lp.lines));
            previous = Some(lp);
        }
    }
}

#[test]
fn the_ring_around_a_blocked_centre() {
    let mut blocked = vec![false; 9];
    blocked[4] = true;
    let table = LoopTable::new(&Board::with_blocked(3, blocked));
    assert_eq!(table.count(), 1);
    assert_eq!(table.nth(0).to_ascii(), "┌─┐\n│#│\n└─┘\n");
    assert_eq!(table.n_states(), 9);
}

#[test]
fn a_table_agrees_with_the_tables_of_its_parts() {
    // Forbidding or forcing one side splits the loops of a board in two; both
    // parts keep their relative order.
    let mut rng = Rng64::new(5);
    let board = random_board(6, 1, &mut rng);
    let table = LoopTable::new(&board);
    assert!(table.count() > 20, "{}", table.count());
    for side in [3, 17, 31, 44, 58] {
        let mut without = board.clone();
        without.forbidden[side] = true;
        let mut with = board.clone();
        with.forced[side] = true;
        let (without, with) = (LoopTable::new(&without), LoopTable::new(&with));
        assert_eq!(without.count() + with.count(), table.count());

        let (mut next_without, mut next_with) = (0, 0);
        for index in 0..table.count() {
            let lp = table.nth(index);
            if lp.lines[side] {
                assert_eq!(with.rank(&lp), Some(next_with));
                assert_eq!(without.rank(&lp), None);
                next_with += 1;
            } else {
                assert_eq!(without.rank(&lp), Some(next_without));
                assert_eq!(with.rank(&lp), None);
                next_without += 1;
            }
        }
    }
}

#[test]
fn rank_rejects_what_is_not_a_loop_of_the_board() {
    let table = LoopTable::new(&Board::open(4));
    let lp = table.nth(3);
    assert_eq!(table.rank(&lp), Some(3));

    // Another board size, other blocked cells.
    assert_eq!(LoopTable::new(&Board::open(6)).rank(&lp), None);
    let ring = Loop::from_ascii("┌─┐\n│#│\n└─┘").unwrap();
    assert_eq!(LoopTable::new(&Board::open(3)).rank(&ring), None);
    let mut blocked = vec![false; 9];
    blocked[0] = true;
    assert_eq!(
        LoopTable::new(&Board::with_blocked(3, blocked)).rank(&ring),
        None
    );

    // Lines that are not a loop: one side more, one side less, vectors too short.
    let free_side = lp.lines.iter().position(|&line| !line).unwrap();
    let mut extra = lp.clone();
    extra.lines[free_side] = true;
    assert_eq!(table.rank(&extra), None);
    for side in 0..lp.lines.len() {
        let mut flipped = lp.clone();
        flipped.lines[side] = !flipped.lines[side];
        assert_eq!(table.rank(&flipped), None, "side {side}");
    }
    let mut short = lp.clone();
    short.lines.pop();
    assert_eq!(table.rank(&short), None);
    let mut short = lp.clone();
    short.blocked.pop();
    assert_eq!(table.rank(&short), None);

    // Two rings are no loop.
    let rings = Loop {
        n: 4,
        blocked: vec![false; 16],
        lines: Grid::new(4).line_sides(true, 2).into_iter().fold(
            vec![true; 24],
            |mut lines, side| {
                lines[side] = false;
                lines
            },
        ),
    };
    assert!(rings.validate().is_err());
    assert_eq!(table.rank(&rings), None);
}

#[test]
fn a_board_without_loops_has_an_empty_table() {
    let mut forced_wall = Board::open(4);
    forced_wall.forbidden[0] = true;
    forced_wall.forced[0] = true;
    let mut rng = Rng64::new(1);
    for board in [
        Board::open(5),
        Board::with_blocked(3, vec![true; 9]),
        forced_wall,
    ] {
        let table = LoopTable::new(&board);
        assert_eq!(table.count(), 0);
        assert_eq!(table.n_states(), 0);
        assert_eq!(table.sample(&mut rng), None);
    }
    // Asking an empty table costs no random numbers.
    assert_eq!(rng.next_u64(), Rng64::new(1).next_u64());
}

#[test]
#[should_panic(expected = "loop index 6 is not below the number of loops 6")]
fn nth_panics_past_the_end() {
    LoopTable::new(&Board::open(4)).nth(6);
}

#[test]
#[should_panic(expected = "loop index 0 is not below the number of loops 0")]
fn nth_panics_on_an_empty_table() {
    LoopTable::new(&Board::open(3)).nth(0);
}

#[test]
fn debug_output_is_a_summary() {
    let table = LoopTable::new(&Board::open(4));
    let text = format!("{table:?}");
    assert!(
        text.starts_with("LoopTable { n: 4, count: 6, n_states: "),
        "{text}"
    );
    assert!(text.len() < 80, "{text}");
}

#[test]
fn clones_are_independent_tables() {
    let table = LoopTable::new(&Board::open(6));
    let copy = table.clone();
    drop(table);
    assert_eq!(copy.count(), 1072);
    assert_eq!(copy.nth(1071).validate(), Ok(()));
}
