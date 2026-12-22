//! The solver and the loop tables, each as a check of the other.
//!
//! `zebra-loop-sampler` counts and lists the loops of a board by a scan over
//! frontier states; the solver of this crate finds them by search and
//! propagation. The two share nothing but `zebra-loop-core`, so on boards with
//! walls they have to arrive at the same number and at the same loops. The
//! sampler knows nothing about line counts: there its loops are sifted with
//! `Solution::satisfies`, which leaves the solutions of the puzzle.
//!
//! The boards are larger than a brute-force enumeration can handle: sizes 4 to
//! 8 by default, up to 10 in the tests that are run with `-- --ignored`. Their
//! black cells are random; a few boards drawn by hand add what random cells
//! never make: separate rooms, corridors and rings. Boards of sizes 11 to 16,
//! the largest there is, are compared as long as their walls leave few loops.

mod common;

use std::ops::RangeInclusive;

use common::*;
use zebra_loop_core::{Board, Grid, Line, Mark, Puzzle, Rng64, SideId, Solution, sub_seed};
use zebra_loop_sampler::{Field, LoopTable, count_loops, sample_black};
use zebra_loop_solver::engine::{Rules, State, propagate};
use zebra_loop_solver::exact::{NotUnique, is_unique, solve, unique_solution};

/// Puzzles with more loops than this are left out of the count comparisons.
const MAX_COUNTED: u128 = 20_000;

/// Puzzles whose board has more loops than this are left out of the set
/// comparisons.
const MAX_LISTED: u128 = 3_000;

/// The board of size `n` without clues that has these black cells, one flag per
/// cell.
fn board_with_black(n: usize, black: Vec<bool>) -> Puzzle {
    let grid = Grid::new(n);
    let (walls, counts) = (vec![false; grid.n_sides()], vec![None; grid.n_lines()]);
    Puzzle::new(n, black, walls, counts).unwrap()
}

/// A random board and what the sampler knows about it.
struct Sample {
    /// The board without clues.
    base: Puzzle,
    /// Every loop of the board.
    table: LoopTable,
    /// One of them, drawn uniformly, and the walls on its unused sides in
    /// random order; `None` if the board has no loop.
    source: Option<(Solution, Vec<Clue>)>,
}

/// A board of size `n` with black cells from `sample_black`: few of them more
/// often than many, because many leave most boards without a loop.
fn sample(n: usize, rng: &mut Rng64) -> Sample {
    let choices = n / 2 + 1;
    let k = n % 2 + 2 * rng.index(choices).min(rng.index(choices));
    let black = sample_black(n, k, rng).expect("so few black cells are easy to place");
    let base = board_with_black(n, black);
    assert_eq!(base.n_open(), n * n - k);
    let field = Field::from_puzzle(&base);
    let table = LoopTable::new(&field);
    assert_eq!(table.count(), count_loops(&field));
    let source = table.sample(rng).map(|lp| {
        assert!(lp.satisfies(&base));
        let mut walls = wall_clues(&lp);
        rng.shuffle(&mut walls);
        (lp, walls)
    });
    Sample {
        base,
        table,
        source,
    }
}

/// Calls `compare` with fewer and fewer of `walls`: all of them first, then 1
/// to 4 fewer each time, down to none. `compare` returns false once the puzzle
/// has too many loops, which ends the descent: fewer walls only add loops.
fn descend(walls: &[Clue], rng: &mut Rng64, mut compare: impl FnMut(&[Clue], &mut Rng64) -> bool) {
    let mut keep = walls.len();
    while compare(&walls[..keep], rng) && keep > 0 {
        keep -= 1 + rng.index(keep.min(4));
    }
}

/// What the comparisons of one test covered.
#[derive(Debug, Default)]
struct Tally {
    /// Puzzles on which the two methods were compared ...
    compared: usize,
    /// ... without a solution, with exactly one, with a thousand or more.
    none: usize,
    unique: usize,
    large: usize,
    /// Solutions, over all compared puzzles.
    solutions: usize,
    /// Puzzles left out because they have too many loops.
    skipped: usize,
}

