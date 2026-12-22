//! Every technique alone. What it derives has to hold in every loop that solves
//! the puzzle and agrees with the marks, and the whole list of its steps has to
//! be that of the second implementation in `naive`.

use zebra_loop_core::{Board, Mark, Puzzle, Rng64, SideId, Solution};
use zebra_loop_sampler::sample_solution;
use zebra_loop_solver::logic::{LADDER, Technique, all_steps};

use crate::common::{
    Clue, arbitrary_clue, arbitrary_puzzles, clues_of, count_clues, mark_in, random_clues,
    solutions_of, wall_clues, with_clues,
};
use crate::naive;
use crate::picture::draw;
use crate::support::{
    agrees, board_with_loops, dressed, reveal, reveal_stretch, techniques, unknown_sides,
};

/// What the checks have seen, per technique.
#[derive(Debug, Default)]
struct Seen {
    steps: [usize; LADDER.len()],
    contradictions: [usize; LADDER.len()],
    /// Bands with a count on every grid line around them and an open side on one.
    counted_bands: usize,
    boards: usize,
}

impl Seen {
    /// Every technique had many steps, or the sample says little.
    fn assert_steps(&self, least: usize) {
        for technique in techniques() {
            let steps = self.steps[technique.position()];
            assert!(steps >= least, "{technique}: {steps} steps");
        }
        assert!(self.counted_bands >= least, "{self:?}");
    }
}

/// Applies every technique to one board. `solutions` are the solutions of the
/// puzzle that agree with the marks, or some of them.
fn check(puzzle: &Puzzle, board: &Board, solutions: &[&Solution], seen: &mut Seen) {
    for technique in techniques() {
        let found = all_steps(puzzle, board, technique);
        // The second implementation of these two takes its time, so larger boards take
        // turns.
        let turn = match technique {
            Technique::WhatIf => Some(0),
            Technique::DeepWhatIf => Some(3),
            _ => None,
        };
        let skipped = puzzle.n() > 5 && turn.is_some_and(|turn| seen.boards % 6 != turn);
        let naive = (!skipped).then(|| naive::steps(puzzle, board, technique));
        let context = || format!("{technique} on\n{}", draw(puzzle, board));
        match found {
            Err(_) => {
                assert!(solutions.is_empty(), "a solution agrees: {}", context());
                assert!(!matches!(naive, Some(Ok(_))), "{naive:?}: {}", context());
                seen.contradictions[technique.position()] += 1;
            }
            Ok(steps) => {
                if let Some(naive) = naive {
                    assert_eq!(naive.as_ref(), Ok(&steps), "{}", context());
                }
                for step in &steps {
                    assert!(!step.marks.is_empty(), "{step:?}: {}", context());
                    for &(side, mark) in &step.marks {
                        assert_eq!(board.get(side), Mark::Unknown, "{}", context());
                        for lp in solutions {
                            assert_eq!(
                                lp.has_line(side),
                                mark == Mark::Line,
                                "{step:?} fails in\n{}\n{}",
                                lp.over(puzzle),
                                context()
                            );
                        }
                    }
                }
                seen.steps[technique.position()] += steps.len();
            }
        }
    }
    check_counted_bands(puzzle, board, seen);
    seen.boards += 1;
}

/// `area-colours` leaves out the bands of rows and columns with a count on every
/// grid line around them. Where `line-colours` has no step they have nothing to
/// say, neither a mark nor a contradiction. Only a count of 0 is a contradiction
/// there and not for `line-colours`: it cuts the board in two, to which
/// `two-ways-in` objects.
fn check_counted_bands(puzzle: &Puzzle, board: &Board, seen: &mut Seen) {
    let grid = puzzle.grid();
    let open = (0..grid.n_cells()).filter(|&cell| puzzle.is_open(cell));
    let balanced = 2 * open.filter(|&cell| grid.is_dark(cell)).count() == puzzle.n_open();
    if balanced
        && all_steps(puzzle, board, Technique::TwoWaysIn).is_ok()
        && all_steps(puzzle, board, Technique::LineColours) == Ok(Vec::new())
    {
        let context = || format!("\n{}", draw(puzzle, board));
        let (marks, open) = naive::counted_bands(puzzle, board)
            .unwrap_or_else(|_| panic!("a contradiction: {}", context()));
        assert_eq!(marks, [], "{}", context());
        seen.counted_bands += open;
    }
}

/// Puzzles on boards of size `n`, all of whose loops are listed. The clues are
/// read off one loop, so that there is a solution; the marks are those of any
/// solution, and on some boards one of them is wrong.
fn small_boards(seed: u64, n: usize, boards: usize, puzzles: usize) -> Seen {
    let mut rng = Rng64::new(seed);
    let mut seen = Seen::default();
    for index in 0..boards {
        let loops = board_with_loops(n, [0, 2, 4][index % 3], &mut rng);
        for _ in 0..puzzles {
            let source = &loops[rng.index(loops.len())];
            let count = rng.index(3 * n);
            let puzzle = dressed(source, &random_clues(source, &mut rng, count));
            let solutions = solutions_of(&puzzle, &loops);
            let mut board = Board::new(&puzzle);
            let solution = &solutions[rng.index(solutions.len())];
            loop {
                let agreeing: Vec<&Solution> =
                    solutions.iter().filter(|lp| agrees(&board, lp)).collect();
                check(&puzzle, &board, &agreeing, &mut seen);
                if unknown_sides(&board).is_empty() {
                    break;
                }
                reveal(&mut board, solution, &mut rng, 1, 6);
                reveal_stretch(&mut board, solution, &mut rng);
            }
            // A part of the solution and a wrong mark: any, or a line that closes
            // a loop early.
            let mut board = Board::new(&puzzle);
            let share = rng.below(3);
            reveal(&mut board, solution, &mut rng, share, 4);
            reveal_stretch(&mut board, solution, &mut rng);
            let early = all_steps(&puzzle, &board, Technique::NoEarlyLoop).unwrap();
            let sides: Vec<SideId> = (0..board.grid().n_sides())
                .filter(|&side| !board.is_given(side))
                .collect();
            let side = match early.first() {
                Some(step) if rng.chance(1, 2) => step.marks[0].0,
                _ => sides[rng.index(sides.len())],
            };
            let wrong = match mark_in(solution, side) {
                Mark::Line => Mark::Cross,
                _ => Mark::Line,
            };
            board.set(side, wrong).unwrap();
            let agreeing: Vec<&Solution> =
                solutions.iter().filter(|lp| agrees(&board, lp)).collect();
            check(&puzzle, &board, &agreeing, &mut seen);
        }
    }
    seen
}

