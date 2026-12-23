//! The sentences of `describe` have every place and every number of the reason they are
//! about, in the right words.

use zebra_loop_core::{CellId, Line, Mark, Puzzle, SideId};
use zebra_loop_solver::logic::{
    Area, Boundary, Case, Colour, Conflict, Consequence, Crossings, Half, LADDER, Reason, Step,
    Technique, describe, next_step, trace,
};

use crate::examples::{
    AREA_COLOURS, DEEP_WHAT_IF, FULL_CELL, LINE_COLOURS, LINE_COUNT, NO_EARLY_LOOP, ROW_COUNT,
    TWO_OPEN_SIDES, TWO_WAYS_IN, WAYS_THROUGH, WHAT_IF,
};
use crate::picture::read;
use crate::support::all_cases;

/// What a sentence has to say, as words that follow each other in it.
struct Facts<'a> {
    puzzle: &'a Puzzle,
    phrases: Vec<String>,
}

/// "1 line", "2 lines".
fn several(count: usize, what: &str) -> String {
    match count {
        1 => format!("1 {what}"),
        _ => format!("{count} {what}s"),
    }
}

impl Facts<'_> {
    fn say(&mut self, phrase: impl Into<String>) {
        self.phrases.push(phrase.into());
    }

    fn name(&self, cell: CellId) -> String {
        let n = self.puzzle.n();
        format!("r{}c{}", cell / n + 1, cell % n + 1)
    }

    fn side(&mut self, side: SideId) {
        let (a, b) = self.puzzle.grid().side_cells(side);
        self.say(format!("between {} and {}", self.name(a), self.name(b)));
    }

    /// A loop through so many cells and the cells that it misses.
    fn misses(&mut self, cells: usize) {
        self.say(format!("a loop of {}", several(cells, "cell")));
        self.say(format!("the other {}", self.puzzle.n_open() - cells));
    }

    /// The lines and the open sides that decide something, `place` between them.
    fn tally(&mut self, drawn: usize, open: usize, case: Case, place: &str) {
        self.say(match (drawn, case) {
            (0, Case::NeedsAll) => format!("There is no line {place} yet"),
            (0, Case::Reached) => format!("No line is needed {place} so"),
            (1, _) => format!("There is 1 line {place}"),
            _ => format!("There are {drawn} lines {place}"),
        });
        self.decided(open, case);
    }

    /// What the open sides are.
    fn decided(&mut self, open: usize, case: Case) {
        self.say(match (case, open) {
            (Case::Reached, 1) => "the open side is a cross".to_string(),
            (Case::Reached, _) => format!("the {open} open sides are crosses"),
            (Case::NeedsAll, 1) => "the open side is a line".to_string(),
            (Case::NeedsAll, _) => format!("the {open} open sides are lines"),
        });
    }

    fn dark_and_light(&mut self, dark: usize, light: usize) {
        let number = |count: usize| match count {
            0 => "no".to_string(),
            _ => count.to_string(),
        };
        let cells = match (dark, light) {
            (_, 1) | (1, 0) => "cell",
            _ => "cells",
        };
        let (dark, light) = (number(dark), number(light));
        self.say(format!("has {dark} dark and {light} light {cells} Every"));
    }
}

/// "vertical grid line between columns 1 and 2".
fn named(line: Line) -> String {
    let (kind, along) = if line.vertical {
        ("vertical", "columns")
    } else {
        ("horizontal", "rows")
    };
    let index = line.index;
    format!("{kind} grid line between {along} {index} and {}", index + 1)
}

/// Lines and open sides that are counted together.
fn counted(drawn: usize, open: usize) -> String {
    let lines = match (drawn, open) {
        (0, 0) => "no line".to_string(),
        (0, _) => "no line yet".to_string(),
        _ => several(drawn, "line"),
    };
    let open = match open {
        0 => "no open side left".to_string(),
        _ => several(open, "open side"),
    };
    format!("{lines} and {open}")
}

