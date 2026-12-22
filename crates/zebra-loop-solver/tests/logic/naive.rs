//! Every technique once more, from its definition: slow, and without anything
//! that the crate computes. Only the ids of cells and sides are taken from the
//! documentation of the core crate, and the types of the reasons from the crate
//! under test.

use zebra_loop_core::{Board, CellId, Line, Mark, Puzzle, SideId};
use zebra_loop_solver::logic::{Boundary, Case, Colour, Half, Reason, Step, Technique};

/// No solution agrees with the marks.
#[derive(Debug, PartialEq, Eq)]
pub struct Broken;

/// The steps of `technique` on `board`, in canonical order.
pub fn steps(puzzle: &Puzzle, board: &Board, technique: Technique) -> Result<Vec<Step>, Broken> {
    let n = puzzle.n();
    let view = View {
        n,
        open: (0..n * n).map(|cell| !puzzle.is_black(cell)).collect(),
        marks: (0..2 * n * (n - 1)).map(|side| board.get(side)).collect(),
        puzzle,
    };
    let found = match technique {
        Technique::FullCell => view.full_cell(),
        Technique::TwoOpenSides => view.two_open_sides(),
        Technique::NoEarlyLoop => view.no_early_loop(),
        Technique::LineCount => view.line_count(),
        Technique::RowCount => view.row_count(),
        Technique::WaysThrough => view.ways_through(),
        Technique::TwoWaysIn => view.two_ways_in(),
        Technique::LineColours => view.line_colours(),
        Technique::AreaColours | Technique::WhatIf => Ok(Vec::new()),
    }?;
    Ok(found
        .into_iter()
        .map(|(mut marks, reason)| {
            marks.sort_by_key(|&(side, _)| side);
            Step {
                technique,
                marks,
                reason,
            }
        })
        .collect())
}

type Found = Result<Vec<(Vec<(SideId, Mark)>, Reason)>, Broken>;

struct View<'a> {
    n: usize,
    open: Vec<bool>,
    marks: Vec<Mark>,
    puzzle: &'a Puzzle,
}

