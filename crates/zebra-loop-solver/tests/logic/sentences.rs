//! The sentences of `describe` have every number of the reason they are about.

use zebra_loop_core::{CellId, Line, Puzzle, SideId};
use zebra_loop_solver::logic::{
    Area, Boundary, Conflict, LADDER, Reason, Step, describe, next_step, trace,
};

use crate::examples::{
    AREA_COLOURS, DEEP_WHAT_IF, FULL_CELL, LINE_COLOURS, LINE_COUNT, NO_EARLY_LOOP, ROW_COUNT,
    TWO_OPEN_SIDES, TWO_WAYS_IN, WAYS_THROUGH, WHAT_IF,
};
use crate::picture::read;
use crate::support::all_cases;

/// What a sentence has to name.
struct Facts<'a> {
    puzzle: &'a Puzzle,
    /// Numbers and names of cells.
    words: Vec<String>,
}

impl Facts<'_> {
    fn numbers(&mut self, numbers: &[usize]) {
        self.words.extend(numbers.iter().map(usize::to_string));
    }

    fn cells(&mut self, cells: &[CellId]) {
        let n = self.puzzle.n();
        let name = |cell: &CellId| format!("r{}c{}", cell / n + 1, cell % n + 1);
        self.words.extend(cells.iter().map(name));
    }

    fn side(&mut self, side: SideId) {
        let (a, b) = self.puzzle.grid().side_cells(side);
        self.cells(&[a, b]);
    }

    fn line(&mut self, line: Line) {
        self.words.push(
            if line.vertical {
                "vertical"
            } else {
                "horizontal"
            }
            .into(),
        );
        self.numbers(&[line.index, line.index + 1]);
    }
}

/// Every number of a reason. Lists of cells are given by their length.
fn facts(puzzle: &Puzzle, step: &Step) -> Vec<String> {
    let mut facts = Facts {
        puzzle,
        words: Vec::new(),
    };
    let missed = |cells: usize| puzzle.n_open() - cells;
    match &step.reason {
        Reason::FullCell { cell } | Reason::TwoOpenSides { cell } => facts.cells(&[*cell]),
        Reason::NoEarlyLoop { side, ends, chain } => {
            facts.side(*side);
            facts.cells(ends);
            facts.numbers(&[chain.len(), missed(chain.len())]);
        }
        Reason::LineCount {
            line,
            count,
            drawn,
            open,
            ..
        } => {
            facts.line(*line);
            facts.numbers(&[*count, *drawn]);
            if *open > 1 {
                facts.numbers(&[*open]);
            }
        }
        Reason::RowCount {
            index,
            cells,
            before,
            after,
            joins,
            drawn,
            open,
            ..
        } => {
            facts.numbers(&[index + 1, *cells, *joins, *drawn]);
            if *open > 1 {
                facts.numbers(&[*open]);
            }
            for boundary in [before, after] {
                match boundary {
                    Boundary::Frame => facts.words.push("frame".into()),
                    Boundary::Crossed(times) => facts.numbers(&[*times]),
                }
            }
        }
        Reason::WaysThrough {
            cell,
            side,
            ends,
            chain,
        } => {
            facts.side(*side);
            facts.cells(&[*cell, ends[0], ends[1]]);
            facts.numbers(&[chain.len() + 1, missed(chain.len() + 1)]);
        }
        Reason::TwoWaysIn { sides, part } => {
            facts.side(sides[0]);
            facts.side(sides[1]);
            facts.cells(&part[..1]);
            facts.numbers(&[part.len(), missed(part.len())]);
        }
        Reason::LineColours {
            line,
            count,
            dark,
            light,
            need,
            drawn,
            open,
            ..
        } => {
            facts.line(*line);
            facts.numbers(&[*count, *dark, *light, *need, *drawn]);
            if *open > 1 {
                facts.numbers(&[*open]);
            }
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
                } => facts.cells(&[top * n + left, bottom * n + right]),
                Area::Cells(cells) => facts.cells(&cells[..1]),
            }
            facts.numbers(&[*dark, *light]);
            for at in [at_dark, at_light] {
                facts.numbers(&[at.need, at.drawn, at.open]);
            }
        }
        Reason::WhatIf {
            side,
            rounds,
            conflict,
            ..
        } => {
            facts.side(*side);
            if !rounds.is_empty() {
                facts.numbers(&[rounds.len()]);
            }
            for round in rounds {
                facts.numbers(&[round.len()]);
            }
            match conflict {
                Conflict::TooManyLines { cell, lines: count }
                | Conflict::TooFewSides { cell, left: count } => {
                    facts.cells(&[*cell]);
                    facts.numbers(&[*count]);
                }
                Conflict::CountExceeded { line, count, drawn } => {
                    facts.line(*line);
                    facts.numbers(&[*count, *drawn]);
                }
                Conflict::CountOutOfReach {
                    line,
                    count,
                    drawn,
                    open,
                } => {
                    facts.line(*line);
                    facts.numbers(&[*count, *drawn, *open]);
                }
                Conflict::EarlyLoop { cells } => {
                    facts.cells(&cells[..1]);
                    facts.numbers(&[cells.len(), missed(cells.len())]);
                }
            }
        }
    }
    facts.words
}

/// Checks one sentence and returns it.
fn check(puzzle: &Puzzle, step: &Step) -> String {
    let sentence = describe(step, puzzle);
    let mut words: Vec<&str> = sentence
        .split(|c: char| !c.is_ascii_alphanumeric())
        .collect();
    for fact in facts(puzzle, step) {
        assert!(
            words.contains(&&fact[..]),
            "{fact} of {step:?} in: {sentence}"
        );
    }
    words.retain(|word| !word.is_empty());
    assert!(words.len() >= 8, "{sentence}");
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
             above it 2 times and crosses the grid line below it 2 times. So there are 4 lines \
             inside the row. There are 0 lines there so far and 4 open sides left, so the 4 open \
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
             crossings of that grid line is at the light cells there. There are 0 lines at them \
             so far and 1 open side left, so the open side is a line.",
        ),
        (
            AREA_COLOURS,
            "The rectangle from r4c1 to r6c2 has 3 dark and 3 light cells. Every line joins a \
             dark cell and a light one, so as many lines leave it at dark cells as at light ones, \
             and at least one each, since the loop has to get in and out. With 0 lines and 3 open \
             sides at its dark cells and 0 lines and 1 open side at its light ones, that takes 1 \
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
