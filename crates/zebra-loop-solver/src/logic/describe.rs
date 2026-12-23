//! Steps in plain English.

use zebra_loop_core::{CellId, Grid, Line, Mark, Puzzle, SideId};

use super::step::{Area, Boundary, Case, Colour, Conflict, Crossings, Half, Reason, Step};

/// Says in one or more plain sentences why a step holds and what it marks, with
/// the numbers of its reason. `puzzle` is the one that the step was taken on.
///
/// Rows and columns are counted from 1, and `r2c3` is the cell in row 2 and
/// column 3.
pub fn describe(step: &Step, puzzle: &Puzzle) -> String {
    let grid = puzzle.grid();
    let cell = |id| cell_name(grid, id);
    let side = |id| side_name(grid, id);
    // How a loop that is closed too early is described.
    let misses = |cells: usize| {
        let missed = puzzle.n_open() - cells;
        format!("a loop of {cells} cells and miss the other {missed}")
    };
    match &step.reason {
        Reason::FullCell { cell: id } => format!(
            "{} has its two lines, so {}.",
            cell(*id),
            open_sides(step.marks.len(), "its", Case::Reached)
        ),
        Reason::TwoOpenSides { cell: id } => format!(
            "The loop can leave {} on two sides only, so both are lines.",
            cell(*id)
        ),
        Reason::NoEarlyLoop {
            ends: [a, b],
            chain,
            ..
        } => format!(
            "{} and {} are the ends of a chain of lines. A line between them would close {}, so \
             there is a cross.",
            cell(*a),
            cell(*b),
            misses(chain.len())
        ),
        Reason::LineCount {
            line,
            count,
            drawn,
            open,
            case,
        } => format!(
            "The {} has the count {count}. {}",
            line_name(*line),
            tally(*drawn, *open, *case, "on it")
        ),
        Reason::RowCount {
            column,
            index,
            cells,
            before,
            after,
            joins,
            drawn,
            open,
            case,
        } => {
            let (name, sides) = if *column {
                ("column", ["on its left", "on its right"])
            } else {
                ("row", ["above it", "below it"])
            };
            let crossed = |boundary: &Boundary, side: &str| match boundary {
                Boundary::Frame => format!("never crosses the frame {side}"),
                Boundary::Crossed(count) => {
                    format!("crosses the grid line {side} {}", times(*count))
                }
            };
            let have = if *cells == 1 { "has" } else { "have" };
            // The lines that the loop needs: some of them may be drawn, or none.
            let inside = match *joins {
                0 => {
                    let crosses = open_sides(*open, "the", *case);
                    format!("no line belongs inside the {name}, and {crosses}.")
                }
                joins => {
                    let belong = if joins == 1 { "belongs" } else { "belong" };
                    let so_far = tally(*drawn, *open, *case, "there");
                    let lines = count_of(joins, "line");
                    format!("{lines} {belong} inside the {name}. {so_far}")
                }
            };
            format!(
                "The {} in {name} {} {have} two lines each, and the loop {} and {}. So {inside}",
                count_of(*cells, "open cell"),
                index + 1,
                crossed(before, sides[0]),
                crossed(after, sides[1]),
            )
        }
        Reason::WaysThrough {
            cell: id,
            side: third,
            ends: [a, b],
            chain,
        } => format!(
            "Two of the three open sides of {} lead to {} and {}, the ends of a chain of lines. \
             Taking both would close {}, so there is a line {}.",
            cell(*id),
            cell(*a),
            cell(*b),
            misses(chain.len() + 1),
            side(*third)
        ),
        Reason::TwoWaysIn {
            sides: [a, b],
            part,
        } => format!(
            "The part of the board with {} has {} and only two ways to the other {}: {} and {}. \
             The loop goes in by one and out by the other, so both are lines.",
            cell(part[0]),
            count_of(part.len(), "cell"),
            puzzle.n_open() - part.len(),
            side(*a),
            side(*b)
        ),
        Reason::LineColours {
            line,
            count,
            half,
            dark,
            light,
            colour,
            need,
            drawn,
            open,
            case,
        } => {
            let half = match (half, line.vertical) {
                (Half::Before, true) => "left of",
                (Half::After, true) => "right of",
                (Half::Before, false) => "above",
                (Half::After, false) => "below",
            };
            format!(
                "The part of the board {half} the {} has {}. Every line joins a dark cell and a \
                 light one, so {need} of the {count} crossings of that grid line {} at the \
                 {colour} cells there. {}",
                line_name(*line),
                dark_and_light(*dark, *light),
                if *need == 1 { "is" } else { "are" },
                tally(*drawn, *open, *case, "at them"),
                colour = colour_name(*colour),
            )
        }
        Reason::AreaColours {
            area,
            dark,
            light,
            at_dark,
            at_light,
        } => area_colours(grid, area, [*dark, *light], [*at_dark, *at_light]),
        Reason::WhatIf {
            side: id,
            assumed,
            rounds,
            conflict,
        } => {
            let (assumed, proved) = match assumed {
                Mark::Line => ("a line", "a cross"),
                _ => ("a cross", "a line"),
            };
            let marks: Vec<String> = rounds.iter().map(|round| round.len().to_string()).collect();
            let after = match &marks[..] {
                [] => "at once".to_string(),
                [only] => format!(
                    "after 1 round of easy steps, of which {only} {}",
                    if only == "1" {
                        "mark matters"
                    } else {
                        "marks matter"
                    }
                ),
                [first @ .., last] => format!(
                    "after {} rounds of easy steps, of which {} and {last} marks matter",
                    marks.len(),
                    first.join(", ")
                ),
            };
            format!(
                "Suppose there is {assumed} {}. Then, {after}, {}. So there is {proved}.",
                side(*id),
                conflict_clause(puzzle, conflict)
            )
        }
    }
}

