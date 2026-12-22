//! Hints: from any board without a mistake they lead to the solution, and a board
//! with mistakes gets those.

use zebra_loop_core::{Board, Mark, Puzzle, Rng64, SideId, Solution};
use zebra_loop_sampler::sample_solution;
use zebra_loop_solver::logic::{Hint, HintError, hint, next_step};

use crate::common::{Clue, mark_in, wall_clues};
use crate::picture::draw;
use crate::support::{
    agrees, all_cases, bare, dressed, reveal, reveal_stretch, take, unknown_sides,
};

/// The puzzle without counts and with a wall on every side that the loop does not
/// cross and that `keep` lets through.
fn walled(lp: &Solution, keep: impl Fn(SideId) -> bool) -> Puzzle {
    let mut clues = wall_clues(lp);
    clues.retain(|clue| matches!(clue, Clue::Wall(side) if keep(*side)));
    dressed(lp, &clues)
}

#[test]
fn hints_lead_to_the_solution() {
    let mut rng = Rng64::new(21);
    let (mut steps, mut reveals) = (0, 0);
    for case in all_cases() {
        let (puzzle, solution) = (&case.puzzle, &case.solution);
        for share in [0, 1, 3, 5] {
            let mut board = Board::new(puzzle);
            reveal(&mut board, solution, &mut rng, share, 6);
            if share > 0 {
                reveal_stretch(&mut board, solution, &mut rng);
            }
            loop {
                assert!(agrees(&board, solution));
                let context = || format!("\n{}", draw(puzzle, &board));
                match hint(puzzle, solution, &board).unwrap() {
                    Hint::Solved => {
                        assert!(board.is_solved_by(solution), "{}", context());
                        break;
                    }
                    Hint::Step(step) => {
                        assert_eq!(next_step(puzzle, &board), Ok(Some(step.clone())));
                        take(&mut board, &step);
                        steps += 1;
                    }
                    Hint::Reveal { side, mark } => {
                        assert_eq!(next_step(puzzle, &board), Ok(None));
                        // The lowest side on which a line is missing.
                        let missing = unknown_sides(&board);
                        let first = missing.into_iter().find(|&side| solution.has_line(side));
                        assert_eq!((Some(side), mark), (first, Mark::Line), "{}", context());
                        board.set(side, mark).unwrap();
                        reveals += 1;
                    }
                    Hint::Mistakes { .. } => panic!("no mark is wrong: {}", context()),
                }
            }
        }
    }
    assert!(steps > 10_000 && reveals > 100, "{steps} {reveals}");
}

#[test]
fn a_board_with_wrong_marks_gets_exactly_those() {
    let mut rng = Rng64::new(22);
    let mut kinds = [0; 2];
    for case in all_cases() {
        let (puzzle, solution) = (&case.puzzle, &case.solution);
        let mut board = Board::new(puzzle);
        let share = rng.below(6);
        reveal(&mut board, solution, &mut rng, share, 5);
        let mut sides: Vec<SideId> = (0..board.grid().n_sides())
            .filter(|&side| !board.is_given(side))
            .collect();
        rng.shuffle(&mut sides);
        sides.truncate(1 + rng.index(4));
        sides.sort();
        for &side in &sides {
            let wrong = match mark_in(solution, side) {
                Mark::Line => Mark::Cross,
                _ => Mark::Line,
            };
            kinds[usize::from(wrong == Mark::Line)] += 1;
            board.set(side, wrong).unwrap();
        }
        let mistakes = hint(puzzle, solution, &board);
        assert_eq!(
            mistakes,
            Ok(Hint::Mistakes { sides }),
            "\n{}",
            draw(puzzle, &board)
        );
    }
    assert!(kinds.iter().all(|&count| count > 50), "{kinds:?}");
}

