//! Propagation and the solver on solved boards drawn by the sampler.
//!
//! `zebra_loop_sampler::sample_solution` draws a solved board uniformly from
//! all loops of a board size that no enumeration reaches. Such a board is
//! dressed with random selections of the clues that can be read off it: walls
//! and line counts. Whatever the engine derives from these clues has to hold in
//! the board they were read from, which is a solution of every such puzzle and,
//! where the solver finds only one, the solution.
//!
//! Sizes 8 and 10 with 0 and 2 black cells by default; more boards, more black
//! cells and sizes up to 14 in the tests that are run with `-- --ignored`.

mod common;

use common::*;
use zebra_loop_core::{Puzzle, Rng64, SideId, Solution, sub_seed};
use zebra_loop_sampler::{Field, LoopTable, count_loops, sample_solution};
use zebra_loop_solver::engine::{Outcome, Rules, State, propagate, propagate_rounds};
use zebra_loop_solver::exact::{NotUnique, is_unique, solve, unique_solution};

/// The largest board the exact search is run on. It looks for a second
/// solution in a fixed order, and on a larger board with few clues, a handful
/// of line counts above all, that can take minutes or far longer.
const MAX_SEARCHED: usize = 10;

/// The board of a loop without clues.
fn bare(lp: &Solution) -> Puzzle {
    let grid = lp.grid();
    let black: Vec<(usize, usize)> = (0..grid.n_cells())
        .filter(|&cell| lp.is_black(cell))
        .map(|cell| grid.cell_rc(cell))
        .collect();
    board(lp.n(), &black)
}

/// A solved board of size `n` with `k` black cells: the black cells are drawn
/// first, then one of all loops around them, each with the same chance.
fn solved_board(n: usize, k: usize, rng: &mut Rng64) -> Solution {
    let lp = sample_solution(n, k, rng).expect("boards of this kind have loops");
    assert_eq!((lp.n(), lp.n_open()), (n, n * n - k));
    // The engine takes the board for what it is: with every side decided as
    // in the loop, no rule objects.
    let mut state = State::new(&bare(&lp));
    for side in state.unknown_sides().collect::<Vec<SideId>>() {
        state.set(side, mark_in(&lp, side));
    }
    assert!(propagate(&mut state, Rules::ALL | Rules::EXTRA).is_ok());
    assert_eq!(state.to_solution().as_ref(), Some(&lp));
    lp
}

/// What a selection takes its clues from.
#[derive(Clone, Copy, Debug)]
enum Mix {
    Walls,
    LineCounts,
    Both,
}

/// A random part of some clues, an eighth of them to all of them.
fn random_part(clues: &[Clue], rng: &mut Rng64) -> Vec<Clue> {
    let num = 1 + rng.below(8);
    let mut part = clues.to_vec();
    part.retain(|_| rng.chance(num, 8));
    part
}

/// A random selection of the clues of a solved board. Of a mix of both kinds,
/// each is left out one time in six.
fn random_selection(lp: &Solution, mix: Mix, rng: &mut Rng64) -> Vec<Clue> {
    let (walls, counts) = (wall_clues(lp), count_clues(lp));
    match mix {
        Mix::Walls => random_part(&walls, rng),
        Mix::LineCounts => random_part(&counts, rng),
        Mix::Both => {
            let mut clues = Vec::new();
            for kind in [walls, counts] {
                if !rng.chance(1, 6) {
                    clues.extend(random_part(&kind, rng));
                }
            }
            clues
        }
    }
}

// ----- soundness -----

