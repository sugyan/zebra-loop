//! The solver and the frontier method, each as a check of the other.
//!
//! `lab-frontier` counts and lists the loops of a board by a scan over frontier
//! states; the solver of this crate finds them by search and propagation. The
//! two share nothing but `lab-core`, so on boards with walls they have to
//! arrive at the same number and at the same loops. For clues the frontier
//! method knows nothing about, its loops are sifted with
//! `Loop::satisfies_all`, which leaves the solutions of the puzzle.
//!
//! The boards are larger than a brute-force enumeration can handle: sizes 4 to
//! 8 by default, up to 10 in the tests that are run with `-- --ignored`. Their
//! blocked cells are random; a few boards drawn by hand add what random cells
//! never make: separate rooms, corridors and rings. Boards of sizes 11 to 16,
//! the largest there is, are compared as long as their walls leave few loops.

mod common;

use std::ops::RangeInclusive;

use common::*;
use lab_core::{Clue, Dir, Grid, Loop, Puzzle, Rng64, SideId, sub_seed};
use lab_engine::agnostic::{Tier, UNBOUNDED, solvable_within, trace};
use lab_engine::{Rules, State, is_unique, propagate, solve, solve_random};
use lab_frontier::{Board, LoopTable, count_loops, sample_blocked};

/// Puzzles with more loops than this are left out of the count comparisons.
const MAX_COUNTED: u128 = 20_000;

/// Puzzles whose board has more loops than this are left out of the set
/// comparisons.
const MAX_LISTED: u128 = 3_000;

/// A random board and what the frontier method knows about it.
struct Sample {
    /// The board without clues.
    base: Puzzle,
    /// Every loop of the board.
    table: LoopTable,
    /// One of them, drawn uniformly, and the walls on its unused sides in
    /// random order; `None` if the board has no loop.
    source: Option<(Loop, Vec<Clue>)>,
}

/// A board of size `n` with blocked cells from `sample_blocked`: few of them
/// more often than many, because many leave most boards without a loop.
fn sample(n: usize, rng: &mut Rng64) -> Sample {
    let choices = n / 2 + 1;
    let k = n % 2 + 2 * rng.index(choices).min(rng.index(choices));
    let blocked = sample_blocked(n, k, rng).expect("so few blocked cells are easy to place");
    assert_eq!(blocked.iter().filter(|&&b| b).count(), k);
    let board = Board::with_blocked(n, blocked.clone());
    let table = LoopTable::new(&board);
    assert_eq!(table.count(), count_loops(&board));
    let source = table.sample(rng).map(|lp| {
        assert_eq!(lp.validate(), Ok(()));
        let mut walls = wall_clues(&lp);
        rng.shuffle(&mut walls);
        (lp, walls)
    });
    Sample {
        base: Puzzle::new(n, blocked),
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

/// The sides a loop crosses.
fn used_sides(lp: &Loop) -> Vec<SideId> {
    (0..lp.lines.len()).filter(|&side| lp.lines[side]).collect()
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
    assert_eq!(found.loops.len(), count, "{context}: {puzzle:?}");
    assert_eq!(is_unique(puzzle), count == 1, "{context}: {puzzle:?}");
    count
}

/// Compares the count of `board` with the solver on `puzzle`, unless there
/// are too many loops; returns whether the comparison was made.
fn compare_count(puzzle: &Puzzle, board: &Board, tally: &mut Tally, context: &str) -> bool {
    let count = count_loops(board);
    if count > MAX_COUNTED {
        tally.skipped += 1;
        return false;
    }
    assert_eq!(LoopTable::new(board).count(), count, "{context}");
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
            let full = with_clues(&base, walls.clone());
            assert_eq!(count_loops(&Board::from_puzzle(&full)), 1, "{context}");
            descend(&walls, &mut rng, |walls, _| {
                let puzzle = with_clues(&base, walls.to_vec());
                assert!(lp.satisfies_all(&puzzle), "{context}");
                compare_count(&puzzle, &Board::from_puzzle(&puzzle), &mut tally, &context)
            });
            // A wall or two across the loop: other loops may remain, or none.
            let used = used_sides(&lp);
            let mut clues = walls[..rng.index(walls.len() + 1)].to_vec();
            for _ in 0..1 + rng.index(2) {
                let side = used[rng.index(used.len())];
                clues.push(Clue::Wall { side });
            }
            let puzzle = with_clues(&base, clues);
            assert!(!lp.satisfies_all(&puzzle), "{context}");
            compare_count(&puzzle, &Board::from_puzzle(&puzzle), &mut tally, &context);
        }
    }
    tally
}

