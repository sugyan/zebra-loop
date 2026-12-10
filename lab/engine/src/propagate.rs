//! Propagation in synchronous rounds; [`propagate_rounds`] defines them.

use crate::rules::Rules;
use crate::state::{BACKWARD, Contradiction, FORWARD, FRAME, Mark, NONE, State};

/// How a run of rounds ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Outcome {
    /// Nothing more can be derived.
    Fixpoint,
    /// The allowed number of rounds was applied and more marks could be derived.
    Limit,
    /// The state admits no solution.
    Contradiction,
}

/// The result of [`propagate_rounds`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Sweep {
    /// The number of rounds whose marks were set. For
    /// [`Outcome::Contradiction`]: the number of rounds after which the state
    /// was contradictory.
    pub rounds: u32,
    pub outcome: Outcome,
}

/// Applies `rules` until nothing more can be derived.
///
/// Returns `Ok(true)` if the state changed (a side was marked or a label
/// relation was recorded), `Ok(false)` if it was a fixpoint already, and
/// `Err(Contradiction)` if the state admits no solution. After a contradiction
/// the state is of no further use until it is rolled back.
///
/// Every rule is sound: propagation never rules out a solution of the puzzle
/// that agrees with the marks and label relations of the state.
pub fn propagate(state: &mut State, rules: Rules) -> Result<bool, Contradiction> {
    let before = state.trail_len();
    match propagate_rounds(state, rules, u32::MAX).outcome {
        Outcome::Contradiction => Err(Contradiction),
        Outcome::Fixpoint | Outcome::Limit => Ok(state.trail_len() != before),
    }
}

/// Applies `rules` in synchronous rounds, at most `max_rounds` of them.
///
/// # Rounds
///
/// The rules fall into two groups.
///
/// - *Label bookkeeping* only records relations between point labels:
///   `LABEL_LINE`, `LABEL_FULL`, `LABEL_CROSS`, `LABEL_DIAG` and the labelling
///   half of `ONEWAY` (a `Line` side with a direction requirement fixes the
///   labels of its end points).
/// - *Mark rules* derive side marks: `CELL`, `LOOP`, `EXACT`, `BANK`, the
///   crossing half of `ONEWAY`, and `JUNCTION`.
///
/// *Closing the labels* means applying the enabled bookkeeping rules until no
/// new relation arises. It is free: it never counts as a round.
///
/// The function starts by closing the labels. Then it repeats **rounds**. One
/// round is one synchronous sweep:
///
/// 1. every enabled mark rule is evaluated against the state as it is at the
///    start of the round, and the marks it derives are collected;
/// 2. the collected marks are set together;
/// 3. the labels are closed.
///
/// Because step 1 never sees a mark of its own round, the number of rounds does
/// not depend on the order in which cells, counters and sides are visited.
///
/// # Contradictions
///
/// A state is contradictory when
///
/// - a rule reports a contradiction for the state as it stands (a cell with
///   three `Line` sides, a closed loop that misses a cell, a counter that cannot
///   be met, a decided side that disagrees with the labels of its end points), or
/// - closing the labels fails (two points would have to be equal and
///   different, which is also how a crossing against its required direction
///   shows), or
/// - the marks collected in a round ask for both `Line` and `Cross` on one side;
///   this counts as a contradiction of the state after that round.
///
/// # Result
///
/// The rounds stop at a fixpoint (a round would derive no mark), at a
/// contradiction, or when `max_rounds` rounds have been applied and more marks
/// could be derived. [`Sweep::rounds`] is the number of rounds whose marks were
/// set. With [`Outcome::Contradiction`] it is the number of rounds after which
/// the state was contradictory: `0` means that the state was contradictory as
/// given, once its labels were closed.
///
/// With [`Outcome::Limit`] the state holds the marks of `max_rounds` rounds and
/// a later call continues from there; the rounds of the two calls add up to
/// those of a single call.
pub fn propagate_rounds(state: &mut State, rules: Rules, max_rounds: u32) -> Sweep {
    state.watch(rules);
    let mut rounds = 0;
    if state.close_labels(rules).is_err() {
        return state.fail(rounds);
    }
    loop {
        let found = state.scan(rules);
        match found {
            Scan::Broken => return state.fail(rounds),
            Scan::Quiet => {
                state.queues.clear_marks();
                let outcome = Outcome::Fixpoint;
                return Sweep { rounds, outcome };
            }
            Scan::Marks | Scan::Clash => {}
        }
        if rounds == max_rounds {
            // The scanned items stay queued for a later call.
            state.drop_pending();
            let outcome = Outcome::Limit;
            return Sweep { rounds, outcome };
        }
        rounds += 1;
        if found == Scan::Clash {
            return state.fail(rounds);
        }
        state.commit();
        if state.close_labels(rules).is_err() {
            return state.fail(rounds);
        }
    }
}

