//! Solutions against every loop of small boards, with everything about a loop
//! counted again from the order of its cells.

mod common;

use std::collections::HashSet;

use zebra_loop_core::{Board, Grid, Line, Mark, Puzzle, Rng64, SideId, Solution};

/// Loops of 4×4 and 6×6 boards, without black cells and with some.
fn boards() -> Vec<Vec<Solution>> {
    let mut rng = Rng64::new(3);
    let mut boards = vec![
        common::all_loops(4, &[false; 16]),
        common::all_loops(6, &[false; 36]),
    ];
    while boards.len() < 14 {
        let n = if boards.len() < 6 { 4 } else { 6 };
        let mut black = vec![false; n * n];
        for _ in 0..2 + 2 * rng.below(2) {
            black[rng.index(n * n)] = true;
        }
        let loops = common::all_loops(n, &black);
        if !loops.is_empty() {
            boards.push(loops);
        }
    }
    boards
}

/// The steps of a loop: pairs of cells `(row, column)` that follow each other.
fn steps(solution: &Solution) -> Vec<[(usize, usize); 2]> {
    let cycle = solution.cycle();
    (0..cycle.len())
        .map(|i| [cycle[i], cycle[(i + 1) % cycle.len()]].map(|cell| solution.grid().cell_rc(cell)))
        .collect()
}

/// How many steps of a loop lead from one side of a grid line to the other.
fn crossings_by_walking(solution: &Solution, line: Line) -> usize {
    let before = |(r, c): (usize, usize)| if line.vertical { c } else { r } < line.index;
    let steps = steps(solution);
    steps
        .iter()
        .filter(|[a, b]| before(*a) != before(*b))
        .count()
}

/// Whether a loop solves a puzzle, from its steps alone.
fn satisfies_by_walking(solution: &Solution, puzzle: &Puzzle) -> bool {
    let grid = puzzle.grid();
    let cells: HashSet<usize> = solution.cycle().into_iter().collect();
    let same_board = solution.n() == puzzle.n()
        && (0..grid.n_cells()).all(|c| cells.contains(&c) == puzzle.is_open(c));
    let crosses_a_wall = |[a, b]: &[(usize, usize); 2]| {
        let [a, b] = [a, b].map(|&(r, c)| grid.cell(r, c));
        puzzle.has_wall(grid.side_between(a, b).unwrap())
    };
    same_board
        && !steps(solution).iter().any(crosses_a_wall)
        && grid.lines().all(|line| {
            let count = puzzle.count(line).map(usize::from);
            count.is_none_or(|count| count == crossings_by_walking(solution, line))
        })
}

/// A puzzle that `solution` solves: some of the walls and counts it allows.
fn puzzle_of(solution: &Solution, share: u64, rng: &mut Rng64) -> Puzzle {
    let grid = solution.grid();
    let black = (0..grid.n_cells()).map(|c| solution.is_black(c)).collect();
    let walls = (0..grid.n_sides())
        .map(|s| !solution.has_line(s) && rng.chance(share, 16))
        .collect();
    let counts = grid
        .lines()
        .map(|line| {
            rng.chance(share, 16)
                .then(|| crossings_by_walking(solution, line) as u8)
        })
        .collect();
    Puzzle::new(solution.n(), black, walls, counts).unwrap()
}

#[test]
fn small_boards_have_the_known_numbers_of_loops() {
    for (n, count) in [(2, 1), (3, 0), (4, 6), (5, 0), (6, 1072)] {
        assert_eq!(common::all_loops(n, &vec![false; n * n]).len(), count);
    }
}

#[test]
fn every_loop_can_be_built_from_its_parts() {
    for loops in boards() {
        let distinct: HashSet<Vec<SideId>> = loops.iter().map(|s| s.lines().collect()).collect();
        assert_eq!(distinct.len(), loops.len());
        for s in &loops {
            let grid = s.grid();
            let black: Vec<bool> = (0..grid.n_cells()).map(|c| s.is_black(c)).collect();
            let lines: Vec<bool> = (0..grid.n_sides()).map(|side| s.has_line(side)).collect();
            let ids: Vec<SideId> = s.lines().collect();
            assert_eq!(ids.len(), s.n_open());
            assert_eq!(&Solution::new(s.n(), black.clone(), lines).unwrap(), s);
            assert_eq!(&Solution::from_ids(s.n(), &ids).unwrap(), s);

            let mut cycle = s.cycle();
            assert_eq!(cycle.len(), s.n_open());
            // Clockwise: twice the signed area is positive with rows growing down.
            let area: isize = steps(s)
                .iter()
                .map(|[a, b]| (a.1 * b.0) as isize - (b.1 * a.0) as isize)
                .sum();
            assert!(area > 0, "\n{s}");
            cycle.reverse();
            assert_eq!(&Solution::from_cycle(s.n(), black, &cycle).unwrap(), s);
        }
    }
}