#[test]
fn the_solver_counts_what_the_frontier_counts() {
    let tally = count_boards_with_walls(4..=8, 60);
    assert!(
        tally.compared >= 2000 && tally.none >= 100 && tally.unique >= 500 && tally.large >= 100,
        "{tally:?}"
    );
}

/// A side that has to be crossed, in whichever direction: for the engine a
/// count of one over a single side, for the frontier method a forced side.
fn must_cross(side: SideId) -> Clue {
    Clue::Count {
        sides: vec![side],
        n: 1,
    }
}

/// The board of a puzzle that consists of walls and of sides that must be
/// crossed.
fn board_with_forced_sides(puzzle: &Puzzle) -> Board {
    let mut board = Board::from_puzzle(puzzle);
    for clue in &puzzle.clues {
        match clue {
            Clue::Wall { .. } => {}
            Clue::Count { sides, n: 1 } if sides.len() == 1 => board.forced[sides[0]] = true,
            other => panic!("{other:?} is neither a wall nor a side that must be crossed"),
        }
    }
    board
}

/// Boards with walls and with sides that must be crossed: mostly sides of the
/// loop the walls come from, now and then any side of the board.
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
            let used = used_sides(&lp);
            descend(&walls, &mut rng, |walls, rng| {
                let mut clues = walls.to_vec();
                let num = rng.below(5);
                clues.extend(
                    used.iter()
                        .filter(|_| rng.chance(num, 16))
                        .map(|&side| must_cross(side)),
                );
                // A side the loop may not cross, a wall may close or a blocked
                // cell may touch.
                if rng.chance(1, 3) {
                    clues.push(must_cross(rng.index(n_sides)));
                }
                rng.shuffle(&mut clues);
                let puzzle = with_clues(&base, clues);
                let board = board_with_forced_sides(&puzzle);
                compare_count(&puzzle, &board, &mut tally, &context)
            });
        }
    }
    tally
}

#[test]
fn the_counts_agree_on_sides_that_must_be_crossed() {
    let tally = count_boards_with_forced_sides(4..=8, 40);
    assert!(
        tally.compared >= 1500 && tally.none >= 100 && tally.unique >= 500 && tally.large >= 30,
        "{tally:?}"
    );
}

// ----- sets -----

/// Every loop of a board, in the canonical order of its table.
fn listed(table: &LoopTable) -> Vec<Loop> {
    let loops: Vec<Loop> = (0..table.count()).map(|index| table.nth(index)).collect();
    // The canonical order is the lexicographic order of the crossed sides, so
    // no loop is listed twice.
    assert!(loops.windows(2).all(|pair| pair[0].lines < pair[1].lines));
    loops
}

/// Asserts that the solver finds exactly those loops of `table` that satisfy
/// `puzzle`, and returns them. `table` has to hold the loops of a board that
/// is no stricter than the puzzle.
fn assert_same_set(puzzle: &Puzzle, table: &LoopTable, context: &str) -> Vec<Loop> {
    let all = listed(table);
    for lp in &all {
        assert_eq!(lp.validate(), Ok(()), "{context}");
    }
    let expected: Vec<Loop> = all
        .iter()
        .filter(|lp| lp.satisfies_all(puzzle))
        .cloned()
        .collect();
    let found = solve(puzzle, expected.len() + 1);
    assert_eq!(
        line_sets(&found.loops),
        line_sets(&expected),
        "{context}: {puzzle:?}"
    );
    // The table knows every solution, at the place where it lists it.
    for lp in &found.loops {
        let rank = table.rank(lp).expect("a solution is a loop of the board");
        assert_eq!(all[rank as usize], *lp, "{context}");
    }
    assert_eq!(is_unique(puzzle), expected.len() == 1, "{context}");
    expected
}

