//! Traces, `solvable`, `rating` and `next_step` give the same answers, and none
//! of them depends on the order of the steps.

use zebra_loop_core::{Board, Difficulty, Mark, Puzzle, Rng64};
use zebra_loop_solver::engine::{self, Rules, State, propagate_rounds};
use zebra_loop_solver::exact::unique_solution;
use zebra_loop_solver::logic::{
    Contradiction, LADDER, MAX_DEEP_ROUNDS, MAX_ROUNDS, Outcome, Reason, Step, Technique, Trace,
    all_steps, next_step, rating, solvable, trace, trace_from,
};

use crate::common::{arbitrary_puzzles, clues_of, count_clues, wall_clues, with_clues};
use crate::picture::draw;
use crate::support::{
    agrees, all_cases, cases, reveal, reveal_stretch, take, techniques, unknown_sides,
};

/// What holds for the trace of any puzzle: how it ended, its difficulty and its
/// counts follow from its steps, and `solvable` and `rating` say the same.
fn check_answers(puzzle: &Puzzle, trace: &Trace) {
    assert_eq!(trace.solved, trace.outcome == Outcome::Solved);
    assert_eq!(rating(puzzle), trace.difficulty, "\n{puzzle}");
    for cap in Difficulty::ALL {
        let within = trace.difficulty.is_some_and(|difficulty| difficulty <= cap);
        assert_eq!(solvable(puzzle, cap), within, "{cap}\n{puzzle}");
    }
    let hardest = trace
        .steps
        .iter()
        .map(|step| step.technique.difficulty())
        .max();
    assert_eq!(trace.difficulty, hardest.filter(|_| trace.solved));
    // Up to expert nothing is supposed, and a master puzzle takes a what-if.
    if trace.solved {
        let is_what_if = |step: &Step| matches!(step.reason, Reason::WhatIf { .. });
        let supposes = trace.steps.iter().any(is_what_if);
        assert_eq!(
            supposes,
            !solvable(puzzle, Difficulty::Expert),
            "\n{puzzle}"
        );
        assert_eq!(
            supposes,
            rating(puzzle) == Some(Difficulty::Master),
            "\n{puzzle}"
        );
    }
    assert_eq!(trace.counts.len(), LADDER.len());
    for (count, rung) in trace.counts.iter().zip(&LADDER) {
        assert_eq!(count.technique, rung.technique);
        let steps = trace
            .steps
            .iter()
            .filter(|step| step.technique == rung.technique);
        assert_eq!(count.steps, steps.count());
        assert_eq!(trace.steps_of(rung.technique), count.steps);
    }
}

/// One short what-if makes a master puzzle, and nothing else in it is as hard.
#[test]
fn a_single_short_what_if_makes_a_master_puzzle() {
    let puzzle = Puzzle::from_compact("z1.5.AgAAAA.AAAAAAA.AIQhgGM").unwrap();
    let trace = trace(&puzzle);
    let steps = |technique| trace.steps_of(technique);
    assert_eq!(steps(Technique::WhatIf), 1);
    assert_eq!(
        steps(Technique::AreaColours) + steps(Technique::DeepWhatIf),
        0
    );
    assert_eq!(rating(&puzzle), Some(Difficulty::Master));
    assert!(!solvable(&puzzle, Difficulty::Expert));
}

#[test]
fn traces_ratings_and_solvable_agree() {
    let mut seen = [0; Difficulty::ALL.len() + 1];
    for case in all_cases() {
        let puzzle = &case.puzzle;
        let trace = trace(puzzle);
        check_answers(puzzle, &trace);
        // The puzzle has a solution, and no step leads away from it.
        assert_ne!(trace.outcome, Outcome::Contradiction, "\n{puzzle}");
        let end = Board::from_marks(puzzle, &trace.marks).unwrap();
        assert!(agrees(&end, &case.solution), "\n{puzzle}");
        if trace.solved {
            assert!(end.is_solved_by(&case.solution));
            assert_eq!(unique_solution(puzzle).as_ref(), Ok(&case.solution));
        } else {
            assert!(!unknown_sides(&end).is_empty());
        }
        let solved = trace.difficulty.map(|difficulty| difficulty as usize);
        seen[solved.unwrap_or(Difficulty::ALL.len())] += 1;
    }
    // Every difficulty, and puzzles that are too hard.
    assert!(seen.iter().all(|&count| count >= 10), "{seen:?}");
}

#[test]
fn puzzles_without_a_solution_are_never_solved() {
    let mut rng = Rng64::new(7);
    let mut contradictions = 0;
    for (puzzle, solutions) in arbitrary_puzzles(&mut rng, 150, 6) {
        let trace = trace(&puzzle);
        check_answers(&puzzle, &trace);
        match solutions.len() {
            0 => {
                assert!(!trace.solved, "\n{puzzle}");
                contradictions += usize::from(trace.outcome == Outcome::Contradiction);
            }
            1 => assert_ne!(trace.outcome, Outcome::Contradiction, "\n{puzzle}"),
            _ => assert_eq!(trace.outcome, Outcome::Stuck, "\n{puzzle}"),
        }
    }
    // On boards as small as these the ladder finds out nearly every time.
    assert!(contradictions > 500, "{contradictions}");
}