/// What the mark rules found in the state at the start of a round.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Scan {
    /// No mark to set: a fixpoint.
    Quiet,
    /// At least one mark, no conflict among them.
    Marks,
    /// Some side was asked to be both `Line` and `Cross`.
    Clash,
    /// A rule reported a contradiction for the state as it stands.
    Broken,
}

impl State {
    fn fail(&mut self, rounds: u32) -> Sweep {
        self.drop_pending();
        self.unwatch();
        Sweep {
            rounds,
            outcome: Outcome::Contradiction,
        }
    }

    fn drop_pending(&mut self) {
        for side in self.pending.drain(..) {
            self.pending_mark[usize::from(side)] = Mark::Unknown;
        }
    }

    /// Sets the marks collected by [`State::scan`].
    fn commit(&mut self) {
        self.queues.clear_marks();
        for i in 0..self.pending.len() {
            let side = usize::from(self.pending[i]);
            let mark = std::mem::replace(&mut self.pending_mark[side], Mark::Unknown);
            self.set_raw(side, mark);
        }
        self.pending.clear();
    }

    // ----- label bookkeeping -----

    fn close_labels(&mut self, rules: Rules) -> Result<(), Contradiction> {
        loop {
            if let Some(side) = self.queues.pop_label_side() {
                self.label_side(side, rules)?;
            } else if let Some(cell) = self.queues.pop_label_cell() {
                self.label_cell(cell, rules)?;
            } else {
                return Ok(());
            }
        }
    }

    /// `LABEL_LINE`, `LABEL_CROSS` and the labelling half of `ONEWAY`.
    fn label_side(&mut self, side: usize, rules: Rules) -> Result<(), Contradiction> {
        let [p, q] = self.topo.side_points[side].map(usize::from);
        match self.marks[side] {
            Mark::Unknown => {}
            Mark::Cross => {
                if rules.contains(Rules::LABEL_CROSS) {
                    self.unite(p, q, false)?;
                }
            }
            Mark::Line => {
                if rules.contains(Rules::LABEL_LINE) {
                    self.unite(p, q, true)?;
                }
                let flags = self.dir_flags[side];
                if flags != 0 && rules.contains(Rules::ONEWAY) {
                    let [right, left] = self.topo.side_hands[side].map(usize::from);
                    // The inside is on the right of the direction of travel.
                    if flags & FORWARD != 0 {
                        self.unite(right, FRAME, true)?;
                        self.unite(left, FRAME, false)?;
                    }
                    if flags & BACKWARD != 0 {
                        self.unite(left, FRAME, true)?;
                        self.unite(right, FRAME, false)?;
                    }
                }
            }
        }
        Ok(())
    }

    /// `LABEL_FULL` and `LABEL_DIAG`.
    fn label_cell(&mut self, cell: usize, rules: Rules) -> Result<(), Contradiction> {
        // LABEL_CROSS already relates the end points of every Cross side.
        if rules.contains(Rules::LABEL_FULL)
            && !rules.contains(Rules::LABEL_CROSS)
            && self.cell_line[cell] == 2
        {
            for side in self.topo.cell_sides[cell] {
                if side != NONE && self.marks[usize::from(side)] == Mark::Cross {
                    let [p, q] = self.topo.side_points[usize::from(side)].map(usize::from);
                    self.unite(p, q, false)?;
                }
            }
        }
        if rules.contains(Rules::LABEL_DIAG) {
            let [a, b, c, d] = self.topo.cell_points[cell].map(usize::from);
            if self.relation_raw(a, c) == Some(false) {
                self.unite(b, d, true)?;
            }
            if self.relation_raw(b, d) == Some(false) {
                self.unite(a, c, true)?;
            }
        }
        Ok(())
    }

