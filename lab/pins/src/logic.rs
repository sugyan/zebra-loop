//! `crates/zebra-loop-solver/tests/data/logic.txt`: the marks that techniques of
//! `lab-rate` reach on puzzles of walls, black cells and line counts.
//!
//! `tests/logic/lab.rs` beside the file describes its lines. The techniques are those
//! of the lab that the logic solver of the product took over, in four sets. Where the
//! lab has a closure of its own for a set, the marks are checked against it.

use std::collections::BTreeSet;

use lab_core::{Clue, Loop, Puzzle, Rng64, SideId};
use lab_engine::{Mark, State};
use lab_frontier::sample_board;
use lab_rate::{
    Areas, Cap, Step, SubKind, Technique, all_steps, closure_in, solvable_in, trace_from,
};

use crate::format::{compact, hex};

/// The lab's names of the first four techniques of the product.
const BASIC: [Technique; 4] = [
    Technique::FullCell,
    Technique::TwoExits,
    Technique::EarlyLoop,
    Technique::Count,
];

/// The sets of techniques whose marks are written, on top of `BASIC`.
const ON_TOP: [&[Technique]; 4] = [
    &[],
    &[Technique::Junction],
    &[Technique::ColourCount],
    &[Technique::TwoWaysIn, Technique::ColourCount],
];

// ----- the techniques -----

/// Whether a step of "colour-count" is on all the cells on one side of a grid
/// line that has a line count: the places of the mode `Areas::Lines`, without the
/// cuts of two sides that this mode keeps.
fn is_on_a_counted_line(puzzle: &Puzzle, step: &Step) -> bool {
    if step.kind != Some(SubKind::Band) {
        return false;
    }
    let grid = puzzle.grid();
    let n = puzzle.n;
    let vertical = grid.is_v_side(step.focus.sides[0]);
    let across = |cell: usize| {
        let (r, c) = grid.cell_rc(cell);
        if vertical { c } else { r }
    };
    // No row or column of the boards below is black all along, so the first and
    // the last one of the band have cells.
    let first = step.focus.cells.iter().map(|&cell| across(cell)).min();
    let last = step.focus.cells.iter().map(|&cell| across(cell)).max();
    let line = match (first.unwrap(), last.unwrap() + 1) {
        (0, end) if end < n => end,
        (start, end) if start > 0 && end == n => start,
        _ => return false,
    };
    puzzle.clues.iter().any(|clue| {
        matches!(*clue, Clue::LineCount { vertical: v, index, .. } if (v, index) == (vertical, line))
    })
}

/// The marks that `techniques` reach from `start`, applied one after the other
/// until none of them has a step.
fn reach(puzzle: &Puzzle, start: &[Mark], techniques: &[Technique]) -> Vec<Mark> {
    let mut marks = start.to_vec();
    'again: loop {
        for &technique in techniques {
            let steps = all_steps(puzzle, &marks, technique).expect("there is a solution");
            let mut progress = false;
            for step in &steps {
                if technique == Technique::ColourCount && !is_on_a_counted_line(puzzle, step) {
                    continue;
                }
                for deduction in &step.marks {
                    marks[deduction.side] = deduction.mark;
                    progress = true;
                }
            }
            if progress {
                continue 'again;
            }
        }
        return marks;
    }
}

/// The marks of the four sets of techniques, checked against the lab's own
/// closures where there are any.
fn reached(puzzle: &Puzzle, start: Option<&[Mark]>) -> Vec<Vec<Mark>> {
    let givens = givens(puzzle);
    let from = start.unwrap_or(&givens);
    let marks: Vec<Vec<Mark>> = ON_TOP
        .iter()
        .map(|more| reach(puzzle, from, &[&BASIC, *more].concat()))
        .collect();
    let basic = Cap::through(Technique::Count);
    assert_eq!(marks[0], trace_from(puzzle, from, basic).marks);
    let junction = basic.with(Technique::Junction);
    assert_eq!(marks[1], trace_from(puzzle, from, junction).marks);
    if start.is_none() {
        assert_eq!(
            Some(&marks[3]),
            closure_in(puzzle, regions(), Areas::Lines).as_ref()
        );
    }
    marks
}

/// The basic techniques, "two-ways-in" and "colour-count".
pub(crate) fn regions() -> Cap {
    Cap::through(Technique::Count)
        .with(Technique::TwoWaysIn)
        .with(Technique::ColourCount)
}

/// The marks of the sides that the puzzle itself decides.
pub(crate) fn givens(puzzle: &Puzzle) -> Vec<Mark> {
    let state = State::new(puzzle);
    (0..puzzle.grid().n_sides())
        .map(|side| state.mark(side))
        .collect()
}

// ----- the puzzles -----

fn puzzle_of(lp: &Loop, clues: &[Clue]) -> Puzzle {
    let mut puzzle = Puzzle::new(lp.n, lp.blocked.clone());
    puzzle.clues = clues.to_vec();
    puzzle
}

/// A wall on every side between two open cells that the loop does not cross.
fn walls(lp: &Loop) -> Vec<Clue> {
    let grid = lp.grid();
    (0..grid.n_sides())
        .filter(|&side| {
            let (a, b) = grid.side_cells(side);
            !lp.lines[side] && !lp.blocked[a] && !lp.blocked[b]
        })
        .map(|side| Clue::Wall { side })
        .collect()
}