fn area_colours(grid: Grid, area: &Area, cells: [usize; 2], at: [Crossings; 2]) -> String {
    let area = match area {
        Area::Rectangle {
            top,
            left,
            bottom,
            right,
        } => {
            let corner = |r, c| cell_name(grid, grid.cell(r, c));
            format!(
                "The rectangle from {} to {}",
                corner(*top, *left),
                corner(*bottom, *right)
            )
        }
        Area::Cells(part) => format!("The part of the board with {}", cell_name(grid, part[0])),
    };
    let [dark, light] = cells;
    let rule = if dark == light {
        let once = if at.iter().all(|at| (at.need, at.drawn) == (1, 0)) {
            // Without this no line at all would do as well.
            ", and at least one each, since the loop has to get in and out"
        } else {
            ""
        };
        format!("as many lines leave it at dark cells as at light ones{once}")
    } else {
        let (more, fewer) = if dark > light {
            ("dark", "light")
        } else {
            ("light", "dark")
        };
        format!(
            "{} more lines leave it at {more} cells than at {fewer} ones",
            2 * dark.abs_diff(light)
        )
    };
    let [at_dark, at_light] = at;
    let so_far = |at: Crossings| lines_and_open_sides(at.drawn, at.open);
    let decided: Vec<String> = [(at_dark, "dark"), (at_light, "light")]
        .into_iter()
        .filter_map(|(at, colour)| {
            let what = open_sides(at.open, "the", at.case?);
            // "the open side is a line": the cells go in between.
            let verb = if at.open == 1 { " is " } else { " are " };
            Some(what.replacen(verb, &format!(" at the {colour} cells{verb}"), 1))
        })
        .collect();
    let needed = [
        match at_dark.need {
            0 => "no line".to_string(),
            need => count_of(need, "line"),
        },
        match at_light.need {
            0 => "none".to_string(),
            need => need.to_string(),
        },
    ];
    format!(
        "{area} has {}. Every line joins a dark cell and a light one, so {rule}. With {} at its \
         dark cells and {} at its light ones, that takes {} at dark cells and {} at light ones, \
         so {}.",
        dark_and_light(dark, light),
        so_far(at_dark),
        so_far(at_light),
        needed[0],
        needed[1],
        decided.join(" and ")
    )
}