/// Propagates `rules` from the givens of `puzzle`, and then again and again
/// after one more side has been decided as in `lp`, until no side is left.
/// The solution is never contradicted, and every mark, label and label
/// relation on the way holds in it. Returns how many sides the first
/// propagation decided.
fn walk_to_the_solution(
    puzzle: &Puzzle,
    lp: &Solution,
    rules: Rules,
    rng: &mut Rng64,
    context: &str,
) -> usize {
    let mut state = State::new(puzzle);
    let undecided = state.n_unknown();
    assert!(propagate(&mut state, rules).is_ok(), "{context}\n{puzzle}");
    assert_agrees(&state, std::slice::from_ref(lp), context);
    let first_pass = undecided - state.n_unknown();
    while !state.is_decided() {
        let unknown: Vec<SideId> = state.unknown_sides().collect();
        let side = unknown[rng.index(unknown.len())];
        state.set(side, mark_in(lp, side));
        // Now and then only a few rounds, so that the next side arrives in
        // the middle of the work.
        let max_rounds = if rng.chance(1, 4) {
            rng.below(3) as u32
        } else {
            u32::MAX
        };
        assert_ne!(
            propagate_rounds(&mut state, rules, max_rounds).outcome,
            Outcome::Contradiction,
            "{context}, after side {side}\n{puzzle}"
        );
        assert_marks_agree(&state, lp, context);
    }
    assert!(propagate(&mut state, rules).is_ok(), "{context}\n{puzzle}");
    assert_agrees(&state, std::slice::from_ref(lp), context);
    assert_eq!(state.to_solution().as_ref(), Some(lp), "{context}");
    first_pass
}

/// What the soundness checks of one kind of board covered.
#[derive(Debug, Default)]
struct Tally {
    puzzles: usize,
    /// Sides decided by the first propagation, and puzzles it decided
    /// completely, both with the rules of `Rules::ALL`.
    first_pass: usize,
    decided: usize,
    /// Puzzles the solver was run on, and those with one solution as it sees
    /// it.
    searched: usize,
    unique: usize,
    /// Puzzles whose uniqueness the number of loops settles: those with
    /// several solutions, and those with one.
    settled: [usize; 2],
}

/// Runs the solver on a puzzle that has the solution `lp`, and returns whether
/// it has no other. The solver finds one solution or two; if it finds one,
/// that is `lp`.
fn search(puzzle: &Puzzle, lp: &Solution, context: &str) -> bool {
    let found = solve(puzzle, 2).solutions;
    for other in &found {
        assert!(other.satisfies(puzzle), "{context}\n{puzzle}");
    }
    match &found[..] {
        [only] => {
            assert_eq!(only, lp, "{context}\n{puzzle}");
            true
        }
        [first, second] => {
            assert_ne!(first, second, "{context}\n{puzzle}");
            false
        }
        _ => panic!("{context}: no solution of\n{puzzle}"),
    }
}

/// Boards of size `n` with `k` black cells, each dressed as four puzzles: the
/// walks with every rule set, and up to `MAX_SEARCHED` the solver and what the
/// number of loops tells about its answer.
fn check_boards(n: usize, k: usize, boards: u64) -> Tally {
    let mut tally = Tally::default();
    for case in 0..boards {
        let mut rng = Rng64::new(sub_seed(8100 + (100 * n + k) as u64, case));
        let lp = solved_board(n, k, &mut rng);
        for mix in [Mix::Walls, Mix::LineCounts, Mix::Both, Mix::Both] {
            let context = format!("{n}x{n} with {k} black cells, board {case}, {mix:?}");
            let puzzle = with_clues(&bare(&lp), &random_selection(&lp, mix, &mut rng));
            assert!(lp.satisfies(&puzzle));
            tally.puzzles += 1;
            for rules in rule_sets() {
                let context = format!("{context}, {rules}");
                let first_pass = walk_to_the_solution(&puzzle, &lp, rules, &mut rng, &context);
                if rules == Rules::ALL {
                    tally.first_pass += first_pass;
                    let undecided = State::new(&puzzle).n_unknown();
                    tally.decided += usize::from(first_pass == undecided);
                }
            }
            if n > MAX_SEARCHED {
                continue;
            }
            let unique = search(&puzzle, &lp, &context);
            tally.searched += 1;
            tally.unique += usize::from(unique);

            // The sampler counts the loops that respect the walls. That is
            // never less than the number of solutions, and exactly that number
            // if the puzzle has no line count.
            let loops = count_loops(&Field::from_puzzle(&puzzle));
            assert!(loops >= 1, "{context}\n{puzzle}");
            if loops == 1 || puzzle.counts().next().is_none() {
                assert_eq!(unique, loops == 1, "{context}\n{puzzle}");
                tally.settled[usize::from(unique)] += 1;
            }
        }
    }
    tally
}