impl Tally {
    fn record(&mut self, solutions: usize) {
        self.compared += 1;
        self.none += usize::from(solutions == 0);
        self.unique += usize::from(solutions == 1);
        self.large += usize::from(solutions >= 1000);
        self.solutions += solutions;
    }
}

// ----- counts -----

/// Asserts that the solver, with a limit above `count`, finds exactly `count`
/// solutions of `puzzle`.
fn assert_count(puzzle: &Puzzle, count: u128, context: &str) -> usize {
    let count = usize::try_from(count).expect("a count the solver can reach");
    let found = solve(puzzle, count + 1);
    assert_eq!(found.solutions.len(), count, "{context}\n{puzzle}");
    assert_eq!(is_unique(puzzle), count == 1, "{context}\n{puzzle}");
    count
}

/// Compares the number of loops of a puzzle without line counts with the
/// solver, unless there are too many; returns whether the comparison was made.
fn compare_count(puzzle: &Puzzle, tally: &mut Tally, context: &str) -> bool {
    let field = Field::from_puzzle(puzzle);
    let count = count_loops(&field);
    if count > MAX_COUNTED {
        tally.skipped += 1;
        return false;
    }
    assert_eq!(LoopTable::new(&field).count(), count, "{context}");
    tally.record(assert_count(puzzle, count, context));
    true
}

/// Boards with walls: random subsets, from all to none, of the unused sides of
/// a loop drawn on the board, and now and then a wall across that loop.
fn count_boards_with_walls(sizes: RangeInclusive<usize>, boards: u64) -> Tally {
    let mut tally = Tally::default();
    for n in sizes {
        for case in 0..boards {
            let mut rng = Rng64::new(sub_seed(7100 + n as u64, case));
            let context = format!("{n}x{n} board {case}");
            let Sample { base, source, .. } = sample(n, &mut rng);
            let Some((lp, walls)) = source else {
                // Not a single loop: the search has to come back empty-handed.
                tally.record(assert_count(&base, 0, &context));
                continue;
            };
            // With every wall in place the loop has no choice left.
            let full = with_clues(&base, &walls);
            assert_eq!(count_loops(&Field::from_puzzle(&full)), 1, "{context}");
            descend(&walls, &mut rng, |walls, _| {
                let puzzle = with_clues(&base, walls);
                assert!(lp.satisfies(&puzzle), "{context}");
                compare_count(&puzzle, &mut tally, &context)
            });
            // A wall or two across the loop: other loops may remain, or none.
            let used: Vec<SideId> = lp.lines().collect();
            let mut clues = walls[..rng.index(walls.len() + 1)].to_vec();
            for _ in 0..1 + rng.index(2) {
                clues.push(Clue::Wall(used[rng.index(used.len())]));
            }
            let puzzle = with_clues(&base, &clues);
            assert!(!lp.satisfies(&puzzle), "{context}");
            compare_count(&puzzle, &mut tally, &context);
        }
    }
    tally
}

#[test]
fn the_solver_counts_what_the_sampler_counts() {
    let tally = count_boards_with_walls(4..=8, 60);
    assert!(
        tally.compared >= 2000 && tally.none >= 100 && tally.unique >= 500 && tally.large >= 100,
        "{tally:?}"
    );
}

// ----- sets -----

/// Every loop of a table, in its canonical order.
fn listed(table: &LoopTable) -> Vec<Solution> {
    let loops: Vec<Solution> = (0..table.count()).map(|index| table.nth(index)).collect();
    // The canonical order is the lexicographic order of the flags per side, so
    // no loop is listed twice.
    let flags = |lp: &Solution| -> Vec<bool> {
        let sides = 0..lp.grid().n_sides();
        sides.map(|side| lp.has_line(side)).collect()
    };
    assert!(
        loops
            .windows(2)
            .all(|pair| flags(&pair[0]) < flags(&pair[1]))
    );
    loops
}

