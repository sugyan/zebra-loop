//! One hand-built example per technique: a position in which the technique
//! is the cheapest one that yields a step, with the marks it proves.
//!
//! A position is drawn as a picture. Cells are `o` (open) or `#` (blocked),
//! two characters apart. Between two cells of a row, and between two cells
//! of a column, stands the mark of their common side: `-` or `|` where the
//! loop is known to pass, `x` where it is known not to, `.` where nothing is
//! known. A digit between four cells is a number on that grid point.

mod common;

use common::{agrees, all_solutions, side_name};
use lab_core::{Clue, Dir, Grid, Puzzle, SideId};
use lab_engine::{Mark, Outcome as Sweep, Rules, State, propagate_rounds};
use lab_rate::{Cap, Outcome, Step, SubKind, Technique, all_steps, next_step, trace_from};

use Mark::{Cross, Line};

/// A vertical side, between the cells `(r, c)` and `(r, c + 1)`.
const V: bool = true;
/// A horizontal side, between the cells `(r, c)` and `(r + 1, c)`.
const H: bool = false;

struct Example {
    puzzle: Puzzle,
    marks: Vec<Mark>,
}

fn side(grid: Grid, vertical: bool, r: usize, c: usize) -> SideId {
    if vertical {
        grid.v_side(r, c)
    } else {
        grid.h_side(r, c)
    }
}

/// Reads a picture; `clues` are added to the numbers found in it.
fn example(picture: &[&str], clues: Vec<Clue>) -> Example {
    let n = picture.len().div_ceil(2);
    assert_eq!(picture.len(), 2 * n - 1, "a picture has 2n - 1 rows");
    let grid = Grid::new(n);
    let mut puzzle = Puzzle::new(n, vec![false; n * n]);
    let mut marks = vec![Mark::Unknown; grid.n_sides()];
    for (y, row) in picture.iter().enumerate() {
        assert_eq!(row.len(), 2 * n - 1, "row {y} of the picture");
        for (x, symbol) in row.chars().enumerate() {
            match (y % 2, x % 2) {
                (0, 0) => match symbol {
                    'o' => {}
                    '#' => puzzle.blocked[grid.cell(y / 2, x / 2)] = true,
                    _ => panic!("cell {symbol:?} in row {y}"),
                },
                (1, 1) => {
                    if let Some(digit) = symbol.to_digit(10) {
                        puzzle.clues.push(Clue::Post {
                            point: grid.point(y / 2 + 1, x / 2 + 1),
                            n: digit as u8,
                        });
                    } else {
                        assert_eq!(symbol, ' ', "point in row {y}");
                    }
                }
                (row_kind, _) => {
                    let vertical = row_kind == 0;
                    marks[side(grid, vertical, y / 2, x / 2)] = match symbol {
                        '-' if vertical => Line,
                        '|' if !vertical => Line,
                        'x' => Cross,
                        '.' | ' ' => Mark::Unknown,
                        _ => panic!("side {symbol:?} in row {y}"),
                    };
                }
            }
        }
    }
    puzzle.clues.extend(clues);
    Example { puzzle, marks }
}

/// The picture of a position, for failure messages.
fn draw(puzzle: &Puzzle, marks: &[Mark]) -> String {
    let grid = puzzle.grid();
    let n = puzzle.n;
    let mut rows = vec![vec![' '; 2 * n - 1]; 2 * n - 1];
    for r in 0..n {
        for c in 0..n {
            rows[2 * r][2 * c] = if puzzle.blocked[grid.cell(r, c)] {
                '#'
            } else {
                'o'
            };
        }
    }
    for (side, &mark) in marks.iter().enumerate() {
        let (vertical, r, c) = grid.side_rc(side);
        let (y, x) = if vertical {
            (2 * r, 2 * c + 1)
        } else {
            (2 * r + 1, 2 * c)
        };
        rows[y][x] = match mark {
            Mark::Line if vertical => '-',
            Mark::Line => '|',
            Mark::Cross if puzzle.side_is_open(side) => 'x',
            Mark::Cross => ' ',
            Mark::Unknown => '.',
        };
    }
    rows.into_iter()
        .map(|row| format!("\"{}\",\n", row.into_iter().collect::<String>()))
        .collect()
}

impl Example {
    fn grid(&self) -> Grid {
        self.puzzle.grid()
    }