/// Every step of a trace is what `next_step` says at that point and the first
/// step of its technique, and no technique above it on the ladder has one.
#[test]
fn a_trace_replays_step_by_step() {
    for case in all_cases() {
        let puzzle = &case.puzzle;
        let whole = trace(puzzle);
        assert_eq!(whole, trace(puzzle));
        let mut board = Board::new(puzzle);
        for (at, step) in whole.steps.iter().enumerate() {
            let context = || format!("step {at}\n{}", draw(puzzle, &board));
            let next = next_step(puzzle, &board);
            assert_eq!(next, Ok(Some(step.clone())), "{}", context());
            for technique in techniques() {
                let steps = all_steps(puzzle, &board, technique).unwrap();
                if technique == step.technique {
                    assert_eq!(steps.first(), Some(step), "{}", context());
                    break;
                }
                assert!(steps.is_empty(), "{technique}: {}", context());
            }
            if at % 16 == 0 {
                let rest = trace_from(puzzle, &board);
                assert_eq!(rest.steps, whole.steps[at..], "{}", context());
                assert_eq!((rest.outcome, &rest.marks), (whole.outcome, &whole.marks));
            }
            take(&mut board, step);
        }
        assert_eq!(next_step(puzzle, &board), Ok(None));
        assert_eq!(board.marks(), whole.marks);
    }
}

/// The marks that the techniques up to `cap` reach when a random one of their
/// steps is taken again and again.
fn reach_at_random(puzzle: &Puzzle, start: &Board, cap: Difficulty, rng: &mut Rng64) -> Board {
    let mut board = start.clone();
    let mut left: Vec<Technique> = techniques().filter(|t| t.difficulty() <= cap).collect();
    while !left.is_empty() {
        let at = rng.index(left.len());
        let steps = all_steps(puzzle, &board, left[at]).expect("there is a solution");
        if steps.is_empty() {
            left.swap_remove(at);
            continue;
        }
        take(&mut board, &steps[rng.index(steps.len())]);
        left = techniques().filter(|t| t.difficulty() <= cap).collect();
    }
    board
}

/// The marks that a trace has when it first takes a step beyond `cap`.
fn reach_in_order(puzzle: &Puzzle, start: &Board, cap: Difficulty) -> Board {
    let mut board = start.clone();
    for step in trace_from(puzzle, start).steps {
        if step.technique.difficulty() > cap {
            break;
        }
        take(&mut board, &step);
    }
    board
}

/// Whether every mark of `less` is on `more` as well.
fn is_part(less: &Board, more: &Board) -> bool {
    (0..less.grid().n_sides())
        .all(|side| less.get(side) == Mark::Unknown || less.get(side) == more.get(side))
}

#[test]
fn the_order_of_the_steps_does_not_matter() {
    let mut rng = Rng64::new(12);
    for case in all_cases() {
        let puzzle = &case.puzzle;
        let start = Board::new(puzzle);
        for cap in Difficulty::ALL {
            let random = reach_at_random(puzzle, &start, cap, &mut rng);
            let in_order = reach_in_order(puzzle, &start, cap);
            assert_eq!(
                draw(puzzle, &random),
                draw(puzzle, &in_order),
                "{cap}\n{puzzle}"
            );
        }
    }
}

#[test]
fn more_marks_and_more_clues_never_hurt() {
    let mut rng = Rng64::new(13);
    let mut richer_solved = 0;
    for case in all_cases() {
        let puzzle = &case.puzzle;
        let start = Board::new(puzzle);
        let mut marked = start.clone();
        reveal(&mut marked, &case.solution, &mut rng, 1, 5);
        // Up to three more clues.
        let mut clues = [wall_clues(&case.solution), count_clues(&case.solution)].concat();
        rng.shuffle(&mut clues);
        clues.truncate(3);
        clues.extend(clues_of(puzzle));
        let richer = with_clues(puzzle, &clues);
        for cap in Difficulty::ALL {
            let before = reach_in_order(puzzle, &start, cap);
            let with_marks = reach_in_order(puzzle, &marked, cap);
            assert!(
                is_part(&before, &with_marks),
                "{cap}\n{}",
                draw(puzzle, &marked)
            );
            let with_clues = reach_in_order(&richer, &Board::new(&richer), cap);
            assert!(is_part(&before, &with_clues), "{cap}\n{puzzle}\n{richer}");
            let solved = solvable(puzzle, cap);
            assert!(!solved || solvable(&richer, cap));
            richer_solved += usize::from(!solved && solvable(&richer, cap));
        }
    }
    assert!(richer_solved > 20, "{richer_solved}");
}