fn conflict_clause(puzzle: &Puzzle, conflict: &Conflict) -> String {
    let cell = |id| cell_name(puzzle.grid(), id);
    match conflict {
        Conflict::TooManyLines { cell: id, lines } => format!("{} has {lines} lines", cell(*id)),
        Conflict::TooFewSides { cell: id, left } => {
            let left = match left {
                0 => "no side".to_string(),
                _ => format!("only {}", count_of(*left, "side")),
            };
            format!("{} has {left} left for its two lines", cell(*id))
        }
        Conflict::CountExceeded { line, count, drawn } => format!(
            "there {} on the {}, which has the count {count}",
            are(*drawn, "line"),
            line_name(*line)
        ),
        Conflict::CountOutOfReach {
            line,
            count,
            drawn,
            open,
        } => {
            let there = match (drawn, open) {
                (0, 1..) => format!("no line yet and only {}", count_of(*open, "open side")),
                (0, 0) => lines_and_open_sides(0, 0),
                _ => format!("only {}", lines_and_open_sides(*drawn, *open)),
            };
            let line = line_name(*line);
            format!("the {line} has the count {count}, but {there}")
        }
        Conflict::EarlyLoop { cells } => format!(
            "a loop of {} cells through {} is closed and misses the other {}",
            cells.len(),
            cell(cells[0]),
            puzzle.n_open() - cells.len()
        ),
    }
}

// ----- names and numbers -----

fn cell_name(grid: Grid, cell: CellId) -> String {
    let (r, c) = grid.cell_rc(cell);
    format!("r{}c{}", r + 1, c + 1)
}

fn side_name(grid: Grid, side: SideId) -> String {
    let (a, b) = grid.side_cells(side);
    format!("between {} and {}", cell_name(grid, a), cell_name(grid, b))
}

fn line_name(Line { vertical, index }: Line) -> String {
    let (kind, along) = if vertical {
        ("vertical", "columns")
    } else {
        ("horizontal", "rows")
    };
    format!("{kind} grid line between {along} {index} and {}", index + 1)
}

fn colour_name(colour: Colour) -> &'static str {
    match colour {
        Colour::Dark => "dark",
        Colour::Light => "light",
    }
}

/// "1 line", "2 lines".
fn count_of(count: usize, what: &str) -> String {
    let s = if count == 1 { "" } else { "s" };
    format!("{count} {what}{s}")
}

/// "3 dark and 4 light cells", "no dark and 1 light cell".
fn dark_and_light(dark: usize, light: usize) -> String {
    let number = |count| match count {
        0 => "no".to_string(),
        _ => count.to_string(),
    };
    // The noun goes with the number next to it, or with the only one there is.
    let one = light == 1 || (dark, light) == (1, 0);
    let cells = if one { "cell" } else { "cells" };
    format!("{} dark and {} light {cells}", number(dark), number(light))
}

/// "is 1 line", "are 2 lines".
fn are(count: usize, what: &str) -> String {
    let verb = if count == 1 { "is" } else { "are" };
    format!("{verb} {}", count_of(count, what))
}

/// "1 time", "2 times".
fn times(count: usize) -> String {
    count_of(count, "time")
}

/// "its open side is a cross", "the 2 open sides are lines".
fn open_sides(count: usize, whose: &str, case: Case) -> String {
    let (one, several) = match case {
        Case::Reached => ("a cross", "crosses"),
        Case::NeedsAll => ("a line", "lines"),
    };
    match count {
        1 => format!("{whose} open side is {one}"),
        _ => format!("{whose} {count} open sides are {several}"),
    }
}

/// "2 lines and 1 open side", "no line yet and 2 open sides", "1 line and no open side
/// left".
fn lines_and_open_sides(drawn: usize, open: usize) -> String {
    let lines = match (drawn, open) {
        (0, 0) => "no line".to_string(),
        (0, _) => "no line yet".to_string(),
        _ => count_of(drawn, "line"),
    };
    match open {
        0 => format!("{lines} and no open side left"),
        _ => format!("{lines} and {}", count_of(open, "open side")),
    }
}

/// The lines so far and the open sides in some place, and what they come to. If all
/// lines are there and there are none, then none is needed.
fn tally(drawn: usize, open: usize, case: Case, place: &str) -> String {
    let lines = are(drawn, "line");
    let left = count_of(open, "open side");
    let so_far = match (case, drawn) {
        (Case::Reached, 0) => format!("No line is needed {place}"),
        (Case::Reached, _) => format!("There {lines} {place} already"),
        (Case::NeedsAll, 0) => {
            let verb = if open == 1 { "is" } else { "are" };
            format!("There is no line {place} yet, and {left} {verb} left")
        }
        (Case::NeedsAll, _) => format!("There {lines} {place} so far and {left} left"),
    };
    format!("{so_far}, so {}.", open_sides(open, "the", case))
}
