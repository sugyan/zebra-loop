//! `area-colours`: at which cells the loop leaves an area.
//!
//! Every cell of an area has two lines, and every line between two of them joins
//! a dark one and a light one. So the lines across the outline of the area at its
//! dark cells are two more, for every dark cell that it has more than light ones,
//! than those at its light cells. And the loop has to enter an area and to leave
//! it, unless it holds no open cell or all of them, so there are two lines across
//! the outline at least. Together with the marks on the outline this can leave a
//! single pair of numbers.
//!
//! The areas are the rectangles of cells, and the smaller part of every cut of two
//! or three sides. One kind of rectangle is left out: a band of full rows or
//! columns with a count on every grid line that bounds it, so that the number of
//! lines across its whole outline is known. It would say nothing new. For each of
//! its one or two grid lines `line-colours` knows how many lines cross it at dark
//! cells, and how many at light ones. Where each of these numbers is neither
//! reached nor needs all the open sides that are left for it, the sums for the
//! band are not reached either, nor do they need all the open sides.

use zebra_loop_core::{CellId, Grid, Line, Mark, SideId};

use super::Found;
use crate::engine::{Contradiction, State};
use crate::logic::cuts::{Cuts, Splitter};
use crate::logic::ladder::Technique;
use crate::logic::step::{Area, Case, Crossings, Reason, Step};

/// Places: the areas by the number of their open cells. Among those of one size
/// the rectangles come first, by top row, left column, bottom row and right
/// column, then the cuts by their sides, of which there are two or three.
///
/// A contradiction at any place comes before all steps, since the areas have to
/// be looked at before they can be put in order. A board with more open cells of
/// one colour is one as well: it is an area without an outline.
pub(super) fn steps(state: &State) -> impl Iterator<Item = Found> + '_ {
    let (broken, settled) = match every_area(state) {
        Ok(settled) => (None, settled),
        Err(contradiction) => (Some(Err(contradiction)), Vec::new()),
    };
    let steps = settled.into_iter().map(|settled| {
        Ok(Some(Step {
            technique: Technique::AreaColours,
            marks: settled.marks(state),
            reason: Reason::AreaColours {
                area: settled.area,
                dark: settled.cells[DARK],
                light: settled.cells[LIGHT],
                at_dark: settled.crossings[DARK],
                at_light: settled.crossings[LIGHT],
            },
        }))
    });
    broken.into_iter().chain(steps)
}

/// Marks the outlines of the rectangles that have something to mark, or, if there
/// is none, those of the cuts.
pub(super) fn apply(state: &mut State) -> Result<bool, Contradiction> {
    check_board(state)?;
    let mut settled = Vec::new();
    rectangles(state, |_, area| settled.push(area))?;
    if settled.is_empty() {
        cuts(state, |_, area| settled.push(area))?;
    }
    for area in &settled {
        for (side, mark) in area.marks(state) {
            state.set(side, mark);
        }
    }
    Ok(!settled.is_empty())
}

// Pairs of numbers about dark and about light cells are arrays.
const DARK: usize = 0;
const LIGHT: usize = 1;

fn colour_of(grid: Grid, cell: CellId) -> usize {
    if grid.is_dark(cell) { DARK } else { LIGHT }
}

/// An area on whose outline the marks decide open sides.
struct Settled {
    area: Area,
    /// The open cells of the area.
    cells: [usize; 2],
    crossings: [Crossings; 2],
}

impl Settled {
    /// The marks on the open sides of the outline, by ascending side.
    fn marks(&self, state: &State) -> Vec<(SideId, Mark)> {
        let grid = state.grid();
        let marks = state.unknown_sides().filter_map(|side| {
            let (a, b) = grid.side_cells(side);
            let inner = match (self.area.contains(grid, a), self.area.contains(grid, b)) {
                (true, false) => a,
                (false, true) => b,
                _ => return None,
            };
            let case = self.crossings[colour_of(grid, inner)].case?;
            Some((side, case.mark()))
        });
        marks.collect()
    }
}

/// The rank of an area among those with as many cells: rectangles before cuts,
/// then the corners of the one and the sides of the other.
type Rank = (bool, Vec<usize>);

/// Every area that has a step, in the order of the places.
fn every_area(state: &State) -> Result<Vec<Settled>, Contradiction> {
    check_board(state)?;
    let mut found: Vec<((usize, Rank), Settled)> = Vec::new();
    let mut add = |rank, settled: Settled| {
        found.push(((settled.cells.iter().sum(), rank), settled));
    };
    rectangles(state, |[top, left, bottom, right], settled| {
        add((false, vec![top, left, bottom, right]), settled);
    })?;
    cuts(state, |sides, settled| add((true, sides.to_vec()), settled))?;
    found.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(found.into_iter().map(|(_, settled)| settled).collect())
}