#[test]
fn a_board_with_a_wrong_mark_is_not_solved() {
    let mut rng = Rng64::new(14);
    let (mut noticed, mut asked) = (0, 0);
    for case in cases(62, 6, 100) {
        let puzzle = &case.puzzle;
        if rating(puzzle).is_none() {
            continue;
        }
        let mut board = Board::new(puzzle);
        reveal(&mut board, &case.solution, &mut rng, 1, 6);
        let open = unknown_sides(&board);
        let side = open[rng.index(open.len())];
        let wrong = if case.solution.has_line(side) {
            Mark::Cross
        } else {
            Mark::Line
        };
        board.set(side, wrong).unwrap();
        let trace = trace_from(puzzle, &board);
        assert_ne!(trace.outcome, Outcome::Solved, "\n{}", draw(puzzle, &board));
        assert_eq!(trace.difficulty, None);
        asked += 1;
        noticed += usize::from(trace.outcome == Outcome::Contradiction);
        if let Outcome::Contradiction = trace.outcome {
            let mut end = board.clone();
            trace.steps.iter().for_each(|step| take(&mut end, step));
            assert_eq!(next_step(puzzle, &end), Err(Contradiction));
        }
    }
    assert!(noticed * 10 > asked * 9, "{noticed} of {asked}");
}

#[test]
fn a_solved_board_has_no_step_and_is_easy() {
    for case in cases(63, 6, 5) {
        let mut board = Board::new(&case.puzzle);
        reveal(&mut board, &case.solution, &mut Rng64::new(1), 1, 1);
        assert_eq!(next_step(&case.puzzle, &board), Ok(None));
        let trace = trace_from(&case.puzzle, &board);
        assert!(trace.solved && trace.steps.is_empty());
        assert_eq!(trace.difficulty, Some(Difficulty::Easy));
    }
}

/// Where the easy techniques have no step, `ways-through` derives what the engine
/// rule `JUNCTION` derives. The bulk path of `solvable` rests on that.
#[test]
fn ways_through_is_what_the_junction_rule_adds_to_the_easy_techniques() {
    let mut rng = Rng64::new(15);
    let mut fired = 0;
    for case in all_cases() {
        let puzzle = &case.puzzle;
        let mut board = Board::new(puzzle);
        while !unknown_sides(&board).is_empty() {
            board = reach_in_order(puzzle, &board, Difficulty::Easy);
            let mut state = State::with_board(puzzle, &board);
            let sweep = propagate_rounds(&mut state, Rules::JUNCTION, 1);
            assert_ne!(sweep.outcome, engine::Outcome::Contradiction);
            let steps = all_steps(puzzle, &board, Technique::WaysThrough).unwrap();
            for step in &steps {
                for &(side, mark) in &step.marks {
                    fired += usize::from(board.get(side) == Mark::Unknown);
                    board.set(side, mark).unwrap();
                }
            }
            for side in 0..board.grid().n_sides() {
                let context = || format!("side {side} of\n{}", draw(puzzle, &board));
                assert_eq!(state.mark(side), board.get(side), "{}", context());
            }
            reveal_stretch(&mut board, &case.solution, &mut rng);
        }
    }
    assert!(fired > 50, "{fired}");
}

/// The bulk path of `solvable` leaves the rounds of `what-if` and `deep-what-if` to
/// the engine. From every mark on every open side they end alike, after as many
/// rounds.
#[test]
fn the_rounds_of_what_if_are_those_of_the_engine() {
    let mut rng = Rng64::new(16);
    let mut refuted = [0; MAX_DEEP_ROUNDS + 1];
    for case in all_cases() {
        let puzzle = &case.puzzle;
        for share in [0, 1, 2] {
            let mut board = Board::new(puzzle);
            reveal(&mut board, &case.solution, &mut rng, share, 6);
            // From half of these boards the easy techniques go on as far as they can.
            if rng.chance(1, 2) {
                board = reach_in_order(puzzle, &board, Difficulty::Easy);
            }
            let mut found = Vec::new();
            for (technique, allowed) in [
                (Technique::WhatIf, 0..=MAX_ROUNDS),
                (Technique::DeepWhatIf, MAX_ROUNDS + 1..=MAX_DEEP_ROUNDS),
            ] {
                for step in all_steps(puzzle, &board, technique).unwrap() {
                    let Reason::WhatIf {
                        side,
                        assumed,
                        rounds,
                        ..
                    } = step.reason
                    else {
                        panic!("{step:?}");
                    };
                    assert!(allowed.contains(&rounds.len()), "{technique}: {rounds:?}");
                    found.push((rounds.len(), side, assumed == Mark::Cross));
                }
            }
            let mut expected = Vec::new();
            for side in unknown_sides(&board) {
                for mark in [Mark::Line, Mark::Cross] {
                    let mut state = State::with_board(puzzle, &board);
                    state.set(side, mark);
                    let sweep = propagate_rounds(&mut state, Rules::BASIC, MAX_DEEP_ROUNDS as u32);
                    if sweep.outcome == engine::Outcome::Contradiction {
                        refuted[sweep.rounds as usize] += 1;
                        expected.push((sweep.rounds as usize, side, mark == Mark::Cross));
                    }
                }
            }
            expected.sort();
            assert_eq!(found, expected, "\n{}", draw(puzzle, &board));
        }
    }
    assert!(refuted.iter().all(|&count| count > 100), "{refuted:?}");
}
