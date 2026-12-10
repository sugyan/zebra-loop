//! Propagation, the solver and the tiers on solved boards drawn by the
//! frontier method.
//!
//! `lab_frontier::sample_board` draws a solved board uniformly from all loops
//! of a board size that no enumeration reaches. Such a board is dressed with
//! random selections of the clues that can be read off it: walls, posts,
//! one-way marks, arrows, line counts and lakes. Whatever the engine derives
//! from these clues has to hold in the board they were read from, which is a
//! solution of every such puzzle and, where the solver finds only one, the
//! solution.
//!
//! Sizes 8 and 10 with 0 and 2 blocked cells by default; more boards, more
//! blocked cells and sizes up to 14 in the tests that are run with
//! `-- --ignored`.

mod common;

use common::*;
use lab_core::{Clue, Loop, Puzzle, Rng64, SideId, sub_seed};
use lab_engine::agnostic::{Tier, UNBOUNDED, solvable_within, trace};
use lab_engine::{Mark, Outcome, Rules, State, is_unique, propagate, propagate_rounds, solve};
use lab_frontier::{Board, count_loops, sample_board};

/// The bases of the tiers: the presets, and the rules outside them on top.
/// Each contains the one before.
const BASES: [Rules; 4] = [
    Rules::BASIC,
    Rules::FLOW,
    Rules::ALL,
    Rules::ALL.union(Rules::EXTRA),
];

/// The largest board the exact search is run on. It looks for a second
/// solution in a fixed order, and on a larger board with few clues, a handful
/// of line counts above all, that can take minutes or far longer.
const MAX_SEARCHED: usize = 10;

/// A solved board of size `n` with `k` blocked cells: the blocked cells are
/// drawn first, then one of all loops around them, each with the same chance.
fn solved_board(n: usize, k: usize, rng: &mut Rng64) -> Loop {
    let lp = sample_board(n, k, rng).expect("boards of this kind have loops");
    assert_eq!(lp.validate(), Ok(()));
    assert_eq!((lp.n, lp.n_open()), (n, n * n - k));
    // The engine takes the board for what it is: with every side decided as
    // in the loop, no rule objects.
    let puzzle = Puzzle::new(n, lp.blocked.clone());
    let mut state = State::new(&puzzle);
    for side in state.unknown_sides().collect::<Vec<SideId>>() {
        state.set(side, mark_in(&lp, side));
    }
    assert!(propagate(&mut state, Rules::ALL | Rules::EXTRA).is_ok());
    assert_eq!(state.to_loop().as_ref(), Some(&lp));
    lp
}

/// Every clue with probability `num / den`.
fn random_subset(clues: &[Clue], rng: &mut Rng64, num: u64, den: u64) -> Vec<Clue> {
    clues
        .iter()
        .filter(|_| rng.chance(num, den))
        .cloned()
        .collect()
}

/// A random selection from the clue pools of a solved board, in random order.
/// With a `kind`: an eighth to all of that pool. Without: up to half of every
/// pool, each pool being left out one time in three.
fn random_selection(pools: &[Vec<Clue>; 6], kind: Option<usize>, rng: &mut Rng64) -> Vec<Clue> {
    let mut clues = Vec::new();
    match kind {
        Some(kind) => {
            let num = 1 + rng.below(8);
            clues = random_subset(&pools[kind], rng, num, 8);
        }
        None => {
            for pool in pools {
                if !rng.chance(1, 3) {
                    let num = 1 + rng.below(8);
                    clues.extend(random_subset(pool, rng, num, 16));
                }
            }
        }
    }
    rng.shuffle(&mut clues);
    clues
}

