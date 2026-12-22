//! `line-colours`: at which cells the loop crosses a counted grid line.
//!
//! Take the cells between the grid line and the frame, on either side of it.
//! Each of them has two lines, and every line between two of them joins a dark
//! one and a light one. So the lines across the grid line at their dark cells
//! are two more, for every dark cell that they have more than light ones, than
//! those at their light cells. Together the two numbers are the count.

use zebra_loop_core::{Grid, Line, Puzzle, SideId};

use super::{Found, fill, open_sides, tally};
use crate::engine::{Contradiction, Counter, State};
use crate::logic::ladder::Technique;
use crate::logic::step::{Case, Colour, Half, Reason, Step};

const COLOURS: [Colour; 2] = [Colour::Dark, Colour::Light];

/// Places: the grid lines with a count, in the order of `Grid::lines`, and for
/// each the dark cells before the light ones.
pub(super) fn steps(state: &State) -> impl Iterator<Item = Found> + '_ {
    let cells = CellCounts::of(state.puzzle());
    state.counters().flat_map(move |counter| {
        let half = cells.smaller_half(counter.line);
        COLOURS.map(|colour| {
            let found = read(state, &counter, half, colour)?;
            Ok(found.map(|(case, reason)| {
                let sides = sides_at(state.grid(), counter.line, half.0, colour);
                Step {
                    technique: Technique::LineColours,
                    marks: open_sides(state, sides, case.mark()),
                    reason,
                }
            }))
        })
    })
}

/// Marks the sides on every counted grid line that has something to mark.
pub(super) fn apply(state: &mut State) -> Result<bool, Contradiction> {
    let cells = CellCounts::of(state.puzzle());
    let mut progress = false;
    for index in 0..state.n_counters() {
        let line = state.counter(index).line;
        let half = cells.smaller_half(line);
        for colour in COLOURS {
            if let Some((case, _)) = read(state, &state.counter(index), half, colour)? {
                let sides = sides_at(state.grid(), line, half.0, colour);
                progress |= fill(state, sides, case.mark());
            }
        }
    }
    Ok(progress)
}

/// `None` if nothing follows. A number of crossings that the colour has already
/// exceeded or cannot reach is a contradiction.
fn read(
    state: &State,
    counter: &Counter<'_>,
    (half, Cells { dark, light }): (Half, Cells),
    colour: Colour,
) -> Result<Option<(Case, Reason)>, Contradiction> {
    let surplus = match colour {
        Colour::Dark => dark as isize - light as isize,
        Colour::Light => light as isize - dark as isize,
    };
    let need = (counter.count / 2) as isize + surplus;
    let sides = sides_at(state.grid(), counter.line, half, colour);
    let (drawn, open) = tally(state, sides);
    let case = Case::of(need, drawn, open)?;
    Ok(case.map(|case| {
        let reason = Reason::LineColours {
            line: counter.line,
            count: counter.count,
            half,
            dark,
            light,
            colour,
            // Not below `drawn`, or `Case::of` had refused it.
            need: need as usize,
            drawn,
            open,
            case,
        };
        (case, reason)
    }))
}

/// The sides on `line` whose cell in `half` has the given colour.
fn sides_at(grid: Grid, line: Line, half: Half, colour: Colour) -> impl Iterator<Item = SideId> {
    grid.line_sides(line).filter(move |&side| {
        let (before, after) = grid.side_cells(side);
        let cell = match half {
            Half::Before => before,
            Half::After => after,
        };
        grid.is_dark(cell) == (colour == Colour::Dark)
    })
}

/// Numbers of open cells by colour.
#[derive(Clone, Copy, Default)]
struct Cells {
    dark: usize,
    light: usize,
}

impl Cells {
    fn total(self) -> usize {
        self.dark + self.light
    }
}

/// The open cells before every grid line. Entry `index` of a table counts the
/// cells of the columns (or rows) below `index`, and the last one all cells.
struct CellCounts {
    columns: Vec<Cells>,
    rows: Vec<Cells>,
}

impl CellCounts {
    fn of(puzzle: &Puzzle) -> CellCounts {
        let grid = puzzle.grid();
        let n = grid.n();
        let sum_up = |cell_at: &dyn Fn(usize, usize) -> usize| {
            let mut sum = Cells::default();
            let mut table = vec![sum];
            for index in 0..n {
                for k in 0..n {
                    let cell = cell_at(index, k);
                    if puzzle.is_open(cell) {
                        if grid.is_dark(cell) {
                            sum.dark += 1;
                        } else {
                            sum.light += 1;
                        }
                    }
                }
                table.push(sum);
            }
            table
        };
        CellCounts {
            columns: sum_up(&|column, k| grid.cell(k, column)),
            rows: sum_up(&|row, k| grid.cell(row, k)),
        }
    }

    /// The half of the board along `line` with fewer open cells, `Before` if both
    /// have as many, and its cells.
    fn smaller_half(&self, line: Line) -> (Half, Cells) {
        let table = if line.vertical {
            &self.columns
        } else {
            &self.rows
        };
        let before = table[line.index];
        let all = table[table.len() - 1];
        let after = Cells {
            dark: all.dark - before.dark,
            light: all.light - before.light,
        };
        if before.total() <= after.total() {
            (Half::Before, before)
        } else {
            (Half::After, after)
        }
    }
}