    /// Checks that no technique below `technique` yields a step, that
    /// `technique` yields exactly `expected` as its first step, and that the
    /// position has a solution and the step holds in every solution.
    fn expect(
        &self,
        technique: Technique,
        kind: Option<SubKind>,
        expected: &[(bool, usize, usize, Mark)],
    ) -> Step {
        let grid = self.grid();
        if let Some(cheaper) = Technique::at(technique.position() - 1) {
            let cheaper = Cap::through(cheaper);
            let below = next_step(&self.puzzle, &self.marks, cheaper);
            assert!(
                below == Ok(None),
                "a technique below {technique} yields {below:?}; without it the position is\n{}",
                draw(
                    &self.puzzle,
                    &trace_from(&self.puzzle, &self.marks, cheaper).marks
                )
            );
        }
        let step = next_step(&self.puzzle, &self.marks, Cap::through(technique))
            .expect("the position has a solution")
            .unwrap_or_else(|| panic!("{technique} yields nothing"));
        let name = |deduction: &lab_rate::Deduction| {
            format!("{}={:?}", side_name(grid, deduction.side), deduction.mark)
        };
        let found: Vec<String> = step.marks.iter().map(name).collect();
        let mut wanted: Vec<(SideId, Mark)> = expected
            .iter()
            .map(|&(vertical, r, c, mark)| (side(grid, vertical, r, c), mark))
            .collect();
        wanted.sort_unstable_by_key(|&(side, _)| side);
        let wanted: Vec<String> = wanted
            .into_iter()
            .map(|(side, mark)| format!("{}={mark:?}", side_name(grid, side)))
            .collect();
        assert_eq!(found, wanted, "the marks of {step:?}");
        assert_eq!((step.technique, step.kind), (technique, kind), "{step:?}");

        let solutions = all_solutions(&self.puzzle);
        let agreeing: Vec<_> = solutions
            .iter()
            .filter(|solution| agrees(solution, &self.marks))
            .collect();
        assert!(!agreeing.is_empty(), "the position has no solution");
        for solution in agreeing {
            for deduction in &step.marks {
                assert_eq!(
                    solution.lines[deduction.side],
                    deduction.mark == Line,
                    "{} fails in {solution:?}",
                    name(deduction)
                );
            }
        }
        step
    }

    /// Checks the depth of a what-if step against the engine: the assumption
    /// opposite to the proved mark is contradictory after exactly `depth`
    /// rounds of the base rules.
    fn expect_depth(&self, step: &Step, depth: u32) {
        assert_eq!(step.depth, Some(depth), "{step:?}");
        assert_eq!(step.marks.len(), 1, "{step:?}");
        let proved = step.marks[0];
        assert_eq!(step.focus.sides, [proved.side], "{step:?}");
        let assumed = if proved.mark == Line { Cross } else { Line };
        let rules = Rules::ALL | Rules::JUNCTION;
        let outcome_after = |rounds: u32| {
            let mut state = State::new(&self.puzzle);
            for (side, &mark) in self.marks.iter().enumerate() {
                if mark != Mark::Unknown && state.mark(side) == Mark::Unknown {
                    state.set(side, mark);
                }
            }
            state.set(proved.side, assumed);
            propagate_rounds(&mut state, rules, rounds).outcome
        };
        assert_eq!(outcome_after(depth), Sweep::Contradiction);
        if depth > 0 {
            assert_ne!(outcome_after(depth - 1), Sweep::Contradiction);
        }
    }
}

#[test]
fn full_cell() {
    // The loop passes straight through the cell (1, 1); it cannot also leave
    // it upwards or downwards.
    let position = example(
        &[
            "o.o.o.o", //
            ". . . .", //
            "o-o-o.o", //
            ". . . .", //
            "o.o.o.o", //
            ". . . .", //
            "o.o.o.o", //
        ],
        vec![],
    );
    let step = position.expect(
        Technique::FullCell,
        None,
        &[(H, 0, 1, Cross), (H, 1, 1, Cross)],
    );
    assert_eq!(step.focus.cells, [position.grid().cell(1, 1)]);
}

#[test]
fn two_exits() {
    // A corner cell has two sides only.
    let position = example(
        &[
            "o.o.o.o", //
            ". . . .", //
            "o.o.o.o", //
            ". . . .", //
            "o.o.o.o", //
            ". . . .", //
            "o.o.o.o", //
        ],
        vec![],
    );
    let step = position.expect(
        Technique::TwoExits,
        None,
        &[(V, 0, 0, Line), (H, 0, 0, Line)],
    );
    assert_eq!(step.focus.cells, [0]);
}