/// Every place and every number of a reason in the words around it. Lists of cells
/// are given by their length.
fn facts(puzzle: &Puzzle, step: &Step) -> Vec<String> {
    let mut facts = Facts {
        puzzle,
        phrases: Vec::new(),
    };
    match &step.reason {
        Reason::FullCell { cell } => facts.say(format!("{} has its two", facts.name(*cell))),
        Reason::TwoOpenSides { cell } => {
            facts.say(format!("leave {} on two sides", facts.name(*cell)));
        }
        Reason::NoEarlyLoop { ends, chain, .. } => {
            let [a, b] = ends.map(|cell| facts.name(cell));
            facts.say(format!("{a} and {b} are the ends"));
            facts.misses(chain.len());
        }
        Reason::LineCount {
            line,
            count,
            drawn,
            open,
            case,
        } => {
            facts.say(format!("The {} has the count {count}", named(*line)));
            facts.tally(*drawn, *open, *case, "on it");
        }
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
            let (name, beside) = if *column {
                ("column", ["on its left", "on its right"])
            } else {
                ("row", ["above it", "below it"])
            };
            let cells = several(*cells, "open cell");
            facts.say(format!("The {cells} in {name} {}", index + 1));
            for (boundary, beside) in [before, after].into_iter().zip(beside) {
                facts.say(match boundary {
                    Boundary::Frame => format!("never crosses the frame {beside}"),
                    Boundary::Crossed(count) => {
                        let times = several(*count, "time");
                        format!("crosses the grid line {beside} {times}")
                    }
                });
            }
            match joins {
                0 => {
                    facts.say(format!("So no line belongs inside the {name} and the"));
                    facts.decided(*open, *case);
                }
                1 => facts.say(format!("So 1 line belongs inside the {name}")),
                _ => facts.say(format!("So {joins} lines belong inside the {name}")),
            }
            if *joins > 0 {
                facts.tally(*drawn, *open, *case, "there");
            }
        }
        Reason::WaysThrough {
            cell,
            side,
            ends,
            chain,
        } => {
            let [a, b] = ends.map(|cell| facts.name(cell));
            let cell = facts.name(*cell);
            facts.say(format!("open sides of {cell} lead to {a} and {b}"));
            facts.misses(chain.len() + 1);
            facts.side(*side);
        }
        Reason::TwoWaysIn { sides, part } => {
            facts.say(format!(
                "The part of the board with {}",
                facts.name(part[0])
            ));
            facts.say(format!("has {}", several(part.len(), "cell")));
            facts.say(format!("the other {}", puzzle.n_open() - part.len()));
            facts.side(sides[0]);
            facts.side(sides[1]);
        }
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
            let half = match (line.vertical, half) {
                (true, Half::Before) => "left of",
                (true, Half::After) => "right of",
                (false, Half::Before) => "above",
                (false, Half::After) => "below",
            };
            facts.say(format!("The part of the board {half} the {}", named(*line)));
            facts.dark_and_light(*dark, *light);
            facts.say(format!("so {need} of the {count} crossings"));
            let colour = match colour {
                Colour::Dark => "dark",
                Colour::Light => "light",
            };
            facts.say(format!("at the {colour} cells there"));
            facts.tally(*drawn, *open, *case, "at them");
        }
        Reason::AreaColours {
            area,
            dark,
            light,
            at_dark,
            at_light,
        } => {
            let n = puzzle.n();
            match area {
                Area::Rectangle {
                    top,
                    left,
                    bottom,
                    right,
                } => {
                    let first = facts.name(top * n + left);
                    let last = facts.name(bottom * n + right);
                    facts.say(format!("The rectangle from {first} to {last}"));
                }
                Area::Cells(cells) => {
                    facts.say(format!(
                        "The part of the board with {}",
                        facts.name(cells[0])
                    ));
                }
            }
            facts.dark_and_light(*dark, *light);
            facts.say(match (dark.checked_sub(*light), light.checked_sub(*dark)) {
                (Some(0), _) => "as many lines leave it at dark cells as at light ones".to_string(),
                (Some(more), _) => {
                    let twice = 2 * more;
                    format!("{twice} more lines leave it at dark cells than at light ones")
                }
                (None, more) => {
                    let twice = 2 * more.unwrap();
                    format!("{twice} more lines leave it at light cells than at dark ones")
                }
            });
            facts.say(format!(
                "With {} at its dark cells",
                counted(at_dark.drawn, at_dark.open)
            ));
            facts.say(format!(
                "{} at its light ones",
                counted(at_light.drawn, at_light.open)
            ));
            let at_dark = match at_dark.need {
                0 => "no line".to_string(),
                need => several(need, "line"),
            };
            let at_light = match at_light.need {
                0 => "none".to_string(),
                need => need.to_string(),
            };
            facts.say(format!(
                "takes {at_dark} at dark cells and {at_light} at light ones"
            ));
        }
        Reason::WhatIf {
            side,
            assumed,
            rounds,
            conflict,
        } => {
            facts.say(match assumed {
                Mark::Line => "Suppose there is a line between",
                _ => "Suppose there is a cross between",
            });
            facts.side(*side);
            facts.say(match rounds.len() {
                0 => "Then at once".to_string(),
                len => format!("after {} of easy steps", several(len, "round")),
            });
            for round in rounds {
                facts.say(round.len().to_string());
            }
            match conflict {
                Conflict::TooManyLines { cell, lines } => {
                    facts.say(format!("{} has {lines} lines", facts.name(*cell)));
                }
                Conflict::TooFewSides { cell, left } => {
                    let left = match left {
                        0 => "no side".to_string(),
                        _ => format!("only {}", several(*left, "side")),
                    };
                    facts.say(format!("{} has {left} left", facts.name(*cell)));
                }
                Conflict::CountExceeded { line, count, drawn } => {
                    let lines = several(*drawn, "line");
                    let line = named(*line);
                    facts.say(format!("{lines} on the {line} which has the count {count}"));
                }
                Conflict::CountOutOfReach {
                    line,
                    count,
                    drawn,
                    open,
                } => {
                    facts.say(format!("the {} has the count {count} but", named(*line)));
                    facts.say(match drawn {
                        0 => counted(0, *open).replace("yet and", "yet and only"),
                        _ => format!("only {}", counted(*drawn, *open)),
                    });
                }
                Conflict::EarlyLoop { cells } => {
                    facts.misses(cells.len());
                    facts.say(format!("through {} is closed", facts.name(cells[0])));
                }
            }
        }
    }
    facts.phrases
}

