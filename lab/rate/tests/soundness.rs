//! Every technique alone, against brute force.
//!
//! On small boards every loop of the board is listed and filtered by the
//! clues, independently of the crate under test. A mark that a technique
//! derives must then hold in every solution that agrees with the marks it
//! was given, and a technique may report a contradiction only if no solution
//! agrees. On larger boards the marks walk towards one known solution and
//! every technique has to stay with it.

mod common;

use common::{Family, agrees, all_solutions, givens, marks_of, puzzle_of, random_clue, reveal};
use lab_core::{Clue, Loop, Puzzle, Rng64};
use lab_engine::Mark;
use lab_frontier::{Board, LoopTable, sample_blocked};
use lab_rate::{LADDER, Step, Technique, Tier, all_steps};

/// Checks the form of a step: marks on unknown sides only, in ascending
/// order, at least one; sorted focus lists; a depth exactly for what-ifs.
fn check_form(puzzle: &Puzzle, marks: &[Mark], technique: Technique, step: &Step) {
    let context = || format!("{technique} on {puzzle:?} with {marks:?}: {step:?}");
    assert_eq!(step.technique, technique, "{}", context());
    assert!(!step.marks.is_empty(), "{}", context());
    assert!(
        step.marks
            .windows(2)
            .all(|pair| pair[0].side < pair[1].side),
        "{}",
        context()
    );
    for deduction in &step.marks {
        assert_eq!(marks[deduction.side], Mark::Unknown, "{}", context());
        assert_ne!(deduction.mark, Mark::Unknown, "{}", context());
    }
    let sorted = |list: &[usize]| list.windows(2).all(|pair| pair[0] < pair[1]);
    let focus = &step.focus;
    assert!(
        sorted(&focus.cells) && sorted(&focus.points) && sorted(&focus.sides),
        "{}",
        context()
    );
    let empty = focus.cells.is_empty()
        && focus.points.is_empty()
        && focus.sides.is_empty()
        && focus.clues.is_empty();
    assert!(!empty, "{}", context());
    assert_eq!(
        step.depth.is_some(),
        technique.tier() == Tier::WhatIf,
        "{}",
        context()
    );
    if let (Some(depth), Some(bound)) = (step.depth, technique.what_if_depth()) {
        assert!(depth <= bound, "{}", context());
    }
}

/// Applies every technique alone to `marks` and compares with the solutions
/// that agree with the marks. Returns the number of steps per technique.
fn check(puzzle: &Puzzle, marks: &[Mark], solutions: &[&Loop], fired: &mut [usize]) {
    for entry in &LADDER {
        let technique = entry.technique;
        match all_steps(puzzle, marks, technique) {
            Ok(steps) => {
                fired[technique.index()] += steps.len();
                for step in &steps {
                    check_form(puzzle, marks, technique, step);
                    for deduction in &step.marks {
                        for solution in solutions {
                            assert_eq!(
                                solution.lines[deduction.side],
                                deduction.mark == Mark::Line,
                                "{technique} derives {deduction:?}, which fails in a solution\n\
                                 puzzle: {puzzle:?}\nmarks: {marks:?}\nstep: {step:?}\n\
                                 solution: {solution:?}"
                            );
                        }
                    }
                }
            }
            Err(_) => assert!(
                solutions.is_empty(),
                "{technique} reports a contradiction although a solution agrees\n\
                 puzzle: {puzzle:?}\nmarks: {marks:?}\nsolution: {:?}",
                solutions[0]
            ),
        }
    }
}

/// A random puzzle on a small board: clues of every kind taken from one loop
/// of the board, sometimes with a few from a second loop, which leaves the
/// puzzle with any number of solutions.
fn random_puzzle(n: usize, rng: &mut Rng64) -> Option<(Puzzle, Loop, Loop)> {
    // A board with a loop has as many dark cells as light ones: an even
    // number of blocked cells on an even board, an odd number on an odd one.
    let k = 2 * rng.index(4) + n % 2;
    let blocked = if k == 0 || (n % 2 == 0 && rng.chance(1, 2)) {
        vec![false; n * n]
    } else {
        sample_blocked(n, k, rng)?
    };
    let table = LoopTable::new(&Board::with_blocked(n, blocked));
    let (first, second) = (table.sample(rng)?, table.sample(rng)?);
    let mut clues: Vec<Clue> = (0..rng.index(3 * n))
        .map(|_| random_clue(&first, rng))
        .collect();
    if rng.chance(1, 4) {
        for _ in 0..1 + rng.index(3) {
            clues.push(random_clue(&second, rng));
        }
        rng.shuffle(&mut clues);
    }
    Some((puzzle_of(&first, clues), first, second))
}