#[test]
fn early_loop() {
    // The path (1, 0), (0, 0), (0, 1), (1, 1) must not be closed: twelve
    // cells would be left out.
    let position = example(
        &[
            "o-oxo-o", //
            "| | | |", //
            "o.o.o.o", //
            ". . . .", //
            "o.o.o.o", //
            "| . . |", //
            "o-o.o-o", //
        ],
        vec![],
    );
    let grid = position.grid();
    let step = position.expect(Technique::EarlyLoop, None, &[(V, 1, 0, Cross)]);
    assert_eq!(step.focus.sides, [grid.v_side(1, 0)]);
    assert_eq!(step.focus.cells, [0, 1, 4, 5]);
}

#[test]
fn count_that_has_its_number() {
    // The 2 already has the two lines of the corner cell.
    let position = example(
        &[
            "o-o.o-o", //
            "|2. . |", //
            "o.o.o.o", //
            ". . . .", //
            "o.o.o.o", //
            "| . . |", //
            "o-o.o-o", //
        ],
        vec![],
    );
    let step = position.expect(
        Technique::Count,
        Some(SubKind::Post),
        &[(V, 1, 0, Cross), (H, 0, 1, Cross)],
    );
    assert_eq!(step.focus.clues, [0]);
    assert_eq!(step.focus.points, [position.grid().point(1, 1)]);
}

#[test]
fn count_that_needs_every_side() {
    // The two cells of a lake are joined: of the sides between the k cells
    // of a lake k - 1 are lines.
    let grid = Grid::new(4);
    let position = example(
        &[
            "o-o.o-o", //
            "| . . |", //
            "o.o.o.o", //
            ". . . .", //
            "o.o.o.o", //
            "| . . |", //
            "o-o.o-o", //
        ],
        vec![Clue::Lake {
            cells: vec![grid.cell(1, 1), grid.cell(2, 1)],
        }],
    );
    let step = position.expect(
        Technique::Count,
        Some(SubKind::LakeInterior),
        &[(H, 1, 1, Line)],
    );
    assert_eq!(step.focus.cells, [grid.cell(1, 1), grid.cell(2, 1)]);
}

#[test]
fn flow_along_a_directed_line() {
    // The line crosses the one-way side eastwards, so the grid point below
    // it is inside and the one above it outside, like the frame: the side
    // from that point up to the frame is not crossed.
    let grid = Grid::new(4);
    let position = example(
        &[
            "o-o.o-o", //
            "| . . |", //
            "o.o-o.o", //
            ". . . .", //
            "o.o.o.o", //
            "| . . |", //
            "o-o.o-o", //
        ],
        vec![Clue::OneWay {
            side: grid.v_side(1, 1),
            forward: true,
        }],
    );
    let step = position.expect(Technique::Flow, Some(SubKind::Bank), &[(V, 0, 1, Cross)]);
    assert_eq!(step.focus.points, [grid.point(0, 2), grid.point(1, 2)]);
}

#[test]
fn flow_against_a_one_way_side() {
    // The inner corner point of the corner cell (3, 3) is inside. Crossing
    // the one-way side southwards would leave it on the left, outside.
    let grid = Grid::new(4);
    let position = example(
        &[
            "o-o.o-o", //
            "| . . |", //
            "o.o.o.o", //
            ". . . .", //
            "o.o.o.o", //
            "| . . |", //
            "o-o.o-o", //
        ],
        vec![Clue::OneWay {
            side: grid.h_side(2, 2),
            forward: true,
        }],
    );
    let step = position.expect(Technique::Flow, Some(SubKind::OneWay), &[(H, 2, 2, Cross)]);
    assert_eq!(step.focus.clues, [0]);
}

#[test]
fn flow_is_skipped_without_directions() {
    let position = example(
        &[
            "o-o.o-o", //
            "| . . |", //
            "o.o-o.o", //
            ". . . .", //
            "o.o.o.o", //
            "| . . |", //
            "o-o.o-o", //
        ],
        vec![],
    );
    assert_eq!(
        next_step(&position.puzzle, &position.marks, Technique::Flow),
        Ok(None)
    );
}