/// Asserts that propagation agrees with the complete set of solutions: it
/// derives only what holds in every solution, and it reports a contradiction
/// only if there is none.
fn assert_sound(puzzle: &Puzzle, solutions: &[Loop], context: &str) {
    for rules in [
        Rules::BASIC,
        Rules::FLOW,
        Rules::ALL,
        Rules::ALL | Rules::EXTRA,
    ] {
        let context = format!("{context} {rules}");
        let mut state = State::new(puzzle);
        if propagate(&mut state, rules).is_err() {
            assert!(solutions.is_empty(), "{context}: {puzzle:?}");
            continue;
        }
        assert_agrees(&state, solutions, &context);
        if state.is_decided() {
            // Nothing is left open: the marks are the one solution, or the
            // puzzle has none.
            assert!(solutions.len() <= 1, "{context}: {puzzle:?}");
            assert_eq!(
                state.to_loop().as_ref(),
                solutions.first(),
                "{context}: {puzzle:?}"
            );
        }
    }
}

/// Asserts that the randomised search finds a solution exactly when there is
/// one.
fn assert_random_search(puzzle: &Puzzle, solutions: &[Loop], rng: &mut Rng64, context: &str) {
    match solve_random(puzzle, rng) {
        Some(lp) => assert!(solutions.contains(&lp), "{context}: {puzzle:?}"),
        None => assert!(solutions.is_empty(), "{context}: {puzzle:?}"),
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
                let puzzle = with_clues(&base, walls.to_vec());
                let table = LoopTable::new(&Board::from_puzzle(&puzzle));
                if table.count() > MAX_LISTED {
                    tally.skipped += 1;
                    return false;
                }
                let solutions = assert_same_set(&puzzle, &table, &context);
                // The frontier method sees every clue of this puzzle.
                assert_eq!(solutions.len() as u128, table.count(), "{context}");
                assert!(solutions.contains(&lp), "{context}");
                // Of the loops of the board without walls, the table has a
                // place for exactly those that keep off the walls.
                for _ in 0..8 {
                    let other = open.sample(rng).expect("the board has loops");
                    assert_eq!(
                        table.rank(&other).is_some(),
                        other.satisfies_all(&puzzle),
                        "{context}: {puzzle:?}"
                    );
                }
                assert_sound(&puzzle, &solutions, &context);
                assert_random_search(&puzzle, &solutions, rng, &context);
                tally.record(solutions.len());
                true
            });
        }
    }
    tally
}

#[test]
fn the_solver_lists_what_the_frontier_lists() {
    let tally = list_boards_with_walls(4..=8, 40);
    assert!(
        tally.compared >= 1500 && tally.unique >= 500 && tally.large >= 30,
        "{tally:?}"
    );
}

/// The arrow that crosses the same side the other way.
fn reversed(grid: Grid, arrow: &Clue) -> Clue {
    let Clue::Arrow { cell, dir } = *arrow else {
        panic!("{arrow:?} is not an arrow");
    };
    let cell = grid.neighbor(cell, dir).expect("the arrow crosses a side");
    Clue::Arrow {
        cell,
        dir: dir.opposite(),
    }
}

