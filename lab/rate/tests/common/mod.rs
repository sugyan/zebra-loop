//! Shared by the integration tests and the measurement example: clues derived
//! from solved boards, random puzzles, thinning, and brute-force solutions.

#![allow(dead_code)]

use lab_core::{Clue, Dir, Grid, Loop, Puzzle, Rng64, SideId};
use lab_engine::{Mark, State};
use lab_frontier::{Board, LoopTable};

/// A wall on every side between two open cells that the loop does not cross.
pub fn wall_clues(lp: &Loop) -> Vec<Clue> {
    open_sides(lp)
        .filter(|&side| !lp.lines[side])
        .map(|side| Clue::Wall { side })
        .collect()
}

/// The number of crossed sides at every point that is not on the frame.
pub fn post_clues(lp: &Loop) -> Vec<Clue> {
    let grid = lp.grid();
    (0..grid.n_points())
        .filter(|&point| !grid.is_border_point(point))
        .map(|point| Clue::Post {
            point,
            n: crossed(lp, grid.point_sides(point).into_iter().flatten()),
        })
        .collect()
}

/// A one-way mark on every side between two open cells: in the direction of
/// the clockwise loop where the loop crosses the side, in a random direction
/// where it does not.
pub fn one_way_clues(lp: &Loop, rng: &mut Rng64) -> Vec<Clue> {
    let forward = lp.forward();
    open_sides(lp)
        .map(|side| Clue::OneWay {
            side,
            forward: forward[side].unwrap_or_else(|| rng.chance(1, 2)),
        })
        .collect()
}

/// For every open cell the direction in which the clockwise loop leaves it.
pub fn arrow_clues(lp: &Loop) -> Vec<Clue> {
    let grid = lp.grid();
    let cycle = lp.cycle();
    (0..cycle.len())
        .map(|i| {
            let (cell, next) = (cycle[i], cycle[(i + 1) % cycle.len()]);
            let dir = Dir::ALL
                .into_iter()
                .find(|&d| grid.neighbor(cell, d) == Some(next))
                .expect("consecutive cells of a loop are neighbours");
            Clue::Arrow { cell, dir }
        })
        .collect()
}

/// The number of crossed sides on every full grid line.
pub fn line_count_clues(lp: &Loop) -> Vec<Clue> {
    let grid = lp.grid();
    let mut clues = Vec::new();
    for vertical in [true, false] {
        for index in 1..lp.n {
            clues.push(Clue::LineCount {
                vertical,
                index,
                n: crossed(lp, grid.line_sides(vertical, index)),
            });
        }
    }
    clues
}

/// A count over a random set of two to six sides.
pub fn count_clue(lp: &Loop, rng: &mut Rng64) -> Clue {
    let grid = lp.grid();
    let mut sides: Vec<SideId> = (0..grid.n_sides()).collect();
    rng.shuffle(&mut sides);
    sides.truncate(2 + rng.index(5));
    sides.sort_unstable();
    Clue::Count {
        n: crossed(lp, sides.iter().copied()),
        sides,
    }
}

/// Lakes along the loop: the loop is cut into stretches of `min..=max` cells
/// with gaps of zero to two cells between them, starting at a random cell.
/// Every stretch is entered once, walked through and left once.
pub fn lake_clues(lp: &Loop, rng: &mut Rng64, min: usize, max: usize) -> Vec<Clue> {
    let cycle = lp.cycle();
    let len = cycle.len();
    let start = rng.index(len);
    let mut clues = Vec::new();
    let mut at = 0;
    loop {
        let size = min + rng.index(max - min + 1);
        if at + size >= len {
            return clues;
        }
        let mut cells: Vec<_> = (at..at + size).map(|i| cycle[(start + i) % len]).collect();
        cells.sort_unstable();
        clues.push(Clue::Lake { cells });
        at += size + rng.index(3);
    }
}

/// One random clue of any kind that `lp` satisfies.
pub fn random_clue(lp: &Loop, rng: &mut Rng64) -> Clue {
    let pick = |clues: Vec<Clue>, rng: &mut Rng64| -> Option<Clue> {
        (!clues.is_empty()).then(|| clues[rng.index(clues.len())].clone())
    };
    loop {
        let clue = match rng.index(8) {
            0 | 1 => pick(wall_clues(lp), rng),
            2 => pick(post_clues(lp), rng),
            3 => pick(one_way_clues(lp, rng), rng),
            4 => pick(arrow_clues(lp), rng),
            5 => pick(line_count_clues(lp), rng),
            6 => Some(count_clue(lp, rng)),
            _ => pick(lake_clues(lp, rng, 2, 5), rng),
        };
        if let Some(clue) = clue {
            return clue;
        }
    }
}

fn open_sides(lp: &Loop) -> impl Iterator<Item = SideId> + '_ {
    let grid = lp.grid();
    (0..grid.n_sides()).filter(move |&side| {
        let (a, b) = grid.side_cells(side);
        !lp.blocked[a] && !lp.blocked[b]
    })
}

fn crossed(lp: &Loop, sides: impl IntoIterator<Item = SideId>) -> u8 {
    sides.into_iter().filter(|&side| lp.lines[side]).count() as u8
}

/// A puzzle on the board of `lp` with the given clues.
pub fn puzzle_of(lp: &Loop, clues: Vec<Clue>) -> Puzzle {
    let mut puzzle = Puzzle::new(lp.n, lp.blocked.clone());
    puzzle.clues = clues;
    puzzle
}