fn words(text: &str) -> Vec<&str> {
    let words = text.split(|c: char| !c.is_ascii_alphanumeric());
    words.filter(|word| !word.is_empty()).collect()
}

/// Checks one sentence and returns it.
fn check(puzzle: &Puzzle, step: &Step) -> String {
    let sentence = describe(step, puzzle);
    let said = words(&sentence);
    for fact in facts(puzzle, step) {
        let fact = words(&fact);
        assert!(
            said.windows(fact.len()).any(|said| said == fact),
            "{fact:?} of {step:?} in: {sentence}"
        );
    }
    assert!(said.len() >= 8, "{sentence}");
    assert!(sentence.ends_with('.') && !sentence.contains("  ") && !sentence.contains(".."));
    sentence
}

#[test]
fn every_number_of_a_reason_is_in_its_sentence() {
    let mut seen = [0; LADDER.len()];
    for case in all_cases() {
        for step in trace(&case.puzzle).steps {
            check(&case.puzzle, &step);
            seen[step.technique.position()] += 1;
        }
    }
    assert!(seen.iter().all(|&count| count >= 10), "{seen:?}");
}

#[test]
fn one_sentence_of_each_technique() {
    let sentences = [
        (
            FULL_CELL,
            "r2c2 has its two lines, so its 2 open sides are crosses.",
        ),
        (
            TWO_OPEN_SIDES,
            "The loop can leave r1c1 on two sides only, so both are lines.",
        ),
        (
            NO_EARLY_LOOP,
            "r2c1 and r2c2 are the ends of a chain of lines. A line between them would close a \
             loop of 4 cells and miss the other 12, so there is a cross.",
        ),
        (
            LINE_COUNT,
            "The vertical grid line between columns 1 and 2 has the count 2. There are 2 lines on \
             it already, so the 2 open sides are crosses.",
        ),
        (
            ROW_COUNT,
            "The 6 open cells in row 3 have two lines each, and the loop crosses the grid line \
             above it 2 times and crosses the grid line below it 2 times. So 4 lines belong \
             inside the row. There is no line there yet, and 4 open sides are left, so the 4 open \
             sides are lines.",
        ),
        (
            WAYS_THROUGH,
            "Two of the three open sides of r3c2 lead to r3c1 and r4c2, the ends of a chain of \
             lines. Taking both would close a loop of 4 cells and miss the other 12, so there is \
             a line between r2c2 and r3c2.",
        ),
        (
            TWO_WAYS_IN,
            "The part of the board with r4c5 has 6 cells and only two ways to the other 30: \
             between r6c4 and r6c5 and between r3c6 and r4c6. The loop goes in by one and out by \
             the other, so both are lines.",
        ),
        (
            LINE_COLOURS,
            "The part of the board left of the vertical grid line between columns 2 and 3 has 4 \
             dark and 4 light cells. Every line joins a dark cell and a light one, so 1 of the 2 \
             crossings of that grid line is at the light cells there. There is no line at them \
             yet, and 1 open side is left, so the open side is a line.",
        ),
        (
            AREA_COLOURS,
            "The rectangle from r4c1 to r6c2 has 3 dark and 3 light cells. Every line joins a \
             dark cell and a light one, so as many lines leave it at dark cells as at light ones, \
             and at least one each, since the loop has to get in and out. With no line yet and 3 open \
             sides at its dark cells and no line yet and 1 open side at its light ones, that takes 1 \
             line at dark cells and 1 at light ones, so the open side at the light cells is a \
             line.",
        ),
        (
            WHAT_IF,
            "Suppose there is a line between r3c5 and r4c5. Then, after 2 rounds of easy steps, of \
             which 2 and 2 marks matter, there are 5 lines on the horizontal grid line between rows \
             4 and 5, which has the count 4. So there is a cross.",
        ),
        (
            DEEP_WHAT_IF,
            "Suppose there is a cross between r2c2 and r3c2. Then, after 3 rounds of easy steps, \
             of which 2, 1 and 2 marks matter, a loop of 8 cells through r1c1 is closed and misses the \
             other 26. So there is a line.",
        ),
    ];
    for (picture, sentence) in sentences {
        let (puzzle, board) = read(picture);
        let step = next_step(&puzzle, &board).unwrap().unwrap();
        assert_eq!(check(&puzzle, &step), sentence);
    }
}