#[test]
fn junction() {
    // The cell (2, 1) cannot continue to the left and downwards: with the
    // corner below that would be a loop of four cells. Either way it goes up.
    let position = example(
        &[
            "o-o.o-o", //
            "| . . |", //
            "o.o.o.o", //
            ". . . .", //
            "o.oxo.o", //
            "| . . |", //
            "o-o.o-o", //
        ],
        vec![],
    );
    let step = position.expect(Technique::Junction, None, &[(H, 1, 1, Line)]);
    assert_eq!(step.focus.cells, [position.grid().cell(2, 1)]);
}

#[test]
fn inside_outside() {
    // The grid line down the middle is crossed three times above its last
    // side; a closed curve is crossed an even number of times.
    let position = example(
        &[
            "o-o-o-o", //
            "| x x |", //
            "o.o-o.o", //
            ". . . .", //
            "o.o-o.o", //
            "| . . |", //
            "o-o.o-o", //
        ],
        vec![],
    );
    let grid = position.grid();
    let step = position.expect(
        Technique::InsideOutside,
        Some(SubKind::Bank),
        &[(V, 3, 1, Line)],
    );
    assert_eq!(step.focus.points, [grid.point(3, 2), grid.point(4, 2)]);
}

#[test]
fn corner_audit() {
    // The loop crosses the one-way side southwards, so the point at its
    // western end, the lower right corner of the cell (2, 1), is inside. The
    // upper left corner of that cell is inside as well, by the line that
    // comes down the left edge. With two opposite corners on the same side
    // of the loop, the loop cuts off one of the other two: they differ.
    //
    // From the lower left corner the known marks lead round below and to the
    // right of the one-way side, over one line, three crosses, two lines and
    // one cross, to the point (2, 3): it differs from that corner too. So it
    // is on the same side as the upper right corner, its neighbour, and the
    // side between the two is not crossed.
    //
    // Without a direction this cannot happen: the two corners that the rule
    // relates then lie on different sides of a closed chain of known marks,
    // and no undecided side joins what is known about them.
    let grid = Grid::new(6);
    let position = example(
        &[
            "o-o.o.o.o-o", //
            "| . . . . |", //
            "oxo.o.o.o.o", //
            "| . . x . .", //
            "o.o.o.o-o.o", //
            ". . | . . .", //
            "o-o.o.o-o.o", //
            ". x x x . .", //
            "o.o-o.o.o.o", //
            "| . . . . |", //
            "o-o.o.o.o-o", //
        ],
        vec![Clue::OneWay {
            side: grid.h_side(2, 2),
            forward: true,
        }],
    );
    let step = position.expect(
        Technique::CornerAudit,
        Some(SubKind::Bank),
        &[(H, 1, 2, Cross)],
    );
    assert_eq!(step.focus.points, [grid.point(2, 2), grid.point(2, 3)]);
}

#[test]
fn cell_patterns() {
    // Crossing the one-way side eastwards needs the point below it inside
    // and the point above it outside. With the line below the cell (1, 1)
    // and its inside corner on the upper left, all four sides of the cell
    // would then be crossed.
    let grid = Grid::new(4);
    let position = example(
        &[
            "o-o.o-o", //
            "| . . |", //
            "o.o.o.o", //
            ". | . .", //
            "o.o.o.o", //
            "| . . |", //
            "o-o.o-o", //
        ],
        vec![Clue::OneWay {
            side: grid.v_side(1, 1),
            forward: true,
        }],
    );
    let step = position.expect(Technique::CellPatterns, None, &[(V, 1, 1, Cross)]);
    assert_eq!(step.focus.cells, [grid.cell(1, 1)]);
    assert_eq!(step.focus.points.len(), 4);
}

#[test]
fn block_patterns_round_a_post() {
    // Three of the four sides at the 3 are crossed. Were it the side above
    // it, the top row would be one line and both sides beside the 3 would
    // be left out. So the loop dips below the 3: down, across and up again.
    let position = example(
        &[
            "o-o.o-o", //
            "| .3. |", //
            "o.o.o.o", //
            ". . . .", //
            "o.o.o.o", //
            "| . . |", //
            "o-o.o-o", //
        ],
        vec![],
    );
    let step = position.expect(
        Technique::BlockPatterns,
        None,
        &[
            (V, 0, 1, Cross),
            (H, 0, 1, Line),
            (H, 0, 2, Line),
            (V, 1, 1, Line),
            (V, 1, 0, Cross),
            (V, 1, 2, Cross),
            (H, 1, 1, Cross),
            (H, 1, 2, Cross),
        ],
    );
    assert_eq!(step.focus.cells, [1, 2, 5, 6]);
    assert_eq!(step.focus.points.len(), 9);
}