impl View<'_> {
    // ----- the board -----

    /// The side between two neighbours.
    fn side(&self, a: CellId, b: CellId) -> SideId {
        let n = self.n;
        let (a, b) = (a.min(b), a.max(b));
        if b == a + 1 {
            (a / n) * (n - 1) + a % n
        } else {
            assert_eq!(b, a + n);
            n * (n - 1) + a
        }
    }

    fn neighbours(&self, cell: CellId) -> Vec<CellId> {
        let n = self.n;
        let mut cells = Vec::new();
        if cell >= n {
            cells.push(cell - n);
        }
        if cell % n > 0 {
            cells.push(cell - 1);
        }
        if cell % n < n - 1 {
            cells.push(cell + 1);
        }
        if cell < n * (n - 1) {
            cells.push(cell + n);
        }
        cells
    }

    /// The neighbours across a side with the given mark.
    fn across(&self, cell: CellId, mark: Mark) -> Vec<CellId> {
        let mut cells = self.neighbours(cell);
        cells.retain(|&other| self.marks[self.side(cell, other)] == mark);
        cells
    }

    fn open_cells(&self) -> Vec<CellId> {
        (0..self.open.len())
            .filter(|&cell| self.open[cell])
            .collect()
    }

    fn count_marks(&self, sides: &[SideId], mark: Mark) -> usize {
        sides
            .iter()
            .filter(|&&side| self.marks[side] == mark)
            .count()
    }

    /// `mark` on the open ones of some sides.
    fn on_open(&self, sides: &[SideId], mark: Mark) -> Vec<(SideId, Mark)> {
        let open = |side: &SideId| self.marks[*side] == Mark::Unknown;
        sides
            .iter()
            .copied()
            .filter(open)
            .map(|side| (side, mark))
            .collect()
    }

    /// Every pair of a cell before a grid line and the cell after it.
    fn pairs(&self, line: Line) -> Vec<(CellId, CellId)> {
        let (n, i) = (self.n, line.index);
        (0..n)
            .map(|k| {
                if line.vertical {
                    (k * n + i - 1, k * n + i)
                } else {
                    ((i - 1) * n + k, i * n + k)
                }
            })
            .collect()
    }

    fn sides_on(&self, line: Line) -> Vec<SideId> {
        self.pairs(line)
            .iter()
            .map(|&(a, b)| self.side(a, b))
            .collect()
    }

    fn lines(&self) -> Vec<Line> {
        let n = self.n;
        let line = |vertical| (1..n).map(move |index| Line { vertical, index });
        line(true).chain(line(false)).collect()
    }

    /// The cells that can be reached from `start` over sides that `pass`.
    fn reach(&self, start: CellId, pass: impl Fn(SideId) -> bool) -> Vec<CellId> {
        let mut seen = vec![false; self.open.len()];
        seen[start] = true;
        let mut queue = vec![start];
        let mut at = 0;
        while at < queue.len() {
            let cell = queue[at];
            at += 1;
            for other in self.neighbours(cell) {
                if !seen[other] && pass(self.side(cell, other)) {
                    seen[other] = true;
                    queue.push(other);
                }
            }
        }
        queue.sort();
        queue
    }

    /// The chain that ends in `a` and `b`, from the lower one to the higher one,
    /// if there is one. Nobody follows chains while a cell has three lines.
    fn chain(&self, a: CellId, b: CellId) -> Option<Vec<CellId>> {
        let degree = |cell| self.across(cell, Mark::Line).len();
        if self.open_cells().into_iter().any(|cell| degree(cell) > 2) {
            return None;
        }
        if a == b || degree(a) != 1 || degree(b) != 1 {
            return None;
        }
        let mut chain = vec![a.min(b)];
        loop {
            let last = chain[chain.len() - 1];
            let mut next = self.across(last, Mark::Line);
            next.retain(|cell| !chain.contains(cell));
            match next[..] {
                [] => break,
                [cell] => chain.push(cell),
                _ => unreachable!("a chain does not fork"),
            }
        }
        (chain[chain.len() - 1] == a.max(b)).then_some(chain)
    }

    // ----- the techniques -----

    fn full_cell(&self) -> Found {
        let mut found = Vec::new();
        for cell in self.open_cells() {
            let open = self.across(cell, Mark::Unknown);
            match self.across(cell, Mark::Line).len() {
                0 | 1 => {}
                2 if open.is_empty() => {}
                2 => {
                    let marks = open.iter().map(|&o| (self.side(cell, o), Mark::Cross));
                    found.push((marks.collect(), Reason::FullCell { cell }));
                }
                _ => return Err(Broken),
            }
        }
        Ok(found)
    }

    fn two_open_sides(&self) -> Found {
        let mut found = Vec::new();
        for cell in self.open_cells() {
            let open = self.across(cell, Mark::Unknown);
            match self.across(cell, Mark::Line).len() + open.len() {
                0 | 1 => return Err(Broken),
                2 if !open.is_empty() => {
                    let marks = open.iter().map(|&o| (self.side(cell, o), Mark::Line));
                    found.push((marks.collect(), Reason::TwoOpenSides { cell }));
                }
                _ => {}
            }
        }
        Ok(found)
    }

    fn no_early_loop(&self) -> Found {
        let cells = self.open_cells();
        let degree = |cell| self.across(cell, Mark::Line).len();
        if cells.iter().any(|&cell| degree(cell) > 2) {
            return Ok(Vec::new());
        }
        for &cell in &cells {
            let joined = self.reach(cell, |side| self.marks[side] == Mark::Line);
            if joined.len() < cells.len() && joined.iter().all(|&cell| degree(cell) == 2) {
                return Err(Broken);
            }
        }
        let mut found = Vec::new();
        for &a in &cells {
            for b in self.across(a, Mark::Unknown) {
                if a > b {
                    continue;
                }
                if let Some(chain) = self.chain(a, b).filter(|c| c.len() < cells.len()) {
                    let side = self.side(a, b);
                    let ends = [a, b];
                    let reason = Reason::NoEarlyLoop { side, ends, chain };
                    found.push((vec![(side, Mark::Cross)], reason));
                }
            }
        }
        found.sort_by_key(|(marks, _)| marks[0].0);
        Ok(found)
    }

    /// Whether exactly `lines` of `sides` can be lines, and what follows if so.
    fn exactly(&self, sides: &[SideId], lines: isize) -> Result<Option<(Case, Mark)>, Broken> {
        let drawn = self.count_marks(sides, Mark::Line) as isize;
        let open = self.count_marks(sides, Mark::Unknown) as isize;
        if !(drawn..=drawn + open).contains(&lines) {
            Err(Broken)
        } else if open == 0 {
            Ok(None)
        } else if lines == drawn {
            Ok(Some((Case::Reached, Mark::Cross)))
        } else if lines == drawn + open {
            Ok(Some((Case::NeedsAll, Mark::Line)))
        } else {
            Ok(None)
        }
    }

    fn line_count(&self) -> Found {
        let mut found = Vec::new();
        for line in self.lines() {
            let Some(count) = self.puzzle.count(line) else {
                continue;
            };
            let sides = self.sides_on(line);
            if let Some((case, mark)) = self.exactly(&sides, count.into())? {
                let reason = Reason::LineCount {
                    line,
                    count: count.into(),
                    drawn: self.count_marks(&sides, Mark::Line),
                    open: self.count_marks(&sides, Mark::Unknown),
                    case,
                };
                found.push((self.on_open(&sides, mark), reason));
            }
        }
        Ok(found)
    }

    fn boundary(&self, vertical: bool, index: usize) -> Option<Boundary> {
        if index == 0 || index == self.n {
            return Some(Boundary::Frame);
        }
        let line = Line { vertical, index };
        let sides = self.sides_on(line);
        match self.puzzle.count(line) {
            Some(count) => Some(Boundary::Crossed(count.into())),
            None if self.count_marks(&sides, Mark::Unknown) > 0 => None,
            None => Some(Boundary::Crossed(self.count_marks(&sides, Mark::Line))),
        }
    }

    fn row_count(&self) -> Found {
        let n = self.n;
        let mut found = Vec::new();
        for column in [false, true] {
            for index in 0..n {
                let cells: Vec<CellId> = (0..n)
                    .map(|k| if column { k * n + index } else { index * n + k })
                    .collect();
                let sides: Vec<SideId> = cells
                    .windows(2)
                    .map(|pair| self.side(pair[0], pair[1]))
                    .collect();
                let boundaries = (
                    self.boundary(column, index),
                    self.boundary(column, index + 1),
                );
                let (Some(before), Some(after)) = boundaries else {
                    continue;
                };
                let times = |boundary| match boundary {
                    Boundary::Frame => 0,
                    Boundary::Crossed(times) => times,
                };
                let cells = cells.iter().filter(|&&cell| self.open[cell]).count();
                // The ends of lines in the cells of the row that are left for the
                // lines inside it, which have two each.
                let ends = 2 * cells as isize - (times(before) + times(after)) as isize;
                if ends.rem_euclid(2) != 0 {
                    return Err(Broken);
                }
                if let Some((case, mark)) = self.exactly(&sides, ends / 2)? {
                    let reason = Reason::RowCount {
                        column,
                        index,
                        cells,
                        before,
                        after,
                        joins: (ends / 2) as usize,
                        drawn: self.count_marks(&sides, Mark::Line),
                        open: self.count_marks(&sides, Mark::Unknown),
                        case,
                    };
                    found.push((self.on_open(&sides, mark), reason));
                }
            }
        }
        Ok(found)
    }

    fn ways_through(&self) -> Found {
        let cells = self.open_cells();
        let mut found = Vec::new();
        for &cell in &cells {
            let ways = self.across(cell, Mark::Unknown);
            if !self.across(cell, Mark::Line).is_empty() || !(2..=3).contains(&ways.len()) {
                continue;
            }
            for &a in &ways {
                for &b in ways.iter().filter(|&&b| b > a) {
                    let Some(chain) = self.chain(a, b).filter(|c| c.len() + 1 < cells.len()) else {
                        continue;
                    };
                    let Some(&third) = ways.iter().find(|&&way| way != a && way != b) else {
                        return Err(Broken);
                    };
                    let (side, ends) = (self.side(cell, third), [a, b]);
                    let reason = Reason::WaysThrough {
                        cell,
                        side,
                        ends,
                        chain,
                    };
                    found.push((vec![(side, Mark::Line)], reason));
                }
            }
        }
        Ok(found)
    }

    fn two_ways_in(&self) -> Found {
        let cells = self.open_cells();
        let ways: Vec<SideId> = (0..self.marks.len())
            .filter(|&side| self.marks[side] != Mark::Cross)
            .collect();
        // What can be reached from `start` without the sides `cut`.
        let part = |start, cut: &[SideId]| {
            self.reach(start, |side| {
                self.marks[side] != Mark::Cross && !cut.contains(&side)
            })
        };
        let whole = |cut: &[SideId]| {
            cells
                .first()
                .is_some_and(|&start| part(start, cut).len() == cells.len())
        };
        if !whole(&[]) || ways.iter().any(|&side| !whole(&[side])) {
            return Err(Broken);
        }
        let mut found = Vec::new();
        for &low in &ways {
            for &high in ways.iter().filter(|&&high| high > low) {
                let sides = [low, high];
                if self.count_marks(&sides, Mark::Unknown) == 0 || whole(&sides) {
                    continue;
                }
                // The two cells of the lower side are in different parts.
                let pairs = cells.iter().flat_map(|&a| {
                    let after = self.neighbours(a).into_iter().filter(move |&b| b > a);
                    after.map(move |b| (a, b))
                });
                let (a, b) = pairs
                    .into_iter()
                    .find(|&(a, b)| self.side(a, b) == low)
                    .expect("a side has two cells");
                let (first, second) = (part(a, &sides), part(b, &sides));
                assert_eq!(first.len() + second.len(), cells.len());
                let part = if first.len() <= second.len() {
                    first
                } else {
                    second
                };
                let reason = Reason::TwoWaysIn { sides, part };
                found.push((self.on_open(&sides, Mark::Line), reason));
            }
        }
        Ok(found)
    }

    fn line_colours(&self) -> Found {
        let n = self.n;
        let is_dark = |cell: CellId| (cell / n + cell % n) % 2 == 0;
        let mut found = Vec::new();
        for line in self.lines() {
            let Some(count) = self.puzzle.count(line).map(usize::from) else {
                continue;
            };
            let across = |cell: CellId| if line.vertical { cell % n } else { cell / n };
            let (before, after): (Vec<CellId>, Vec<CellId>) = self
                .open_cells()
                .into_iter()
                .partition(|&cell| across(cell) < line.index);
            let (half, cells) = if after.len() < before.len() {
                (Half::After, after)
            } else {
                (Half::Before, before)
            };
            let dark = cells.iter().filter(|&&cell| is_dark(cell)).count();
            let light = cells.len() - dark;
            for colour in [Colour::Dark, Colour::Light] {
                let sides: Vec<SideId> = self
                    .pairs(line)
                    .into_iter()
                    .filter(|&(a, b)| {
                        let cell = if half == Half::Before { a } else { b };
                        is_dark(cell) == (colour == Colour::Dark)
                    })
                    .map(|(a, b)| self.side(a, b))
                    .collect();
                // The lines inside the half have one end in a cell of either
                // colour, so the ends that are left differ by twice the surplus.
                let (own, other) = match colour {
                    Colour::Dark => (dark, light),
                    Colour::Light => (light, dark),
                };
                let twice = count as isize + 2 * own as isize - 2 * other as isize;
                if let Some((case, mark)) = self.exactly(&sides, twice / 2)? {
                    let reason = Reason::LineColours {
                        line,
                        count,
                        half,
                        dark,
                        light,
                        colour,
                        need: (twice / 2) as usize,
                        drawn: self.count_marks(&sides, Mark::Line),
                        open: self.count_marks(&sides, Mark::Unknown),
                        case,
                    };
                    found.push((self.on_open(&sides, mark), reason));
                }
            }
        }
        Ok(found)
    }
}
