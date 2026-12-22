//! What the tips say of every loop, tried on every loop of small boards.
//!
//! A tip is a consequence of the rules that is told to a newcomer, so it has
//! to be true of every puzzle it is shown with: on an open board, on one
//! with black cells and on one with walls. Each test takes one tip of
//! [`rule_text`], finds its claim in the sentence, and checks the claim on
//! all loops of three boards. A wall takes loops away from a board and adds
//! none, so the loops of the boards without walls stand for those with.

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

/// A wall is a side that the loop does not cross, and nothing else: a board
/// with walls has the loops of the board without them that cross none. So
/// what holds for every side that a loop does not cross holds for every
/// wall, and the tests need no boards with walls of their own.
#[test]
fn the_loops_of_a_board_with_walls_are_those_that_cross_no_wall() {
    let grid = Grid::new(6);
    let walls = [grid.v_side(2, 2), grid.h_side(1, 4), grid.v_side(4, 1)];
    let open = Board::open(6);
    let mut walled = open.clone();
    for side in walls {
        walled.forbidden[side] = true;
    }
    let list = |board: &Board| -> Vec<Loop> {
        let table = LoopTable::new(board);
        (0..table.count()).map(|index| table.nth(index)).collect()
    };
    let crossing_none: Vec<Loop> = list(&open)
        .into_iter()
        .filter(|lp| walls.iter().all(|&side| !lp.lines[side]))
        .collect();
    assert!(!crossing_none.is_empty() && crossing_none.len() < 1072);
    assert_eq!(list(&walled), crossing_none);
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

/// The steps of a loop from cell to cell in the order of a clockwise walk.
/// The walk follows the lines from the first open cell, and its sense is
/// that of the area it goes round: nothing here asks the loop which of its
/// points are inside.
fn clockwise(lp: &Loop) -> Vec<(CellId, CellId)> {
    let grid = lp.grid();
    let start = (0..grid.n_cells())
        .find(|&cell| !lp.blocked[cell])
        .expect("an open cell");
    let mut walk = vec![start];
    let (mut from, mut at) = (None, start);
    loop {
        let next = Dir::ALL
            .into_iter()
            .filter(|&d| grid.cell_side(at, d).is_some_and(|side| lp.lines[side]))
            .filter_map(|d| grid.neighbor(at, d))
            .find(|&next| Some(next) != from)
            .expect("the loop goes on");
        if next == start {
            break;
        }
        walk.push(next);
        (from, at) = (Some(at), next);
    }
    assert_eq!(walk.len(), lp.n_open());
    let steps = |walk: &[CellId]| -> Vec<(CellId, CellId)> {
        let next = walk.iter().cycle().skip(1);
        walk.iter().copied().zip(next.copied()).collect()
    };
    // Twice the area the walk goes round. With columns for x and rows,
    // which grow downwards, for y it is positive for a clockwise walk.
    let area: isize = steps(&walk)
        .into_iter()
        .map(|(a, b)| {
            let ((r0, c0), (r1, c1)) = (grid.cell_rc(a), grid.cell_rc(b));
            (c0 * r1) as isize - (c1 * r0) as isize
        })
        .sum();
    assert_ne!(area, 0);
    if area < 0 {
        walk.reverse();
    }
    steps(&walk)
}

/// The two ends of the side between two neighbouring cells: the one on the
/// right and the one on the left of someone who steps from `from` to `to`.
fn hands(grid: Grid, from: CellId, to: CellId) -> (PointId, PointId) {
    let ((r0, c0), (r1, c1)) = (grid.cell_rc(from), grid.cell_rc(to));
    // Twice the row and the column of the middle of the side, and the step
    // across it. Rows grow downwards, so the right hand of a step
    // `(dr, dc)` points to `(dc, -dr)`.
    let (mid_r, mid_c) = ((r0 + r1 + 1) as isize, (c0 + c1 + 1) as isize);
    let (dr, dc) = (r1 as isize - r0 as isize, c1 as isize - c0 as isize);
    let end = |sign: isize| {
        let (r, c) = ((mid_r + sign * dc) / 2, (mid_c - sign * dr) / 2);
        grid.point(r as usize, c as usize)
    };
    (end(1), end(-1))
}

#[test]
fn a_chain_whose_ends_are_neighbours_is_closed_only_by_the_whole_loop() {
    for variant in VariantId::ALL {
        says(
            variant,
            "Never close a loop early: when the two ends of one chain of lines are neighbours, the side between them gets an ×, unless that line completes the whole loop.",
        );
    }
    // The chains with neighbouring ends that are not the whole loop, by the
    // black cells of their board.
    let mut chains: Vec<(Vec<bool>, usize)> = Vec::new();
    for lp in loops() {
        let grid = lp.grid();
        let cycle = lp.cycle();
        let len = cycle.len();
        let mut found = 0;
        // A chain is a run of cells that follow each other on the loop, of
        // three cells or more, from any cell on.
        for start in 0..len {
            let end = |cells: usize| cycle[(start + cells - 1) % len];
            for cells in 3..len {
                let (first, last) = (cycle[start], end(cells));
                if let Some(side) = grid.side_between(first, last) {
                    found += 1;
                    assert!(!lp.lines[side], "{first} to {last} of\n{}", lp.to_ascii());
                }
            }
            // The chain of every cell is the whole loop: its two ends are
            // neighbours, and the side between them is a line.
            let (first, last) = (cycle[start], end(len));
            let side = grid.side_between(first, last).expect("neighbours");
            assert!(lp.lines[side], "{first} to {last} of\n{}", lp.to_ascii());
        }
        match chains
            .iter_mut()
            .find(|(blocked, _)| *blocked == lp.blocked)
        {
            Some((_, count)) => *count += found,
            None => chains.push((lp.blocked.clone(), found)),
        }
    }
    // Every board has them.
    assert_eq!(chains.len(), 3);
    assert!(chains.iter().all(|&(_, count)| count > 0), "{chains:?}");
}

#[test]
fn the_places_of_a_grid_line_are_counted_as_the_tips_say() {
    says(
        VariantId::Fords,
        "A grid line that has been crossed as often as its number says is crossed nowhere else: every other place on it gets an ×.",
    );
    says(
        VariantId::Fords,
        "When the places still open on a grid line are exactly as many as the crossings it still needs, the loop crosses at every one of them.",
    );
    says(
        VariantId::Fords,
        "A number as large as the board is wide, for example, means the loop crosses that line at every place.",
    );
    says(
        VariantId::Fords,
        "A place with a wall on it cannot be crossed, so it does not count as a place.",
    );
    says(
        VariantId::Fords,
        "A place beside a black cell cannot be crossed, so it does not count as a place.",
    );
    // What a place of a grid line shows on a board that the loop solves.
    #[derive(Clone, Copy, PartialEq, Eq)]
    enum Shown {
        Line,
        Cross,
        Wall,
        Open,
    }
    use Shown::{Cross, Line, Open, Wall};
    let (mut reached, mut needs_all, mut whole, mut beside_a_wall) = (0, 0, 0, 0);
    let mut beside_a_black_cell = 0;
    for lp in loops() {
        let grid = lp.grid();
        for (vertical, index) in [false, true]
            .into_iter()
            .flat_map(|vertical| (1..lp.n).map(move |index| (vertical, index)))
        {
            // A grid line has as many places as the board is wide.
            let places = grid.line_sides(vertical, index);
            assert_eq!(places.len(), lp.n);
            let number = places.iter().filter(|&&side| lp.lines[side]).count();
            // The loop comes back across the line as often as it goes over.
            assert_eq!(number % 2, 0, "line {index} of\n{}", lp.to_ascii());
            if number == lp.n {
                whole += 1;
                assert!(places.iter().all(|&side| lp.lines[side]));
            }
            // Every board that the loop solves: a place it crosses has its
            // line or is still open; another one has a wall or an × or is
            // still open. A place beside a black cell is never crossed, and
            // the tip says it is no place at all: whatever the page shows
            // there, it is never counted as open.
            let choices: Vec<&[Shown]> = places
                .iter()
                .map(|&side| {
                    let (a, b) = grid.side_cells(side);
                    if lp.blocked[a] || lp.blocked[b] {
                        assert!(!lp.lines[side], "{}", lp.to_ascii());
                        &[Cross][..]
                    } else if lp.lines[side] {
                        &[Line, Open][..]
                    } else {
                        &[Cross, Wall, Open][..]
                    }
                })
                .collect();
            let black = places.iter().any(|&side| {
                let (a, b) = grid.side_cells(side);
                lp.blocked[a] || lp.blocked[b]
            });
            let boards: usize = choices.iter().map(|choice| choice.len()).product();
            for mut board in 0..boards {
                let mut shown = Vec::with_capacity(places.len());
                for choice in &choices {
                    shown.push(choice[board % choice.len()]);
                    board /= choice.len();
                }
                let count = |what: Shown| shown.iter().filter(|&&place| place == what).count();
                let (drawn, open, walls) = (count(Line), count(Open), count(Wall));
                let needs = number - drawn;
                // The places still open that the loop crosses.
                let crossed = (0..places.len())
                    .filter(|&i| shown[i] == Open && lp.lines[places[i]])
                    .count();
                assert_eq!(crossed, needs);
                if needs == 0 && open > 0 {
                    // Crossed as often as the number says: nowhere else.
                    reached += 1;
                    assert_eq!(crossed, 0);
                }
                if open == needs && open > 0 {
                    // As many places as crossings still needed: every one.
                    needs_all += 1;
                    assert_eq!(crossed, open);
                    // With a wall on the line the count comes out only if
                    // the wall is not taken for a place, and so it does
                    // with a place beside a black cell.
                    beside_a_wall += usize::from(walls > 0);
                    beside_a_black_cell += usize::from(black);
                }
            }
        }
    }
    assert!(reached > 0 && needs_all > 0 && whole > 0 && beside_a_wall > 0);
    assert!(beside_a_black_cell > 0);
}

#[test]
fn the_lines_along_a_row_are_its_cells_less_half_the_numbers_beside_it() {
    says(
        VariantId::Fords,
        "The lines that join the cells of a row (or column) are as many as its cells, less half the sum of the numbers of the two grid lines beside it (both need a number; the frame counts as 0).",
    );
    says(
        VariantId::Fords,
        "For example, if the grid line next to a row along the frame has the number 2, the row has just one line fewer than cells, so all its cells are joined in one straight run.",
    );
    // On a board with black cells the cells of a row are those that are
    // not black, which is what this test counts.
    says(
        VariantId::Fords,
        "The lines that join the cells of a row (or column) are as many as its cells other than the black ones, less half the sum of the numbers of the two grid lines beside it (both need a number; the frame counts as 0).",
    );
    // The tip of any part of the board names such a row as a part worth
    // trying, by the lines that leave it.
    says(
        VariantId::Fords,
        "Parts worth trying: a row or column between two numbered grid lines, which as many lines leave as the two numbers say together,",
    );
    says(
        VariantId::Fords,
        "For example, if the grid line next to a row along the frame has the number 2, the row has just one line fewer than such cells, so all of them are joined in one straight run.",
    );
    // Rows along the frame beside a grid line crossed twice, those of them
    // with black cells, rows with black cells, and rows between two grid
    // lines.
    let (mut examples, mut black_examples, mut with_black, mut middle) = (0, 0, 0, 0);
    for lp in loops() {
        let grid = lp.grid();
        let n = lp.n;
        // How often the loop crosses the grid line `index` (0 and n are
        // the frame).
        let number = |vertical: bool, index: usize| -> i64 {
            if index == 0 || index == n {
                return 0;
            }
            let sides = grid.line_sides(vertical, index);
            sides.into_iter().filter(|&side| lp.lines[side]).count() as i64
        };
        // Rows first, then columns: a column is a row of the board turned.
        for (column, at) in [false, true]
            .into_iter()
            .flat_map(|column| (0..n).map(move |at| (column, at)))
        {
            let cell = |k: usize| {
                if column {
                    grid.cell(k, at)
                } else {
                    grid.cell(at, k)
                }
            };
            // The open cells of the row by their place along it, and the
            // sides between two neighbouring cells of it.
            let open: Vec<usize> = (0..n).filter(|&k| !lp.blocked[cell(k)]).collect();
            let inner: Vec<SideId> = (1..n)
                .map(|k| grid.side_between(cell(k - 1), cell(k)).expect("neighbours"))
                .collect();
            let lines = inner.iter().filter(|&&side| lp.lines[side]).count() as i64;
            // The grid lines beside the row are the lines of rows or columns
            // that the row lies between.
            let (before, after) = (number(column, at), number(column, at + 1));
            // The lines that leave the row, from any of its cells to a cell
            // that is not in the row: as many as the two grid lines are
            // crossed together.
            let mut leaving = 0;
            for from in (0..n).map(cell) {
                for d in Dir::ALL {
                    let (Some(side), Some(to)) = (grid.cell_side(from, d), grid.neighbor(from, d))
                    else {
                        continue;
                    };
                    let (r, c) = grid.cell_rc(to);
                    let outside = if column { c != at } else { r != at };
                    leaving += i64::from(outside && lp.lines[side]);
                }
            }
            assert_eq!(leaving, before + after, "row {at} (column: {column})");
            let cells = open.len() as i64;
            assert_eq!(
                2 * lines,
                2 * cells - (before + after),
                "row {at} (column: {column}) of\n{}",
                lp.to_ascii()
            );
            with_black += usize::from(open.len() < n);
            middle += usize::from(at > 0 && at < n - 1);
            // The example: a row along the frame whose other grid line is
            // crossed twice is one unbroken run, joined by every side
            // between two of its open cells.
            let next = if at == 0 { after } else { before };
            if (at == 0 || at == n - 1) && next == 2 {
                examples += 1;
                black_examples += usize::from(open.len() < n);
                let (first, last) = (open[0], open[open.len() - 1]);
                assert_eq!(last - first + 1, open.len(), "{}", lp.to_ascii());
                for k in 1..n {
                    if !lp.blocked[cell(k - 1)] && !lp.blocked[cell(k)] {
                        assert!(lp.lines[inner[k - 1]], "{}", lp.to_ascii());
                    }
                }
            }
        }
    }
    assert!(
        examples > 0 && black_examples > 0,
        "{examples} {black_examples}"
    );
    assert!(with_black > 0 && middle > 0);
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
fn a_line_along_the_frame_goes_the_way_of_the_arrow_beside_it() {
    says(
        VariantId::OneWay,
        "The loop is travelled clockwise (the arrows round the frame show the direction). A line that runs along the frame goes the way of the arrow beside it. The inside of the loop",
    );
    // The arrows round the frame, as steps (rows down, columns right):
    // east along the top, south along the right, west along the bottom
    // and north along the left.
    let arrows: [(isize, isize); 4] = [(0, 1), (1, 0), (0, -1), (-1, 0)];
    let mut along = [0; 4];
    for lp in loops() {
        let grid = lp.grid();
        let last = lp.n - 1;
        for (from, to) in clockwise(&lp) {
            let ((r0, c0), (r1, c1)) = (grid.cell_rc(from), grid.cell_rc(to));
            // A line between two cells of the outermost row or column
            // that runs parallel to the frame beside it.
            let beside = [
                r0 == 0 && r1 == 0,
                c0 == last && c1 == last,
                r0 == last && r1 == last,
                c0 == 0 && c1 == 0,
            ];
            let step = (r1 as isize - r0 as isize, c1 as isize - c0 as isize);
            for edge in (0..4).filter(|&edge| beside[edge]) {
                along[edge] += 1;
                assert_eq!(step, arrows[edge], "{from} to {to} of\n{}", lp.to_ascii());
            }
        }
    }
    assert!(along.iter().all(|&lines| lines > 0));
}

#[test]
fn a_ledge_is_crossed_with_the_inside_on_the_right() {
    let tip = "The frame is outside. The two ends of a side lie on the same side when the loop does not cross it (a wall, an ×) and on different sides when it does.";
    says(VariantId::OneWay, tip);
    says(
        VariantId::OneWay,
        "Going over a ledge, the end of the ledge on the right of the way across is inside and the end on its left is outside.",
    );
    says(
        VariantId::OneWay,
        "So a ledge whose right-hand end is known to be outside, or whose left-hand end is known to be inside, stays uncrossed.",
    );
    let (mut crossed, mut barred) = (0, 0);
    for lp in loops() {
        let grid = lp.grid();
        // A point is inside if a walk to it from the frame meets the loop
        // an odd number of times.
        let inside = lp.inside();
        for point in (0..grid.n_points()).filter(|&point| grid.is_border_point(point)) {
            assert!(!inside[point]);
        }
        // A wall and a side with an × are sides that the loop does not
        // cross, and the loops of a board with walls are among these, so
        // every side stands for them here.
        for side in 0..grid.n_sides() {
            let (p, q) = grid.side_points(side);
            assert_eq!(inside[p] != inside[q], lp.lines[side], "side {side}");
        }
        // A ledge lies on a side and allows one way across. Whatever side
        // and way: the loop goes that way only with the inside on its right
        // and the outside on its left.
        let steps = clockwise(&lp);
        assert_eq!(steps.len(), lp.lines.iter().filter(|&&line| line).count());
        for side in 0..grid.n_sides() {
            let (first, second) = grid.side_cells(side);
            for (from, to) in [(first, second), (second, first)] {
                let (right, left) = hands(grid, from, to);
                let fits = inside[right] && !inside[left];
                if steps.contains(&(from, to)) {
                    crossed += 1;
                    assert!(fits, "{from} to {to} of\n{}", lp.to_ascii());
                }
                if !fits {
                    barred += 1;
                    assert!(!steps.contains(&(from, to)));
                }
            }
        }
    }
    assert!(crossed > 0 && barred > crossed);
}

#[test]
fn the_colours_of_a_part_of_the_board_give_the_lines_that_leave_it() {
    for variant in [VariantId::Walls, VariantId::Fords, VariantId::Lakes] {
        says(
            variant,
            "outnumber those that leave it from light cells by 2k",
        );
    }
    // Line counts say it of any part of the board after a grid line.
    says(
        VariantId::Fords,
        "the same count works for any part of the board, not only for one side of a grid line. If a part has k more dark cells than light ones, the lines that leave it from dark cells outnumber those that leave it from light cells by 2k.",
    );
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

/// One side of a grid line as its tips count it.
struct OneSide {
    /// The crossings of the line by the colour of their cell on this side,
    /// dark first.
    from: [usize; 2],
    /// The places of the line by the colour of their cell on this side,
    /// dark first: a place beside a black cell is none.
    places: [usize; 2],
    /// The open cells on this side, dark minus light.
    surplus: i32,
}

impl OneSide {
    /// What the count gives the colours, dark first: the number of the line
    /// split in two halves, and two more crossings from the colour with a
    /// cell more for each such cell.
    fn gives(&self) -> [i32; 2] {
        let number = (self.from[0] + self.from[1]) as i32;
        [number / 2 + self.surplus, number / 2 - self.surplus]
    }
}

/// The side before a grid line (above it or left of it) or the one after it.
fn one_side(lp: &Loop, vertical: bool, index: usize, before: bool) -> OneSide {
    let grid = lp.grid();
    let side_of = |cell: CellId| {
        let (r, c) = grid.cell_rc(cell);
        (if vertical { c } else { r } < index) == before
    };
    let surplus = (0..grid.n_cells())
        .filter(|&cell| side_of(cell) && !lp.blocked[cell])
        .map(|cell| if grid.is_dark(cell) { 1 } else { -1 })
        .sum();
    let (mut from, mut places) = ([0, 0], [0, 0]);
    for side in grid.line_sides(vertical, index) {
        let (a, b) = grid.side_cells(side);
        if lp.blocked[a] || lp.blocked[b] {
            continue;
        }
        let colour = usize::from(!grid.is_dark(if side_of(a) { a } else { b }));
        places[colour] += 1;
        from[colour] += usize::from(lp.lines[side]);
    }
    OneSide {
        from,
        places,
        surplus,
    }
}

/// The last sentence of the tips of one grid line on one side of it: the
/// crossings from a colour are what the count gives it, so once that many
/// are drawn, no other place of that colour on that side is crossed.
/// Returns whether there is such a place to get an ×.
fn every_other_place_gets_a_cross(seen: &OneSide, at: &str) -> [bool; 2] {
    let gives = seen.gives();
    [0, 1].map(|colour| {
        assert_eq!(seen.from[colour] as i32, gives[colour], "{at}");
        seen.places[colour] > seen.from[colour]
    })
}

/// The grid lines of a board, horizontal ones first.
fn grid_lines(n: usize) -> impl Iterator<Item = (bool, usize)> {
    [false, true]
        .into_iter()
        .flat_map(move |vertical| (1..n).map(move |index| (vertical, index)))
}

#[test]
fn without_black_cells_one_side_of_a_grid_line_gives_its_crossings_in_halves() {
    says(
        VariantId::Fords,
        "Now take all the cells on one side of a grid line. On a board without black cells they are as many dark as light, so the loop crosses that grid line as often from the dark cells of that side as from its light cells.",
    );
    says(
        VariantId::Fords,
        "A grid line with the number 4, for example, is crossed twice from dark cells and twice from light cells.",
    );
    says(
        VariantId::Fords,
        "Once the crossings from one colour are all drawn, every other place where the loop could cross from a cell of that colour gets an ×.",
    );
    // Lines crossed twice, four times, and more often, and the sides of a
    // line with a place of a colour beyond its crossings.
    let (mut numbers, mut crossed_out) = ([0usize; 3], 0);
    for lp in loops().iter().filter(|lp| !lp.blocked.contains(&true)) {
        let grid = lp.grid();
        for (vertical, index) in grid_lines(lp.n) {
            for before in [true, false] {
                let seen = one_side(lp, vertical, index, before);
                let at = format!("line {index} of\n{}", lp.to_ascii());
                // On a board without black cells, the cells on one side of
                // a grid line are as many dark as light.
                assert_eq!(seen.surplus, 0, "{at}");
                crossed_out += every_other_place_gets_a_cross(&seen, &at)
                    .iter()
                    .filter(|&&any| any)
                    .count();
                // The crossings by the colour of their cell in the row or
                // column along the line: a crossing goes from a cell of that
                // row, so it comes to the same as all the cells on the side.
                let along = if before { index - 1 } else { index };
                let mut from = [0, 0];
                for side in grid.line_sides(vertical, index) {
                    if !lp.lines[side] {
                        continue;
                    }
                    let (a, b) = grid.side_cells(side);
                    let (r, c) = grid.cell_rc(a);
                    let cell = if (if vertical { c } else { r }) == along {
                        a
                    } else {
                        b
                    };
                    from[usize::from(!grid.is_dark(cell))] += 1;
                }
                assert_eq!(from[0], from[1], "{at}");
                assert_eq!(from, seen.from);
                let number = from[0] + from[1];
                if number == 4 {
                    assert_eq!(from, [2, 2]);
                }
                match number {
                    2 => numbers[0] += 1,
                    4 => numbers[1] += 1,
                    _ => numbers[2] += 1,
                }
            }
        }
    }
    assert!(numbers.iter().all(|&count| count > 0), "{numbers:?}");
    assert!(crossed_out > 0);
}

#[test]
fn the_cells_on_one_side_of_a_grid_line_give_the_colours_of_its_crossings() {
    says(
        VariantId::Fords,
        "Now count all the cells on one side of a grid line. If they are as many dark as light, the loop crosses that grid line as often from the dark cells of that side as from its light cells.",
    );
    says(
        VariantId::Fords,
        "If one colour has one cell more, two more crossings come from the cells of that colour.",
    );
    says(
        VariantId::Fords,
        "Once the crossings from one colour are all drawn, every other place where the loop could cross from a cell of that colour gets an ×.",
    );
    // Sides with as many cells of each colour, and with one more of one
    // colour. On a board six cells wide no side of a line has two more: the
    // three cells of a colour along the line could not take four more
    // crossings. Of both kinds, the sides with a place of a colour beyond
    // its crossings.
    let (mut surpluses, mut crossed_out) = ([0usize; 2], [0usize; 2]);
    let boards = loops().into_iter().filter(|lp| lp.blocked.contains(&true));
    for lp in boards {
        for (vertical, index) in grid_lines(lp.n) {
            for before in [true, false] {
                let seen = one_side(&lp, vertical, index, before);
                let (from, surplus) = (seen.from, seen.surplus);
                let at = format!("line {index} of\n{}", lp.to_ascii());
                match surplus {
                    0 => assert_eq!(from[0], from[1], "{at}"),
                    1 => assert_eq!(from[0], from[1] + 2, "{at}"),
                    -1 => assert_eq!(from[1], from[0] + 2, "{at}"),
                    _ => {}
                }
                // Whatever the surplus: twice as many more crossings.
                assert_eq!(from[0] as i32 - from[1] as i32, 2 * surplus, "{at}");
                surpluses[surplus.unsigned_abs() as usize] += 1;
                let any = every_other_place_gets_a_cross(&seen, &at);
                crossed_out[surplus.unsigned_abs() as usize] += usize::from(any.contains(&true));
            }
        }
    }
    assert!(surpluses.iter().all(|&count| count > 0), "{surpluses:?}");
    assert!(
        crossed_out.iter().all(|&count| count > 0),
        "{crossed_out:?}"
    );
}

#[test]
fn a_region_that_is_passed_in_one_go_is_crossed_twice_and_ends_at_its_dead_ends() {
    says(VariantId::Lakes, "exactly twice");
    says(VariantId::Lakes, "has k - 1 lines between its cells");
    says(
        VariantId::Lakes,
        "A cell from which only one side leads to another cell of its region is an end of the visit",
    );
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
                // The sides of the cell that lead to another cell of the
                // region, and those of them that the loop crosses.
                let (ways_on, lines_on) = Dir::ALL
                    .into_iter()
                    .filter_map(|d| Some((grid.cell_side(cell, d)?, grid.neighbor(cell, d)?)))
                    .filter(|&(_, next)| member[next])
                    .fold((0, 0), |(ways, lines), (side, _)| {
                        (ways + 1, lines + usize::from(lp.lines[side]))
                    });
                if ways_on == 1 {
                    dead_ends += 1;
                    assert!(cell == first || cell == last, "{}", lp.to_ascii());
                }
                // A wall or an × between two cells of the region takes a
                // way on away, and the loop does not cross it. A cell is an
                // end of the visit exactly when the loop crosses at most
                // one side that leads on, so it is one all the same.
                assert_eq!(
                    lines_on <= 1,
                    cell == first || cell == last,
                    "{}",
                    lp.to_ascii()
                );
            }
        }
    }
    assert!(dead_ends > 0);
}