#[test]
fn nothing_contradicts_a_sampled_8x8_board() {
    for k in [0, 2] {
        let tally = check_boards(8, k, 120);
        assert!(
            tally.unique >= 150 && tally.decided >= 120 && tally.first_pass >= 15_000,
            "{k} black cells: {tally:?}"
        );
        assert!(tally.settled.iter().all(|&count| count >= 50), "{tally:?}");
    }
}

#[test]
fn nothing_contradicts_a_sampled_10x10_board() {
    for k in [0, 2] {
        let tally = check_boards(10, k, 60);
        assert!(
            tally.unique >= 60 && tally.decided >= 50 && tally.first_pass >= 10_000,
            "{k} black cells: {tally:?}"
        );
        assert!(tally.settled.iter().all(|&count| count >= 30), "{tally:?}");
    }
}

// ----- puzzles with one solution -----

/// Boards with more loops than this are not listed to check the solver.
const MAX_LISTED: u128 = 20_000;

/// Clues of `lp` that leave no other solution: a random selection, topped up
/// with walls until the solver finds no second one.
fn unique_clues(lp: &Solution, rng: &mut Rng64) -> Vec<Clue> {
    let mix = [Mix::Walls, Mix::LineCounts, Mix::Both, Mix::Both][rng.index(4)];
    let mut clues = random_selection(lp, mix, rng);
    let mut walls = wall_clues(lp);
    rng.shuffle(&mut walls);
    while !is_unique(&with_clues(&bare(lp), &clues)) {
        // Every wall in place leaves only the loop they were read from.
        let more = walls.len().min(4);
        assert!(more > 0, "{lp} is not the only loop between its walls");
        clues.extend(walls.drain(..more));
    }
    // A wall can have been picked twice.
    clues_of(&with_clues(&bare(lp), &clues))
}

/// The number of solutions of a puzzle, from the list of the loops of its
/// board; `None` if there are too many loops.
fn sifted(puzzle: &Puzzle) -> Option<usize> {
    let table = LoopTable::new(&Field::from_puzzle(puzzle));
    (table.count() <= MAX_LISTED).then(|| {
        let loops = (0..table.count()).map(|index| table.nth(index));
        loops.filter(|lp| lp.satisfies(puzzle)).count()
    })
}

/// What [`check_unique_puzzles`] covered.
#[derive(Debug, Default)]
struct Thinned {
    puzzles: usize,
    /// Line counts that the thinned puzzles kept.
    counts: usize,
    /// Answers of the solver that the list of loops confirmed: one solution,
    /// and more than one without some clue.
    confirmed: [usize; 2],
}