#[test]
fn two_ways_in() {
    // Two sides join the upper half of the board to the lower half.
    let position = example(
        &[
            "o-o.o-o", //
            "| . . |", //
            "o.o-o.o", //
            ". x x .", //
            "o.o-o.o", //
            "| . . |", //
            "o-o.o-o", //
        ],
        vec![],
    );
    let grid = position.grid();
    let step = position.expect(
        Technique::TwoWaysIn,
        None,
        &[(H, 1, 0, Line), (H, 1, 3, Line)],
    );
    // The focus is one of the two parts with the sides that join them.
    assert_eq!(step.focus.sides, [grid.h_side(1, 0), grid.h_side(1, 3)]);
    assert_eq!(step.focus.cells, [0, 1, 2, 3, 4, 5, 6, 7]);
}

#[test]
fn colour_count_of_a_rectangle() {
    // The columns 1 and 2 of the three upper rows hold three dark and three
    // light cells, so the loop leaves this block as often from a dark cell as
    // from a light one. Two lines leave it to the left, both from light
    // cells. So two leave it from dark cells, by the only two sides that are
    // open there, and no other from a light cell.
    let position = example(
        &[
            "o-o.o.o.o-o", //
            "| . . . . |", //
            "oxo-o.o.o.o", //
            "| . . . . .", //
            "o-o.oxo.o.o", //
            "x . . . . .", //
            "o-o.o.o.o.o", //
            "| . . . . .", //
            "oxo-o.o.o.o", //
            "| . . . . |", //
            "o-o.o.o.o-o", //
        ],
        vec![],
    );
    let grid = position.grid();
    let step = position.expect(
        Technique::ColourCount,
        Some(SubKind::Rectangle),
        &[
            (V, 0, 2, Line),
            (H, 2, 2, Line),
            (V, 1, 2, Cross),
            (H, 2, 1, Cross),
        ],
    );
    // The focus is the block with the sides that lead out of it and are not
    // closed: the two lines and the four sides the step decides.
    assert_eq!(step.focus.cells, [1, 2, 7, 8, 13, 14]);
    assert_eq!(
        step.focus.sides,
        [
            grid.v_side(0, 0),
            grid.v_side(0, 2),
            grid.v_side(1, 2),
            grid.v_side(2, 0),
            grid.h_side(2, 1),
            grid.h_side(2, 2)
        ]
    );
    assert!(step.focus.clues.is_empty());
}

#[test]
fn colour_count_of_a_lake() {
    // The lake of 3x3 cells has five dark cells and four light ones: the
    // loop enters it at a dark cell and leaves it at a dark cell.
    let grid = Grid::new(6);
    let lake = (0..3)
        .flat_map(|r| (0..3).map(move |c| grid.cell(r, c)))
        .collect();
    let position = example(
        &[
            "o-o.o.o.o-o", //
            "| . . . . |", //
            "o.o.o.o.o.o", //
            ". . . . . .", //
            "o.o.o.o.o.o", //
            ". . . . . .", //
            "o.o.o.o.o.o", //
            ". . . . . .", //
            "o.o.o.o.o.o", //
            "| . . . . |", //
            "o-o.o.o.o-o", //
        ],
        vec![Clue::Lake { cells: lake }],
    );
    let step = position.expect(
        Technique::ColourCount,
        Some(SubKind::Lake),
        &[(V, 1, 2, Cross), (H, 2, 1, Cross)],
    );
    assert_eq!(step.focus.clues, [0]);
    assert_eq!(step.focus.cells, [0, 1, 2, 6, 7, 8, 12, 13, 14]);
    assert_eq!(step.focus.sides.len(), 6);
}

