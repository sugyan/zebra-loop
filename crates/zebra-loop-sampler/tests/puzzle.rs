//! Fields made from puzzles: what the frontier method keeps of the clues.

mod common;

use common::fits;
use zebra_loop_core::{Grid, Puzzle, Rng64, SideId, Solution};
use zebra_loop_sampler::{Field, LoopTable, count_loops};

/// The loops of the open board of size `n`.
fn all_loops(n: usize) -> Vec<Solution> {
    let table = LoopTable::new(&Field::open(n));
    (0..table.count()).map(|index| table.nth(index)).collect()
}

#[test]
fn walls_and_forced_sides_select_the_loops_of_the_board() {
    let n = 6;
    let grid = Grid::new(n);
    let loops = all_loops(n);
    let mut rng = Rng64::new(66);
    let mut seen_fewer_solutions = false;
    for _ in 0..40 {
        // Clues that hold on one loop: walls on sides it does not cross and one
        // line count. The sides it does cross are forced afterwards.
        let model = &loops[rng.index(loops.len())];
        let (mut walls, mut forced) = (vec![false; grid.n_sides()], Vec::new());
        for _ in 0..1 + rng.index(4) {
            let side = rng.index(grid.n_sides());
            if model.has_line(side) {
                forced.push(side);
            } else {
                walls[side] = true;
            }
        }
        let mut counts = vec![None; grid.n_lines()];
        let counted = rng.index(counts.len());
        counts[counted] = grid.lines().nth(counted).map(|line| model.crossings(line));
        let puzzle = Puzzle::new(n, vec![false; n * n], walls.clone(), counts).unwrap();
        assert!(model.satisfies(&puzzle));

        let mut field = Field::from_puzzle(&puzzle);
        // The field ignores the count, so its loops are a superset of the
        // solutions of the puzzle.
        let solutions = loops.iter().filter(|lp| lp.satisfies(&puzzle)).count();
        let on_field = check(&field, &loops);
        assert!(1 <= solutions && solutions <= on_field);
        seen_fewer_solutions |= solutions < on_field;

        for side in forced {
            field.force(side);
        }
        assert!(fits(model, &field));
        assert!(check(&field, &loops) >= 1);
    }
    assert!(seen_fewer_solutions);
}

/// Checks that `field`, an open board but for its sides, has exactly those of
/// `loops` that fit it, in the same order. Returns their number.
fn check(field: &Field, loops: &[Solution]) -> usize {
    let expected: Vec<&Solution> = loops.iter().filter(|lp| fits(lp, field)).collect();
    assert_eq!(count_loops(field), expected.len() as u128);
    let table = LoopTable::new(field);
    assert_eq!(table.count(), expected.len() as u128);
    for (index, lp) in expected.iter().enumerate() {
        assert_eq!(&table.nth(index as u128), *lp);
    }
    expected.len()
}

/// A puzzle of size `n` without counts.
fn puzzle(n: usize, black: &[usize], walls: &[SideId]) -> Puzzle {
    let counts = vec![None; n - 1];
    Puzzle::from_ids(n, black, walls, &counts, &counts).unwrap()
}

#[test]
fn a_forced_side_of_a_black_cell_leaves_no_loop() {
    let grid = Grid::new(4);
    let plain = Field::from_puzzle(&puzzle(4, &[grid.cell(0, 0), grid.cell(0, 1)], &[]));
    assert_eq!(count_loops(&plain), 2);

    // Between an open and a black cell, and between the two black cells.
    for side in [grid.h_side(0, 0), grid.v_side(0, 1), grid.v_side(0, 0)] {
        let mut field = plain.clone();
        field.force(side);
        assert_eq!(count_loops(&field), 0, "side {side}");
        assert_eq!(LoopTable::new(&field).count(), 0, "side {side}");
        // A wall there says nothing new.
        let mut field = plain.clone();
        field.forbid(side);
        assert_eq!(count_loops(&field), 2, "side {side}");
    }
}

#[test]
fn a_wall_between_a_corner_and_its_neighbour_leaves_no_loop() {
    let grid = Grid::new(6);
    let count = |side| count_loops(&Field::from_puzzle(&puzzle(6, &[], &[side])));
    assert_eq!(count(grid.v_side(0, 0)), 0);
    // Away from the corners a wall only removes some loops.
    let count = count(grid.v_side(2, 2));
    assert!(0 < count && count < 1072, "{count}");
}