#[test]
fn a_changed_loop_is_no_loop() {
    // Two different loops differ in at least two sides, so no single change of a
    // side gives another loop.
    for s in boards().concat() {
        let grid = s.grid();
        let black: Vec<bool> = (0..grid.n_cells()).map(|c| s.is_black(c)).collect();
        for changed in 0..grid.n_sides() {
            let lines = (0..grid.n_sides())
                .map(|side| s.has_line(side) != (side == changed))
                .collect();
            assert!(Solution::new(s.n(), black.clone(), lines).is_err());
        }
    }
}

#[test]
fn crossings_are_those_of_a_walk_and_even() {
    for s in boards().concat() {
        for line in s.grid().lines() {
            let crossings = usize::from(s.crossings(line));
            assert_eq!(crossings, crossings_by_walking(&s, line), "{line} of\n{s}");
            assert_eq!(crossings % 2, 0, "{line} of\n{s}");
        }
    }
}

#[test]
fn the_loop_runs_between_the_points_inside_and_those_outside() {
    for s in boards().concat() {
        let grid = s.grid();
        let inside = s.inside();
        assert_eq!(inside.len(), grid.n_points());
        for point in (0..grid.n_points()).filter(|&point| grid.is_border_point(point)) {
            assert!(!inside[point], "point {point} of\n{s}");
        }
        for side in 0..grid.n_sides() {
            let (p, q) = grid.side_points(side);
            assert_eq!(
                inside[p] != inside[q],
                s.has_line(side),
                "side {side} of\n{s}"
            );
        }
        if s.n_open() == grid.n_cells() {
            // Pick's theorem: a loop through all n² cells has n²/2 - 1 inside.
            let count = inside.iter().filter(|&&inside| inside).count();
            assert_eq!(count, s.n_open() / 2 - 1, "\n{s}");
        }
    }
}

#[test]
fn a_loop_satisfies_a_puzzle_when_a_walk_says_so() {
    let mut rng = Rng64::new(4);
    let (mut yes, mut no) = (0, 0);
    let boards = boards();
    for loops in &boards {
        for _ in 0..40 {
            let maker = &loops[rng.index(loops.len())];
            let share = 1 + rng.below(16);
            let puzzle = puzzle_of(maker, share, &mut rng);
            assert!(maker.satisfies(&puzzle));
            for other in &loops[..] {
                let expected = satisfies_by_walking(other, &puzzle);
                assert_eq!(
                    other.satisfies(&puzzle),
                    expected,
                    "\n{}",
                    other.over(&puzzle)
                );
                *if expected { &mut yes } else { &mut no } += 1;
            }
            // The first loop of every other board: another size or black cells.
            for other in boards.iter().map(|loops| &loops[0]) {
                assert_eq!(
                    other.satisfies(&puzzle),
                    satisfies_by_walking(other, &puzzle)
                );
            }
        }
    }
    assert!(yes > 1000 && no > 1000, "{yes} yes, {no} no");
}

#[test]
fn a_puzzle_with_other_black_cells_is_not_satisfied() {
    let ring = Solution::from_ids(3, &[0, 1, 4, 5, 6, 8, 9, 11]).unwrap();
    let puzzle = |black: &[usize]| Puzzle::from_ids(3, black, &[], &[None; 2], &[None; 2]).unwrap();
    assert!(ring.satisfies(&puzzle(&[4])));
    assert!(!ring.satisfies(&puzzle(&[])));
    assert!(!ring.satisfies(&puzzle(&[4, 8])));
}

#[test]
fn a_board_is_solved_by_the_loop_drawn_on_it_only() {
    let mut rng = Rng64::new(5);
    for loops in boards() {
        let maker = &loops[rng.index(loops.len())];
        let puzzle = puzzle_of(maker, 8, &mut rng);
        let grid = Grid::new(puzzle.n());
        let mut board = Board::new(&puzzle);
        for side in 0..grid.n_sides() {
            assert_eq!(board.is_given(side), !puzzle.side_is_open(side));
            if maker.has_line(side) {
                board.set(side, Mark::Line).unwrap();
            }
        }
        for s in &loops {
            assert_eq!(board.is_solved_by(s), s == maker);
        }
    }
}
