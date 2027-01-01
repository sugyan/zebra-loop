//! Puzzles and boards for the tests, and small helpers on boards.

use zebra_loop_core::{Board, CellId, Difficulty, Mark, Puzzle, Rng64, SideId, Solution};
use zebra_loop_sampler::{Field, LoopTable, sample_black, sample_solution};
use zebra_loop_solver::logic::{LADDER, Step, Technique, solvable};

use crate::common::{Clue, clues_of, count_clues, mark_in, random_clues, wall_clues, with_clues};

/// Every technique.
pub fn techniques() -> impl Iterator<Item = Technique> {
    LADDER.iter().map(|rung| rung.technique)
}

/// The board of a loop without clues.
pub fn bare(lp: &Solution) -> Puzzle {
    let n = lp.n();
    let black: Vec<CellId> = (0..n * n).filter(|&cell| lp.is_black(cell)).collect();
    let none = vec![None; n - 1];
    Puzzle::from_ids(n, &black, &[], &none, &none).unwrap()
}

/// The board of a loop with these clues.
pub fn dressed(lp: &Solution, clues: &[Clue]) -> Puzzle {
    with_clues(&bare(lp), clues)
}

/// Every loop of a board of size `n` with `k` random black cells. The board has
/// one at least.
pub fn board_with_loops(n: usize, k: usize, rng: &mut Rng64) -> Vec<Solution> {
    loop {
        let black = if k == 0 {
            vec![false; n * n]
        } else {
            sample_black(n, k, rng).expect("such boards exist")
        };
        let table = LoopTable::new(&Field::with_black(n, black));
        if table.count() > 0 {
            return (0..table.count()).map(|index| table.nth(index)).collect();
        }
    }
}

/// Every wall and every line count of `lp`, taken away one after the other for
/// as long as the techniques of `cap` solve the puzzle: the walls first, then the
/// counts, each in random order.
pub fn thinned(lp: &Solution, cap: Difficulty, rng: &mut Rng64) -> Puzzle {
    let (mut walls, mut counts) = (wall_clues(lp), count_clues(lp));
    rng.shuffle(&mut walls);
    rng.shuffle(&mut counts);
    let mut clues = [walls, counts].concat();
    let mut at = 0;
    while at < clues.len() {
        let clue = clues.remove(at);
        if !solvable(&dressed(lp, &clues), cap) {
            clues.insert(at, clue);
            at += 1;
        }
    }
    dressed(lp, &clues)
}

/// A puzzle and a loop that solves it.
pub struct Case {
    pub puzzle: Puzzle,
    pub solution: Solution,
}

/// Puzzles on boards of size `n` with up to four black cells: of every eight, five
/// are thinned under one cap each, one more under the highest, one is thinned and lost
/// a few clues more, and one has a few random clues.
pub fn cases(seed: u64, n: usize, count: usize) -> Vec<Case> {
    let mut rng = Rng64::new(seed);
    (0..count)
        .map(|index| {
            let k = [0, 0, 2, 4][rng.index(4)];
            let solution = sample_solution(n, k, &mut rng).expect("such boards exist");
            let puzzle = match index % 8 {
                cap @ 0..5 => thinned(&solution, Difficulty::ALL[cap], &mut rng),
                5 => thinned(&solution, Difficulty::Master, &mut rng),
                6 => {
                    let cap = Difficulty::ALL[index / 8 % 5];
                    let mut clues = clues_of(&thinned(&solution, cap, &mut rng));
                    rng.shuffle(&mut clues);
                    clues.truncate(clues.len().saturating_sub(1 + rng.index(3)));
                    dressed(&solution, &clues)
                }
                _ => {
                    let count = rng.index(4 * n);
                    dressed(&solution, &random_clues(&solution, &mut rng, count))
                }
            };
            Case { puzzle, solution }
        })
        .collect()
}

/// Cases of three sizes, and some more that are thinned under one cap. Under expert:
/// of the puzzles that are thinned under a cap, those need it least often. And small
/// ones under master, for their short what-ifs.
pub fn all_cases() -> Vec<Case> {
    let mut all = cases(61, 6, 200);
    all.extend(cases(81, 8, 64));
    all.extend(cases(101, 10, 16));
    let mut rng = Rng64::new(121);
    let more = [
        (Difficulty::Expert, [6, 6, 8].repeat(12)),
        (Difficulty::Master, vec![6; 12]),
    ];
    for (cap, sizes) in more {
        all.extend(sizes.into_iter().map(|n| {
            let solution = sample_solution(n, 0, &mut rng).expect("such boards exist");
            let puzzle = thinned(&solution, cap, &mut rng);
            Case { puzzle, solution }
        }));
    }
    all
}

// ----- boards -----

/// The sides without a mark.
pub fn unknown_sides(board: &Board) -> Vec<SideId> {
    (0..board.grid().n_sides())
        .filter(|&side| board.get(side) == Mark::Unknown)
        .collect()
}

/// Gives each unmarked side the mark it has in `lp`, with a chance of `num` in
/// `den`.
pub fn reveal(board: &mut Board, lp: &Solution, rng: &mut Rng64, num: u64, den: u64) {
    for side in unknown_sides(board) {
        if rng.chance(num, den) {
            board.set(side, mark_in(lp, side)).unwrap();
        }
    }
}

/// Draws the lines along a random stretch of `lp`, up to ten of them. Marks that
/// are spread at random seldom make a chain of any length.
pub fn reveal_stretch(board: &mut Board, lp: &Solution, rng: &mut Rng64) {
    let cycle = lp.cycle();
    let start = rng.index(cycle.len());
    for at in start..start + 1 + rng.index(10) {
        let (a, b) = (cycle[at % cycle.len()], cycle[(at + 1) % cycle.len()]);
        let side = lp
            .grid()
            .side_between(a, b)
            .expect("the loop joins neighbours");
        board.set(side, Mark::Line).unwrap();
    }
}

/// Whether every mark of `board` holds in `lp`.
pub fn agrees(board: &Board, lp: &Solution) -> bool {
    (0..board.grid().n_sides()).all(|side| {
        let mark = board.get(side);
        mark == Mark::Unknown || mark == mark_in(lp, side)
    })
}

/// Sets the marks of a step, which must all be new.
pub fn take(board: &mut Board, step: &Step) {
    for &(side, mark) in &step.marks {
        assert_eq!(board.get(side), Mark::Unknown, "{step:?}");
        board.set(side, mark).unwrap();
    }
}