/// No line leaves the board, so it has as many dark as light open cells, or no
/// loop.
fn check_board(state: &State) -> Result<(), Contradiction> {
    let grid = state.grid();
    let open = (0..grid.n_cells()).filter(|&cell| state.puzzle().is_open(cell));
    let dark = open.filter(|&cell| grid.is_dark(cell)).count();
    if 2 * dark == state.n_open() {
        Ok(())
    } else {
        Err(Contradiction)
    }
}

// ----- the numbers of one area -----

/// The lines and the open sides among some sides, by the colour of the cell that
/// each has on one side of them.
#[derive(Clone, Copy, Default)]
struct Tally {
    drawn: [u8; 2],
    open: [u8; 2],
}

impl Tally {
    /// Counts a side with this mark at a cell of this colour.
    fn count(&mut self, mark: Mark, colour: usize) {
        match mark {
            Mark::Line => self.drawn[colour] += 1,
            Mark::Unknown => self.open[colour] += 1,
            Mark::Cross => {}
        }
    }

    /// The same sides, seen from the cells across them.
    fn flipped(self) -> Tally {
        let swap = |[dark, light]: [u8; 2]| [light, dark];
        Tally {
            drawn: swap(self.drawn),
            open: swap(self.open),
        }
    }

    fn plus(self, other: Tally) -> Tally {
        let sum = |a: [u8; 2], b: [u8; 2]| [a[DARK] + b[DARK], a[LIGHT] + b[LIGHT]];
        Tally {
            drawn: sum(self.drawn, other.drawn),
            open: sum(self.open, other.open),
        }
    }

    /// What is left without the sides of `other`, which are among these.
    fn minus(self, other: Tally) -> Tally {
        let rest = |a: [u8; 2], b: [u8; 2]| [a[DARK] - b[DARK], a[LIGHT] - b[LIGHT]];
        Tally {
            drawn: rest(self.drawn, other.drawn),
            open: rest(self.open, other.open),
        }
    }
}

/// What the marks on the outline of an area with these cells decide, if they
/// decide an open side. The area is neither empty nor the whole board.
fn read(cells: [usize; 2], outline: Tally) -> Result<Option<[Crossings; 2]>, Contradiction> {
    let surplus = cells[DARK] as isize - cells[LIGHT] as isize;
    let drawn = outline.drawn.map(isize::from);
    let most = [DARK, LIGHT].map(|colour| drawn[colour] + isize::from(outline.open[colour]));
    // With `light` lines at light cells there are `light + 2 * surplus` at dark
    // ones. That is two in all at least, and each number is within its marks.
    let least = drawn[LIGHT].max(drawn[DARK] - 2 * surplus).max(1 - surplus);
    let light = most[LIGHT].min(most[DARK] - 2 * surplus);
    if least > light {
        return Err(Contradiction);
    }
    if least < light {
        // No colour has all of its lines, or needs all of its open sides: one more
        // or one less at both colours would do as well.
        return Ok(None);
    }
    let need = [light + 2 * surplus, light];
    let crossings = |colour: usize| {
        let (drawn, open) = (outline.drawn[colour].into(), outline.open[colour].into());
        let case = Case::of(need[colour], drawn, open)?;
        // Not below `drawn`, or `Case::of` had refused it.
        let need = need[colour] as usize;
        Ok(Crossings {
            need,
            drawn,
            open,
            case,
        })
    };
    let crossings = [crossings(DARK)?, crossings(LIGHT)?];
    let decides = crossings.iter().any(|crossings| crossings.case.is_some());
    Ok(decides.then_some(crossings))
}

// ----- rectangles -----

/// Calls `visit` with the top row, left column, bottom row and right column of
/// every rectangle that has a step.
fn rectangles(
    state: &State,
    mut visit: impl FnMut([usize; 4], Settled),
) -> Result<(), Contradiction> {
    let n = state.grid().n();
    let sums = Sums::of(state);
    // Whether the crossings of a grid line are given, or those of the frame.
    let given = [false, true].map(|vertical| {
        let given = |index| {
            let line = Line { vertical, index };
            index == 0 || index == n || state.puzzle().count(line).is_some()
        };
        (0..=n).map(given).collect::<Vec<bool>>()
    });
    for top in 0..n {
        for left in 0..n {
            for bottom in top..n {
                for right in left..n {
                    let rows = left == 0 && right == n - 1;
                    let columns = top == 0 && bottom == n - 1;
                    if (rows && given[0][top] && given[0][bottom + 1])
                        || (columns && given[1][left] && given[1][right + 1])
                    {
                        continue;
                    }
                    let corners = [top, left, bottom, right];
                    let cells = sums.cells_in(corners);
                    if [0, state.n_open()].contains(&(cells[DARK] + cells[LIGHT])) {
                        continue;
                    }
                    if let Some(crossings) = read(cells, sums.outline(corners))? {
                        let area = Area::Rectangle {
                            top,
                            left,
                            bottom,
                            right,
                        };
                        visit(
                            corners,
                            Settled {
                                area,
                                cells,
                                crossings,
                            },
                        );
                    }
                }
            }
        }
    }
    Ok(())
}