    // ----- mark rules -----

    /// Evaluates the mark rules on every queued item and collects the marks
    /// they derive in `pending`. The state itself is not changed.
    fn scan(&mut self, rules: Rules) -> Scan {
        debug_assert!(self.pending.is_empty());
        let mut clash = false;
        // A closed loop that misses a cell; the count is exact while no cell is
        // overfull.
        let mut sound = !(rules.intersects(Rules::LOOP | Rules::JUNCTION)
            && self.overfull == 0
            && self.early_loops > 0);
        let mut i = 0;
        while sound && i < self.queues.mark_cells.len() {
            let cell = usize::from(self.queues.mark_cells[i]);
            sound = self.scan_cell(cell, rules, &mut clash);
            i += 1;
        }
        let mut i = 0;
        while sound && rules.contains(Rules::EXACT) && i < self.queues.mark_counters.len() {
            let counter = self.queues.mark_counters[i] as usize;
            sound = self.scan_counter(counter, &mut clash);
            i += 1;
        }
        let mut i = 0;
        while sound && i < self.queues.mark_sides.len() {
            let side = usize::from(self.queues.mark_sides[i]);
            sound = self.scan_side(side, rules, &mut clash);
            i += 1;
        }
        if !sound {
            self.drop_pending();
            Scan::Broken
        } else if clash {
            Scan::Clash
        } else if self.pending.is_empty() {
            Scan::Quiet
        } else {
            Scan::Marks
        }
    }

    /// Asks for `mark` on an `Unknown` side at the end of the round.
    fn emit(&mut self, side: usize, mark: Mark, clash: &mut bool) {
        debug_assert!(self.marks[side] == Mark::Unknown);
        let pending = self.pending_mark[side];
        if pending == Mark::Unknown {
            self.pending_mark[side] = mark;
            self.pending.push(side as u16);
        } else if pending != mark {
            *clash = true;
        }
    }

    /// `CELL`, `LOOP` and `JUNCTION` for one open cell. False on a contradiction.
    fn scan_cell(&mut self, cell: usize, rules: Rules, clash: &mut bool) -> bool {
        let lines = self.cell_line[cell];
        let unknown = self.cell_unknown[cell];
        let sides = self.topo.cell_sides[cell];
        if rules.contains(Rules::CELL) {
            if lines > 2 || lines + unknown < 2 {
                return false;
            }
            let fill = if lines == 2 {
                Some(Mark::Cross)
            } else if lines + unknown == 2 {
                Some(Mark::Line)
            } else {
                None
            };
            if let (Some(mark), true) = (fill, unknown > 0) {
                for side in sides {
                    if side != NONE && self.marks[usize::from(side)] == Mark::Unknown {
                        self.emit(usize::from(side), mark, clash);
                    }
                }
            }
        }
        // The two rules below read the paths, which are exact only while no
        // cell has more than two Line sides.
        if self.overfull > 0 {
            return true;
        }
        if rules.contains(Rules::LOOP)
            && lines == 1
            && unknown > 0
            && self.path_len[cell] < self.n_open
        {
            let far = self.other_end[cell];
            let nbrs = self.topo.cell_nbrs[cell];
            for i in 0..4 {
                if nbrs[i] == far && self.marks[usize::from(sides[i])] == Mark::Unknown {
                    self.emit(usize::from(sides[i]), Mark::Cross, clash);
                }
            }
        }
        if rules.contains(Rules::JUNCTION) && lines < 2 {
            return self.scan_junction(cell, clash);
        }
        true
    }

