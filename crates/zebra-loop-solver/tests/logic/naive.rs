//! Every technique once more, from its definition: slow, and without anything
//! that the crate computes. Only the ids of cells and sides are taken from the
//! documentation of the core crate, and the types of the reasons from the crate
//! under test.

use zebra_loop_core::{Board, CellId, Line, Mark, Puzzle, SideId};
use zebra_loop_solver::logic::{
    Area, Boundary, Case, Colour, Conflict, Consequence, Crossings, Half, Reason, Step, Technique,
};

/// No solution agrees with the marks.
#[derive(Debug, PartialEq, Eq)]
pub struct Broken;

/// The steps of `technique` on `board`, in canonical order.
pub fn steps(puzzle: &Puzzle, board: &Board, technique: Technique) -> Result<Vec<Step>, Broken> {
    let view = View::of(puzzle, board);
    let found = match technique {
        Technique::FullCell => view.full_cell(),
        Technique::TwoOpenSides => view.two_open_sides(),
        Technique::NoEarlyLoop => view.no_early_loop(),
        Technique::LineCount => view.line_count(),
        Technique::RowCount => view.row_count(),
        Technique::WaysThrough => view.ways_through(),
        Technique::TwoWaysIn => view.two_ways_in(),
        Technique::LineColours => view.line_colours(),
        Technique::AreaColours => view.area_colours(),
        Technique::WhatIf => view.what_if(0, 2),
        Technique::DeepWhatIf => view.what_if(3, 4),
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

/// What the equations of `area-colours` decide on the bands of rows and columns
/// that this technique leaves out, those with a count on every grid line around
/// them. The counts say how many lines leave such a band in all. Also returns how
/// many such bands have an open side on their outline.
pub fn counted_bands(
    puzzle: &Puzzle,
    board: &Board,
) -> Result<(Vec<(SideId, Mark)>, usize), Broken> {
    let view = View::of(puzzle, board);
    let n = view.n;
    let (mut marks, mut open_bands) = (Vec::new(), 0);
    for vertical in [false, true] {
        for first in 0..n {
            for end in first + 1..=n {
                let lines: Vec<Line> = [first, end]
                    .into_iter()
                    .filter(|&index| index != 0 && index != n)
                    .map(|index| Line { vertical, index })
                    .collect();
                let counts: Option<Vec<u8>> =
                    lines.iter().map(|&line| puzzle.count(line)).collect();
                let Some(counts) = counts.filter(|counts| !counts.is_empty()) else {
                    continue;
                };
                let total = counts.into_iter().map(usize::from).sum();
                let cells: Vec<CellId> = (0..n * n)
                    .filter(|&cell| {
                        (first..end).contains(&if vertical { cell % n } else { cell / n })
                    })
                    .collect();
                let open = cells.iter().filter(|&&cell| view.open[cell]).count();
                if open == 0 || open == view.open_cells().len() {
                    continue;
                }
                let (decided, [at_dark, at_light]) = view.leaving(&cells, Some(total))?;
                open_bands += usize::from(at_dark.open + at_light.open > 0);
                marks.extend(decided);
            }
        }
    }
    Ok((marks, open_bands))
}

/// What a mark leads to that the easy techniques refute.
pub struct Refuted {
    /// Everything that each round marks.
    pub rounds: Vec<Vec<Consequence>>,
    /// What the conflict rests on of that.
    pub kept: Vec<Vec<Consequence>>,
    /// The conflict, with the numbers of the board that has only the kept marks.
    pub conflict: Conflict,
}

/// What `assumed` on `side` leads to within four rounds, `None` if it is not refuted.
pub fn refute(puzzle: &Puzzle, board: &Board, side: SideId, assumed: Mark) -> Option<Refuted> {
    View::of(puzzle, board).refute(side, assumed, 4)
}

/// What is wrong with the marks of `board`, the first of several.
pub fn conflict(puzzle: &Puzzle, board: &Board) -> Option<Conflict> {
    View::of(puzzle, board).conflicts().into_iter().next()
}

/// Whether two conflicts are the same but for their numbers.
fn same_place(a: &Conflict, b: &Conflict) -> bool {
    use Conflict::{CountExceeded, CountOutOfReach, EarlyLoop, TooFewSides, TooManyLines};
    match (a, b) {
        (TooManyLines { cell: a, .. }, TooManyLines { cell: b, .. })
        | (TooFewSides { cell: a, .. }, TooFewSides { cell: b, .. }) => a == b,
        (CountExceeded { line: a, .. }, CountExceeded { line: b, .. })
        | (CountOutOfReach { line: a, .. }, CountOutOfReach { line: b, .. }) => a == b,
        (EarlyLoop { cells: a }, EarlyLoop { cells: b }) => a == b,
        _ => false,
    }
}

type Marks = Vec<(SideId, Mark)>;
type Found = Result<Vec<(Marks, Reason)>, Broken>;

#[derive(Clone)]
struct View<'a> {
    n: usize,
    open: Vec<bool>,
    marks: Vec<Mark>,
    puzzle: &'a Puzzle,
}

impl View<'_> {
    fn of<'a>(puzzle: &'a Puzzle, board: &Board) -> View<'a> {
        let n = puzzle.n();
        View {
            n,
            open: (0..n * n).map(|cell| !puzzle.is_black(cell)).collect(),
            marks: (0..2 * n * (n - 1)).map(|side| board.get(side)).collect(),
            puzzle,
        }
    }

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

    /// The two cells of a side, ascending.
    fn cells_of(&self, side: SideId) -> (CellId, CellId) {
        let pairs = (0..self.open.len()).flat_map(|a| {
            let after = self.neighbours(a).filter(move |&b| b > a);
            after.map(move |b| (a, b))
        });
        pairs
            .into_iter()
            .find(|&(a, b)| self.side(a, b) == side)
            .expect("a side has two cells")
    }

    /// The cells next to a cell, ascending.
    fn neighbours(&self, cell: CellId) -> impl Iterator<Item = CellId> + use<> {
        let n = self.n;
        let north = (cell >= n).then(|| cell - n);
        let west = (cell % n > 0).then(|| cell - 1);
        let east = (cell % n < n - 1).then(|| cell + 1);
        let south = (cell < n * (n - 1)).then(|| cell + n);
        [north, west, east, south].into_iter().flatten()
    }

    /// The neighbours across a side with the given mark.
    fn across(&self, cell: CellId, mark: Mark) -> Vec<CellId> {
        let mut cells = Vec::from_iter(self.neighbours(cell));
        cells.retain(|&other| self.marks[self.side(cell, other)] == mark);
        cells
    }

    /// How many sides of a cell have the given mark.
    fn degree(&self, cell: CellId, mark: Mark) -> usize {
        let sides = self.neighbours(cell).map(|other| self.side(cell, other));
        sides.filter(|&side| self.marks[side] == mark).count()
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
        let degree = |cell| self.degree(cell, Mark::Line);
        if a == b || degree(a) != 1 || degree(b) != 1 {
            return None;
        }
        if self.open_cells().into_iter().any(|cell| degree(cell) > 2) {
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
            match self.degree(cell, Mark::Line) {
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
            match self.degree(cell, Mark::Line) + open.len() {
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
        let degree = |cell| self.degree(cell, Mark::Line);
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
            if self.degree(cell, Mark::Line) > 0 || !(2..=3).contains(&ways.len()) {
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
        let mut found = Vec::new();
        for cut in self.small_cuts(2)? {
            if self.count_marks(&cut, Mark::Unknown) > 0 {
                let reason = Reason::TwoWaysIn {
                    sides: [cut[0], cut[1]],
                    part: self.smaller_part(&cut),
                };
                found.push((self.on_open(&cut, Mark::Line), reason));
            }
        }
        Ok(found)
    }

    /// The sets of two sides, or of two and of three, without which the graph of the
    /// sides that are not crosses falls in two, and with any one of which it does
    /// not. Broken if it is in parts already, or falls apart without one side.
    fn small_cuts(&self, most: usize) -> Result<Vec<Vec<SideId>>, Broken> {
        let cells = self.open_cells();
        let ways: Vec<SideId> = (0..self.marks.len())
            .filter(|&side| self.marks[side] != Mark::Cross)
            .collect();
        let mut ways_from = vec![Vec::new(); self.open.len()];
        for &side in &ways {
            let (a, b) = self.cells_of(side);
            ways_from[a].push((b, side));
            ways_from[b].push((a, side));
        }
        let bridges = |cut: &[SideId]| self.bridges(&ways_from, cut);
        let start = cells.first().ok_or(Broken)?;
        let joined = self.reach(*start, |side| self.marks[side] != Mark::Cross);
        if joined.len() < cells.len() || !bridges(&[]).is_empty() {
            return Err(Broken);
        }
        // For each side, those that become bridges without it.
        let partners: Vec<Vec<SideId>> = ways.iter().map(|&side| bridges(&[side])).collect();
        let mut cuts = Vec::new();
        for (i, &a) in ways.iter().enumerate() {
            for (j, &b) in ways.iter().enumerate().skip(i + 1) {
                if partners[i].contains(&b) {
                    cuts.push(vec![a, b]);
                } else if most > 2 {
                    for c in bridges(&[a, b]) {
                        if c > b && !partners[i].contains(&c) && !partners[j].contains(&c) {
                            cuts.push(vec![a, b, c]);
                        }
                    }
                }
            }
        }
        Ok(cuts)
    }

    /// The smaller part that a cut leaves, or the one with the first cell of its
    /// first side.
    fn smaller_part(&self, cut: &[SideId]) -> Vec<CellId> {
        let part = |start| {
            self.reach(start, |side| {
                self.marks[side] != Mark::Cross && !cut.contains(&side)
            })
        };
        let (a, b) = self.cells_of(cut[0]);
        let (first, second) = (part(a), part(b));
        assert_eq!(first.len() + second.len(), self.open_cells().len());
        if first.len() <= second.len() {
            first
        } else {
            second
        }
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
    /// The bridges of the graph of the sides that are not crosses, without the
    /// sides `cut`: each of them is the only way between the cells on its two ends.
    /// A depth first search finds them, as the sides behind which no way leads back.
    fn bridges(&self, ways: &[Vec<(CellId, SideId)>], cut: &[SideId]) -> Vec<SideId> {
        struct Search<'a> {
            ways: &'a [Vec<(CellId, SideId)>],
            cut: &'a [SideId],
            /// When a cell was reached first, from 1, and the earliest cell that
            /// its branch leads back to.
            reached: Vec<usize>,
            back_to: Vec<usize>,
            clock: usize,
            bridges: Vec<SideId>,
        }
        impl Search<'_> {
            fn visit(&mut self, cell: CellId, came_by: SideId) {
                self.clock += 1;
                self.reached[cell] = self.clock;
                self.back_to[cell] = self.clock;
                let ways = self.ways;
                for &(other, side) in &ways[cell] {
                    if side == came_by || self.cut.contains(&side) {
                        continue;
                    }
                    if self.reached[other] == 0 {
                        self.visit(other, side);
                        if self.back_to[other] > self.reached[cell] {
                            self.bridges.push(side);
                        }
                    }
                    self.back_to[cell] = self.back_to[cell].min(self.back_to[other]);
                }
            }
        }
        let mut search = Search {
            ways,
            cut,
            reached: vec![0; ways.len()],
            back_to: vec![0; ways.len()],
            clock: 0,
            bridges: Vec::new(),
        };
        for cell in 0..ways.len() {
            if search.reached[cell] == 0 {
                search.visit(cell, SideId::MAX);
            }
        }
        search.bridges.sort();
        search.bridges
    }

    /// Every way to make the lines across the outline of `cells` add up, tried
    /// one by one: the marks that all of them have in common, and the numbers of
    /// the outline at dark and at light cells. `total` is how many lines leave the
    /// area, if that is known.
    fn leaving(
        &self,
        cells: &[CellId],
        total: Option<usize>,
    ) -> Result<(Marks, [Crossings; 2]), Broken> {
        let is_dark = |cell: CellId| (cell / self.n + cell % self.n) % 2 == 0;
        // The sides from the area to other cells, at dark and at light cells.
        let mut outline = [Vec::new(), Vec::new()];
        let mut numbers = [0, 0];
        let mut inside = vec![false; self.open.len()];
        cells.iter().for_each(|&cell| inside[cell] = true);
        for &cell in cells.iter().filter(|&&cell| self.open[cell]) {
            let colour = usize::from(!is_dark(cell));
            numbers[colour] += 1;
            for other in self.neighbours(cell) {
                if !inside[other] {
                    outline[colour].push(self.side(cell, other));
                }
            }
        }
        let drawn = [0, 1].map(|colour| self.count_marks(&outline[colour], Mark::Line));
        let open = [0, 1].map(|colour| self.count_marks(&outline[colour], Mark::Unknown));
        let mut ways = Vec::new();
        for dark in drawn[0]..=drawn[0] + open[0] {
            for light in drawn[1]..=drawn[1] + open[1] {
                let adds_up = dark + 2 * numbers[1] == light + 2 * numbers[0];
                if adds_up && dark + light >= 2 && total.is_none_or(|total| dark + light == total) {
                    ways.push([dark, light]);
                }
            }
        }
        let Some(&first) = ways.first() else {
            return Err(Broken);
        };
        let mut marks = Vec::new();
        let crossings = [0, 1].map(|colour| {
            let all =
                |lines: usize| open[colour] > 0 && ways.iter().all(|way| way[colour] == lines);
            let case = if all(drawn[colour]) {
                marks.extend(self.on_open(&outline[colour], Mark::Cross));
                Some(Case::Reached)
            } else if all(drawn[colour] + open[colour]) {
                marks.extend(self.on_open(&outline[colour], Mark::Line));
                Some(Case::NeedsAll)
            } else {
                None
            };
            Crossings {
                need: first[colour],
                drawn: drawn[colour],
                open: open[colour],
                case,
            }
        });
        assert!(
            marks.is_empty() || ways.len() == 1,
            "the numbers are not known"
        );
        Ok((marks, crossings))
    }

    fn area_colours(&self) -> Found {
        let n = self.n;
        let cells = self.open_cells();
        let numbers = |cells: &[CellId]| {
            let open = cells.iter().filter(|&&cell| self.open[cell]);
            let (dark, light): (Vec<CellId>, Vec<CellId>) =
                open.partition(|&&cell| (cell / n + cell % n) % 2 == 0);
            (dark.len(), light.len())
        };
        let (dark, light) = numbers(&cells);
        if dark != light {
            return Err(Broken);
        }
        // Areas with their order among those of one size.
        let mut areas: Vec<(Vec<CellId>, bool, Vec<usize>, Area)> = Vec::new();
        let given = |vertical, index| {
            index == 0 || index == n || self.puzzle.count(Line { vertical, index }).is_some()
        };
        for top in 0..n {
            for bottom in top..n {
                for left in 0..n {
                    for right in left..n {
                        let is_row = (left, right) == (0, n - 1);
                        let is_column = (top, bottom) == (0, n - 1);
                        if is_row && given(false, top) && given(false, bottom + 1)
                            || is_column && given(true, left) && given(true, right + 1)
                        {
                            continue;
                        }
                        let inside: Vec<CellId> = (top..=bottom)
                            .flat_map(|r| (left..=right).map(move |c| r * n + c))
                            .collect();
                        let area = Area::Rectangle {
                            top,
                            left,
                            bottom,
                            right,
                        };
                        areas.push((inside, false, vec![top, left, bottom, right], area));
                    }
                }
            }
        }
        for cut in self.small_cuts(3)? {
            if self.count_marks(&cut, Mark::Unknown) > 0 {
                let part = self.smaller_part(&cut);
                areas.push((part.clone(), true, cut, Area::Cells(part)));
            }
        }
        let mut found = Vec::new();
        for (inside, is_cut, key, area) in areas {
            let (dark, light) = numbers(&inside);
            if dark + light == 0 || dark + light == cells.len() {
                continue;
            }
            let (marks, [at_dark, at_light]) = self.leaving(&inside, None)?;
            if !marks.is_empty() {
                let reason = Reason::AreaColours {
                    area,
                    dark,
                    light,
                    at_dark,
                    at_light,
                };
                found.push(((dark + light, is_cut, key), (marks, reason)));
            }
        }
        found.sort_by(|a, b| a.0.cmp(&b.0));
        Ok(found.into_iter().map(|(_, step)| step).collect())
    }
    /// Everything that is wrong with the marks, the first in the canonical order
    /// first.
    fn conflicts(&self) -> Vec<Conflict> {
        let cells = self.open_cells();
        let lines = |cell| self.degree(cell, Mark::Line);
        let mut found = Vec::new();
        for &cell in &cells {
            if lines(cell) > 2 {
                let lines = lines(cell);
                found.push(Conflict::TooManyLines { cell, lines });
            }
        }
        let overfull = !found.is_empty();
        for &cell in &cells {
            let left = lines(cell) + self.degree(cell, Mark::Unknown);
            if left < 2 {
                found.push(Conflict::TooFewSides { cell, left });
            }
        }
        let counted = self.lines().into_iter().filter_map(|line| {
            let sides = self.sides_on(line);
            let count = usize::from(self.puzzle.count(line)?);
            let drawn = self.count_marks(&sides, Mark::Line);
            let open = self.count_marks(&sides, Mark::Unknown);
            Some((line, count, drawn, open))
        });
        let counted: Vec<(Line, usize, usize, usize)> = counted.collect();
        for &(line, count, drawn, _) in &counted {
            if drawn > count {
                found.push(Conflict::CountExceeded { line, count, drawn });
            }
        }
        for &(line, count, drawn, open) in &counted {
            if drawn + open < count {
                found.push(Conflict::CountOutOfReach {
                    line,
                    count,
                    drawn,
                    open,
                });
            }
        }
        if !overfull {
            for &start in &cells {
                let joined = self.reach(start, |side| self.marks[side] == Mark::Line);
                if joined[0] < start
                    || joined.len() == cells.len()
                    || joined.iter().any(|&cell| lines(cell) != 2)
                {
                    continue;
                }
                let mut loop_cells =
                    vec![start, *self.across(start, Mark::Line).iter().min().unwrap()];
                while loop_cells.len() < joined.len() {
                    let last = loop_cells[loop_cells.len() - 1];
                    let mut next = self.across(last, Mark::Line);
                    next.retain(|cell| !loop_cells.contains(cell));
                    loop_cells.push(next[0]);
                }
                found.push(Conflict::EarlyLoop { cells: loop_cells });
            }
        }
        found
    }

    /// What one mark leads to in rounds of the four easy techniques, `most` of them
    /// at most.
    fn refute(&self, side: SideId, assumed: Mark, most: usize) -> Option<Refuted> {
        let mut view = self.clone();
        view.marks[side] = assumed;
        let mut rounds = Vec::new();
        // For each side marked in a round, the sides that its technique read.
        let mut read: Vec<Option<Vec<SideId>>> = vec![None; self.marks.len()];
        loop {
            if let Some(reached) = view.conflicts().into_iter().next() {
                let kept = view.kept(&rounds, &read, &reached);
                let mut view = self.clone();
                view.marks[side] = assumed;
                for consequence in kept.iter().flatten() {
                    view.marks[consequence.side] = consequence.mark;
                }
                // Other conflicts may be gone with the other marks.
                let conflict = view
                    .conflicts()
                    .into_iter()
                    .find(|c| same_place(c, &reached));
                let conflict = conflict.expect("it rests on the kept marks only");
                return Some(Refuted {
                    rounds,
                    kept,
                    conflict,
                });
            }
            if rounds.len() == most {
                return None;
            }
            let easy = [
                (Technique::FullCell, view.full_cell()),
                (Technique::TwoOpenSides, view.two_open_sides()),
                (Technique::NoEarlyLoop, view.no_early_loop()),
                (Technique::LineCount, view.line_count()),
            ];
            let mut round: Vec<Consequence> = Vec::new();
            for (technique, found) in easy {
                for (marks, reason) in found.expect("the marks are not in conflict") {
                    for (side, mark) in marks {
                        if round.iter().all(|earlier| earlier.side != side) {
                            read[side] = Some(view.read_for(&reason));
                            round.push(Consequence {
                                side,
                                mark,
                                technique,
                            });
                        }
                    }
                }
            }
            if round.is_empty() {
                return None;
            }
            round.sort_by_key(|consequence| consequence.side);
            for consequence in &round {
                view.marks[consequence.side] = consequence.mark;
            }
            rounds.push(round);
        }
    }

    /// Those of some sides that have the given mark.
    fn marked(&self, mut sides: Vec<SideId>, mark: Mark) -> Vec<SideId> {
        sides.retain(|&side| self.marks[side] == mark);
        sides
    }

    fn sides_of(&self, cell: CellId) -> Vec<SideId> {
        let sides = self.neighbours(cell).map(|other| self.side(cell, other));
        sides.collect()
    }

    /// The sides whose marks an easy step with this reason rests on.
    fn read_for(&self, reason: &Reason) -> Vec<SideId> {
        match reason {
            Reason::FullCell { cell } => self.marked(self.sides_of(*cell), Mark::Line),
            Reason::TwoOpenSides { cell } => self.marked(self.sides_of(*cell), Mark::Cross),
            Reason::NoEarlyLoop { chain, .. } => {
                let pairs = chain.windows(2);
                pairs.map(|pair| self.side(pair[0], pair[1])).collect()
            }
            Reason::LineCount { line, case, .. } => {
                let mark = match case {
                    Case::Reached => Mark::Line,
                    Case::NeedsAll => Mark::Cross,
                };
                self.marked(self.sides_on(*line), mark)
            }
            _ => panic!("{reason:?} is not easy"),
        }
    }

    /// What is left of the rounds if one goes from the conflict to the marks that it
    /// rests on, from these to those that they rest on, and so on.
    fn kept(
        &self,
        rounds: &[Vec<Consequence>],
        read: &[Option<Vec<SideId>>],
        conflict: &Conflict,
    ) -> Vec<Vec<Consequence>> {
        let mut queue = match conflict {
            Conflict::TooManyLines { cell, .. } => self.marked(self.sides_of(*cell), Mark::Line),
            Conflict::TooFewSides { cell, .. } => self.marked(self.sides_of(*cell), Mark::Cross),
            Conflict::CountExceeded { line, .. } => self.marked(self.sides_on(*line), Mark::Line),
            Conflict::CountOutOfReach { line, .. } => {
                self.marked(self.sides_on(*line), Mark::Cross)
            }
            Conflict::EarlyLoop { cells } => (0..cells.len())
                .map(|at| self.side(cells[at], cells[(at + 1) % cells.len()]))
                .collect(),
        };
        let mut reached = Vec::new();
        while let Some(side) = queue.pop() {
            if let Some(more) = &read[side] {
                if !reached.contains(&side) {
                    reached.push(side);
                    queue.extend(more);
                }
            }
        }
        let keep = |round: &Vec<Consequence>| {
            let mut round = round.clone();
            round.retain(|consequence| reached.contains(&consequence.side));
            round
        };
        rounds.iter().map(keep).collect()
    }

    /// The marks that are refuted in `least` to `most` rounds.
    fn what_if(&self, least: usize, most: usize) -> Found {
        let mut found = Vec::new();
        for side in (0..self.marks.len()).filter(|&side| self.marks[side] == Mark::Unknown) {
            let line = self.refute(side, Mark::Line, most);
            let cross = self.refute(side, Mark::Cross, most);
            if line.is_some() && cross.is_some() {
                return Err(Broken);
            }
            for (assumed, proved, refuted) in [
                (Mark::Line, Mark::Cross, line),
                (Mark::Cross, Mark::Line, cross),
            ] {
                if let Some(refuted) = refuted.filter(|r| r.rounds.len() >= least) {
                    let reason = Reason::WhatIf {
                        side,
                        assumed,
                        rounds: refuted.kept,
                        conflict: refuted.conflict,
                    };
                    found.push((vec![(side, proved)], reason));
                }
            }
        }
        // The sides are in order already.
        found.sort_by_key(|(_, reason)| match reason {
            Reason::WhatIf { rounds, .. } => rounds.len(),
            _ => unreachable!(),
        });
        Ok(found)
    }
}