#[test]
fn a_solved_board_needs_no_crosses() {
    for case in all_cases() {
        let mut board = Board::new(&case.puzzle);
        for side in case.solution.lines() {
            let before = hint(&case.puzzle, &case.solution, &board).unwrap();
            assert!(matches!(before, Hint::Step(_) | Hint::Reveal { .. }));
            board.set(side, Mark::Line).unwrap();
        }
        let solved = hint(&case.puzzle, &case.solution, &board);
        assert_eq!(solved, Ok(Hint::Solved));
        // With a line too many it is not solved, and with every cross it is.
        if let Some(&side) = unknown_sides(&board).first() {
            board.set(side, Mark::Line).unwrap();
            let mistakes = hint(&case.puzzle, &case.solution, &board);
            assert_eq!(mistakes, Ok(Hint::Mistakes { sides: vec![side] }));
            board.set(side, Mark::Unknown).unwrap();
        }
        reveal(&mut board, &case.solution, &mut Rng64::new(1), 1, 1);
        let solved = hint(&case.puzzle, &case.solution, &board);
        assert_eq!(solved, Ok(Hint::Solved));
    }
}

#[test]
fn where_no_technique_has_a_step_a_line_is_revealed() {
    // Nothing but the corners is decided on a board without clues.
    let lp = sample_solution(6, 0, &mut Rng64::new(5)).unwrap();
    let puzzle = bare(&lp);
    let mut board = Board::new(&puzzle);
    while let Hint::Step(step) = hint(&puzzle, &lp, &board).unwrap() {
        take(&mut board, &step);
    }
    assert_eq!(board.marks().lines.len(), 8);
    let missing = lp.lines().find(|&side| board.get(side) != Mark::Line);
    let reveal = Hint::Reveal {
        side: missing.unwrap(),
        mark: Mark::Line,
    };
    assert_eq!(hint(&puzzle, &lp, &board), Ok(reveal));
}

#[test]
fn what_does_not_belong_together_is_an_error() {
    let mut rng = Rng64::new(23);
    let solutions: Vec<Solution> = (0..20)
        .map(|index| sample_solution(6, [0, 2][index % 2], &mut rng).unwrap())
        .collect();
    let small = sample_solution(4, 0, &mut rng).unwrap();
    for (index, lp) in solutions.iter().enumerate() {
        let puzzle = walled(lp, |_| true);
        let board = Board::new(&puzzle);
        assert!(hint(&puzzle, lp, &board).is_ok());
        for (at, other) in solutions.iter().chain([&small]).enumerate() {
            if other != lp {
                let wrong = hint(&puzzle, other, &board);
                assert_eq!(wrong, Err(HintError::NotTheSolution), "{index} {at}");
            }
        }
        // Of another size, with a wall less, with a wall more.
        let bigger = Board::new(&bare(&small));
        let first = puzzle.walls().next().unwrap();
        let fewer = walled(lp, |side| side != first);
        for (puzzle, board) in [
            (&puzzle, &bigger),
            (&puzzle, &Board::new(&fewer)),
            (&fewer, &board),
        ] {
            assert_eq!(hint(puzzle, lp, board), Err(HintError::NotTheBoard));
        }
        // A smaller board whose sides are open as far as they go, and a larger one.
        let none = bare(lp);
        let (blank, tiny) = (Board::new(&none), Board::new(&bare(&small)));
        assert!(hint(&none, lp, &blank).is_ok());
        assert_eq!(hint(&none, lp, &tiny), Err(HintError::NotTheBoard));
        let wrong = hint(&bare(&small), &small, &blank);
        assert_eq!(wrong, Err(HintError::NotTheBoard));
        // Counts leave no trace on a board.
        assert!(hint(&fewer, lp, &Board::new(&fewer)).is_ok());
    }
    assert_eq!(
        HintError::NotTheSolution.to_string(),
        "the solution does not solve the puzzle"
    );
    assert_eq!(
        HintError::NotTheBoard.to_string(),
        "the board belongs to another puzzle"
    );
}