    /// `JUNCTION` for an open cell with fewer than two `Line` sides.
    fn scan_junction(&mut self, cell: usize, clash: &mut bool) -> bool {
        let sides = self.topo.cell_sides[cell];
        let nbrs = self.topo.cell_nbrs[cell];
        // The Unknown sides that lead into a cell with room for another Line.
        let mut live = [(0usize, 0usize); 4];
        let mut n_live = 0;
        for i in 0..4 {
            if sides[i] == NONE || self.marks[usize::from(sides[i])] != Mark::Unknown {
                continue;
            }
            let (side, nbr) = (usize::from(sides[i]), usize::from(nbrs[i]));
            if self.cell_line[nbr] >= 2 {
                self.emit(side, Mark::Cross, clash);
            } else {
                live[n_live] = (side, nbr);
                n_live += 1;
            }
        }
        let live = &live[..n_live];
        // Per live side: is it part of every / of some viable completion?
        let mut in_all = [true; 4];
        let mut in_some = [false; 4];
        let mut viable = false;
        if self.cell_line[cell] == 1 {
            let closes_early = self.path_len[cell] < self.n_open;
            let far = usize::from(self.other_end[cell]);
            for (i, &(_, nbr)) in live.iter().enumerate() {
                if nbr == far && closes_early {
                    continue;
                }
                viable = true;
                in_some[i] = true;
                for (j, all) in in_all.iter_mut().enumerate() {
                    *all &= j == i;
                }
            }
        } else {
            for (i, &(_, x)) in live.iter().enumerate() {
                for (j, &(_, y)) in live.iter().enumerate().skip(i + 1) {
                    // Two ends of one path: taking both sides closes a loop
                    // of the path plus this cell.
                    let closes_early = self.cell_line[x] == 1
                        && usize::from(self.other_end[x]) == y
                        && self.path_len[x] + 1 < self.n_open;
                    if closes_early {
                        continue;
                    }
                    viable = true;
                    in_some[i] = true;
                    in_some[j] = true;
                    for (k, all) in in_all.iter_mut().enumerate() {
                        *all &= k == i || k == j;
                    }
                }
            }
        }
        if !viable {
            return false;
        }
        for (i, &(side, _)) in live.iter().enumerate() {
            if in_all[i] {
                self.emit(side, Mark::Line, clash);
            } else if !in_some[i] {
                self.emit(side, Mark::Cross, clash);
            }
        }
        true
    }

    /// `EXACT` for one counter. False on a contradiction.
    fn scan_counter(&mut self, counter: usize, clash: &mut bool) -> bool {
        let lines = self.counter_line[counter];
        let unknown = self.counter_unknown[counter];
        let n = self.counter_n[counter];
        if lines > n || lines + unknown < n {
            return false;
        }
        let mark = if lines == n {
            Mark::Cross
        } else if lines + unknown == n {
            Mark::Line
        } else {
            return true;
        };
        if unknown > 0 {
            for i in self.counter_start[counter] as usize..self.counter_start[counter + 1] as usize
            {
                let side = self.counter_sides[i];
                if self.marks[side] == Mark::Unknown {
                    self.emit(side, mark, clash);
                }
            }
        }
        true
    }

    /// `BANK` and the crossing half of `ONEWAY` for one side. False on a
    /// contradiction.
    fn scan_side(&mut self, side: usize, rules: Rules, clash: &mut bool) -> bool {
        let mark = self.marks[side];
        if rules.contains(Rules::BANK) {
            let [p, q] = self.topo.side_points[side].map(usize::from);
            match (mark, self.relation_raw(p, q)) {
                (_, None) | (Mark::Line, Some(true)) | (Mark::Cross, Some(false)) => {}
                (Mark::Unknown, Some(true)) => self.emit(side, Mark::Line, clash),
                (Mark::Unknown, Some(false)) => self.emit(side, Mark::Cross, clash),
                (Mark::Line, Some(false)) | (Mark::Cross, Some(true)) => return false,
            }
        }
        // A side that must be crossed is a given and never Unknown; for it the
        // labelling half of the rule reports labels that rule its direction out.
        let flags = self.dir_flags[side];
        if flags != 0 && mark == Mark::Unknown && rules.contains(Rules::ONEWAY) {
            let [right, left] = self.topo.side_hands[side].map(usize::from);
            let (right, left) = (self.label_raw(right), self.label_raw(left));
            // A forward crossing has its right end point inside and its left
            // end point outside; a backward crossing the other way round.
            let no_forward = right == Some(false) || left == Some(true);
            let no_backward = left == Some(false) || right == Some(true);
            if (flags & FORWARD != 0 && no_forward) || (flags & BACKWARD != 0 && no_backward) {
                self.emit(side, Mark::Cross, clash);
            }
        }
        true
    }
}
