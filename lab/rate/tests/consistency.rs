//! Traces, closures and ratings agree with each other and behave monotonely.

mod common;

use common::{Family, givens, marks_of, puzzle_of, random_clue, reveal, thinned};
use lab_core::{Loop, Puzzle, Rng64};
use lab_engine::agnostic::solvable_within;
use lab_engine::{Mark, Rules, State};
use lab_rate::{
    Cap, LADDER, Outcome, PRESETS, Technique, Tier, Trace, all_steps, closure, next_step, rating,
    solvable, solvable_from, trace, trace_from,
};

/// A puzzle with the loop its clues were read off. The loop is a solution;
/// whether it is the only one depends on the puzzle.
struct Case {
    puzzle: Puzzle,
    lp: Loop,
    /// True if the loop is known to be the only solution.
    unique: bool,
}

/// Puzzles of every family, thinned under bounds of different strength, on
/// boards of size `n`; with them a few puzzles with too few clues.
fn cases(seed: u64, n: usize, count: usize) -> Vec<Case> {
    let mut rng = Rng64::new(seed);
    let mut cases = Vec::new();
    for index in 0..count {
        let lp = common::sample(n, 2 * rng.index(3), &mut rng);
        let family = Family::ALL[index % Family::ALL.len()];
        let puzzle = match index % 4 {
            0 => thinned(&lp, family, &mut rng, |p| {
                solvable_within(p, Rules::ALL, None)
            }),
            1 => thinned(&lp, family, &mut rng, |p| {
                solvable_within(p, Rules::ALL, Some(1))
            }),
            2 => thinned(&lp, family, &mut rng, |p| {
                solvable_within(p, Rules::ALL, Some(2))
            }),
            _ => thinned(&lp, family, &mut rng, |p| solvable(p, Cap::FULL)),
        };
        cases.push(Case {
            puzzle,
            lp: lp.clone(),
            unique: true,
        });
        if index % 5 == 0 {
            let clues = (0..n).map(|_| random_clue(&lp, &mut rng)).collect();
            cases.push(Case {
                puzzle: puzzle_of(&lp, clues),
                lp,
                unique: false,
            });
        }
    }
    cases
}

fn caps() -> Vec<Cap> {
    let mut caps: Vec<Cap> = LADDER
        .iter()
        .map(|entry| Cap::through(entry.technique))
        .collect();
    caps.extend(PRESETS.iter().map(|preset| preset.cap));
    caps
}

/// Applies the steps of a trace to the givens.
fn replay(puzzle: &Puzzle, trace: &Trace) -> Vec<Mark> {
    let mut marks = givens(puzzle);
    for step in &trace.steps {
        for deduction in &step.marks {
            assert_eq!(marks[deduction.side], Mark::Unknown);
            marks[deduction.side] = deduction.mark;
        }
    }
    marks
}

fn check_caps(case: &Case) {
    let puzzle = &case.puzzle;
    let solution = marks_of(&case.lp);
    let mut solved_before = false;
    for (index, cap) in caps().into_iter().enumerate() {
        let result = trace(puzzle, cap);
        assert_eq!(
            solvable(puzzle, cap),
            result.solved,
            "{cap:?} on {puzzle:?}"
        );
        // The puzzle has a solution, so no technique may see a contradiction,
        // and the bulk machinery reaches the very same marks.
        assert_ne!(
            result.outcome,
            Outcome::Contradiction,
            "{cap:?} on {puzzle:?}"
        );
        assert_eq!(
            closure(puzzle, cap).as_ref(),
            Some(&result.marks),
            "{cap:?} on {puzzle:?}"
        );
        assert_eq!(result.solved, result.outcome == Outcome::Solved);
        assert_eq!(result.marks, replay(puzzle, &result));
        for (side, &mark) in result.marks.iter().enumerate() {
            assert!(
                mark == Mark::Unknown || mark == solution[side],
                "{cap:?} on {puzzle:?}"
            );
        }
        if result.solved {
            assert_eq!(result.marks, solution);
        } else {
            assert!(result.marks.contains(&Mark::Unknown));
        }
        for step in &result.steps {
            assert!(cap.contains(step.technique));
        }
        assert_eq!(
            result.highest_position(),
            result
                .steps
                .iter()
                .map(|s| s.technique.position())
                .max()
                .unwrap_or(0)
        );
        let total: usize = result.counts.iter().map(|count| count.steps).sum();
        assert_eq!(total, result.steps.len());
        // A larger cap never solves less: along the ladder, and from one
        // preset to the next.
        if index < LADDER.len() {
            assert!(result.solved || !solved_before, "{cap:?} on {puzzle:?}");
            solved_before = result.solved;
        }
    }
    let by_preset: Vec<bool> = PRESETS.iter().map(|p| solvable(puzzle, p.cap)).collect();
    assert!(by_preset.windows(2).all(|pair| pair[1] || !pair[0]));
    if !case.unique {
        return;
    }
    // The whole ladder solves a puzzle that single what-ifs solve.
    if solvable_within(puzzle, Rules::ALL, Some(u8::MAX)) {
        assert!(solvable(puzzle, Cap::FULL), "{puzzle:?}");
    }
}