#[test]
fn a_region_passed_in_one_go_begins_and_ends_with_the_colour_it_has_more_of() {
    says(
        VariantId::Lakes,
        "For example, a tinted region with as many dark cells as light ones is entered at a cell of one colour and left at a cell of the other; a region with one more cell of one colour is entered and left at cells of that colour.",
    );
    let (mut even, mut odd) = (0, 0);
    for lp in loops() {
        let grid = lp.grid();
        let n = lp.n;
        let cycle = lp.cycle();
        // Every rectangle of open cells that the loop passes in one go.
        for (r1, c1) in (0..n).flat_map(|r| (0..n).map(move |c| (r, c))) {
            for (r2, c2) in (r1..n).flat_map(|r| (c1..n).map(move |c| (r, c))) {
                let member = |cell: CellId| {
                    let (r, c) = grid.cell_rc(cell);
                    (r1..=r2).contains(&r) && (c1..=c2).contains(&c)
                };
                let cells: Vec<CellId> = (0..grid.n_cells()).filter(|&cell| member(cell)).collect();
                if cells.iter().any(|&cell| lp.blocked[cell]) {
                    continue;
                }
                let leaves: Vec<usize> = (0..cycle.len())
                    .filter(|&i| member(cycle[i]) && !member(cycle[(i + 1) % cycle.len()]))
                    .collect();
                if leaves.len() != 1 {
                    continue;
                }
                // The cell the loop leaves from, and the one it came in by.
                let last = cycle[leaves[0]];
                let first = cycle[(leaves[0] + cycle.len() + 1 - cells.len()) % cycle.len()];
                let surplus: i32 = cells
                    .iter()
                    .map(|&cell| if grid.is_dark(cell) { 1 } else { -1 })
                    .sum();
                let at = |cell: CellId| grid.is_dark(cell);
                match surplus {
                    0 => {
                        even += 1;
                        assert_ne!(at(first), at(last), "{}", lp.to_ascii());
                    }
                    1 | -1 => {
                        odd += 1;
                        let dark = surplus == 1;
                        assert_eq!((at(first), at(last)), (dark, dark), "{}", lp.to_ascii());
                    }
                    // The visit alternates colours from end to end.
                    _ => panic!("a region passed in one go with {surplus} more dark cells"),
                }
            }
        }
    }
    assert!(even > 0 && odd > 0);
}