/// Boards with walls and arrows. The frontier method takes an arrow for a
/// side that must be crossed and ignores its direction.
fn list_boards_with_arrows(sizes: RangeInclusive<usize>, boards: u64) -> Tally {
    let mut tally = Tally::default();
    let mut directions_mattered = 0;
    for n in sizes {
        let grid = Grid::new(n);
        for case in 0..boards {
            let mut rng = Rng64::new(sub_seed(7400 + n as u64, case));
            let context = format!("{n}x{n} board {case}");
            let Sample { base, source, .. } = sample(n, &mut rng);
            let Some((lp, walls)) = source else {
                continue;
            };
            let arrows = arrow_clues(&lp);
            descend(&walls, &mut rng, |walls, rng| {
                let mut clues = walls.to_vec();
                let num = 1 + rng.below(4);
                clues.extend(arrows.iter().filter(|_| rng.chance(num, 16)).cloned());
                match rng.below(6) {
                    // Against the loop the arrows come from: what remains are
                    // the loops that cross this side the other way.
                    0 => clues.push(reversed(grid, &arrows[rng.index(arrows.len())])),
                    // Any arrow at all: it may point off the board, at a
                    // blocked cell or at a wall.
                    1 => clues.push(Clue::Arrow {
                        cell: rng.index(grid.n_cells()),
                        dir: Dir::ALL[rng.index(4)],
                    }),
                    _ => {}
                }
                rng.shuffle(&mut clues);
                let puzzle = with_clues(&base, clues);
                let table = LoopTable::new(&Board::from_puzzle(&puzzle));
                if table.count() > MAX_LISTED {
                    tally.skipped += 1;
                    return false;
                }
                // Without its direction an arrow is the count it amounts to,
                // a side that must be crossed. That is all the frontier
                // method sees of it: its loops are exactly the solutions of
                // the puzzle with these counts.
                let undirected = puzzle
                    .clues
                    .iter()
                    .map(|clue| match clue {
                        Clue::Arrow { .. } => {
                            let exact = clue.exact(grid).pop().expect("an arrow counts");
                            Clue::Count {
                                sides: exact.sides,
                                n: exact.n,
                            }
                        }
                        wall => wall.clone(),
                    })
                    .collect();
                let undirected = with_clues(&base, undirected);
                let crossing = assert_same_set(&undirected, &table, &context);
                assert_eq!(crossing.len() as u128, table.count(), "{context}");
                // With their directions they keep the loops that cross each
                // of these sides the right way.
                let solutions = assert_same_set(&puzzle, &table, &context);
                assert_eq!(solutions.contains(&lp), lp.satisfies_all(&puzzle));
                directions_mattered += usize::from(solutions.len() < crossing.len());
                assert_sound(&puzzle, &solutions, &context);
                assert_random_search(&puzzle, &solutions, rng, &context);
                tally.record(solutions.len());
                true
            });
        }
    }
    assert!(
        directions_mattered * 10 >= tally.compared,
        "the directions mattered in {directions_mattered} of {} puzzles",
        tally.compared
    );
    tally
}

#[test]
fn arrows_keep_the_loops_that_cross_them_the_right_way() {
    let tally = list_boards_with_arrows(4..=8, 40);
    assert!(
        tally.compared >= 1500 && tally.none >= 50 && tally.unique >= 500 && tally.large >= 5,
        "{tally:?}"
    );
}

/// Asserts that the tiers agree with the complete set of solutions: a what-if
/// only proves marks that every solution has, a puzzle is only called solved
/// if it has one solution, and only called contradictory if it has none.
fn assert_tiers_fit(puzzle: &Puzzle, solutions: &[Loop], base: Rules, context: &str) {
    let found = trace(puzzle, base, Some(UNBOUNDED));
    for step in &found.steps {
        for lp in solutions {
            assert_eq!(mark_in(lp, step.side), step.mark, "{context}: {puzzle:?}");
        }
    }
    if found.tier != Tier::XX {
        assert_eq!(solutions.len(), 1, "{context}: {puzzle:?}");
    }
    if found.contradiction {
        assert!(solutions.is_empty(), "{context}: {puzzle:?}");
    }
    assert_eq!(
        solvable_within(puzzle, base, Some(UNBOUNDED)),
        found.tier != Tier::XX,
        "{context}: {puzzle:?}"
    );
}

/// Boards with walls and a few clues of every other kind, most of them read
/// off the loop the walls come from, some off another loop of the board.
fn list_boards_with_every_kind_of_clue(sizes: RangeInclusive<usize>, boards: u64) -> Tally {
    let mut tally = Tally::default();
    for n in sizes {
        for case in 0..boards {
            let mut rng = Rng64::new(sub_seed(7500 + n as u64, case));
            let context = format!("{n}x{n} board {case}");
            let Sample {
                base,
                table,
                source,
            } = sample(n, &mut rng);
            let Some((lp, walls)) = source else {
                continue;
            };
            descend(&walls, &mut rng, |walls, rng| {
                let mut clues = walls.to_vec();
                let count = rng.index(7);
                clues.extend(random_clues(&lp, rng, count));
                if rng.chance(1, 3) {
                    let other = table.sample(rng).expect("the board has loops");
                    let count = 1 + rng.index(2);
                    clues.extend(random_clues(&other, rng, count));
                }
                rng.shuffle(&mut clues);
                let puzzle = with_clues(&base, clues);
                // Walls and the sides of arrows: a superset of the solutions.
                let table = LoopTable::new(&Board::from_puzzle(&puzzle));
                if table.count() > MAX_LISTED {
                    tally.skipped += 1;
                    return false;
                }
                let solutions = assert_same_set(&puzzle, &table, &context);
                assert_eq!(solutions.contains(&lp), lp.satisfies_all(&puzzle));
                assert_sound(&puzzle, &solutions, &context);
                assert_random_search(&puzzle, &solutions, rng, &context);
                for base in [Rules::BASIC, Rules::ALL] {
                    assert_tiers_fit(&puzzle, &solutions, base, &context);
                }
                tally.record(solutions.len());
                true
            });
        }
    }
    tally
}