/// Every loop of the board of `puzzle` that satisfies its clues, by listing
/// all loops of the board.
pub fn all_solutions(puzzle: &Puzzle) -> Vec<Loop> {
    let table = LoopTable::new(&Board::with_blocked(puzzle.n, puzzle.blocked.clone()));
    (0..table.count())
        .map(|index| table.nth(index))
        .filter(|lp| lp.satisfies_all(puzzle))
        .collect()
}

/// The marks of the initial state: the givens.
pub fn givens(puzzle: &Puzzle) -> Vec<Mark> {
    let state = State::new(puzzle);
    (0..puzzle.grid().n_sides())
        .map(|side| state.mark(side))
        .collect()
}

/// The marks of a solved board.
pub fn marks_of(lp: &Loop) -> Vec<Mark> {
    lp.lines
        .iter()
        .map(|&line| if line { Mark::Line } else { Mark::Cross })
        .collect()
}

/// True if `lp` has a line on every `Line` side and none on a `Cross` side.
pub fn agrees(lp: &Loop, marks: &[Mark]) -> bool {
    marks
        .iter()
        .zip(&lp.lines)
        .all(|(&mark, &line)| match mark {
            Mark::Unknown => true,
            Mark::Line => line,
            Mark::Cross => !line,
        })
}

/// `marks` plus the mark of `lp` on each side with probability `num / den`.
pub fn reveal(marks: &[Mark], lp: &Loop, rng: &mut Rng64, num: u64, den: u64) -> Vec<Mark> {
    let solved = marks_of(lp);
    (0..marks.len())
        .map(|side| {
            if marks[side] == Mark::Unknown && rng.chance(num, den) {
                solved[side]
            } else {
                marks[side]
            }
        })
        .collect()
}

/// Removes clues in the given order of indices while `keep` holds for the
/// puzzle; returns the indices of the clues that stayed.
pub fn thin(puzzle: &mut Puzzle, order: &[usize], keep: impl Fn(&Puzzle) -> bool) {
    let mut alive = vec![true; puzzle.clues.len()];
    let all = puzzle.clues.clone();
    for &index in order {
        alive[index] = false;
        puzzle.clues = (0..all.len())
            .filter(|&i| alive[i])
            .map(|i| all[i].clone())
            .collect();
        if !keep(puzzle) {
            alive[index] = true;
        }
    }
    puzzle.clues = (0..all.len())
        .filter(|&i| alive[i])
        .map(|i| all[i].clone())
        .collect();
}

/// The clue families of the rule variants under study.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family {
    Walls,
    Posts,
    OneWays,
    LineCounts,
    Lakes,
}

impl Family {
    pub const ALL: [Family; 5] = [
        Family::Walls,
        Family::Posts,
        Family::OneWays,
        Family::LineCounts,
        Family::Lakes,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Family::Walls => "walls",
            Family::Posts => "posts",
            Family::OneWays => "one-ways",
            Family::LineCounts => "line counts",
            Family::Lakes => "lakes",
        }
    }
}

/// The full set of clues of a family for a solved board: every wall, and
/// with it every clue of the family's own kind.
pub fn full_clues(lp: &Loop, family: Family, rng: &mut Rng64) -> Vec<Clue> {
    let mut clues = wall_clues(lp);
    clues.extend(match family {
        Family::Walls => Vec::new(),
        Family::Posts => post_clues(lp),
        Family::OneWays => one_way_clues(lp, rng),
        Family::LineCounts => line_count_clues(lp),
        Family::Lakes => lake_clues(lp, rng, 3, 6),
    });
    clues
}

/// A puzzle of one family, thinned while `keep` holds: the walls are removed
/// first, in random order, then the clues of the family's own kind. What
/// stays is mostly the family's own kind, with the walls it cannot do
/// without.
pub fn thinned(
    lp: &Loop,
    family: Family,
    rng: &mut Rng64,
    keep: impl Fn(&Puzzle) -> bool,
) -> Puzzle {
    let mut puzzle = puzzle_of(lp, full_clues(lp, family, rng));
    let is_wall = |clue: &Clue| matches!(clue, Clue::Wall { .. });
    let mut walls: Vec<usize> = (0..puzzle.clues.len())
        .filter(|&i| is_wall(&puzzle.clues[i]))
        .collect();
    let mut others: Vec<usize> = (0..puzzle.clues.len())
        .filter(|&i| !is_wall(&puzzle.clues[i]))
        .collect();
    rng.shuffle(&mut walls);
    rng.shuffle(&mut others);
    // A family of its own kind only keeps its walls for last.
    let order: Vec<usize> = walls.into_iter().chain(others).collect();
    thin(&mut puzzle, &order, keep);
    puzzle
}

/// A random board of size `n` with `k` blocked cells and one of its loops.
pub fn sample(n: usize, k: usize, rng: &mut Rng64) -> Loop {
    lab_frontier::sample_board(n, k, rng).expect("the board size and the blocked cells fit")
}

/// A side as text, for failure messages.
pub fn side_name(grid: Grid, side: SideId) -> String {
    let (vertical, r, c) = grid.side_rc(side);
    format!("{}({r},{c})", if vertical { 'v' } else { 'h' })
}