#[test]
fn colour_count_of_a_band_with_a_line_count() {
    // The grid line under the two upper rows is crossed twice. The rows hold
    // as many dark cells as light ones, so one crossing is at a dark cell and
    // one at a light cell; the known one is at a light cell.
    let position = example(
        &[
            "o-o.o-o", //
            "| . . |", //
            "o.o.o.o", //
            ". . | .", //
            "o.o.o.o", //
            "| . . |", //
            "o-o.o-o", //
        ],
        vec![Clue::LineCount {
            vertical: false,
            index: 2,
            n: 2,
        }],
    );
    let step = position.expect(
        Technique::ColourCount,
        Some(SubKind::Band),
        &[(H, 1, 0, Cross)],
    );
    assert_eq!(step.focus.cells, [0, 1, 2, 3, 4, 5, 6, 7]);
    assert_eq!(step.focus.sides.len(), 4);
    // Without the line count the dark exits could both be used, with the
    // light one: the step rests on it.
    assert_eq!(step.focus.clues, [0]);
}

#[test]
fn a_band_names_its_line_count_only_where_it_proves_more_with_it() {
    // The two upper rows hold six dark and six light cells, and the grid
    // line under them is crossed four times. One crossing at a light cell is
    // known and one side at a dark cell is closed.
    let count = Clue::LineCount {
        vertical: false,
        index: 2,
        n: 4,
    };
    let rows: Vec<usize> = (0..12).collect();
    let band_step = |picture: &[&str]| {
        let position = example(picture, vec![count.clone()]);
        all_steps(&position.puzzle, &position.marks, Technique::ColourCount)
            .expect("the position has a solution")
            .into_iter()
            .find(|step| step.focus.cells == rows)
            .expect("the two upper rows have a step")
    };
    let grid = Grid::new(6);
    let proved = |step: &Step| -> Vec<(SideId, Mark)> {
        let marks = step.marks.iter();
        marks
            .map(|deduction| (deduction.side, deduction.mark))
            .collect()
    };

    // Of four crossings two are at dark cells, as many as at light cells,
    // and only two sides at dark cells are left: both are lines. That takes
    // the number of the grid line: by the colours alone, one crossing at a
    // dark cell would do.
    let step = band_step(&[
        "o.o.o.o.o.o", //
        ". . . . . .", //
        "o.o.o.o.o.o", //
        "| . . x . .", //
        "o.o.o.o.o.o", //
        ". . . . . .", //
        "o.o.o.o.o.o", //
        ". . . . . .", //
        "o.o.o.o.o.o", //
        ". . . . . .", //
        "o.o.o.o.o.o", //
    ]);
    assert_eq!(step.kind, Some(SubKind::Band));
    assert_eq!(
        proved(&step),
        [(grid.h_side(1, 1), Line), (grid.h_side(1, 5), Line)]
    );
    assert_eq!(step.focus.clues, [0]);

    // With a second crossing known at a light cell the colours alone ask for
    // two crossings at dark cells, and then leave none for the last side at
    // a light cell: this step does not rest on the number.
    let step = band_step(&[
        "o.o.o.o.o.o", //
        ". . . . . .", //
        "o.o.o.o.o.o", //
        "| . . x | .", //
        "o.o.o.o.o.o", //
        ". . . . . .", //
        "o.o.o.o.o.o", //
        ". . . . . .", //
        "o.o.o.o.o.o", //
        ". . . . . .", //
        "o.o.o.o.o.o", //
    ]);
    assert_eq!(step.kind, Some(SubKind::Band));
    assert_eq!(
        proved(&step),
        [
            (grid.h_side(1, 1), Line),
            (grid.h_side(1, 2), Cross),
            (grid.h_side(1, 5), Line)
        ]
    );
    assert!(step.focus.clues.is_empty());
}

#[test]
fn colour_count_of_a_cut() {
    // Three sides lead out of the eight cells in the upper left, the 3x3
    // block without its lower right cell: two at dark cells and one, below
    // the cell (2, 1), at a light cell. Four dark and four light cells are
    // left once at each colour.
    let position = example(
        &[
            "o-o.o.o.o-o", //
            "| . | . . |", //
            "oxo-oxo.o.o", //
            "| . x . . .", //
            "o.oxo-o.o.o", //
            ". . | . . .", //
            "o.o.o.o.o.o", //
            ". . . . . .", //
            "o.o.o.o.o.o", //
            "| . . . . |", //
            "o-o.o.o.o-o", //
        ],
        vec![],
    );
    let grid = position.grid();
    let step = position.expect(
        Technique::ColourCount,
        Some(SubKind::Cut),
        &[(H, 2, 1, Line)],
    );
    assert_eq!(
        step.focus.sides,
        [grid.v_side(0, 2), grid.h_side(2, 0), grid.h_side(2, 1)]
    );
    assert_eq!(step.focus.cells, [0, 1, 2, 6, 7, 8, 12, 13]);
}