/// The puzzles one board is dressed as: one per kind of clue and two mixes,
/// each with a name for failure messages.
fn dressed(lp: &Loop, rng: &mut Rng64) -> Vec<(&'static str, Puzzle)> {
    let pools = clue_pools(lp, rng);
    (0..CLUE_KINDS.len() + 2)
        .map(|profile| {
            let kind = (profile < CLUE_KINDS.len()).then_some(profile);
            let puzzle = Puzzle {
                n: lp.n,
                blocked: lp.blocked.clone(),
                clues: random_selection(&pools, kind, rng),
            };
            assert!(lp.satisfies_all(&puzzle));
            (kind.map_or("a mix", |kind| CLUE_KINDS[kind]), puzzle)
        })
        .collect()
}

// ----- soundness -----

/// Propagates `rules` from the givens of `puzzle`, and then again and again
/// after one more side has been decided as in `lp`, until no side is left.
/// The solution is never contradicted, and every mark, label and label
/// relation on the way holds in it. Returns how many sides the first
/// propagation decided.
fn walk_to_the_solution(
    puzzle: &Puzzle,
    lp: &Loop,
    rules: Rules,
    rng: &mut Rng64,
    context: &str,
) -> usize {
    let mut state = State::new(puzzle);
    let undecided = state.n_unknown();
    assert!(
        propagate(&mut state, rules).is_ok(),
        "{context}: {puzzle:?}"
    );
    assert_agrees(&state, std::slice::from_ref(lp), context);
    let first_pass = undecided - state.n_unknown();
    while !state.is_decided() {
        let unknown: Vec<SideId> = state.unknown_sides().collect();
        let side = unknown[rng.index(unknown.len())];
        state.set(side, mark_in(lp, side));
        // Now and then only a few rounds, so that the next side arrives in
        // the middle of the work.
        let outcome = if rng.chance(1, 4) {
            propagate_rounds(&mut state, rules, rng.below(3) as u32).outcome
        } else {
            propagate_rounds(&mut state, rules, u32::MAX).outcome
        };
        assert_ne!(
            outcome,
            Outcome::Contradiction,
            "{context}, after side {side}: {puzzle:?}"
        );
        assert_marks_agree(&state, lp, context);
    }
    assert!(
        propagate(&mut state, rules).is_ok(),
        "{context}: {puzzle:?}"
    );
    assert_agrees(&state, std::slice::from_ref(lp), context);
    assert_eq!(state.to_loop().as_ref(), Some(lp), "{context}");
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
    /// Puzzles whose uniqueness the frontier count settles, either way.
    settled: [usize; 2],
}

/// Runs the solver on a puzzle that has the solution `lp`, and returns whether
/// it has no other. The solver finds one solution or two; if it finds one,
/// that is `lp`.
fn search(puzzle: &Puzzle, lp: &Loop, context: &str) -> bool {
    let found = solve(puzzle, 2);
    for other in &found.loops {
        assert!(other.satisfies_all(puzzle), "{context}: {puzzle:?}");
    }
    let unique = match &found.loops[..] {
        [only] => {
            assert_eq!(only, lp, "{context}: {puzzle:?}");
            true
        }
        [first, second] => {
            assert_ne!(first, second, "{context}: {puzzle:?}");
            false
        }
        _ => panic!("{context}: no solution of {puzzle:?}"),
    };
    assert_eq!(is_unique(puzzle), unique, "{context}");
    unique
}