/// Sums over the board that give the numbers of a rectangle without going through
/// its cells and sides.
struct Sums {
    n: usize,
    /// The open cells above and to the left of every grid point.
    cells: Vec<[usize; 2]>,
    /// For every horizontal and every vertical grid line, the frame included: the
    /// first `k` sides on it, for every `k`, at the cells above it or to its left.
    lines: [Vec<Tally>; 2],
}

impl Sums {
    fn of(state: &State) -> Sums {
        let grid = state.grid();
        let n = grid.n();
        let width = n + 1;
        let mut cells = vec![[0; 2]; width * width];
        for cell in 0..grid.n_cells() {
            let (r, c) = grid.cell_rc(cell);
            let at = (r + 1) * width + c + 1;
            for colour in [DARK, LIGHT] {
                cells[at][colour] = cells[at - 1][colour] + cells[at - width][colour]
                    - cells[at - width - 1][colour];
            }
            if state.puzzle().is_open(cell) {
                cells[at][colour_of(grid, cell)] += 1;
            }
        }
        let mut lines = [false, true].map(|_| vec![Tally::default(); width * width]);
        for line in grid.lines() {
            let table = &mut lines[usize::from(line.vertical)];
            for (k, side) in grid.line_sides(line).enumerate() {
                let at = line.index * width + k;
                let (before, _) = grid.side_cells(side);
                table[at + 1] = table[at];
                table[at + 1].count(state.mark(side), colour_of(grid, before));
            }
        }
        Sums { n, cells, lines }
    }

    fn cells_in(&self, [top, left, bottom, right]: [usize; 4]) -> [usize; 2] {
        let at = |r: usize, c: usize| self.cells[r * (self.n + 1) + c];
        let (bottom, right) = (bottom + 1, right + 1);
        [DARK, LIGHT].map(|colour| {
            at(bottom, right)[colour] + at(top, left)[colour]
                - at(top, right)[colour]
                - at(bottom, left)[colour]
        })
    }

    /// The outline by the cells inside. There are no marks on the frame.
    fn outline(&self, [top, left, bottom, right]: [usize; 4]) -> Tally {
        let run = |vertical: bool, index: usize, first: usize, last: usize| {
            let line = &self.lines[usize::from(vertical)][index * (self.n + 1)..];
            line[last + 1].minus(line[first])
        };
        run(false, top, left, right)
            .plus(run(true, left, top, bottom))
            .flipped()
            .plus(run(false, bottom + 1, left, right))
            .plus(run(true, right + 1, top, bottom))
    }
}

// ----- cuts -----

/// Calls `visit` with the sides of every cut of two or three sides that has a
/// step. A board that is in parts, or held together by a single side, is a
/// contradiction.
fn cuts(state: &State, mut visit: impl FnMut(&[SideId], Settled)) -> Result<(), Contradiction> {
    let grid = state.grid();
    let cuts = Cuts::of(state)?;
    let mut splitter = Splitter::new(grid);
    let mut look_at = |cut: &[SideId]| {
        if cut.iter().all(|&side| state.mark(side) != Mark::Unknown) {
            return Ok(());
        }
        let part = splitter.smaller_part(state, cut);
        let mut cells = [0; 2];
        for &cell in part.cells() {
            cells[colour_of(grid, cell)] += 1;
        }
        let mut outline = Tally::default();
        for &side in cut {
            let (a, b) = grid.side_cells(side);
            let inner = if part.contains(a) { a } else { b };
            outline.count(state.mark(side), colour_of(grid, inner));
        }
        if let Some(crossings) = read(cells, outline)? {
            let area = Area::Cells(part.sorted());
            visit(
                cut,
                Settled {
                    area,
                    cells,
                    crossings,
                },
            );
        }
        Ok(())
    };
    for pair in cuts.pairs() {
        look_at(&pair)?;
    }
    for triple in cuts.triples() {
        look_at(&triple)?;
    }
    Ok(())
}