/// Puzzles with one solution on boards of size `n` with `k` black cells, each
/// stripped of every clue it can spare. The solution is the sampled board, the
/// list of loops confirms that it is the only one and that no clue can go,
/// and propagation never leaves it.
fn check_unique_puzzles(n: usize, k: usize, boards: u64, puzzles_per_board: usize) -> Thinned {
    let mut tally = Thinned::default();
    for case in 0..boards {
        let mut rng = Rng64::new(sub_seed(8200 + (100 * n + k) as u64, case));
        let lp = solved_board(n, k, &mut rng);
        for index in 0..puzzles_per_board {
            let context = format!("{n}x{n} with {k} black cells, board {case}, puzzle {index}");
            let mut clues = unique_clues(&lp, &mut rng);
            rng.shuffle(&mut clues);
            let mut at = 0;
            while at < clues.len() {
                let clue = clues.remove(at);
                let puzzle = with_clues(&bare(&lp), &clues);
                if is_unique(&puzzle) {
                    continue;
                }
                assert_eq!(
                    unique_solution(&puzzle),
                    Err(NotUnique::SeveralSolutions),
                    "{context}\n{puzzle}"
                );
                if let Some(count) = sifted(&puzzle) {
                    assert!(count > 1, "{context}\n{puzzle}");
                    tally.confirmed[1] += 1;
                }
                clues.insert(at, clue);
                at += 1;
            }
            let puzzle = with_clues(&bare(&lp), &clues);
            assert_eq!(unique_solution(&puzzle).as_ref(), Ok(&lp), "{context}");
            if let Some(count) = sifted(&puzzle) {
                assert_eq!(count, 1, "{context}\n{puzzle}");
                tally.confirmed[0] += 1;
            }
            for rules in PRESETS {
                let context = format!("{context}, {rules}");
                walk_to_the_solution(&puzzle, &lp, rules, &mut rng, &context);
            }
            tally.puzzles += 1;
            tally.counts += puzzle.counts().count();
        }
    }
    tally
}

/// The same over several kinds of board: size, black cells, number of boards.
fn check_thinned(kinds: &[(usize, usize, u64)]) -> Thinned {
    let mut sum = Thinned::default();
    for &(n, k, boards) in kinds {
        let tally = check_unique_puzzles(n, k, boards, 4);
        sum.puzzles += tally.puzzles;
        sum.counts += tally.counts;
        sum.confirmed[0] += tally.confirmed[0];
        sum.confirmed[1] += tally.confirmed[1];
    }
    sum
}

#[test]
fn unique_puzzles_have_the_sampled_board_as_their_solution() {
    let tally = check_thinned(&[(8, 0, 12), (8, 2, 12), (10, 0, 6), (10, 2, 6)]);
    assert!(
        tally.confirmed[0] >= 80 && tally.confirmed[1] >= 1000 && tally.counts >= 200,
        "{tally:?}"
    );
}

// ----- more of the same -----

#[test]
#[ignore = "minutes, and tables of about 250 MB; run with --release -- --ignored"]
fn nothing_contradicts_many_more_and_larger_boards() {
    for (n, k, boards) in [
        (8, 0, 1200),
        (8, 2, 1200),
        (8, 4, 600),
        (9, 1, 600),
        (9, 3, 600),
        (10, 0, 600),
        (10, 2, 600),
        (10, 4, 300),
        (12, 0, 120),
        (12, 2, 120),
        (14, 0, 16),
        (14, 2, 16),
    ] {
        let tally = check_boards(n, k, boards);
        assert!(tally.first_pass >= tally.puzzles, "{n} {k}: {tally:?}");
        assert!(tally.decided * 20 >= tally.puzzles, "{n} {k}: {tally:?}");
        if n > MAX_SEARCHED {
            assert_eq!(tally.searched, 0, "{n} {k}: {tally:?}");
        } else {
            assert_eq!(tally.searched, tally.puzzles, "{n} {k}: {tally:?}");
            assert!(tally.unique * 10 >= tally.puzzles, "{n} {k}: {tally:?}");
            assert!(
                tally
                    .settled
                    .iter()
                    .all(|&count| count * 50 >= tally.puzzles),
                "{n} {k}: {tally:?}"
            );
        }
    }
}

#[test]
#[ignore = "minutes; run with --release -- --ignored"]
fn many_more_unique_puzzles() {
    let tally = check_thinned(&[
        (8, 0, 300),
        (8, 2, 300),
        (9, 1, 150),
        (10, 0, 40),
        (10, 2, 40),
    ]);
    assert!(
        tally.confirmed[0] * 2 >= tally.puzzles && tally.counts >= tally.puzzles,
        "{tally:?}"
    );
}