#[test]
fn solvable_agrees_with_trace_for_every_cap() {
    for case in cases(5, 6, 150) {
        check_caps(&case);
    }
    for case in cases(8, 8, 30) {
        check_caps(&case);
    }
    for case in cases(10, 10, 6) {
        check_caps(&case);
    }
}

#[test]
#[ignore = "a larger sample of the same checks"]
fn solvable_agrees_with_trace_on_many_puzzles() {
    for case in cases(50, 6, 2000) {
        check_caps(&case);
    }
    for case in cases(80, 8, 400) {
        check_caps(&case);
    }
    for case in cases(100, 10, 120) {
        check_caps(&case);
    }
    for case in cases(120, 12, 30) {
        check_caps(&case);
    }
}

#[test]
fn rating_is_the_lowest_solving_position() {
    let mut seen = vec![0; Technique::COUNT + 1];
    for case in cases(17, 6, 150).iter().chain(&cases(18, 8, 25)) {
        let puzzle = &case.puzzle;
        let lowest = LADDER
            .iter()
            .map(|entry| entry.technique)
            .find(|&technique| solvable(puzzle, technique));
        assert_eq!(rating(puzzle), lowest, "{puzzle:?}");
        let full = trace(puzzle, Cap::FULL);
        assert_eq!(full.solved, lowest.is_some());
        if full.solved {
            // A trace never reaches for a technique above the rating.
            assert_eq!(full.highest, lowest, "{puzzle:?}");
        }
        seen[lowest.map_or(0, Technique::position)] += 1;
    }
    // The sample is spread over the ladder, unsolved puzzles included.
    assert!(seen[0] > 0, "{seen:?}");
    assert!(
        seen.iter().filter(|&&count| count > 0).count() >= 6,
        "{seen:?}"
    );
}

#[test]
fn more_marks_and_more_clues_never_hurt() {
    let mut rng = Rng64::new(23);
    for case in cases(29, 6, 100).iter().chain(&cases(30, 8, 15)) {
        let puzzle = &case.puzzle;
        let start = givens(puzzle);
        for cap in caps() {
            let solved = solvable(puzzle, cap);
            assert_eq!(solvable_from(puzzle, &start, cap), solved);
            assert_eq!(
                solvable_from(puzzle, &vec![Mark::Unknown; start.len()], cap),
                solved
            );
            // Marks of the solution on top of the givens.
            let marks = reveal(&start, &case.lp, &mut rng, 1, 4);
            let with_marks = solvable_from(puzzle, &marks, cap);
            assert_eq!(with_marks, trace_from(puzzle, &marks, cap).solved);
            // One more clue that the solution satisfies.
            let mut richer = puzzle.clone();
            let at = rng.index(richer.clues.len() + 1);
            richer.clues.insert(at, random_clue(&case.lp, &mut rng));
            let with_clue = solvable(&richer, cap);
            if solved && case.unique {
                assert!(with_marks, "{cap:?} on {puzzle:?} with {marks:?}");
                assert!(with_clue, "{cap:?} on {richer:?}");
            }
            // What the cap reaches only grows.
            if let (Some(before), Some(after)) = (closure(puzzle, cap), closure(&richer, cap)) {
                for side in 0..before.len() {
                    assert!(before[side] == Mark::Unknown || before[side] == after[side]);
                }
            }
        }
    }
}

