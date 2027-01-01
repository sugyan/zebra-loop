//! What the feature `analysis-hooks` adds: the rounds of a puzzle's hardest
//! techniques.

use zebra_loop_core::{Board, Difficulty, Grid, Mark, Puzzle};
use zebra_loop_solver::logic::bottleneck::{
    BottleneckProfile, BottleneckRound, Sweep, compute_bottlenecks,
};
use zebra_loop_solver::logic::{Step, Technique, all_steps, trace};

use crate::support::{all_cases, techniques, unknown_sides};

const SWEEPS: [Sweep; 2] = [Sweep::AtOnce, Sweep::Exhaustive];

/// Sets those marks of `step` that are not there yet, and says whether there were
/// any.
fn add(board: &mut Board, step: &Step) -> bool {
    let mut progress = false;
    for &(side, mark) in &step.marks {
        if board.get(side) == Mark::Unknown {
            board.set(side, mark).unwrap();
            progress = true;
        }
        assert_eq!(board.get(side), mark);
    }
    progress
}

/// The rounds of a puzzle from their definition, one step after the other.
fn naive_rounds(puzzle: &Puzzle, top: Difficulty, sweep: Sweep) -> Vec<BottleneckRound> {
    let steps = |board: &Board, technique| all_steps(puzzle, board, technique).unwrap();
    let close = |board: &mut Board| {
        let below = || techniques().filter(|technique| technique.difficulty() < top);
        while let Some(step) = below().find_map(|t| steps(board, t).into_iter().next()) {
            add(board, &step);
        }
    };
    let mut board = Board::new(puzzle);
    close(&mut board);
    let mut rounds = Vec::new();
    while !unknown_sides(&board).is_empty() {
        let mut keys: Vec<Step> = Vec::new();
        for technique in techniques().filter(|technique| technique.difficulty() == top) {
            let mut reached = board.clone();
            match sweep {
                Sweep::AtOnce => {
                    let found = steps(&board, technique).into_iter();
                    keys.extend(found.filter(|step| add(&mut reached, step)));
                }
                Sweep::Exhaustive => {
                    while let Some(step) = steps(&reached, technique).into_iter().next() {
                        add(&mut reached, &step);
                        keys.push(step);
                    }
                }
            }
        }
        for step in &keys {
            add(&mut board, step);
        }
        let open = unknown_sides(&board).len();
        close(&mut board);
        rounds.push(BottleneckRound {
            width: keys.len(),
            cascade: open - unknown_sides(&board).len(),
        });
    }
    rounds
}

#[test]
fn the_rounds_are_those_of_the_definition() {
    let mut differ = 0;
    for case in all_cases() {
        let puzzle = &case.puzzle;
        let Some(top) = trace(puzzle).difficulty else {
            for sweep in SWEEPS {
                assert_eq!(compute_bottlenecks(puzzle, sweep), None);
            }
            continue;
        };
        let [at_once, exhaustive] = SWEEPS.map(|sweep| {
            let profile = compute_bottlenecks(puzzle, sweep).unwrap();
            assert_eq!(profile.top, top);
            assert_eq!(
                profile.rounds,
                naive_rounds(puzzle, top, sweep),
                "{sweep:?}\n{puzzle}"
            );
            profile
        });
        differ += usize::from(at_once.bottlenecks() != exhaustive.bottlenecks());
        // Going on until nothing is left reaches more, so there are fewer rounds.
        // And a trace has a top step for every round at least.
        let whole = trace(puzzle);
        let top_steps = whole.steps.iter();
        let top_steps = top_steps.filter(|step| step.technique.difficulty() == top);
        assert!(exhaustive.bottlenecks() <= at_once.bottlenecks());
        assert!(at_once.bottlenecks() <= top_steps.count());
    }
    assert!(differ > 5, "{differ}");
}

/// A hard puzzle whose trace has four hard steps, all of which are there at once.
/// The generator's `bottlenecks` counts the steps; its tests have the same puzzle.
#[test]
fn steps_that_are_there_at_once_are_one_round() {
    let compact = "z1.7.AAAAAAgAAA.AAAAAAAAAAAEAAA.GMYwEIMAxgA";
    let puzzle = Puzzle::from_compact(compact).unwrap();
    let trace = trace(&puzzle);
    assert_eq!(trace.difficulty, Some(Difficulty::Hard));
    let hard = |step: &&Step| step.technique.difficulty() == Difficulty::Hard;
    assert_eq!(trace.steps.iter().filter(hard).count(), 4);
    let profile = compute_bottlenecks(&puzzle, Sweep::AtOnce).unwrap();
    assert_eq!((profile.bottlenecks(), profile.total_top_steps()), (1, 4));
}