/// Boards of size `n` with `k` blocked cells, each dressed as eight puzzles:
/// the walks with every rule set, and up to `MAX_SEARCHED` the solver and
/// what the frontier count knows about its answer.
fn check_boards(n: usize, k: usize, boards: u64) -> Tally {
    let mut tally = Tally::default();
    for case in 0..boards {
        let mut rng = Rng64::new(sub_seed(8100 + (100 * n + k) as u64, case));
        let lp = solved_board(n, k, &mut rng);
        for (name, puzzle) in dressed(&lp, &mut rng) {
            let context = format!("{n}x{n} with {k} blocked cells, board {case}, {name}");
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

            // The frontier method counts the loops that respect the walls and
            // cross the sides of the arrows. That is never less than the
            // number of solutions, and exactly that number if the puzzle has
            // no other clue and no arrow.
            let only_walls = puzzle
                .clues
                .iter()
                .all(|clue| matches!(clue, Clue::Wall { .. }));
            let narrowed = puzzle
                .clues
                .iter()
                .any(|clue| matches!(clue, Clue::Wall { .. } | Clue::Arrow { .. }));
            if narrowed {
                let loops = count_loops(&Board::from_puzzle(&puzzle));
                assert!(loops >= 1, "{context}: {puzzle:?}");
                if loops == 1 || only_walls {
                    assert_eq!(unique, loops == 1, "{context}: {puzzle:?}");
                    tally.settled[usize::from(unique)] += 1;
                }
            }
        }
    }
    tally
}

#[test]
fn nothing_contradicts_a_sampled_8x8_board() {
    for k in [0, 2] {
        let tally = check_boards(8, k, 60);
        assert!(
            tally.unique >= 80 && tally.decided >= 60 && tally.first_pass >= 10_000,
            "{k} blocked cells: {tally:?}"
        );
        assert!(tally.settled.iter().all(|&count| count >= 10), "{tally:?}");
    }
}

#[test]
fn nothing_contradicts_a_sampled_10x10_board() {
    for k in [0, 2] {
        let tally = check_boards(10, k, 30);
        assert!(
            tally.unique >= 30 && tally.decided >= 20 && tally.first_pass >= 5_000,
            "{k} blocked cells: {tally:?}"
        );
        assert!(tally.settled.iter().all(|&count| count >= 5), "{tally:?}");
    }
}

// ----- tiers -----

/// A puzzle with one solution, `lp`: a random selection of clues, topped up
/// with walls until the solver finds no second solution. One puzzle in two is
/// then stripped of every clue it can spare, which makes for deeper what-ifs.
fn unique_puzzle(lp: &Loop, pools: &[Vec<Clue>; 6], rng: &mut Rng64) -> Puzzle {
    let kind = rng.chance(1, 2).then(|| rng.index(pools.len()));
    let mut puzzle = Puzzle {
        n: lp.n,
        blocked: lp.blocked.clone(),
        clues: random_selection(pools, kind, rng),
    };
    let mut walls = pools[0].clone();
    rng.shuffle(&mut walls);
    while !is_unique(&puzzle) {
        // Every wall in place leaves only the loop they were read from.
        let more = walls.len().min(4);
        assert!(more > 0, "{puzzle:?} has other solutions than its source");
        puzzle.clues.extend(walls.drain(..more));
    }
    if rng.chance(1, 2) {
        rng.shuffle(&mut puzzle.clues);
        let mut index = 0;
        while index < puzzle.clues.len() {
            let clue = puzzle.clues.remove(index);
            if !is_unique(&puzzle) {
                puzzle.clues.insert(index, clue);
                index += 1;
            }
        }
    }
    puzzle
}

/// Replays a trace of a puzzle whose one solution is `lp`: the first
/// propagation, then every step. Every proved mark is the mark of the
/// solution, and unless the trace is stuck it ends with every side decided as
/// in the solution.
fn replay(puzzle: &Puzzle, lp: &Loop, base: Rules, context: &str) -> Tier {
    let found = trace(puzzle, base, Some(UNBOUNDED));
    assert!(!found.contradiction, "{context}: {puzzle:?}");
    let mut state = State::new(puzzle);
    assert_eq!(found.undecided_before, state.n_unknown(), "{context}");
    assert!(propagate(&mut state, base).is_ok(), "{context}");
    assert_eq!(
        found.first_pass,
        found.undecided_before - state.n_unknown(),
        "{context}"
    );
    for step in &found.steps {
        assert_eq!(state.mark(step.side), Mark::Unknown, "{context}");
        assert_eq!(step.mark, mark_in(lp, step.side), "{context}: {puzzle:?}");
        state.set(step.side, step.mark);
        assert!(propagate(&mut state, base).is_ok(), "{context}");
    }
    if found.tier == Tier::XX {
        // Stuck, with every mark so far as in the solution.
        assert!(!state.is_decided(), "{context}");
        assert_marks_agree(&state, lp, context);
    } else {
        assert_eq!(state.to_loop().as_ref(), Some(lp), "{context}");
        let deepest = found.steps.iter().map(|step| step.depth).max();
        assert_eq!(
            found.tier,
            deepest.map_or(Tier::P, Tier::of_depth),
            "{context}"
        );
    }
    found.tier
}