#[test]
fn every_kind_of_clue_keeps_the_loops_that_satisfy_it() {
    let tally = list_boards_with_every_kind_of_clue(4..=8, 40);
    assert!(
        tally.compared >= 1500 && tally.none >= 50 && tally.unique >= 500 && tally.large >= 5,
        "{tally:?}"
    );
}

// ----- boards drawn by hand -----

/// Boards that `sample_blocked` never draws, each with the number of its
/// loops: `#` is a blocked cell, `.` an open one.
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
    // A rectangle of 6 by 8 cells, wherever the blocked rows or columns lie.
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
    let mut blocked = Vec::new();
    for row in rows {
        assert_eq!(row.len(), n, "a picture is square");
        blocked.extend(row.chars().map(|glyph| glyph == '#'));
    }
    Puzzle::new(n, blocked)
}

#[test]
fn rooms_corridors_and_rings_have_the_same_loops() {
    for (name, rows, count) in PICTURES {
        let puzzle = picture(rows);
        let board = Board::from_puzzle(&puzzle);
        assert_eq!(count_loops(&board), count, "{name}");
        assert_count(&puzzle, count, name);
        if count <= MAX_LISTED {
            let table = LoopTable::new(&board);
            let solutions = assert_same_set(&puzzle, &table, name);
            assert_eq!(solutions.len() as u128, count, "{name}");
            assert_sound(&puzzle, &solutions, name);
            for base in [Rules::BASIC, Rules::ALL] {
                assert_tiers_fit(&puzzle, &solutions, base, name);
            }
        }
    }
}

// ----- boards cut in two -----

/// The open board of size `n` with a wall on every side of one full grid
/// line, except on the sides at the positions in `gaps`.
fn wall_line(n: usize, vertical: bool, index: usize, gaps: &[usize]) -> Puzzle {
    let mut puzzle = Puzzle::new(n, vec![false; n * n]);
    let line = puzzle.grid().line_sides(vertical, index);
    for (position, side) in line.into_iter().enumerate() {
        if !gaps.contains(&position) {
            puzzle.clues.push(Clue::Wall { side });
        }
    }
    puzzle
}

/// Asserts that `puzzle`, whose open cells are cut in two, has no loop for
/// either method, and that the solver knows without a search: its only node,
/// if any, is the root with a contradiction.
fn assert_cut(puzzle: &Puzzle, context: &str) {
    assert_eq!(count_loops(&Board::from_puzzle(puzzle)), 0, "{context}");
    let found = solve(puzzle, usize::MAX);
    assert!(found.loops.is_empty(), "{context}");
    assert!(found.nodes <= 1, "{context}: {} nodes", found.nodes);
    assert!(!is_unique(puzzle), "{context}");
    assert_eq!(solve_random(puzzle, &mut Rng64::new(1)), None, "{context}");
}