#[test]
fn techniques_are_sound_on_4x4_boards() {
    let seen = small_boards(4, 4, 60, 12);
    seen.assert_steps(50);
    // The wrong marks made every technique object.
    for technique in techniques() {
        let count = seen.contradictions[technique.position()];
        assert!(count > 0, "{technique}: {seen:?}");
    }
}

#[test]
fn techniques_are_sound_on_6x6_boards() {
    small_boards(6, 6, 24, 12).assert_steps(100);
}

/// Boards of size 2 to 5 with black cells anywhere, and clues that need not fit.
/// Many of the puzzles have no solution.
#[test]
fn techniques_are_sound_on_puzzles_nobody_would_set() {
    let mut rng = Rng64::new(25);
    let mut seen = Seen::default();
    let mut unsolvable = 0;
    for (puzzle, solutions) in arbitrary_puzzles(&mut rng, 120, 6) {
        let mut board = Board::new(&puzzle);
        let all: Vec<&Solution> = solutions.iter().collect();
        unsolvable += usize::from(all.is_empty());
        check(&puzzle, &board, &all, &mut seen);
        if let Some(lp) = solutions.first() {
            reveal(&mut board, lp, &mut rng, 1, 3);
            let agreeing: Vec<&Solution> =
                solutions.iter().filter(|lp| agrees(&board, lp)).collect();
            check(&puzzle, &board, &agreeing, &mut seen);
        } else {
            // Marks of no loop at all.
            for side in unknown_sides(&board) {
                match rng.below(6) {
                    0 => board.set(side, Mark::Line).unwrap(),
                    1 => board.set(side, Mark::Cross).unwrap(),
                    _ => {}
                }
            }
            check(&puzzle, &board, &[], &mut seen);
        }
    }
    assert!(unsolvable > 100, "{unsolvable}");
}

/// Walks from the givens to the solution, a few random sides at a time.
fn walks(seed: u64, n: usize, boards: usize) -> Seen {
    let mut rng = Rng64::new(seed);
    let mut seen = Seen::default();
    for index in 0..boards {
        let lp = sample_solution(n, [0, 2, 4][index % 3], &mut rng).expect("such boards exist");
        // A share of the walls, and of the counts.
        let mut clues: Vec<Clue> = Vec::new();
        for mut kind in [wall_clues(&lp), count_clues(&lp)] {
            let share = rng.below(5);
            kind.retain(|_| rng.chance(share, 4));
            clues.extend(kind);
        }
        let puzzle = dressed(&lp, &clues);
        let mut board = Board::new(&puzzle);
        loop {
            check(&puzzle, &board, &[&lp], &mut seen);
            if unknown_sides(&board).is_empty() {
                break;
            }
            reveal(&mut board, &lp, &mut rng, 1, 8);
            reveal_stretch(&mut board, &lp, &mut rng);
        }
        // A clue that need not hold.
        let mut clues = clues_of(&puzzle);
        clues.push(arbitrary_clue(puzzle.grid(), &mut rng));
        let changed = with_clues(&puzzle, &clues);
        let fits: Vec<&Solution> = [&lp]
            .into_iter()
            .filter(|lp| lp.satisfies(&changed))
            .collect();
        let mut board = Board::new(&changed);
        if !fits.is_empty() {
            reveal(&mut board, &lp, &mut rng, 1, 3);
        }
        check(&changed, &board, &fits, &mut seen);
    }
    seen
}

#[test]
fn techniques_follow_the_known_loop_on_8x8_boards() {
    walks(8, 8, 60).assert_steps(20);
}

#[test]
fn techniques_follow_the_known_loop_on_10x10_boards() {
    walks(10, 10, 24).assert_steps(8);
}

// Larger samples of the same checks, a few minutes each.

#[test]
#[ignore = "a larger sample; run with --release -- --ignored"]
fn techniques_are_sound_on_many_4x4_boards() {
    small_boards(400, 4, 1500, 12).assert_steps(1000);
}

#[test]
#[ignore = "a larger sample; run with --release -- --ignored"]
fn techniques_are_sound_on_many_6x6_boards() {
    small_boards(600, 6, 600, 12).assert_steps(1000);
}

#[test]
#[ignore = "a larger sample; run with --release -- --ignored"]
fn techniques_follow_the_known_loop_on_many_boards() {
    walks(800, 8, 400).assert_steps(100);
    walks(1000, 10, 100).assert_steps(30);
    walks(1200, 12, 20).assert_steps(5);
}
