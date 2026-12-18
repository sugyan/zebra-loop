//! What the tips say of every loop, tried on every loop of small boards.
//!
//! A tip is a consequence of the rules that is told to a newcomer, so it has
//! to be true of every puzzle it is shown with: on an open board and on one
//! with black cells. Each test takes one tip of [`rule_text`], finds its claim
//! in the sentence, and checks the claim on all loops of three boards.

use lab_core::{CellId, Dir, Grid, Loop, PointId, SideId};
use lab_frontier::{Board, LoopTable};
use lab_variants::{VariantId, rule_text};

/// Every loop of the open board of 6×6 cells and of two boards with two
/// black cells: in a corner, and next to each other in the middle.
fn loops() -> Vec<Loop> {
    let grid = Grid::new(6);
    let holes: [&[CellId]; 3] = [
        &[],
        &[grid.cell(0, 0), grid.cell(0, 1)],
        &[grid.cell(2, 2), grid.cell(2, 3)],
    ];
    let mut out = Vec::new();
    for cells in holes {
        let mut blocked = vec![false; grid.n_cells()];
        for &cell in cells {
            blocked[cell] = true;
        }
        let table = LoopTable::new(&Board::with_blocked(6, blocked));
        let before = out.len();
        out.extend((0..table.count()).map(|index| table.nth(index)));
        assert!(out.len() > before, "a board without a loop");
    }
    // The open board alone has 1072 loops.
    assert!(out.len() > 1072);
    out
}

/// Some rule or tip of the variant has `words` in its English sentence.
fn says(variant: VariantId, words: &str) {
    let text = rule_text(variant);
    let rules = text.rules.iter().map(|rule| rule.en);
    let tips = text.tips.iter().map(|tip| tip.en);
    assert!(
        rules.chain(tips).any(|en| en.contains(words)),
        "{variant}: no sentence says {words:?}"
    );
}

/// The sides that meet at an inner grid point.
fn sides_at(grid: Grid, point: PointId) -> Vec<SideId> {
    grid.point_sides(point).into_iter().flatten().collect()
}

#[test]
fn a_grid_line_is_crossed_an_even_number_of_times() {
    says(VariantId::Fords, "every number is even");
    for lp in loops() {
        let grid = lp.grid();
        for vertical in [false, true] {
            for index in 1..lp.n {
                let sides = grid.line_sides(vertical, index);
                let crossed = sides.iter().filter(|&&side| lp.lines[side]).count();
                assert_eq!(crossed % 2, 0, "line {index} of\n{}", lp.to_ascii());
            }
        }
    }
}

#[test]
fn a_three_turns_round_its_point() {
    says(
        VariantId::Posts,
        "A 3 means the loop turns round that point",
    );
    let mut threes = 0;
    for lp in loops() {
        let grid = lp.grid();
        let cycle = lp.cycle();
        let mut place = vec![usize::MAX; grid.n_cells()];
        for (i, &cell) in cycle.iter().enumerate() {
            place[cell] = i;
        }
        for point in (0..grid.n_points()).filter(|&point| !grid.is_border_point(point)) {
            let crossed = sides_at(grid, point)
                .into_iter()
                .filter(|&side| lp.lines[side])
                .count();
            // Four crossings would be a loop of four cells.
            assert!(crossed <= 3, "{}", lp.to_ascii());
            if crossed < 3 {
                continue;
            }
            threes += 1;
            // The loop passes the four cells round the point one after the
            // other: three steps in a row lead from one to the next.
            let cells: Vec<CellId> = grid.point_cells(point).into_iter().flatten().collect();
            assert!(cells.iter().all(|&cell| !lp.blocked[cell]));
            let first = cells
                .iter()
                .map(|&cell| place[cell])
                .find(|&at| {
                    let before = cycle[(at + cycle.len() - 1) % cycle.len()];
                    !cells.contains(&before)
                })
                .expect("the loop comes to the four cells from outside");
            for step in 0..4 {
                let cell = cycle[(first + step) % cycle.len()];
                assert!(cells.contains(&cell), "{}", lp.to_ascii());
            }
        }
    }
    assert!(threes > 0);
}

#[test]
fn a_number_counts_the_neighbouring_points_on_the_other_side() {
    says(VariantId::Posts, "The frame is outside");
    says(VariantId::Posts, "exactly when the loop crosses it");
    says(
        VariantId::Posts,
        "a number counts the neighbouring grid points that lie on the other side",
    );
    for lp in loops() {
        let grid = lp.grid();
        let inside = lp.inside();
        for side in 0..grid.n_sides() {
            let (p, q) = grid.side_points(side);
            assert_eq!(inside[p] != inside[q], lp.lines[side], "side {side}");
        }
        for point in 0..grid.n_points() {
            if grid.is_border_point(point) {
                assert!(!inside[point]);
                continue;
            }
            let number = sides_at(grid, point)
                .into_iter()
                .filter(|&side| lp.lines[side])
                .count();
            let across = Dir::ALL
                .into_iter()
                .filter_map(|d| grid.point_neighbor(point, d))
                .filter(|&other| inside[other] != inside[point])
                .count();
            assert_eq!(number, across, "point {point} of\n{}", lp.to_ascii());
        }
    }
}

