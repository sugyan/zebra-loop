//! What happens with ids that are not on the board.

// These tests catch panics, which end the program where they do not unwind.
#![cfg(panic = "unwind")]

use std::panic::{RefUnwindSafe, catch_unwind};

use zebra_loop_core::{Board, Puzzle, Solution};

/// Asserts that `f` returns for every id below `len` and panics for the ids from
/// there on.
fn assert_panics_from<T>(name: &str, len: usize, f: impl Fn(usize) -> T + RefUnwindSafe) {
    for id in [0, len - 1, len, len + 1, usize::MAX] {
        let panics = catch_unwind(|| drop(f(id))).is_err();
        assert_eq!(panics, id >= len, "{name} of {id}");
    }
}

#[test]
fn accessors_panic() {
    let ring = [0, 1, 4, 5, 6, 8, 9, 11];
    let solution = Solution::from_ids(3, &ring).unwrap();
    let puzzle = Puzzle::from_ids(3, &[4], &[], &[None; 2], &[None; 2]).unwrap();
    let board = Board::new(&puzzle);
    let (cells, sides) = (9, 12);

    assert_panics_from("Puzzle::is_black", cells, |id| puzzle.is_black(id));
    assert_panics_from("Puzzle::is_open", cells, |id| puzzle.is_open(id));
    assert_panics_from("Puzzle::has_wall", sides, |id| puzzle.has_wall(id));
    assert_panics_from("Puzzle::side_is_open", sides, |id| puzzle.side_is_open(id));
    assert_panics_from("Solution::is_black", cells, |id| solution.is_black(id));
    assert_panics_from("Solution::has_line", sides, |id| solution.has_line(id));
    assert_panics_from("Board::is_given", sides, |id| board.is_given(id));
    assert_panics_from("Board::get", sides, |id| board.get(id));
}

#[cfg(debug_assertions)]
#[test]
fn the_id_functions_of_a_grid_panic_in_debug_builds() {
    use zebra_loop_core::{Dir, Grid};

    let g = Grid::new(3);
    let (cells, sides, points) = (9, 12, 16);

    assert_panics_from("cell_rc", cells, |id| g.cell_rc(id));
    assert_panics_from("is_dark", cells, |id| g.is_dark(id));
    assert_panics_from("cell_sides", cells, |id| g.cell_sides(id));
    assert_panics_from("cell_points", cells, |id| g.cell_points(id));
    assert_panics_from("is_v_side", sides, |id| g.is_v_side(id));
    assert_panics_from("side_rc", sides, |id| g.side_rc(id));
    assert_panics_from("side_cells", sides, |id| g.side_cells(id));
    assert_panics_from("side_points", sides, |id| g.side_points(id));
    assert_panics_from("side_right_point", sides, |id| g.side_right_point(id));
    assert_panics_from("side_left_point", sides, |id| g.side_left_point(id));
    assert_panics_from("point_rc", points, |id| g.point_rc(id));
    assert_panics_from("is_border_point", points, |id| g.is_border_point(id));
    assert_panics_from("point_sides", points, |id| g.point_sides(id));
    assert_panics_from("point_cells", points, |id| g.point_cells(id));
    for d in Dir::ALL {
        assert_panics_from("neighbor", cells, |id| g.neighbor(id, d));
        assert_panics_from("cell_side", cells, |id| g.cell_side(id, d));
        assert_panics_from("point_neighbor", points, |id| g.point_neighbor(id, d));
    }

    // Of a row and a column, each has a limit of its own.
    assert_panics_from("cell", 3, |r| g.cell(r, 0));
    assert_panics_from("cell", 3, |c| g.cell(0, c));
    assert_panics_from("v_side", 3, |r| g.v_side(r, 0));
    assert_panics_from("v_side", 2, |c| g.v_side(0, c));
    assert_panics_from("h_side", 2, |r| g.h_side(r, 0));
    assert_panics_from("h_side", 3, |c| g.h_side(0, c));
    assert_panics_from("point", 4, |pr| g.point(pr, 0));
    assert_panics_from("point", 4, |pc| g.point(0, pc));
}