fn small_boards(seed: u64, n: usize, puzzles: usize) -> Vec<usize> {
    let mut rng = Rng64::new(seed);
    let mut fired = vec![0; Technique::COUNT];
    let mut kinds = [0usize; 3];
    let mut made = 0;
    while made < puzzles {
        let Some((puzzle, first, second)) = random_puzzle(n, &mut rng) else {
            continue;
        };
        made += 1;
        let solutions = all_solutions(&puzzle);
        kinds[solutions.len().min(2)] += 1;
        let start = givens(&puzzle);
        for round in 0..6 {
            // Marks that agree with a solution if there is one; every third
            // round marks of a loop that may not be a solution, and now and
            // then one mark that is turned over.
            let source = if round % 3 == 2 || solutions.is_empty() {
                if round % 2 == 0 { &first } else { &second }
            } else {
                &solutions[rng.index(solutions.len())]
            };
            let mut marks = reveal(&start, source, &mut rng, rng_share(round), 6);
            if round == 5 {
                let side = rng.index(marks.len());
                if start[side] == Mark::Unknown {
                    marks[side] = marks_of(source)[side].opposite();
                }
            }
            let agreeing: Vec<&Loop> = solutions.iter().filter(|lp| agrees(lp, &marks)).collect();
            check(&puzzle, &marks, &agreeing, &mut fired);
        }
    }
    // The sample has puzzles without a solution, with one and with several.
    assert!(kinds.iter().all(|&count| count > 0), "{kinds:?}");
    fired
}

/// The share of the sides that are revealed, in sixths.
fn rng_share(round: usize) -> u64 {
    [0, 1, 2, 3, 4, 2][round]
}

#[test]
fn techniques_are_sound_on_4x4_boards() {
    let fired = small_boards(41, 4, 1000);
    // Every technique that can act on such boards did.
    for entry in &LADDER {
        assert!(
            fired[entry.technique.index()] > 0,
            "{} never fired",
            entry.id
        );
    }
}

/// Odd boards have a blocked cell at least.
#[test]
fn techniques_are_sound_on_5x5_boards() {
    small_boards(51, 5, 500);
}

#[test]
fn techniques_are_sound_on_6x6_boards() {
    let fired = small_boards(61, 6, 600);
    for entry in &LADDER {
        assert!(
            fired[entry.technique.index()] > 0,
            "{} never fired",
            entry.id
        );
    }
}

#[test]
#[ignore = "a larger sample of the same checks; a few minutes"]
fn techniques_are_sound_on_many_small_boards() {
    for seed in 0..4 {
        small_boards(1000 + seed, 4, 1500);
        small_boards(2000 + seed, 6, 1000);
        small_boards(3000 + seed, 5, 1000);
    }
}

/// Walks from the givens to the known loop, a few random sides at a time,
/// and applies every technique alone at every stop.
fn walk(lp: &Loop, puzzle: &Puzzle, rng: &mut Rng64, fired: &mut [usize]) {
    assert!(lp.satisfies_all(puzzle));
    let mut marks = givens(puzzle);
    loop {
        check(puzzle, &marks, &[lp], fired);
        if marks.iter().all(|&mark| mark != Mark::Unknown) {
            return;
        }
        marks = reveal(&marks, lp, rng, 1, 5);
    }
}

fn large_boards(seed: u64, n: usize, boards: usize) -> Vec<usize> {
    let mut rng = Rng64::new(seed);
    let mut fired = vec![0; Technique::COUNT];
    for board in 0..boards {
        let k = 2 * rng.index(4);
        let lp = common::sample(n, k, &mut rng);
        // One puzzle per family with a share of its clues, and a mix.
        for family in Family::ALL {
            let mut clues = common::full_clues(&lp, family, &mut rng);
            rng.shuffle(&mut clues);
            clues.truncate(clues.len() * (1 + rng.index(4)) / 5);
            walk(&lp, &puzzle_of(&lp, clues), &mut rng, &mut fired);
        }
        let mixed = (0..n * (1 + board % 4))
            .map(|_| random_clue(&lp, &mut rng))
            .collect();
        walk(&lp, &puzzle_of(&lp, mixed), &mut rng, &mut fired);
    }
    fired
}

#[test]
fn techniques_follow_the_known_loop_on_8x8_boards() {
    let fired = large_boards(88, 8, 12);
    for entry in &LADDER {
        assert!(
            fired[entry.technique.index()] > 0,
            "{} never fired",
            entry.id
        );
    }
}

#[test]
fn techniques_follow_the_known_loop_on_10x10_boards() {
    let fired = large_boards(1010, 10, 6);
    for entry in &LADDER {
        assert!(
            fired[entry.technique.index()] > 0,
            "{} never fired",
            entry.id
        );
    }
}

#[test]
#[ignore = "a larger sample of the same checks; a few minutes"]
fn techniques_follow_the_known_loop_on_many_large_boards() {
    large_boards(8800, 8, 60);
    large_boards(101000, 10, 30);
    large_boards(121200, 12, 10);
}