/// Asserts that the solver finds exactly those loops of `table` that satisfy
/// `puzzle`, and returns them. `table` has to hold the loops of a board that
/// is no stricter than the puzzle.
fn assert_same_set(puzzle: &Puzzle, table: &LoopTable, context: &str) -> Vec<Solution> {
    let all = listed(table);
    let expected = solutions_of(puzzle, &all);
    let found = solve(puzzle, expected.len() + 1);
    assert_eq!(
        line_sets(&found.solutions),
        line_sets(&expected),
        "{context}\n{puzzle}"
    );
    // The table knows every solution, at the place where it lists it.
    for lp in &found.solutions {
        let rank = table.rank(lp).expect("a solution is a loop of the board");
        assert_eq!(all[rank as usize], *lp, "{context}");
    }
    let unique = match &expected[..] {
        [] => Err(NotUnique::NoSolution),
        [only] => Ok(only.clone()),
        _ => Err(NotUnique::SeveralSolutions),
    };
    assert_eq!(unique_solution(puzzle), unique, "{context}\n{puzzle}");
    expected
}

/// Asserts that propagation from `start` agrees with the complete set of the
/// solutions that `start` leaves: it derives only what holds in every one of
/// them, and it reports a contradiction only if there is none.
fn assert_sound(start: &State, solutions: &[Solution], context: &str) {
    let puzzle = start.puzzle();
    for rules in PRESETS {
        let context = format!("{context} {rules}");
        let mut state = start.clone();
        if propagate(&mut state, rules).is_err() {
            assert!(solutions.is_empty(), "{context}\n{puzzle}");
            continue;
        }
        assert_agrees(&state, solutions, &context);
        if state.is_decided() {
            // Nothing is left open: the marks are the one solution, or there
            // is none.
            assert!(solutions.len() <= 1, "{context}\n{puzzle}");
            assert_eq!(
                state.to_solution().as_ref(),
                solutions.first(),
                "{context}\n{puzzle}"
            );
        }
    }
}

/// Boards with walls, where the solutions are the loops of the board.
fn list_boards_with_walls(sizes: RangeInclusive<usize>, boards: u64) -> Tally {
    let mut tally = Tally::default();
    for n in sizes {
        for case in 0..boards {
            let mut rng = Rng64::new(sub_seed(7300 + n as u64, case));
            let context = format!("{n}x{n} board {case}");
            let Sample {
                base,
                table: open,
                source,
            } = sample(n, &mut rng);
            let Some((lp, walls)) = source else {
                continue;
            };
            descend(&walls, &mut rng, |walls, rng| {
                let puzzle = with_clues(&base, walls);
                let table = LoopTable::new(&Field::from_puzzle(&puzzle));
                if table.count() > MAX_LISTED {
                    tally.skipped += 1;
                    return false;
                }
                let solutions = assert_same_set(&puzzle, &table, &context);
                // The sampler sees every clue of this puzzle.
                assert_eq!(solutions.len() as u128, table.count(), "{context}");
                assert!(solutions.contains(&lp), "{context}");
                // Of the loops of the board without walls, the table has a
                // place for exactly those that keep off the walls.
                for _ in 0..8 {
                    let other = open.sample(rng).expect("the board has loops");
                    assert_eq!(
                        table.rank(&other).is_some(),
                        other.satisfies(&puzzle),
                        "{context}\n{puzzle}"
                    );
                }
                assert_sound(&State::new(&puzzle), &solutions, &context);
                tally.record(solutions.len());
                true
            });
        }
    }
    tally
}

#[test]
fn the_solver_lists_what_the_sampler_lists() {
    let tally = list_boards_with_walls(4..=8, 40);
    assert!(
        tally.compared >= 1500 && tally.unique >= 500 && tally.large >= 30,
        "{tally:?}"
    );
}