#[test]
fn wide_patterns() {
    // Were the point below the cells (1, 0) and (1, 1) outside, the loop
    // would turn right in (1, 0), run on through (1, 1) and (1, 2) and close
    // round the six cells of the block. So that point is inside.
    let position = example(
        &[
            "o-o.o.o-o", //
            "| . | . |", //
            "o.o.o.o.o", //
            ". . . . .", //
            "o.o-o.o.o", //
            "|   . . .", //
            "o # o.o.o", //
            "|   . . |", //
            "o-o-o.o-o", //
        ],
        vec![],
    );
    let step = position.expect(
        Technique::WidePatterns,
        None,
        &[(V, 1, 0, Cross), (H, 1, 0, Line), (H, 1, 1, Line)],
    );
    assert_eq!(step.focus.cells, [0, 1, 2, 5, 6, 7]);
    assert_eq!(step.focus.points.len(), 12);
}

#[test]
fn what_if_1() {
    let position = example(
        &[
            "o-o-o.o-o", //
            "| x . . |", //
            "o.o.o.o.o", //
            ". .   . .", //
            "o.o # o.o", //
            ". .   . .", //
            "o.o.o.o.o", //
            "| . | . |", //
            "o-o.o.o-o", //
        ],
        vec![],
    );
    let step = position.expect(Technique::WhatIf1, None, &[(V, 3, 0, Cross)]);
    position.expect_depth(&step, 1);
}

#[test]
fn what_if_2() {
    let position = example(
        &[
            "o-o.o.o-o", //
            "| . | . |", //
            "o.o.o.o.o", //
            ". . . . .", //
            "o.o.o.o.o", //
            ". . .   |", //
            "o.o.o # o", //
            "| . .   |", //
            "o-o.o-o-o", //
        ],
        vec![],
    );
    let step = position.expect(Technique::WhatIf2, None, &[(H, 1, 3, Line)]);
    position.expect_depth(&step, 2);
}

#[test]
fn what_if_4() {
    let position = example(
        &[
            "o-o.o.o.o-o", //
            "| . . . . |", //
            "o.o.o.o.o.o", //
            ". . . . . .", //
            "o.o.o.o.o.o", //
            ". . . . . .", //
            "o.o.o.o.o-o", //
            ". x . . . .", //
            "o.o-o.o.o.o", //
            "| . . x x |", //
            "o-o.o-o-o-o", //
        ],
        vec![],
    );
    let step = position.expect(Technique::WhatIf4, None, &[(H, 3, 3, Line)]);
    position.expect_depth(&step, 4);
}

#[test]
fn what_if_deep() {
    let position = example(
        &[
            "o-o.o-oxo-o", //
            "| . . | | |", //
            "o.o.oxoxoxo", //
            ". . . | | |", //
            "o.o.o.o.oxo", //
            "| . . . . |", //
            "o-o.o.o.o.o", //
            "x . . | . .", //
            "o-o.o.o.o.o", //
            "| x . . . |", //
            "o-o-o.o.o-o", //
        ],
        vec![],
    );
    let step = position.expect(Technique::WhatIfDeep, None, &[(V, 2, 2, Cross)]);
    position.expect_depth(&step, 5);
}

#[test]
fn an_arrow_gives_a_line_and_a_direction() {
    // The arrow in (2, 1) points east: the side is a line from the start,
    // and the loop travels eastwards over it. The point above the side is on
    // the left of that, outside; the point below it is inside and the side
    // from there down to the frame is crossed.
    let grid = Grid::new(4);
    let position = example(
        &[
            "o-o.o-o", //
            "| . . |", //
            "o.o.o.o", //
            ". . . .", //
            "o.o.o.o", //
            "| . . |", //
            "o-o.o-o", //
        ],
        vec![Clue::Arrow {
            cell: grid.cell(2, 1),
            dir: Dir::E,
        }],
    );
    position.expect(Technique::Flow, Some(SubKind::Bank), &[(V, 3, 1, Line)]);
    let solved = trace_from(&position.puzzle, &position.marks, Technique::Flow);
    assert_ne!(solved.outcome, Outcome::Contradiction);
}