#[test]
fn marks_that_contradict_the_givens_are_a_contradiction() {
    let lp = common::sample(6, 2, &mut Rng64::new(3));
    let puzzle = puzzle_of(&lp, common::wall_clues(&lp));
    let mut marks = givens(&puzzle);
    let wall = marks.iter().position(|&m| m == Mark::Cross).unwrap();
    marks[wall] = Mark::Line;
    assert!(!solvable_from(&puzzle, &marks, Cap::FULL));
    let result = trace_from(&puzzle, &marks, Cap::FULL);
    assert_eq!(result.outcome, Outcome::Contradiction);
    assert!(result.steps.is_empty());
    assert!(next_step(&puzzle, &marks, Cap::FULL).is_err());
    assert!(all_steps(&puzzle, &marks, Technique::FullCell).is_err());
}

#[test]
fn puzzles_without_a_solution_are_never_solved() {
    let mut rng = Rng64::new(77);
    let mut contradictions = 0;
    for _ in 0..40 {
        let lp = common::sample(6, 2 * rng.index(3), &mut rng);
        let other = common::sample(6, 0, &mut rng);
        let mut clues: Vec<_> = (0..12).map(|_| random_clue(&lp, &mut rng)).collect();
        // Clues of a loop on another board: mostly impossible together.
        clues.extend((0..4).map(|_| random_clue(&other, &mut rng)));
        let puzzle = puzzle_of(&lp, clues);
        if lab_engine::solve(&puzzle, 1).loops.len() == 1 {
            continue;
        }
        for cap in caps() {
            let result = trace(&puzzle, cap);
            assert!(!result.solved);
            assert!(!solvable(&puzzle, cap));
            contradictions += usize::from(result.outcome == Outcome::Contradiction);
        }
        assert_eq!(rating(&puzzle), None);
    }
    assert!(contradictions > 0);
}

/// Every step of a trace is what `next_step` gives for the marks before it,
/// and the first step of its technique; no cheaper technique of the cap has
/// a step there.
fn check_steps(puzzle: &Puzzle, cap: Cap) {
    let result = trace(puzzle, cap);
    assert_eq!(result, trace(puzzle, cap), "a trace is deterministic");
    let mut marks = givens(puzzle);
    for step in &result.steps {
        assert_eq!(next_step(puzzle, &marks, cap).unwrap().as_ref(), Some(step));
        for technique in cap.techniques() {
            let alone = all_steps(puzzle, &marks, technique).unwrap();
            if technique == step.technique {
                assert_eq!(alone.first(), Some(step), "{puzzle:?} at {marks:?}");
                break;
            }
            // A deeper what-if technique alone finds the shallower what-ifs
            // too; on the ladder they belong to the shallower technique.
            let shallower = technique.tier() == Tier::WhatIf;
            assert!(alone.is_empty() || shallower, "{technique} before {step:?}");
        }
        for deduction in &step.marks {
            marks[deduction.side] = deduction.mark;
        }
    }
    assert_eq!(marks, result.marks);
    if !result.solved {
        assert_eq!(next_step(puzzle, &marks, cap), Ok(None));
    }
    // The final marks are those of a state that was never propagated.
    let state = State::new(puzzle);
    for (side, &mark) in marks.iter().enumerate() {
        assert!(state.mark(side) == Mark::Unknown || state.mark(side) == mark);
    }
}

#[test]
fn traces_are_deterministic_and_replay() {
    for case in cases(31, 6, 60).iter().chain(&cases(32, 8, 10)) {
        for cap in [
            Cap::through(Technique::Count),
            Cap::through(Technique::CornerAudit),
            PRESETS[1].cap,
            Cap::through(Technique::WidePatterns),
            Cap::FULL,
        ] {
            check_steps(&case.puzzle, cap);
        }
    }
}

/// Sets of techniques that are no ladder position: the answers still agree.
#[test]
fn odd_caps_agree_too() {
    let odd = [
        Cap::NONE,
        Cap::only(Technique::FullCell),
        Cap::only(Technique::TwoExits).with(Technique::Count),
        Cap::through(Technique::Count).with(Technique::BlockPatterns),
        Cap::through(Technique::Count).with(Technique::ColourCount),
        Cap::through(Technique::TwoExits).with(Technique::WhatIfDeep),
        Cap::only(Technique::ColourCount),
        Cap::FULL,
    ];
    for case in cases(37, 6, 60) {
        for cap in odd {
            let result = trace(&case.puzzle, cap);
            assert_eq!(solvable(&case.puzzle, cap), result.solved, "{cap:?}");
            assert_ne!(result.outcome, Outcome::Contradiction, "{cap:?}");
            assert_eq!(closure(&case.puzzle, cap), Some(result.marks), "{cap:?}");
        }
    }
}