/// How many traces ended in each tier, in the order of `Tier::ALL`.
type Tiers = [usize; 6];

fn check_tiers(n: usize, k: usize, boards: u64, puzzles_per_board: usize) -> Tiers {
    let mut tiers = Tiers::default();
    for case in 0..boards {
        let mut rng = Rng64::new(sub_seed(8200 + (100 * n + k) as u64, case));
        let lp = solved_board(n, k, &mut rng);
        let pools = clue_pools(&lp, &mut rng);
        for index in 0..puzzles_per_board {
            let puzzle = unique_puzzle(&lp, &pools, &mut rng);
            assert_eq!(solve(&puzzle, 2).loops, std::slice::from_ref(&lp));
            let mut smaller_base = None;
            for base in BASES {
                let context =
                    format!("{n}x{n} with {k} blocked cells, board {case}, puzzle {index}, {base}");
                let tier = replay(&puzzle, &lp, base, &context);
                tiers[Tier::ALL.iter().position(|&t| t == tier).unwrap()] += 1;
                // Each base contains the one before. What that one refutes
                // within some rounds, this one refutes within no more, so
                // the puzzle cannot have become harder.
                assert!(
                    smaller_base.is_none_or(|before| tier <= before),
                    "{context}: {tier} after {smaller_base:?}: {puzzle:?}"
                );
                smaller_base = Some(tier);
                // The bound that goes with a tier admits the puzzle exactly if
                // its own tier is that one or an easier one.
                for bound in &Tier::ALL[..5] {
                    let within = tier <= *bound;
                    let max_depth = bound.max_depth();
                    assert_eq!(
                        solvable_within(&puzzle, base, max_depth),
                        within,
                        "{context}, bound {bound}: {puzzle:?}"
                    );
                    let bounded = trace(&puzzle, base, max_depth).tier;
                    assert_eq!(
                        bounded,
                        if within { tier } else { Tier::XX },
                        "{context}, bound {bound}: {puzzle:?}"
                    );
                }
            }
        }
    }
    tiers
}

#[test]
fn traces_of_unique_puzzles_end_in_the_sampled_board() {
    let mut tiers = Tiers::default();
    for (n, k, boards) in [(8, 0, 12), (8, 2, 12), (10, 0, 6), (10, 2, 6)] {
        for (sum, count) in tiers.iter_mut().zip(check_tiers(n, k, boards, 4)) {
            *sum += count;
        }
    }
    let [p, d1, d2, d4, ..] = tiers;
    assert!(p >= 50 && d1 >= 20 && d2 + d4 >= 5, "tiers: {tiers:?}");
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
fn traces_of_many_more_unique_puzzles() {
    let mut tiers = Tiers::default();
    for (n, k, boards) in [
        (8, 0, 900),
        (8, 2, 900),
        (9, 1, 450),
        (10, 0, 300),
        (10, 2, 300),
    ] {
        for (sum, count) in tiers.iter_mut().zip(check_tiers(n, k, boards, 4)) {
            *sum += count;
        }
    }
    let traces: usize = tiers.iter().sum();
    assert!(
        tiers.iter().all(|&count| count * 100 >= traces),
        "tiers: {tiers:?}"
    );
}