/// Boards with walls and with sides that must be crossed: mostly sides of the
/// loop the walls come from, now and then any side of the board. For the sampler
/// these are forced sides. A puzzle has no such clue, so on this side they are
/// `Line` marks of a player: the solutions that agree with them are as many as
/// the field has loops, and propagation from the marked board fits them.
fn count_boards_with_forced_sides(sizes: RangeInclusive<usize>, boards: u64) -> Tally {
    let mut tally = Tally::default();
    for n in sizes {
        let n_sides = Grid::new(n).n_sides();
        for case in 0..boards {
            let mut rng = Rng64::new(sub_seed(7200 + n as u64, case));
            let context = format!("{n}x{n} board {case}");
            let Sample { base, source, .. } = sample(n, &mut rng);
            let Some((lp, walls)) = source else {
                continue;
            };
            let used: Vec<SideId> = lp.lines().collect();
            descend(&walls, &mut rng, |walls, rng| {
                let puzzle = with_clues(&base, walls);
                let mut field = Field::from_puzzle(&puzzle);
                let count = count_loops(&field);
                if count > MAX_LISTED {
                    tally.skipped += 1;
                    return false;
                }
                let num = rng.below(5);
                let mut forced: Vec<SideId> = used
                    .iter()
                    .copied()
                    .filter(|_| rng.chance(num, 16))
                    .collect();
                // A side the loop may not cross, a wall may close or a black
                // cell may touch.
                if rng.chance(1, 3) {
                    forced.push(rng.index(n_sides));
                }
                for &side in &forced {
                    field.force(side);
                }
                let mut solutions = solve(&puzzle, count as usize + 1).solutions;
                solutions.retain(|lp| forced.iter().all(|&side| lp.has_line(side)));
                assert_eq!(
                    solutions.len() as u128,
                    count_loops(&field),
                    "{context}, forced {forced:?}\n{puzzle}"
                );
                let mut board = Board::new(&puzzle);
                let marked = forced
                    .iter()
                    .all(|&side| board.set(side, Mark::Line).is_ok());
                if marked {
                    assert_sound(&State::with_board(&puzzle, &board), &solutions, &context);
                } else {
                    // A given cannot be marked, and no loop crosses it.
                    assert!(solutions.is_empty(), "{context}, forced {forced:?}");
                }
                tally.record(solutions.len());
                true
            });
        }
    }
    tally
}

#[test]
fn the_counts_agree_on_sides_that_must_be_crossed() {
    let tally = count_boards_with_forced_sides(4..=8, 40);
    assert!(
        tally.compared >= 1500 && tally.none >= 100 && tally.unique >= 500 && tally.large >= 5,
        "{tally:?}"
    );
}

/// Boards with walls and line counts, most of the counts read off the loop the
/// walls come from, some off another loop of the board or off none.
fn list_boards_with_line_counts(sizes: RangeInclusive<usize>, boards: u64) -> Tally {
    let mut tally = Tally::default();
    let mut counts_mattered = 0;
    for n in sizes {
        let lines: Vec<Line> = Grid::new(n).lines().collect();
        for case in 0..boards {
            let mut rng = Rng64::new(sub_seed(7500 + n as u64, case));
            let context = format!("{n}x{n} board {case}");
            let Sample {
                base,
                table: open,
                source,
            } = sample(n, &mut rng);
            let Some((lp, walls)) = source else {
                continue;
            };
            descend(&walls, &mut rng, |walls, rng| {
                let mut clues = walls.to_vec();
                let num = rng.below(5);
                clues.extend(count_clues(&lp).iter().filter(|_| rng.chance(num, 8)));
                // Of two counts on one grid line the later one stands.
                match rng.below(6) {
                    // Against the loop the walls come from, more often than not.
                    0 | 1 => {
                        let other = open.sample(rng).expect("the board has loops");
                        for _ in 0..1 + rng.index(2) {
                            let line = lines[rng.index(lines.len())];
                            clues.push(Clue::Count(line, other.crossings(line)));
                        }
                    }
                    // Any count at all, 0 and `n` included.
                    2 => {
                        let line = lines[rng.index(lines.len())];
                        clues.push(Clue::Count(line, 2 * rng.index(n / 2 + 1) as u8));
                    }
                    _ => {}
                }
                let puzzle = with_clues(&base, &clues);
                // The sampler sees the walls only: a superset of the solutions.
                let table = LoopTable::new(&Field::from_puzzle(&puzzle));
                if table.count() > MAX_LISTED {
                    tally.skipped += 1;
                    return false;
                }
                let solutions = assert_same_set(&puzzle, &table, &context);
                assert_eq!(solutions.contains(&lp), lp.satisfies(&puzzle));
                counts_mattered += usize::from((solutions.len() as u128) < table.count());
                assert_sound(&State::new(&puzzle), &solutions, &context);
                tally.record(solutions.len());
                true
            });
        }
    }
    assert!(
        counts_mattered * 10 >= tally.compared,
        "the counts mattered in {counts_mattered} of {} puzzles",
        tally.compared
    );
    tally
}