/// A board of six rows and columns with two black cells, so 34 open ones. The sentences
/// say nothing else about it.
fn board() -> Puzzle {
    Puzzle::from_ids(6, &[14, 15], &[], &[None; 5], &[None; 5]).unwrap()
}

/// What is said about steps with these reasons, which need not be steps on any board.
fn assert_sentences(cases: impl IntoIterator<Item = (Reason, &'static str)>) {
    let puzzle = board();
    for (reason, sentence) in cases {
        // Of the reasons below only the sentence of a full cell looks at the marks, and
        // none at the technique.
        let step = Step {
            technique: Technique::FullCell,
            marks: vec![(0, Mark::Cross)],
            reason,
        };
        assert_eq!(check(&puzzle, &step), sentence);
    }
}

fn vertical(index: usize) -> Line {
    Line {
        vertical: true,
        index,
    }
}

fn horizontal(index: usize) -> Line {
    Line {
        vertical: false,
        index,
    }
}

#[test]
fn a_row_or_column_has_two_sides() {
    let row_count = |column, index, before, after| Reason::RowCount {
        column,
        index,
        cells: 5,
        before,
        after,
        joins: 2,
        drawn: 2,
        open: 1,
        case: Case::Reached,
    };
    let (two, four) = (Boundary::Crossed(2), Boundary::Crossed(4));
    assert_sentences([
        (
            row_count(true, 1, two, four),
            "The 5 open cells in column 2 have two lines each, and the loop crosses the grid line \
             on its left 2 times and crosses the grid line on its right 4 times. So 2 lines \
             belong inside the column. There are 2 lines there already, so the open side is a \
             cross.",
        ),
        (
            row_count(false, 2, two, four),
            "The 5 open cells in row 3 have two lines each, and the loop crosses the grid line \
             above it 2 times and crosses the grid line below it 4 times. So 2 lines belong \
             inside the row. There are 2 lines there already, so the open side is a cross.",
        ),
        (
            row_count(true, 0, Boundary::Frame, two),
            "The 5 open cells in column 1 have two lines each, and the loop never crosses the \
             frame on its left and crosses the grid line on its right 2 times. So 2 lines \
             belong inside the column. There are 2 lines there already, so the open side is a \
             cross.",
        ),
        (
            Reason::RowCount {
                column: false,
                index: 5,
                cells: 1,
                before: Boundary::Crossed(1),
                after: Boundary::Frame,
                joins: 1,
                drawn: 0,
                open: 1,
                case: Case::NeedsAll,
            },
            "The 1 open cell in row 6 has two lines each, and the loop crosses the grid line above \
             it 1 time and never crosses the frame below it. So 1 line belongs inside the row. \
             There is no line there yet, and 1 open side is left, so the open side is a line.",
        ),
    ]);
}

#[test]
fn a_row_or_column_may_have_no_line_inside() {
    let row_count = |column, open| Reason::RowCount {
        column,
        index: 1,
        cells: 3,
        before: Boundary::Crossed(3),
        after: Boundary::Crossed(3),
        joins: 0,
        drawn: 0,
        open,
        case: Case::Reached,
    };
    assert_sentences([
        (
            row_count(true, 2),
            "The 3 open cells in column 2 have two lines each, and the loop crosses the grid line \
             on its left 3 times and crosses the grid line on its right 3 times. So no line \
             belongs inside the column, and the 2 open sides are crosses.",
        ),
        (
            row_count(false, 1),
            "The 3 open cells in row 2 have two lines each, and the loop crosses the grid line \
             above it 3 times and crosses the grid line below it 3 times. So no line belongs \
             inside the row, and the open side is a cross.",
        ),
    ]);
}

#[test]
fn where_no_line_is_needed_none_is_counted() {
    let line_count = |line, open| Reason::LineCount {
        line,
        count: 0,
        drawn: 0,
        open,
        case: Case::Reached,
    };
    let line_colours = |colour, open| Reason::LineColours {
        line: vertical(2),
        count: 2,
        half: Half::Before,
        dark: 4,
        light: 5,
        colour,
        need: 0,
        drawn: 0,
        open,
        case: Case::Reached,
    };
    assert_sentences([
        (
            line_count(vertical(1), 3),
            "The vertical grid line between columns 1 and 2 has the count 0. No line is needed on \
             it, so the 3 open sides are crosses.",
        ),
        (
            line_count(horizontal(4), 1),
            "The horizontal grid line between rows 4 and 5 has the count 0. No line is needed on \
             it, so the open side is a cross.",
        ),
        (
            line_colours(Colour::Dark, 1),
            "The part of the board left of the vertical grid line between columns 2 and 3 has 4 \
             dark and 5 light cells. Every line joins a dark cell and a light one, so 0 of the 2 \
             crossings of that grid line are at the dark cells there. No line is needed at them, \
             so the open side is a cross.",
        ),
    ]);
}

/// An area of one cell has none of the other colour, and so may a row in which black
/// cells lie between the open ones.
#[test]
fn an_area_may_have_no_cell_of_a_colour() {
    let area_colours = |dark, light| {
        let (none, two) = (
            Crossings {
                need: 0,
                drawn: 0,
                open: 0,
                case: None,
            },
            Crossings {
                need: 2,
                drawn: 1,
                open: 1,
                case: Some(Case::NeedsAll),
            },
        );
        Reason::AreaColours {
            area: Area::Cells(vec![0]),
            dark,
            light,
            at_dark: if dark > light { two } else { none },
            at_light: if dark > light { none } else { two },
        }
    };
    assert_sentences([
        (
            area_colours(1, 0),
            "The part of the board with r1c1 has 1 dark and no light cell. Every line joins a dark \
             cell and a light one, so 2 more lines leave it at dark cells than at light ones. With \
             1 line and 1 open side at its dark cells and no line and no open side left at its \
             light ones, that takes 2 lines at dark cells and none at light ones, so the open side \
             at the dark cells is a line.",
        ),
        (
            area_colours(0, 1),
            "The part of the board with r1c1 has no dark and 1 light cell. Every line joins a dark \
             cell and a light one, so 2 more lines leave it at light cells than at dark ones. With \
             no line and no open side left at its dark cells and 1 line and 1 open side at its \
             light ones, that takes no line at dark cells and 2 at light ones, so the open side \
             at the light cells is a line.",
        ),
    ]);
    let line_colours = |dark, light| Reason::LineColours {
        line: vertical(1),
        count: 5,
        half: Half::Before,
        dark,
        light,
        colour: Colour::Dark,
        need: 4,
        drawn: 1,
        open: 3,
        case: Case::NeedsAll,
    };
    let has = |dark, light| {
        let sentence = describe(
            &Step {
                technique: Technique::LineColours,
                marks: Vec::new(),
                reason: line_colours(dark, light),
            },
            &board(),
        );
        let (_, cells) = sentence.split_once(" has ").unwrap();
        cells.split_once('.').unwrap().0.to_string()
    };
    assert_eq!(has(2, 0), "2 dark and no light cells");
    assert_eq!(has(0, 2), "no dark and 2 light cells");
    assert_eq!(has(2, 1), "2 dark and 1 light cell");
    assert_eq!(has(1, 1), "1 dark and 1 light cell");
    assert_eq!(has(1, 2), "1 dark and 2 light cells");
}

#[test]
fn a_grid_line_has_two_halves() {
    let line_colours = |line, half, colour| Reason::LineColours {
        line,
        count: 4,
        half,
        dark: 5,
        light: 6,
        colour,
        need: if colour == Colour::Dark { 1 } else { 3 },
        drawn: 1,
        open: 2,
        case: match colour {
            Colour::Dark => Case::Reached,
            Colour::Light => Case::NeedsAll,
        },
    };
    assert_sentences([
        (
            line_colours(vertical(2), Half::Before, Colour::Dark),
            "The part of the board left of the vertical grid line between columns 2 and 3 has 5 \
             dark and 6 light cells. Every line joins a dark cell and a light one, so 1 of the 4 \
             crossings of that grid line is at the dark cells there. There is 1 line at them \
             already, so the 2 open sides are crosses.",
        ),
        (
            line_colours(vertical(4), Half::After, Colour::Light),
            "The part of the board right of the vertical grid line between columns 4 and 5 has 5 \
             dark and 6 light cells. Every line joins a dark cell and a light one, so 3 of the 4 \
             crossings of that grid line are at the light cells there. There is 1 line at them so \
             far and 2 open sides left, so the 2 open sides are lines.",
        ),
        (
            line_colours(horizontal(2), Half::Before, Colour::Light),
            "The part of the board above the horizontal grid line between rows 2 and 3 has 5 dark \
             and 6 light cells. Every line joins a dark cell and a light one, so 3 of the 4 \
             crossings of that grid line are at the light cells there. There is 1 line at them so \
             far and 2 open sides left, so the 2 open sides are lines.",
        ),
        (
            line_colours(horizontal(4), Half::After, Colour::Dark),
            "The part of the board below the horizontal grid line between rows 4 and 5 has 5 dark \
             and 6 light cells. Every line joins a dark cell and a light one, so 1 of the 4 \
             crossings of that grid line is at the dark cells there. There is 1 line at them \
             already, so the 2 open sides are crosses.",
        ),
    ]);
}

#[test]
fn an_area_has_more_cells_of_one_colour() {
    let rectangle = || Area::Rectangle {
        top: 0,
        left: 1,
        bottom: 2,
        right: 3,
    };
    let at = |need, drawn, open, case| Crossings {
        need,
        drawn,
        open,
        case,
    };
    let (reached, needs_all) = (Some(Case::Reached), Some(Case::NeedsAll));
    assert_sentences([
        (
            Reason::AreaColours {
                area: rectangle(),
                dark: 5,
                light: 3,
                at_dark: at(4, 1, 3, needs_all),
                at_light: at(0, 0, 2, reached),
            },
            "The rectangle from r1c2 to r3c4 has 5 dark and 3 light cells. Every line joins a dark \
             cell and a light one, so 4 more lines leave it at dark cells than at light ones. With \
             1 line and 3 open sides at its dark cells and no line yet and 2 open sides at its \
             light ones, that takes 4 lines at dark cells and none at light ones, so the 3 open sides \
             at the dark cells are lines and the 2 open sides at the light cells are crosses.",
        ),
        (
            Reason::AreaColours {
                area: rectangle(),
                dark: 3,
                light: 4,
                at_dark: at(1, 1, 0, None),
                at_light: at(3, 2, 1, needs_all),
            },
            "The rectangle from r1c2 to r3c4 has 3 dark and 4 light cells. Every line joins a dark \
             cell and a light one, so 2 more lines leave it at light cells than at dark ones. With \
             1 line and no open side left at its dark cells and 2 lines and 1 open side at its \
             light ones, that takes 1 line at dark cells and 3 at light ones, so the open side at \
             the light cells is a line.",
        ),
        // A line is drawn, so the loop gets in and out anyway.
        (
            Reason::AreaColours {
                area: Area::Cells(vec![4, 5, 10, 11]),
                dark: 2,
                light: 2,
                at_dark: at(1, 1, 1, reached),
                at_light: at(1, 0, 1, needs_all),
            },
            "The part of the board with r1c5 has 2 dark and 2 light cells. Every line joins a dark \
             cell and a light one, so as many lines leave it at dark cells as at light ones. With \
             1 line and 1 open side at its dark cells and no line yet and 1 open side at its light \
             ones, that takes 1 line at dark cells and 1 at light ones, so the open side at the \
             dark cells is a cross and the open side at the light cells is a line.",
        ),
        (
            Reason::AreaColours {
                area: rectangle(),
                dark: 3,
                light: 4,
                at_dark: at(0, 0, 0, None),
                at_light: at(2, 0, 2, needs_all),
            },
            "The rectangle from r1c2 to r3c4 has 3 dark and 4 light cells. Every line joins a dark \
             cell and a light one, so 2 more lines leave it at light cells than at dark ones. With \
             no line and no open side left at its dark cells and no line yet and 2 open sides at \
             its light ones, that takes no line at dark cells and 2 at light ones, so the 2 open \
             sides at the light cells are lines.",
        ),
    ]);
}

#[test]
fn every_kind_of_conflict_after_some_rounds() {
    // Rounds with so many marks.
    let what_if = |assumed, marks: &[usize], conflict| Reason::WhatIf {
        side: 0,
        assumed,
        rounds: marks
            .iter()
            .map(|&marks| {
                let consequence = |side| Consequence {
                    side,
                    mark: Mark::Cross,
                    technique: Technique::FullCell,
                };
                (1..=marks).map(consequence).collect()
            })
            .collect(),
        conflict,
    };
    let out_of_reach = |drawn, open| Conflict::CountOutOfReach {
        line: horizontal(3),
        count: 4,
        drawn,
        open,
    };
    assert_sentences([
        (
            what_if(
                Mark::Line,
                &[],
                Conflict::TooManyLines { cell: 7, lines: 3 },
            ),
            "Suppose there is a line between r1c1 and r1c2. Then, at once, r2c2 has 3 lines. So \
             there is a cross.",
        ),
        (
            what_if(
                Mark::Cross,
                &[1],
                Conflict::TooFewSides { cell: 7, left: 1 },
            ),
            "Suppose there is a cross between r1c1 and r1c2. Then, after 1 round of easy steps, of \
             which 1 mark matters, r2c2 has only 1 side left for its two lines. So there is a line.",
        ),
        (
            what_if(
                Mark::Cross,
                &[2],
                Conflict::TooFewSides { cell: 7, left: 0 },
            ),
            "Suppose there is a cross between r1c1 and r1c2. Then, after 1 round of easy steps, of \
             which 2 marks matter, r2c2 has no side left for its two lines. So there is a line.",
        ),
        (
            what_if(
                Mark::Line,
                &[3, 1],
                Conflict::CountExceeded {
                    line: vertical(3),
                    count: 2,
                    drawn: 4,
                },
            ),
            "Suppose there is a line between r1c1 and r1c2. Then, after 2 rounds of easy steps, of \
             which 3 and 1 marks matter, there are 4 lines on the vertical grid line between \
             columns 3 and 4, which has the count 2. So there is a cross.",
        ),
        (
            what_if(Mark::Line, &[1, 2, 3, 1], out_of_reach(1, 2)),
            "Suppose there is a line between r1c1 and r1c2. Then, after 4 rounds of easy steps, of \
             which 1, 2, 3 and 1 marks matter, the horizontal grid line between rows 3 and 4 has \
             the count 4, but only 1 line and 2 open sides. So there is a cross.",
        ),
        (
            what_if(Mark::Line, &[], out_of_reach(2, 1)),
            "Suppose there is a line between r1c1 and r1c2. Then, at once, the horizontal grid line \
             between rows 3 and 4 has the count 4, but only 2 lines and 1 open side. So there is a \
             cross.",
        ),
        (
            what_if(Mark::Line, &[], out_of_reach(3, 0)),
            "Suppose there is a line between r1c1 and r1c2. Then, at once, the horizontal grid line \
             between rows 3 and 4 has the count 4, but only 3 lines and no open side left. So \
             there is a cross.",
        ),
        (
            what_if(Mark::Line, &[], out_of_reach(0, 2)),
            "Suppose there is a line between r1c1 and r1c2. Then, at once, the horizontal grid line \
             between rows 3 and 4 has the count 4, but no line yet and only 2 open sides. So there is \
             a cross.",
        ),
        (
            what_if(Mark::Line, &[], out_of_reach(0, 0)),
            "Suppose there is a line between r1c1 and r1c2. Then, at once, the horizontal grid line \
             between rows 3 and 4 has the count 4, but no line and no open side left. So there is \
             a cross.",
        ),
        (
            what_if(
                Mark::Line,
                &[],
                Conflict::EarlyLoop {
                    cells: vec![1, 2, 8, 7],
                },
            ),
            "Suppose there is a line between r1c1 and r1c2. Then, at once, a loop of 4 cells through \
             r1c2 is closed and misses the other 30. So there is a cross.",
        ),
    ]);
}