#[test]
fn the_numbers_of_a_profile_come_from_its_rounds() {
    let round = |width, cascade| BottleneckRound { width, cascade };
    let profile = BottleneckProfile {
        top: Difficulty::Hard,
        rounds: vec![round(3, 0), round(1, 7), round(2, 1)],
    };
    assert_eq!(profile.bottlenecks(), 3);
    assert_eq!(profile.releases(), 2);
    assert_eq!(profile.buildup_rounds(), 1);
    assert_eq!(profile.total_top_steps(), 6);
}

// ----- puzzles of two halves -----

/// A side of a block: the row and column of its upper or left cell, and whether it
/// is the side to the right of that cell (or else the one below it).
type Side = (usize, usize, bool);

/// A block of 6 rows and 4 columns: its walls, and the counts of its three vertical
/// grid lines.
struct Block {
    walls: &'static [Side],
    counts: [Option<u8>; 3],
}

/// Every wall there can be, so that the block is easy.
const EASY: Block = Block {
    walls: &[
        (0, 1, false),
        (0, 2, false),
        (1, 0, false),
        (1, 1, false),
        (1, 2, true),
        (2, 1, false),
        (2, 2, true),
        (2, 2, false),
        (3, 0, true),
        (3, 2, false),
        (3, 3, false),
        (4, 0, true),
        (4, 1, false),
        (4, 2, false),
    ],
    counts: [None; 3],
};

/// Medium, with one round.
const MEDIUM_WALLS: Block = Block {
    walls: &[(3, 1, true), (3, 2, false)],
    counts: [None, None, None],
};

/// Medium, with one round.
const MEDIUM_COUNTED: Block = Block {
    walls: &[(2, 1, false), (3, 0, true)],
    counts: [None, None, Some(4)],
};

/// Expert, with one round.
const EXPERT_WALLS: Block = Block {
    walls: &[(3, 1, true), (5, 1, true)],
    counts: [None, None, None],
};

/// Expert, with one round.
const EXPERT_COUNTED: Block = Block {
    walls: &[(1, 2, true), (3, 1, false)],
    counts: [None, None, Some(6)],
};

/// Expert, with two rounds.
const EXPERT_TWO: Block = Block {
    walls: &[(2, 1, false), (4, 0, true), (4, 2, true)],
    counts: [None, Some(4), Some(6)],
};

/// Master, with one round.
const MASTER_LEFT: Block = Block {
    walls: &[(1, 0, true), (4, 1, true)],
    counts: [None, None, Some(6)],
};

/// Master, with one round.
const MASTER_MIDDLE: Block = Block {
    walls: &[(2, 1, false), (3, 1, true)],
    counts: [None, None, Some(6)],
};

/// Master, with two rounds.
const MASTER_TWO: Block = Block {
    walls: &[(4, 1, true)],
    counts: [Some(6), None, Some(6)],
};

/// Two blocks side by side on a 9×9 board, the right one mirrored. Between them
/// there are black cells, so the loop goes from one to the other by the two rows
/// above them only:
///
/// ```text
///   +---+---+---+---+---+---+---+---+---+
///   | .   .   .   .   .   .   .   .   . |
///   +   +---+---+---+---+---+---+---+   +
///   | .   . | .   .   .   .   . | .   . |
///   +---+   +   +---+---+---+   +   +---+
///   | .   . | .   . | # | .   . | .   . |
/// ```
///
/// The way through these two rows is easy. With it the loop is known where it
/// enters and leaves each block, and a grid line with a count crosses one block only.
/// What two halves still have in common is the row between two grid lines, which
/// `row-count` looks at, a large area, and the way back through the other block, which
/// can close a loop. The blocks above need none of these for their own steps, so none
/// of them has to wait for the other half. The two with two rounds, [`EXPERT_TWO`] and
/// [`MASTER_TWO`], have other steps in their second round if the other half is not done
/// by then, so neither stands beside itself.
fn side_by_side(left: &Block, right: &Block) -> Puzzle {
    const N: usize = 9;
    let grid = Grid::new(N);
    let cells = (2..N).flat_map(|r| (0..N).map(move |c| (r, c)));
    let black: Vec<usize> = cells
        .filter(|&(r, c)| r == N - 1 || c == 4)
        .map(|(r, c)| grid.cell(r, c))
        .collect();
    let mut walls: Vec<usize> = (1..N - 1).map(|c| grid.h_side(0, c)).collect();
    walls.extend([0, 3, 5, 8].map(|c| grid.h_side(1, c)));
    let mut counts = [None; N - 1];
    for (block, mirrored) in [(left, false), (right, true)] {
        let column = |c: usize| if mirrored { N - 1 - c } else { c };
        let mut wall = |a: (usize, usize), b: (usize, usize)| {
            let cell = |(r, c)| grid.cell(r, column(c));
            walls.push(grid.side_between(cell(a), cell(b)).unwrap());
        };
        wall((1, 1), (1, 2));
        wall((2, 1), (2, 2));
        for &(r, c, vertical) in block.walls {
            let next = if vertical { (r + 2, c + 1) } else { (r + 3, c) };
            wall((r + 2, c), next);
        }
        for (index, &count) in block.counts.iter().enumerate() {
            let at = if mirrored { N - 2 - index } else { index };
            counts[at] = count;
        }
    }
    walls.sort_unstable();
    Puzzle::from_ids(N, &black, &walls, &counts, &[None; N - 1]).unwrap()
}

