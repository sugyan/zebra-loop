//! The modes of "colour-count": [`Areas::All`] is what the functions without
//! a mode do; the band modes are sound, solve no more than the modes with
//! more regions, look at the regions they name and nothing else, and their
//! bulk and step paths agree. [`Areas::Lines`] solves what
//! [`Areas::NumberedBands`] solves and reaches the same marks.

mod common;

use common::{Family, line_count_clues, marks_of, puzzle_of, thin, thinned};
use lab_core::{Clue, Loop, Puzzle, Rng64};
use lab_rate::{
    Areas, Cap, EXPERT, HARD, Mark, Outcome, Step, SubKind, Technique, all_steps, closure,
    closure_in, solvable, solvable_in, trace, trace_in,
};

const BAND_MODES: [Areas; 3] = [Areas::Bands, Areas::NumberedBands, Areas::Lines];
const MODES: [Areas; 4] = [Areas::All, Areas::Bands, Areas::NumberedBands, Areas::Lines];

/// The local techniques with "two-ways-in" and "colour-count".
fn local_and_regions() -> Cap {
    Cap::through(Technique::BlockPatterns)
        .with(Technique::TwoWaysIn)
        .with(Technique::ColourCount)
}

/// A puzzle with the loop its clues were read off.
struct Case {
    puzzle: Puzzle,
    lp: Loop,
}

/// Line-count puzzles on boards of size `n`, every other one with two black
/// cells, thinned under the band modes, under all regions and under the
/// whole ladder. Every third one starts from the line counts alone, without
/// a wall, where they solve the puzzle under its cap.
fn line_count_cases(seed: u64, n: usize, count: usize) -> Vec<Case> {
    let mut rng = Rng64::new(seed);
    let mut cases = Vec::new();
    for index in 0..count {
        let lp = common::sample(n, 2 * (index % 2), &mut rng);
        let keep = |p: &Puzzle| match index / 2 % 4 {
            0 => solvable_in(p, local_and_regions(), Areas::Bands),
            1 => solvable_in(p, local_and_regions(), Areas::NumberedBands),
            2 => solvable(p, Technique::WidePatterns),
            _ => solvable(p, Cap::FULL),
        };
        let bare = puzzle_of(&lp, line_count_clues(&lp));
        let puzzle = if index % 3 == 0 && keep(&bare) {
            let mut puzzle = bare;
            let mut order: Vec<usize> = (0..puzzle.clues.len()).collect();
            rng.shuffle(&mut order);
            thin(&mut puzzle, &order, keep);
            puzzle
        } else {
            thinned(&lp, Family::LineCounts, &mut rng, keep)
        };
        cases.push(Case { puzzle, lp });
    }
    cases
}

/// Puzzles of every family on boards of size `n`, thinned under caps of
/// different strength.
fn family_cases(seed: u64, n: usize, count: usize) -> Vec<Case> {
    let mut rng = Rng64::new(seed);
    let mut cases = Vec::new();
    for index in 0..count {
        let lp = common::sample(n, 2 * rng.index(3), &mut rng);
        let family = Family::ALL[index % Family::ALL.len()];
        let cap = [
            Cap::through(Technique::BlockPatterns),
            Cap::through(Technique::WidePatterns),
            Cap::FULL,
        ][index / Family::ALL.len() % 3];
        let puzzle = thinned(&lp, family, &mut rng, |p| solvable(p, cap));
        cases.push(Case { puzzle, lp });
    }
    cases
}

fn is_wall(clue: &Clue) -> bool {
    matches!(clue, Clue::Wall { .. })
}