/// The count of every grid line.
fn counts(lp: &Loop) -> Vec<Clue> {
    let grid = lp.grid();
    let mut counts = Vec::new();
    for vertical in [true, false] {
        for index in 1..lp.n {
            let sides = grid.line_sides(vertical, index);
            let n = sides.iter().filter(|&&side| lp.lines[side]).count() as u8;
            counts.push(Clue::LineCount { vertical, index, n });
        }
    }
    counts
}

/// A puzzle that `lp` solves. Of every four, two lose their clues for as long as
/// the techniques of [`regions`] solve them on the regions of `areas`, the walls
/// first; one keeps a random part of its walls and counts; and one has all the counts
/// and a few walls.
fn random_puzzle(lp: &Loop, kind: usize, areas: Areas, rng: &mut Rng64) -> Puzzle {
    let (mut walls, mut counts) = (walls(lp), counts(lp));
    rng.shuffle(&mut walls);
    rng.shuffle(&mut counts);
    match kind {
        0 | 1 => {
            let mut clues = [walls, counts].concat();
            let mut at = 0;
            while at < clues.len() {
                let clue = clues.remove(at);
                if !solvable_in(&puzzle_of(lp, &clues), regions(), areas) {
                    clues.insert(at, clue);
                    at += 1;
                }
            }
            puzzle_of(lp, &clues)
        }
        2 => {
            walls.truncate(rng.index(walls.len() + 1));
            counts.truncate(rng.index(counts.len() + 1));
            puzzle_of(lp, &[walls, counts].concat())
        }
        _ => {
            walls.truncate(rng.index(walls.len() / 3 + 1));
            puzzle_of(lp, &[walls, counts].concat())
        }
    }
}

/// The givens and some marks of the solution: a few anywhere, and the lines along
/// a stretch of the loop.
fn random_marks(puzzle: &Puzzle, lp: &Loop, rng: &mut Rng64) -> Vec<Mark> {
    let mut marks = givens(puzzle);
    for side in 0..marks.len() {
        if marks[side] == Mark::Unknown && rng.chance(1, 6) {
            marks[side] = if lp.lines[side] {
                Mark::Line
            } else {
                Mark::Cross
            };
        }
    }
    let cycle = lp.cycle();
    let start = rng.index(cycle.len());
    for at in start..start + rng.index(cycle.len() / 2) {
        let (a, b) = (cycle[at % cycle.len()], cycle[(at + 1) % cycle.len()]);
        let side: SideId = lp.grid().side_between(a, b).expect("neighbours");
        marks[side] = Mark::Line;
    }
    marks
}

/// A puzzle with a solution, and marks of it to start from; `None` for the givens.
pub(crate) struct Case {
    pub puzzle: Puzzle,
    pub start: Option<Vec<Mark>>,
}

impl Case {
    /// The first two fields of a line: the puzzle and the marks to start from.
    pub fn fields(&self) -> Vec<String> {
        let start = self.start.as_deref();
        vec![
            compact(&self.puzzle),
            start.map_or("-".into(), marks_in_hex),
        ]
    }
}

/// So many different cases of every size as `sizes` says. Every second group of four
/// has some marks to start from.
pub(crate) fn cases(seed: u64, sizes: &[(usize, usize)], areas: Areas) -> Vec<Case> {
    let mut rng = Rng64::new(seed);
    let mut cases = Vec::new();
    let mut seen = BTreeSet::new();
    for &(n, target) in sizes {
        let mut made = 0;
        while made < target {
            // An odd board has a loop only with an odd number of black cells.
            let black = match n {
                4 => 2 * rng.index(2),
                5 => 1 + 2 * rng.index(2),
                _ => 2 * rng.index(3),
            };
            let Some(lp) = sample_board(n, black, &mut rng) else {
                continue;
            };
            let puzzle = random_puzzle(&lp, made % 4, areas, &mut rng);
            assert!(lp.satisfies_all(&puzzle));
            let start = (made % 8 >= 4).then(|| random_marks(&puzzle, &lp, &mut rng));
            let case = Case { puzzle, start };
            if seen.insert(case.fields()) {
                cases.push(case);
                made += 1;
            }
        }
    }
    cases
}

/// Two bits per side, `10` for a line and `01` for a cross, in hexadecimal digits.
pub(crate) fn marks_in_hex(marks: &[Mark]) -> String {
    let bits: Vec<bool> = marks
        .iter()
        .flat_map(|&mark| [mark == Mark::Line, mark == Mark::Cross])
        .collect();
    hex(&bits)
}

/// The complete file.
pub fn file() -> String {
    let cases = cases(
        2,
        &[(4, 40), (5, 40), (6, 80), (8, 100), (10, 60)],
        Areas::Lines,
    );
    let mut file = format!(
        "\
# What techniques of `lab-rate` mark on {} puzzles of walls, black
# cells and line counts. See `tests/logic/lab.rs` for the format. `lab/pins` writes
# this file:
# cargo run --release -p lab-pins --bin logic > crates/zebra-loop-solver/tests/data/logic.txt
",
        cases.len()
    );
    for case in &cases {
        let mut fields = case.fields();
        let marks = reached(&case.puzzle, case.start.as_deref());
        fields.extend(marks.iter().map(|marks| marks_in_hex(marks)));
        file += &fields.join(" ");
        file.push('\n');
    }
    file
}