/// The rounds of two halves go on side by side: there are as many as in the half
/// with more of them, while the steps of the trace come one after the other.
#[test]
fn two_halves_share_their_rounds() {
    let medium = vec![(&MEDIUM_WALLS, 1), (&MEDIUM_COUNTED, 1)];
    let expert = vec![(&EXPERT_WALLS, 1), (&EXPERT_COUNTED, 1), (&EXPERT_TWO, 2)];
    let master = vec![(&MASTER_LEFT, 1), (&MASTER_MIDDLE, 1), (&MASTER_TWO, 2)];
    for (top, blocks) in [
        (Difficulty::Medium, medium),
        (Difficulty::Expert, expert),
        (Difficulty::Master, master),
    ] {
        let read = |puzzle: &Puzzle| {
            let profile = compute_bottlenecks(puzzle, Sweep::AtOnce).unwrap();
            assert_eq!(profile.top, top, "\n{puzzle}");
            let trace = trace(puzzle);
            assert_eq!(trace.steps_of(Technique::RowCount), 0);
            let steps = trace.steps.into_iter();
            let is_top = |step: &Step| step.technique.difficulty() == top;
            (profile.rounds, steps.filter(is_top).count())
        };
        for &(left, left_rounds) in &blocks {
            let (alone, alone_steps) = read(&side_by_side(left, &EASY));
            assert_eq!(alone.len(), left_rounds);
            for &(right, right_rounds) in &blocks {
                if left_rounds + right_rounds > 3 {
                    continue;
                }
                let (other, other_steps) = read(&side_by_side(&EASY, right));
                assert_eq!(other.len(), right_rounds);
                let (both, steps) = read(&side_by_side(left, right));
                assert_eq!(both.len(), left_rounds.max(right_rounds));
                assert_eq!(steps, alone_steps + other_steps);
                for (at, round) in both.iter().enumerate() {
                    let parts = || [&alone, &other].into_iter().filter_map(|half| half.get(at));
                    let width = parts().map(|part| part.width).sum();
                    let cascade = parts().map(|part| part.cascade).sum();
                    assert_eq!(*round, BottleneckRound { width, cascade });
                }
            }
        }
    }
}

/// The first round of this block has nothing for the easier techniques, and the
/// second rests on its marks alone.
#[test]
fn an_exhaustive_round_takes_in_what_follows_from_its_own_steps() {
    let puzzle = side_by_side(&MASTER_TWO, &EASY);
    let [at_once, exhaustive] = SWEEPS.map(|sweep| compute_bottlenecks(&puzzle, sweep).unwrap());
    assert_eq!((at_once.bottlenecks(), at_once.buildup_rounds()), (2, 1));
    assert_eq!(exhaustive.bottlenecks(), 1);
    assert!(exhaustive.rounds[0].width > at_once.rounds[0].width);
}

/// An easy puzzle has nothing below its techniques: a round is a round of them.
#[test]
fn the_rounds_of_an_easy_puzzle_have_no_cascade() {
    // The loop is the rim of the board, and every cell of it has two ways only.
    let puzzle = Puzzle::from_ids(3, &[4], &[], &[None; 2], &[None; 2]).unwrap();
    let first = all_steps(&puzzle, &Board::new(&puzzle), Technique::TwoOpenSides).unwrap();
    assert_eq!(first.len(), 8);
    // The last of the eight cells finds both sides marked by its neighbours.
    let profile = compute_bottlenecks(&puzzle, Sweep::AtOnce).unwrap();
    assert_eq!(profile.top, Difficulty::Easy);
    let round = BottleneckRound {
        width: 7,
        cascade: 0,
    };
    assert_eq!(profile.rounds, [round]);
}