#[test]
fn line_counts_keep_the_loops_that_meet_them() {
    let tally = list_boards_with_line_counts(4..=8, 40);
    assert!(
        tally.compared >= 1500 && tally.none >= 50 && tally.unique >= 500 && tally.large >= 5,
        "{tally:?}"
    );
}

// ----- boards drawn by hand -----

/// Boards that `sample_black` never draws, each with the number of its loops:
/// `#` is a black cell, `.` an open one.
const PICTURES: [(&str, &str, u128); 21] = [
    // A loop alternates between the two colours of a chessboard, and here
    // two cells of one colour are missing.
    (
        "two cells of one colour",
        "#.....
         ......
         ..#...
         ......
         ......
         ......",
        0,
    ),
    // Each room has a loop of its own, which is not a loop of the board.
    (
        "two rooms",
        "......
         ......
         ######
         ######
         ......
         ......",
        0,
    ),
    (
        "a ring around a room",
        "........
         ........
         ..####..
         ..#..#..
         ..#..#..
         ..####..
         ........
         ........",
        0,
    ),
    // What goes through a corridor one cell wide cannot come back.
    (
        "a narrow corridor",
        "......
         ......
         #.####
         #.####
         ......
         ......",
        0,
    ),
    (
        "a corridor",
        "......
         ......
         #..###
         #..###
         ......
         ......",
        1,
    ),
    (
        "a comb with narrow teeth",
        "........
         ........
         .#.#.#..
         .#.#.#..
         .#.#.#..
         .#.#.#..
         ........
         ........",
        0,
    ),
    (
        "a comb",
        "........
         ........
         ..#..#..
         ..#..#..
         ..#..#..
         ..#..#..
         ..#..#..
         ..#..#..",
        1,
    ),
    (
        "a cross",
        "###..###
         ###..###
         ###..###
         ........
         ........
         ###..###
         ###..###
         ###..###",
        1,
    ),
    (
        "a hairpin",
        "........
         ........
         ######..
         ######..
         ######..
         ######..
         ........
         ........",
        1,
    ),
    (
        "a double bend",
        "........
         ........
         ######..
         ######..
         ........
         ........
         ..######
         ..######",
        1,
    ),
    (
        "a spiral",
        "........
         ........
         ######..
         ######..
         ..##....
         ..##....
         ........
         ........",
        6,
    ),
    (
        "a thin ring",
        "........
         .######.
         .######.
         .######.
         .######.
         .######.
         .######.
         ........",
        1,
    ),
    (
        "a small ring",
        "......
         ......
         ..##..
         ..##..
         ......
         ......",
        14,
    ),
    (
        "a ring",
        "........
         ........
         ..####..
         ..####..
         ..####..
         ..####..
         ........
         ........",
        22,
    ),
    (
        "two rings",
        "........
         ..#..#..
         ..#..#..
         ........
         ........
         ..#..#..
         ..#..#..
         ........",
        110,
    ),
    (
        "two rooms and a door",
        "....#...
         ....#...
         ....#...
         ........
         ........
         ....#...
         ....#...
         ....#...",
        736,
    ),
    // A rectangle of 6 by 8 cells, wherever the black rows or columns lie.
    (
        "a rectangle at the bottom",
        "########
         ########
         ........
         ........
         ........
         ........
         ........
         ........",
        32_675,
    ),
    (
        "a rectangle at the top",
        "........
         ........
         ........
         ........
         ........
         ........
         ########
         ########",
        32_675,
    ),
    (
        "a rectangle on the right",
        "##......
         ##......
         ##......
         ##......
         ##......
         ##......
         ##......
         ##......",
        32_675,
    ),
    (
        "a rectangle on the left",
        "......##
         ......##
         ......##
         ......##
         ......##
         ......##
         ......##
         ......##",
        32_675,
    ),
    (
        "a rectangle in the middle",
        "########
         ........
         ........
         ........
         ........
         ........
         ........
         ########",
        32_675,
    ),
];