/// The band of a step of "colour-count" on a band: whether its grid lines
/// are vertical (a band of columns), and its first and last row or column.
/// Checks that the step's cells are all the open cells of those rows or
/// columns and that its sides lie on the two grid lines around them.
fn band_of(puzzle: &Puzzle, step: &Step) -> (bool, usize, usize) {
    let grid = puzzle.grid();
    let n = puzzle.n;
    let vertical = grid.is_v_side(step.focus.sides[0]);
    let across = |cell: usize| {
        let (r, c) = grid.cell_rc(cell);
        if vertical { c } else { r }
    };
    let first = step.focus.cells.iter().map(|&cell| across(cell)).min();
    let last = step.focus.cells.iter().map(|&cell| across(cell)).max();
    let (first, last) = (first.unwrap(), last.unwrap());
    let band: Vec<usize> = (0..grid.n_cells())
        .filter(|&cell| puzzle.is_open(cell) && (first..=last).contains(&across(cell)))
        .collect();
    assert_eq!(step.focus.cells, band, "{step:?}");
    for &side in &step.focus.sides {
        assert_eq!(grid.is_v_side(side), vertical, "{step:?}");
        let (a, b) = grid.side_cells(side);
        let (a, b) = (across(a), across(b));
        assert!((a + 1 == first && b == first) || (a == last && b == last + 1));
    }
    assert!(first > 0 || last + 1 < n, "the whole board is no band");
    (vertical, first, last)
}

/// Whether every grid line that bounds the band carries a line count.
fn is_numbered(puzzle: &Puzzle, (vertical, first, last): (bool, usize, usize)) -> bool {
    let counted = |line: usize| {
        puzzle.clues.iter().any(|clue| {
            matches!(*clue, Clue::LineCount { vertical: v, index, .. } if v == vertical && index == line)
        })
    };
    (first == 0 || counted(first)) && (last + 1 == puzzle.n || counted(last + 1))
}

#[test]
fn all_areas_is_what_the_functions_without_a_mode_do() {
    let mut cases = family_cases(3, 6, 250);
    cases.extend(family_cases(4, 8, 50));
    for case in &cases {
        let puzzle = &case.puzzle;
        for cap in [
            Cap::through(Technique::BlockPatterns),
            Cap::through(Technique::ColourCount),
            Cap::through(Technique::WidePatterns),
            Cap::through(Technique::Count).with(Technique::ColourCount),
            HARD.cap,
        ] {
            assert_eq!(
                solvable(puzzle, cap),
                solvable_in(puzzle, cap, Areas::All),
                "{cap:?} on {puzzle:?}"
            );
            assert_eq!(trace(puzzle, cap), trace_in(puzzle, cap, Areas::All));
            assert_eq!(closure(puzzle, cap), closure_in(puzzle, cap, Areas::All));
        }
    }
}

#[test]
fn band_modes_are_sound() {
    let mut cases = line_count_cases(5, 6, 80);
    cases.extend(line_count_cases(6, 8, 40));
    let mut kinds = [0usize; 4];
    let mut band_steps = 0;
    for case in &cases {
        let puzzle = &case.puzzle;
        assert!(lab_engine::is_unique(puzzle), "{puzzle:?}");
        let blocked = puzzle.blocked.contains(&true);
        let walls = puzzle.clues.iter().any(is_wall);
        kinds[usize::from(blocked) * 2 + usize::from(walls)] += 1;
        let solution = marks_of(&case.lp);
        for areas in BAND_MODES {
            for cap in [local_and_regions(), Cap::FULL] {
                let result = trace_in(puzzle, cap, areas);
                assert_ne!(result.outcome, Outcome::Contradiction, "{puzzle:?}");
                for step in &result.steps {
                    band_steps += usize::from(step.technique == Technique::ColourCount);
                    for deduction in &step.marks {
                        assert_eq!(
                            deduction.mark, solution[deduction.side],
                            "{areas:?} {step:?} on {puzzle:?}"
                        );
                    }
                }
                if result.solved {
                    assert_eq!(result.marks, solution);
                }
            }
        }
    }
    // Boards with and without black cells, puzzles with and without walls,
    // and steps on bands to check.
    assert!(kinds.iter().all(|&count| count > 0), "{kinds:?}");
    assert!(band_steps > 50, "{band_steps}");
}