#[test]
fn a_line_of_walls_leaves_the_same_loops() {
    let mut tally = Tally::default();
    for n in [6, 8, 10, 12] {
        for vertical in [false, true] {
            // A room of two rows has one loop, which propagation closes;
            // larger rooms have many.
            let mut lines = vec![2, 3, n / 2];
            lines.dedup();
            for index in lines {
                let context = format!("{n}x{n}, vertical {vertical}, line {index}");
                // No way through the walls, or one, which a loop cannot use.
                assert_cut(&wall_line(n, vertical, index, &[]), &context);
                for gap in 0..n {
                    let context = format!("{context}, gap {gap}");
                    assert_cut(&wall_line(n, vertical, index, &[gap]), &context);
                }
                // Two ways through: a loop takes both, if the rooms let it.
                if n > 8 {
                    continue;
                }
                for first in 0..n {
                    for second in first + 1..n {
                        let context = format!("{context}, gaps {first} and {second}");
                        let puzzle = wall_line(n, vertical, index, &[first, second]);
                        let board = Board::from_puzzle(&puzzle);
                        let count = count_loops(&board);
                        if count > MAX_LISTED {
                            tally.skipped += 1;
                            continue;
                        }
                        let table = LoopTable::new(&board);
                        let solutions = assert_same_set(&puzzle, &table, &context);
                        assert_eq!(solutions.len() as u128, count, "{context}");
                        // Without a loop the randomised search takes far longer
                        // than the plain one to say so.
                        if !solutions.is_empty() {
                            let mut rng = Rng64::new(1);
                            assert_random_search(&puzzle, &solutions, &mut rng, &context);
                        }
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
fn blocked_cells_that_cut_the_board_leave_no_loop() {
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

/// Boards of sizes 11 to 16, where the loops of a board without walls are too
/// many for a table that is built in passing: it takes 2.3 GB at size 16. The
/// loop the walls are read from is found by the randomised search instead,
/// and the walls are taken away only as long as the solver can count the
/// loops they leave. Where they leave few, the loops are compared one by one,
/// and once more with a few clues of every other kind on top.
fn compare_large_boards(sizes: RangeInclusive<usize>, boards: u64) -> Tally {
    let mut tally = Tally::default();
    let mut dressed = 0;
    let mut narrowed = 0;
    for n in sizes {
        for case in 0..boards {
            let mut rng = Rng64::new(sub_seed(7600 + n as u64, case));
            let context = format!("{n}x{n} board {case}");
            let k = n % 2 + 2 * rng.index(3);
            let blocked =
                sample_blocked(n, k, &mut rng).expect("so few blocked cells are easy to place");
            let base = Puzzle::new(n, blocked);
            let Some(lp) = solve_random(&base, &mut rng) else {
                // The search has been through the whole board: it has no loop.
                assert_eq!(count_loops(&Board::from_puzzle(&base)), 0, "{context}");
                tally.record(0);
                continue;
            };
            assert_eq!(lp.validate(), Ok(()), "{context}");
            let mut walls = wall_clues(&lp);
            rng.shuffle(&mut walls);
            descend(&walls, &mut rng, |walls, rng| {
                let puzzle = with_clues(&base, walls.to_vec());
                let board = Board::from_puzzle(&puzzle);
                let count = count_loops(&board);
                if count > MAX_COUNTED_LARGE {
                    tally.skipped += 1;
                    return false;
                }
                let table = LoopTable::new(&board);
                assert_eq!(table.count(), count, "{context}");
                if count > MAX_LISTED_LARGE {
                    tally.record(assert_count(&puzzle, count, &context));
                    return true;
                }
                let solutions = assert_same_set(&puzzle, &table, &context);
                assert_eq!(solutions.len() as u128, count, "{context}");
                assert!(solutions.contains(&lp), "{context}");
                assert_sound(&puzzle, &solutions, &context);
                assert_random_search(&puzzle, &solutions, rng, &context);
                tally.record(solutions.len());

                // A few clues of every kind on top, read off the loop of the
                // walls or off another loop of the table: they keep the loops
                // that satisfy them.
                let source = if rng.chance(1, 3) {
                    table.sample(rng).expect("the board has loops")
                } else {
                    lp.clone()
                };
                let mut clues = walls.to_vec();
                let more = 1 + rng.index(4);
                clues.extend(random_clues(&source, rng, more));
                rng.shuffle(&mut clues);
                let puzzle = with_clues(&base, clues);
                let kept = assert_same_set(&puzzle, &table, &context);
                assert!(kept.contains(&source), "{context}");
                assert_sound(&puzzle, &kept, &context);
                assert_random_search(&puzzle, &kept, rng, &context);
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
    assert!(tally.compared >= 25_000 && tally.large >= 400, "{tally:?}");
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
    let tally = list_boards_with_arrows(4..=10, 400);
    assert!(tally.compared >= 20_000 && tally.large >= 50, "{tally:?}");
    let tally = list_boards_with_every_kind_of_clue(4..=10, 400);
    assert!(tally.compared >= 20_000 && tally.large >= 50, "{tally:?}");
}