/// The board of a picture.
fn picture(rows: &str) -> Puzzle {
    let rows: Vec<&str> = rows.split_whitespace().collect();
    let n = rows.len();
    let mut black = Vec::new();
    for row in rows {
        assert_eq!(row.len(), n, "a picture is square");
        black.extend(row.chars().map(|glyph| glyph == '#'));
    }
    board_with_black(n, black)
}

#[test]
fn rooms_corridors_and_rings_have_the_same_loops() {
    for (name, rows, count) in PICTURES {
        let puzzle = picture(rows);
        let field = Field::from_puzzle(&puzzle);
        assert_eq!(count_loops(&field), count, "{name}");
        assert_count(&puzzle, count, name);
        if count <= MAX_LISTED {
            let solutions = assert_same_set(&puzzle, &LoopTable::new(&field), name);
            assert_eq!(solutions.len() as u128, count, "{name}");
            assert_sound(&State::new(&puzzle), &solutions, name);
        }
    }
}

// ----- boards cut in two -----

/// The open board of size `n` with a wall on every side of one grid line,
/// except on the sides at the positions in `gaps`.
fn wall_line(n: usize, line: Line, gaps: &[usize]) -> Puzzle {
    let walls: Vec<Clue> = Grid::new(n)
        .line_sides(line)
        .enumerate()
        .filter(|(position, _)| !gaps.contains(position))
        .map(|(_, side)| Clue::Wall(side))
        .collect();
    with_clues(&board(n, &[]), &walls)
}

/// Asserts that `puzzle`, whose open cells are cut in two, has no loop for
/// either method, and that the solver knows without a search: its only node,
/// if any, is the root with a contradiction.
fn assert_cut(puzzle: &Puzzle, context: &str) {
    assert_eq!(count_loops(&Field::from_puzzle(puzzle)), 0, "{context}");
    let found = solve(puzzle, usize::MAX);
    assert!(found.solutions.is_empty(), "{context}");
    assert!(found.nodes <= 1, "{context}: {} nodes", found.nodes);
    assert_eq!(
        unique_solution(puzzle),
        Err(NotUnique::NoSolution),
        "{context}"
    );
}

#[test]
fn a_line_of_walls_leaves_the_same_loops() {
    let mut tally = Tally::default();
    for n in [6, 8, 10, 12] {
        for direction in [horizontal, vertical] {
            // A room of two rows has one loop, which propagation closes;
            // larger rooms have many.
            let mut indices = vec![2, 3, n / 2];
            indices.dedup();
            for line in indices.into_iter().map(direction) {
                let context = format!("{n}x{n}, {line:?}");
                // No way through the walls, or one, which a loop cannot use.
                assert_cut(&wall_line(n, line, &[]), &context);
                for gap in 0..n {
                    let context = format!("{context}, gap {gap}");
                    assert_cut(&wall_line(n, line, &[gap]), &context);
                }
                // Two ways through: a loop takes both, if the rooms let it.
                if n > 8 {
                    continue;
                }
                for first in 0..n {
                    for second in first + 1..n {
                        let context = format!("{context}, gaps {first} and {second}");
                        let puzzle = wall_line(n, line, &[first, second]);
                        let field = Field::from_puzzle(&puzzle);
                        let count = count_loops(&field);
                        if count > MAX_LISTED {
                            tally.skipped += 1;
                            continue;
                        }
                        let table = LoopTable::new(&field);
                        let solutions = assert_same_set(&puzzle, &table, &context);
                        assert_eq!(solutions.len() as u128, count, "{context}");
                        tally.record(solutions.len());
                    }
                }
            }
        }
    }
    // Pairs of gaps that no loop can use, pairs that few loops use, and pairs
    // with more loops than are listed here.
    assert!(
        tally.compared >= 100 && tally.none >= 50 && tally.solutions >= 1000,
        "{tally:?}"
    );
    assert!(tally.skipped >= 50, "{tally:?}");
}