#[test]
fn a_cell_has_one_way_in_and_neighbouring_lines_run_opposite_ways() {
    says(VariantId::OneWay, "has one way in and one way out");
    says(
        VariantId::OneWay,
        "Two neighbouring parallel lines always run in opposite directions",
    );
    let mut pairs = 0;
    for lp in loops() {
        let grid = lp.grid();
        let forward = lp.forward();
        for cell in (0..grid.n_cells()).filter(|&cell| !lp.blocked[cell]) {
            // A crossing leaves the cell if it goes away from it.
            let leaves = |side: SideId| Some((grid.side_cells(side).0 == cell) == forward[side]?);
            let ways: Vec<bool> = grid
                .cell_sides(cell)
                .into_iter()
                .flatten()
                .filter_map(leaves)
                .collect();
            assert!(ways == [false, true] || ways == [true, false], "{cell}");
        }
        // Two lines run side by side where they cross two sides that follow
        // each other on one grid line.
        for side in 0..grid.n_sides() {
            let (vertical, r, c) = grid.side_rc(side);
            let next = if vertical {
                (r + 1 < lp.n).then(|| grid.v_side(r + 1, c))
            } else {
                (c + 1 < lp.n).then(|| grid.h_side(r, c + 1))
            };
            let Some(next) = next else { continue };
            if let (Some(one), Some(other)) = (forward[side], forward[next]) {
                pairs += 1;
                assert_ne!(one, other, "sides {side} and {next}");
            }
        }
    }
    assert!(pairs > 0);
}

#[test]
fn the_colours_of_a_part_of_the_board_give_the_lines_that_leave_it() {
    for variant in [VariantId::Walls, VariantId::Fords, VariantId::Lakes] {
        says(
            variant,
            "outnumber those that leave it from light cells by 2k",
        );
    }
    for lp in loops() {
        let grid = lp.grid();
        let n = lp.n;
        // Every rectangle, the whole board included; black cells have no
        // colour and are no part of it.
        for (r1, c1) in (0..n).flat_map(|r| (0..n).map(move |c| (r, c))) {
            for (r2, c2) in (r1..n).flat_map(|r| (c1..n).map(move |c| (r, c))) {
                let part = |cell: CellId| {
                    let (r, c) = grid.cell_rc(cell);
                    (r1..=r2).contains(&r) && (c1..=c2).contains(&c) && !lp.blocked[cell]
                };
                let cells = (0..grid.n_cells()).filter(|&cell| part(cell));
                let surplus: i32 = cells
                    .map(|cell| if grid.is_dark(cell) { 1 } else { -1 })
                    .sum();
                // Lines that leave the part, from dark cells minus from
                // light cells.
                let mut leaving = 0;
                for side in (0..grid.n_sides()).filter(|&side| lp.lines[side]) {
                    let (a, b) = grid.side_cells(side);
                    if part(a) != part(b) {
                        let from = if part(a) { a } else { b };
                        leaving += if grid.is_dark(from) { 1 } else { -1 };
                    }
                }
                assert_eq!(leaving, 2 * surplus, "{}", lp.to_ascii());
            }
        }
    }
}

#[test]
fn a_region_that_is_passed_in_one_go_is_crossed_twice_and_ends_at_its_dead_ends() {
    says(VariantId::Lakes, "exactly twice");
    says(VariantId::Lakes, "has k - 1 lines between its cells");
    says(VariantId::Lakes, "is an end of the visit");
    let mut dead_ends = 0;
    for lp in loops() {
        let grid = lp.grid();
        let cycle = lp.cycle();
        // The loop passes a region in one go exactly if its cells follow
        // each other on the loop. Stretches of the loop are such regions;
        // rectangles are regions of both kinds.
        let mut regions: Vec<Vec<CellId>> = Vec::new();
        for start in 0..cycle.len() {
            for length in [2, 3, 5, 8] {
                let stretch = (0..length).map(|i| cycle[(start + i) % cycle.len()]);
                regions.push(stretch.collect());
            }
        }
        for (r, c) in (0..lp.n - 1).flat_map(|r| (0..lp.n - 2).map(move |c| (r, c))) {
            let block = (0..2).flat_map(|dr| (0..3).map(move |dc| (r + dr, c + dc)));
            let cells: Vec<CellId> = block.map(|(r, c)| grid.cell(r, c)).collect();
            if cells.iter().all(|&cell| !lp.blocked[cell]) {
                regions.push(cells);
            }
        }
        for cells in regions {
            let mut member = vec![false; grid.n_cells()];
            for &cell in &cells {
                member[cell] = true;
            }
            // The cells after which the loop leaves the region.
            let leaves: Vec<usize> = (0..cycle.len())
                .filter(|&i| member[cycle[i]] && !member[cycle[(i + 1) % cycle.len()]])
                .collect();
            let in_one_go = leaves.len() == 1;
            let crossed = |inner: bool| {
                (0..grid.n_sides())
                    .filter(|&side| {
                        let (a, b) = grid.side_cells(side);
                        lp.lines[side]
                            && (member[a] || member[b])
                            && (member[a] == member[b]) == inner
                    })
                    .count()
            };
            assert_eq!(crossed(false) == 2, in_one_go, "{}", lp.to_ascii());
            if !in_one_go {
                continue;
            }
            assert_eq!(crossed(true), cells.len() - 1);
            // The two ends of the visit: the cell the loop leaves from, and
            // the one it came in by.
            let last = cycle[leaves[0]];
            let first = cycle[(leaves[0] + cycle.len() + 1 - cells.len()) % cycle.len()];
            for &cell in &cells {
                let ways_on = Dir::ALL
                    .into_iter()
                    .filter_map(|d| grid.neighbor(cell, d))
                    .filter(|&next| member[next])
                    .count();
                if ways_on == 1 {
                    dead_ends += 1;
                    assert!(cell == first || cell == last, "{}", lp.to_ascii());
                }
            }
        }
    }
    assert!(dead_ends > 0);
}