#[test]
fn fewer_areas_never_solve_more() {
    let mut cases = line_count_cases(7, 6, 60);
    cases.extend(line_count_cases(8, 8, 24));
    cases.extend(family_cases(9, 6, 60));
    let mut differ = [0usize; 2];
    for case in &cases {
        let puzzle = &case.puzzle;
        for cap in [
            Cap::through(Technique::ColourCount),
            local_and_regions(),
            Cap::through(Technique::WidePatterns),
            HARD.cap,
        ] {
            let [all, bands, numbered, lines] = MODES.map(|areas| solvable_in(puzzle, cap, areas));
            assert!(!lines || numbered, "{cap:?} on {puzzle:?}");
            assert!(!numbered || bands, "{cap:?} on {puzzle:?}");
            assert!(!bands || all, "{cap:?} on {puzzle:?}");
            differ[0] += usize::from(bands != numbered);
            differ[1] += usize::from(all != bands);
        }
    }
    // The modes do differ on these puzzles.
    assert!(differ.iter().all(|&count| count > 0), "{differ:?}");
}

/// The open cells of the rows or columns `first..=last`.
fn open_cells(puzzle: &Puzzle, vertical: bool, first: usize, last: usize) -> usize {
    let grid = puzzle.grid();
    (0..grid.n_cells())
        .filter(|&cell| {
            let (r, c) = grid.cell_rc(cell);
            puzzle.is_open(cell) && (first..=last).contains(&if vertical { c } else { r })
        })
        .count()
}

#[test]
fn band_modes_count_on_their_bands_only() {
    let mut cases = line_count_cases(10, 6, 60);
    cases.extend(line_count_cases(11, 8, 24));
    cases.extend(family_cases(12, 6, 40));
    let mut seen = [0usize; 3];
    // Steps of the mode `Lines` on the smaller side of their line, and on
    // the first of two sides of one size.
    let mut sides = [0usize; 2];
    for case in &cases {
        let puzzle = &case.puzzle;
        let n = puzzle.n;
        for (which, areas) in BAND_MODES.into_iter().enumerate() {
            for cap in [
                local_and_regions(),
                Cap::through(Technique::WidePatterns),
                Cap::FULL,
            ] {
                for step in trace_in(puzzle, cap, areas).steps {
                    if step.technique != Technique::ColourCount {
                        continue;
                    }
                    assert_eq!(step.kind, Some(SubKind::Band), "{areas:?} on {puzzle:?}");
                    let band = band_of(puzzle, &step);
                    if areas != Areas::Bands {
                        assert!(is_numbered(puzzle, band), "{step:?} on {puzzle:?}");
                    }
                    if areas == Areas::Lines {
                        // All the open cells on one side of one grid line,
                        // and not more of them than on the other side.
                        let (vertical, first, last) = band;
                        assert!((first == 0) != (last + 1 == n), "{step:?} on {puzzle:?}");
                        let other = if first == 0 {
                            open_cells(puzzle, vertical, last + 1, n - 1)
                        } else {
                            open_cells(puzzle, vertical, 0, first - 1)
                        };
                        let here = step.focus.cells.len();
                        assert!(here <= other, "{step:?} on {puzzle:?}");
                        // Of two sides of one size, the one above or left.
                        assert!(here < other || first == 0, "{step:?} on {puzzle:?}");
                        sides[usize::from(here == other)] += 1;
                    }
                    seen[which] += 1;
                }
            }
        }
    }
    assert!(seen.iter().all(|&count| count > 20), "{seen:?}");
    // Both sizes occur, and so do ties.
    assert!(sides.iter().all(|&count| count > 5), "{sides:?}");
}

/// The side of a grid line that the band of a step of "colour-count" is:
/// whether the line is vertical, its index, and whether the band lies
/// above it or to its left. `None` for a step that is not on a band at the
/// frame.
fn side_of(puzzle: &Puzzle, step: &Step) -> Option<(bool, usize, bool)> {
    if step.kind != Some(SubKind::Band) {
        return None;
    }
    let (vertical, first, last) = band_of(puzzle, step);
    if first == 0 {
        Some((vertical, last + 1, true))
    } else if last + 1 == puzzle.n {
        Some((vertical, first, false))
    } else {
        None
    }
}