#[test]
fn black_cells_that_cut_the_board_leave_no_loop() {
    // Rooms with loops of their own, as many as a search could not go
    // through on the larger boards.
    for (name, rows) in [
        (
            "two large rooms",
            "........
             ........
             ........
             ........
             ########
             ........
             ........
             ........",
        ),
        (
            "a large room in a ring",
            "..........
             ..........
             ..######..
             ..#....#..
             ..#....#..
             ..#....#..
             ..#....#..
             ..######..
             ..........
             ..........",
        ),
        (
            "three rooms",
            "............
             ............
             ............
             ............
             ############
             ............
             ............
             ............
             ############
             ............
             ............
             ............",
        ),
    ] {
        assert_cut(&picture(rows), name);
    }
}

// ----- sizes beyond the tables -----

/// On the boards of [`compare_large_boards`], puzzles with more loops than this
/// are left out: every loop takes the solver longer there, and more boards
/// tell more than more loops of one board.
const MAX_COUNTED_LARGE: u128 = 5_000;

/// On the same boards, puzzles with more loops than this are only counted.
const MAX_LISTED_LARGE: u128 = 500;

/// Attempts of [`some_loop`] after which it gives up.
const ATTEMPTS: usize = 2_000;

/// A loop of a board without clues, or `None` if none turns up: a search with
/// random choices that starts afresh after a few hundred nodes. The loop is not
/// drawn uniformly.
fn some_loop(base: &Puzzle, rng: &mut Rng64) -> Option<Solution> {
    /// The first loop below `state`. Gives up when `nodes` reaches 0.
    fn search(state: &mut State, rng: &mut Rng64, nodes: &mut usize) -> Option<Solution> {
        *nodes = nodes.checked_sub(1)?;
        if propagate(state, Rules::ALL).is_err() {
            return None;
        }
        // A side of one of the cells with the fewest `Unknown` sides.
        let grid = state.grid();
        let cells = 0..grid.n_cells();
        let open = |&cell: &usize| state.cell_unknown(cell) > 0;
        let Some(least) = cells
            .clone()
            .filter(open)
            .map(|cell| state.cell_unknown(cell))
            .min()
        else {
            return state.to_solution();
        };
        let tight: Vec<usize> = cells
            .filter(|&cell| state.cell_unknown(cell) == least)
            .collect();
        let sides = grid.cell_sides(tight[rng.index(tight.len())]);
        let unknown: Vec<SideId> = sides
            .into_iter()
            .flatten()
            .filter(|&side| state.mark(side) == Mark::Unknown)
            .collect();
        let side = unknown[rng.index(unknown.len())];
        let mut marks = [Mark::Line, Mark::Cross];
        rng.shuffle(&mut marks);
        for mark in marks {
            let checkpoint = state.checkpoint();
            state.set(side, mark);
            let found = search(state, rng, nodes);
            state.rollback(checkpoint);
            if found.is_some() {
                return found;
            }
        }
        None
    }
    let mut state = State::new(base);
    (0..ATTEMPTS).find_map(|_| {
        let start = state.checkpoint();
        let found = search(&mut state, rng, &mut (4 * base.n_open()));
        state.rollback(start);
        found
    })
}

