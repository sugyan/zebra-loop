//! `row-count` against every loop of small boards: the lines that join two cells
//! of a row number `cells - (a + b) / 2`, where the loop crosses the boundaries of
//! the row `a` and `b` times, and the technique says so exactly when that settles
//! the open sides.

use zebra_loop_core::{Board, Difficulty, Line, Mark, Rng64, SideId, Solution};
use zebra_loop_solver::logic::{Boundary, Case, LADDER, Reason, Technique, all_steps, next_step};

use crate::common::{Clue, mark_in};
use crate::picture::draw;
use crate::support::{board_with_loops, cases, dressed, reveal, take, unknown_sides};

/// How the loop crosses a boundary of a row; `None` for the frame.
fn crossings(lp: &Solution, column: bool, index: usize) -> Option<usize> {
    let line = Line {
        vertical: column,
        index,
    };
    (0 < index && index < lp.n()).then(|| lp.crossings(line).into())
}

/// The sides between two cells of a row or column.
fn inner_sides(lp: &Solution, column: bool, index: usize) -> Vec<SideId> {
    let grid = lp.grid();
    (1..lp.n())
        .map(|k| {
            if column {
                grid.h_side(k - 1, index)
            } else {
                grid.v_side(index, k - 1)
            }
        })
        .collect()
}

/// How the test lets the technique know a boundary.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Known {
    Count,
    Marks,
    /// All of its sides but one are marked, which is not enough.
    AlmostMarks,
}

/// One row of one loop: the number of its lines, and what the technique makes of
/// it. Returns whether there was a step.
fn check_row(lp: &Solution, column: bool, index: usize, rng: &mut Rng64) -> bool {
    let (n, grid) = (lp.n(), lp.grid());
    let ends = [index, index + 1].map(|at| crossings(lp, column, at));
    let inner = inner_sides(lp, column, index);
    let cells = (0..n)
        .map(|k| if column { k * n + index } else { index * n + k })
        .filter(|&cell| !lp.is_black(cell))
        .count();
    let joins = inner.iter().filter(|&&side| lp.has_line(side)).count();
    let [a, b] = ends.map(|times| times.unwrap_or(0));
    assert_eq!(2 * joins + a + b, 2 * cells, "{lp}");

    let known = [0, 1].map(|_| [Known::Count, Known::Marks, Known::AlmostMarks][rng.index(5) % 3]);
    let mut clues = Vec::new();
    let mut shown = Vec::new();
    let mut all_known = true;
    for (at, known) in [index, index + 1].into_iter().zip(known) {
        if at == 0 || at == n {
            continue;
        }
        let vertical = column;
        let line = Line {
            vertical,
            index: at,
        };
        match known {
            Known::Count => clues.push(Clue::Count(line, lp.crossings(line))),
            Known::Marks => shown.extend(grid.line_sides(line)),
            Known::AlmostMarks => {
                // A side of a black cell is a given and hides nothing.
                let mut sides: Vec<SideId> = grid.line_sides(line).collect();
                let hidden = sides.remove(rng.index(n));
                let (u, v) = grid.side_cells(hidden);
                all_known &= lp.is_black(u) || lp.is_black(v);
                shown.extend(sides);
            }
        }
    }
    let puzzle = dressed(lp, &clues);
    let mut board = Board::new(&puzzle);
    let share = rng.below(5);
    shown.extend(inner.iter().filter(|_| rng.chance(share, 4)));
    for side in shown {
        board.set(side, mark_in(lp, side)).unwrap();
    }

    let with = |mark| {
        inner
            .iter()
            .filter(|&&side| board.get(side) == mark)
            .count()
    };
    let (drawn, open) = (with(Mark::Line), with(Mark::Unknown));
    let settled = all_known && open > 0 && (drawn == joins || drawn + open == joins);
    let steps = all_steps(&puzzle, &board, Technique::RowCount).expect("the loop agrees");
    let is_here = |reason: &Reason| matches!(*reason, Reason::RowCount { column: c, index: i, .. } if (c, i) == (column, index));
    let step = steps.iter().find(|step| is_here(&step.reason));
    let context = || format!("{known:?}\n{}", draw(&puzzle, &board));
    assert_eq!(step.is_some(), settled, "{}", context());
    let Some(step) = step else {
        return false;
    };
    let [before, after] = ends.map(|times| times.map_or(Boundary::Frame, Boundary::Crossed));
    let case = if drawn == joins {
        Case::Reached
    } else {
        Case::NeedsAll
    };
    let expected = Reason::RowCount {
        column,
        index,
        cells,
        before,
        after,
        joins,
        drawn,
        open,
        case,
    };
    assert_eq!(step.reason, expected, "{}", context());
    let marks = inner
        .iter()
        .filter(|&&side| board.get(side) == Mark::Unknown);
    let marks: Vec<(SideId, Mark)> = marks.map(|&side| (side, mark_in(lp, side))).collect();
    assert_eq!(step.marks, marks, "{}", context());
    true
}

#[test]
fn the_lines_in_a_row_follow_from_its_boundaries_in_every_loop() {
    let mut rng = Rng64::new(5);
    let mut rows = [0; 2];
    for (n, k, boards) in [
        (4, 0, 1),
        (4, 2, 20),
        (4, 4, 20),
        (6, 0, 1),
        (6, 2, 6),
        (6, 4, 6),
    ] {
        for _ in 0..boards {
            for lp in board_with_loops(n, k, &mut rng) {
                for column in [false, true] {
                    for index in 0..n {
                        for _ in 0..2 {
                            rows[usize::from(check_row(&lp, column, index, &mut rng))] += 1;
                        }
                    }
                }
            }
        }
    }
    assert!(rows.iter().all(|&count| count > 5000), "{rows:?}");
}

/// Positions on the way to a solution on which the easy techniques have no
/// step and `row-count` has one.
#[test]
fn a_row_gives_steps_where_the_easy_techniques_have_none() {
    let mut rng = Rng64::new(55);
    let mut found = [0; 2];
    for case in cases(50, 6, 60).iter().chain(&cases(51, 8, 30)) {
        let puzzle = &case.puzzle;
        let mut board = Board::new(puzzle);
        while !unknown_sides(&board).is_empty() {
            let Some(step) = next_step(puzzle, &board).expect("there is a solution") else {
                reveal(&mut board, &case.solution, &mut rng, 1, 8);
                continue;
            };
            if let Reason::RowCount { case, .. } = step.reason {
                for rung in &LADDER[..4] {
                    assert_eq!(rung.difficulty, Difficulty::Easy);
                    assert_eq!(all_steps(puzzle, &board, rung.technique), Ok(Vec::new()));
                }
                found[usize::from(case == Case::NeedsAll)] += 1;
            }
            take(&mut board, &step);
        }
    }
    assert!(found.iter().all(|&count| count >= 3), "{found:?}");
}