#[test]
fn the_two_sides_of_a_grid_line_give_the_same_marks() {
    let mut cases = line_count_cases(17, 6, 40);
    cases.extend(line_count_cases(18, 8, 16));
    let mut pairs = [0usize; 2];
    for case in &cases {
        let puzzle = &case.puzzle;
        let trace = trace_in(puzzle, local_and_regions(), Areas::Lines);
        // Every position of the trace: where a side of a grid line gives a
        // step of "colour-count", the other side gives one with the same
        // marks, numbered line or not.
        let mut marks = vec![Mark::Unknown; puzzle.grid().n_sides()];
        for step in &trace.steps {
            let steps = all_steps(puzzle, &marks, Technique::ColourCount).expect("no clash");
            for one in &steps {
                let Some((vertical, line, above)) = side_of(puzzle, one) else {
                    continue;
                };
                let other = steps
                    .iter()
                    .find(|other| side_of(puzzle, other) == Some((vertical, line, !above)));
                let other = other.unwrap_or_else(|| panic!("{one:?} alone on {puzzle:?}"));
                assert_eq!(one.marks, other.marks, "{puzzle:?}");
                pairs[usize::from(one.focus.clues.is_empty())] += 1;
            }
            for deduction in &step.marks {
                marks[deduction.side] = deduction.mark;
            }
        }
    }
    // Pairs that rest on the line's number and pairs that do not.
    assert!(pairs.iter().all(|&count| count > 20), "{pairs:?}");
}

#[test]
fn lines_solve_what_numbered_bands_solve() {
    let mut cases = line_count_cases(19, 6, 240);
    cases.extend(line_count_cases(20, 8, 96));
    let mut kinds = [0usize; 4];
    // Per cap: puzzles solved and puzzles not solved.
    let mut solved = [[0usize; 2]; 2];
    for case in &cases {
        let puzzle = &case.puzzle;
        let blocked = puzzle.blocked.contains(&true);
        let walls = puzzle.clues.iter().any(is_wall);
        kinds[usize::from(blocked) * 2 + usize::from(walls)] += 1;
        for (which, cap) in [
            local_and_regions(),
            Cap::through(Technique::BlockPatterns).with(Technique::ColourCount),
        ]
        .into_iter()
        .enumerate()
        {
            let lines = solvable_in(puzzle, cap, Areas::Lines);
            let numbered = solvable_in(puzzle, cap, Areas::NumberedBands);
            assert_eq!(lines, numbered, "{cap:?} on {puzzle:?}");
            assert_eq!(
                closure_in(puzzle, cap, Areas::Lines),
                closure_in(puzzle, cap, Areas::NumberedBands),
                "{cap:?} on {puzzle:?}"
            );
            solved[which][usize::from(lines)] += 1;
        }
    }
    assert!(kinds.iter().all(|&count| count > 0), "{kinds:?}");
    assert!(
        solved.iter().flatten().all(|&count| count > 20),
        "{solved:?}"
    );
}

#[test]
fn bulk_and_steps_agree_in_every_mode() {
    let mut cases = line_count_cases(13, 6, 40);
    cases.extend(line_count_cases(14, 8, 16));
    cases.extend(family_cases(15, 6, 50));
    cases.extend(family_cases(16, 8, 10));
    for case in &cases {
        let puzzle = &case.puzzle;
        for areas in MODES {
            for cap in [
                Cap::through(Technique::ColourCount),
                local_and_regions(),
                Cap::through(Technique::WidePatterns),
                Cap::through(Technique::WhatIf1),
                HARD.cap,
                EXPERT.cap,
                Cap::through(Technique::Count).with(Technique::ColourCount),
            ] {
                let result = trace_in(puzzle, cap, areas);
                assert_ne!(result.outcome, Outcome::Contradiction, "{puzzle:?}");
                assert_eq!(
                    solvable_in(puzzle, cap, areas),
                    result.solved,
                    "{areas:?} {cap:?} on {puzzle:?}"
                );
                assert_eq!(
                    closure_in(puzzle, cap, areas).as_ref(),
                    Some(&result.marks),
                    "{areas:?} {cap:?} on {puzzle:?}"
                );
            }
        }
    }
}