/// Boards of sizes 11 to 16, where the loops of a board without walls are too
/// many for a table that is built in passing: it takes more than 2 GB at size
/// 16. The loop the walls are read from is found by a randomised search
/// instead, and the walls are taken away only as long as the solver can count
/// the loops they leave. Where they leave few, the loops are compared one by
/// one, and once more with a few walls and line counts on top.
fn compare_large_boards(sizes: RangeInclusive<usize>, boards: u64) -> Tally {
    let mut tally = Tally::default();
    let mut dressed = 0;
    let mut narrowed = 0;
    for n in sizes {
        for case in 0..boards {
            let mut rng = Rng64::new(sub_seed(7600 + n as u64, case));
            let context = format!("{n}x{n} board {case}");
            let k = n % 2 + 2 * rng.index(3);
            let black = sample_black(n, k, &mut rng).expect("so few black cells are easy to place");
            let base = board_with_black(n, black);
            let Some(lp) = some_loop(&base, &mut rng) else {
                // Nothing turned up because the board has no loop.
                assert_eq!(
                    count_loops(&Field::from_puzzle(&base)),
                    0,
                    "{context}\n{base}"
                );
                tally.record(assert_count(&base, 0, &context));
                continue;
            };
            let mut walls = wall_clues(&lp);
            rng.shuffle(&mut walls);
            descend(&walls, &mut rng, |walls, rng| {
                let puzzle = with_clues(&base, walls);
                let field = Field::from_puzzle(&puzzle);
                let count = count_loops(&field);
                if count > MAX_COUNTED_LARGE {
                    tally.skipped += 1;
                    return false;
                }
                let table = LoopTable::new(&field);
                assert_eq!(table.count(), count, "{context}");
                if count > MAX_LISTED_LARGE {
                    tally.record(assert_count(&puzzle, count, &context));
                    return true;
                }
                let solutions = assert_same_set(&puzzle, &table, &context);
                assert_eq!(solutions.len() as u128, count, "{context}");
                assert!(solutions.contains(&lp), "{context}");
                assert_sound(&State::new(&puzzle), &solutions, &context);
                tally.record(solutions.len());

                // A few clues on top, read off the loop of the walls or off
                // another loop of the table: they keep the loops that satisfy
                // them.
                let source = if rng.chance(1, 3) {
                    table.sample(rng).expect("the board has loops")
                } else {
                    lp.clone()
                };
                let mut clues = walls.to_vec();
                let more = 1 + rng.index(4);
                clues.extend(random_clues(&source, rng, more));
                let puzzle = with_clues(&base, &clues);
                let kept = assert_same_set(&puzzle, &table, &context);
                assert!(kept.contains(&source), "{context}");
                assert_sound(&State::new(&puzzle), &kept, &context);
                tally.record(kept.len());
                dressed += 1;
                narrowed += usize::from(kept.len() < solutions.len());
                true
            });
        }
    }
    assert!(
        narrowed * 20 >= dressed,
        "the clues on top left out loops in {narrowed} of {dressed} puzzles"
    );
    tally
}

#[test]
fn walls_leave_the_same_loops_on_boards_up_to_16x16() {
    let tally = compare_large_boards(11..=16, 4);
    assert!(
        tally.compared >= 1200 && tally.unique >= 500 && tally.large >= 30,
        "{tally:?}"
    );
}

// ----- more of the same -----

#[test]
#[ignore = "minutes; run with --release -- --ignored"]
fn many_more_counts_and_sizes_up_to_10() {
    let tally = count_boards_with_walls(4..=10, 600);
    assert!(tally.compared >= 40_000 && tally.large >= 2000, "{tally:?}");
    let tally = count_boards_with_forced_sides(4..=10, 400);
    assert!(tally.compared >= 20_000 && tally.large >= 100, "{tally:?}");
}

#[test]
#[ignore = "minutes; run with --release -- --ignored"]
fn many_more_boards_of_sizes_11_to_16() {
    let tally = compare_large_boards(11..=16, 150);
    assert!(
        tally.compared >= 40_000 && tally.none >= 5 && tally.large >= 1000,
        "{tally:?}"
    );
}

#[test]
#[ignore = "minutes; run with --release -- --ignored"]
fn many_more_sets_and_sizes_up_to_10() {
    let tally = list_boards_with_walls(4..=10, 400);
    assert!(tally.compared >= 20_000 && tally.large >= 300, "{tally:?}");
    let tally = list_boards_with_line_counts(4..=10, 400);
    assert!(tally.compared >= 20_000 && tally.large >= 50, "{tally:?}");
}
