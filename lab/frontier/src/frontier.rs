//! The frontier automaton behind counting and unranking.
//!
//! The scan visits the cells in row-major order and decides, for every cell, which
//! of its east and south sides the loop crosses. The *frontier* is the set of sides
//! between a visited and an unvisited cell. Just before the scan visits cell
//! `(r, c)` it has `n + 1` slots:
//!
//! ```text
//! slot   0 .. c-1    c     c+1 .. n
//! side    south     west    north
//! of     (r, slot)  (r, c)  (r, slot - 1)
//! ```
//!
//! The crossed sides chosen so far form paths through the visited cells. Every path
//! crosses the frontier at exactly two slots, and because paths cannot cross each
//! other in the plane these pairs of slots are properly nested. A state therefore
//! is a balanced bracket word over the slots: [`EMPTY`] for a side that is not
//! crossed, [`LEFT`] for the lower slot of a path and [`RIGHT`] for its higher slot,
//! two bits per slot with slot 0 in the lowest bits.
//!
//! Visiting a cell consumes its west and north slots and writes its south side to
//! slot `c` and its east side to slot `c + 1`, where the next cell finds it as its
//! west side. The east slot of the last cell of a row is always empty; after that
//! cell all slots move up by one, which makes room for the (always empty) west
//! slot of the next row.

use lab_core::{Dir, Grid, SideId};

use crate::Board;

/// Slot value: the side is not crossed.
const EMPTY: u64 = 0;
/// Slot value: the lower of the two slots where one path crosses the frontier.
const LEFT: u64 = 1;
/// Slot value: the higher of the two slots where one path crosses the frontier.
const RIGHT: u64 = 2;

/// Marks a move that the rules do not allow.
pub(crate) const NO_STATE: u64 = u64::MAX;

/// What the board says about one side of a cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SideRule {
    /// The loop cannot cross: frame, blocked neighbour or forbidden side.
    Never,
    Free,
    /// A forced side.
    Always,
}

impl SideRule {
    fn allows_crossing(self) -> bool {
        self != SideRule::Never
    }

    fn allows_staying(self) -> bool {
        self != SideRule::Always
    }
}

/// Everything the scan needs to know about one cell.
#[derive(Clone, Copy, Debug)]
pub(crate) struct CellRule {
    /// Bit offset of the cell's west slot; the north slot follows it.
    shift: u32,
    open: bool,
    /// The last open cell: the only place where the loop may close.
    closes: bool,
    /// The last cell of its row.
    row_end: bool,
    east: SideRule,
    south: SideRule,
}

impl CellRule {
    /// The states that can follow `state` when the scan visits this cell: entry 0
    /// if the loop does not cross the cell's east side, entry 1 if it does;
    /// [`NO_STATE`] where the rules leave no such move.
    ///
    /// Given the two consumed slots, the east side decides the south side, because
    /// an open cell has exactly two crossed sides.
    pub(crate) fn step(&self, state: u64) -> [u64; 2] {
        let west = (state >> self.shift) & 3;
        let north = (state >> (self.shift + 2)) & 3;
        let rest = state & !(0xF << self.shift);
        let south_slot = |value: u64| rest | (value << self.shift);
        let east_slot = |value: u64| rest | (value << (self.shift + 2));

        let mut next = [NO_STATE; 2];
        if !self.open {
            // No path can end at a blocked cell: its sides are never crossed.
            debug_assert!(west == EMPTY && north == EMPTY);
            next[0] = state;
        } else if self.closes {
            // The two ends of the only remaining path meet and close the loop.
            if west == LEFT && north == RIGHT && rest == 0 {
                next[0] = 0;
            }
        } else {
            match (west, north) {
                // A new path starts here and leaves through both remaining sides.
                (EMPTY, EMPTY) => {
                    if self.south.allows_crossing() && self.east.allows_crossing() {
                        next[1] = south_slot(LEFT) | (RIGHT << (self.shift + 2));
                    }
                }
                // One path enters and leaves again, south or east.
                (end, EMPTY) | (EMPTY, end) => {
                    if self.south.allows_crossing() && self.east.allows_staying() {
                        next[0] = south_slot(end);
                    }
                    if self.east.allows_crossing() && self.south.allows_staying() {
                        next[1] = east_slot(end);
                    }
                }
                // Two path ends meet; the cell has no side left to cross.
                _ if !(self.south.allows_staying() && self.east.allows_staying()) => {}
                // Two left ends: the partner of the inner one (north) becomes the
                // left end of the joined path.
                (LEFT, LEFT) => next[0] = rest ^ (3 << partner_above(state, self.shift + 2)),
                // Two right ends: the partner of the inner one (west) becomes the
                // right end of the joined path.
                (RIGHT, RIGHT) => next[0] = rest ^ (3 << partner_below(state, self.shift)),
                // A right end meets a left end: their partners already are the
                // left and right end of the joined path.
                (RIGHT, LEFT) => next[0] = rest,
                // The two ends of one path: joining them would close a loop that
                // misses the cells still to come.
                _ => {}
            }
        }
        if self.row_end {
            for state in &mut next {
                if *state != NO_STATE {
                    *state <<= 2;
                }
            }
        }
        next
    }
}

/// Bit offset of the [`RIGHT`] slot that matches the [`LEFT`] slot at bit `shift`.
fn partner_above(state: u64, shift: u32) -> u32 {
    let mut depth = 0u32;
    let mut at = shift;
    loop {
        match (state >> at) & 3 {
            LEFT => depth += 1,
            RIGHT => depth -= 1,
            _ => {}
        }
        if depth == 0 {
            return at;
        }
        at += 2;
        assert!(at < u64::BITS, "unbalanced frontier state");
    }
}

/// Bit offset of the [`LEFT`] slot that matches the [`RIGHT`] slot at bit `shift`.
fn partner_below(state: u64, shift: u32) -> u32 {
    let mut depth = 0u32;
    let mut at = shift;
    loop {
        match (state >> at) & 3 {
            RIGHT => depth += 1,
            LEFT => depth -= 1,
            _ => {}
        }
        if depth == 0 {
            return at;
        }
        assert!(at >= 2, "unbalanced frontier state");
        at -= 2;
    }
}

/// The rules of the cells of one board in scan order, up to the cell where the
/// loop closes. Any cell after that one is blocked and has nothing to decide.
#[derive(Clone, Debug)]
pub(crate) struct Scan {
    rules: Vec<CellRule>,
}

impl Scan {
    /// `None` if the board has no loop for one of these simple reasons:
    ///
    /// - it has no open cell;
    /// - a forced side cannot be crossed;
    /// - it has more open cells of one colour than of the other, while a loop
    ///   alternates between dark and light cells;
    /// - an open cell has fewer than two sides that can be crossed or more than
    ///   two forced sides, while a loop crosses exactly two sides of every cell.
    ///
    /// # Panics
    /// If the board is malformed; see [`Board`].
    pub(crate) fn new(board: &Board) -> Option<Scan> {
        board.assert_well_formed();
        let grid = Grid::new(board.n);
        for side in 0..grid.n_sides() {
            if board.forced[side] && !board.side_is_usable(side) {
                return None;
            }
        }
        let last = board.blocked.iter().rposition(|&blocked| !blocked)?;
        let open = || (0..=last).filter(|&cell| !board.blocked[cell]);
        let n_dark = open().filter(|&cell| grid.is_dark(cell)).count();
        if 2 * n_dark != board.n_open() {
            return None;
        }
        for cell in open() {
            let sides = grid.cell_sides(cell).into_iter().flatten();
            let n_usable = sides.clone().filter(|&s| board.side_is_usable(s)).count();
            let n_forced = sides.filter(|&s| board.forced[s]).count();
            if n_usable < 2 || n_forced > 2 {
                return None;
            }
        }

        let side_rule = |side: Option<SideId>| match side {
            Some(side) if !board.side_is_usable(side) => SideRule::Never,
            Some(side) if board.forced[side] => SideRule::Always,
            Some(_) => SideRule::Free,
            None => SideRule::Never,
        };
        let rules = (0..=last)
            .map(|cell| {
                let (_, c) = grid.cell_rc(cell);
                CellRule {
                    shift: 2 * c as u32,
                    open: !board.blocked[cell],
                    closes: cell == last,
                    row_end: c + 1 == board.n,
                    east: side_rule(grid.cell_side(cell, Dir::E)),
                    south: side_rule(grid.cell_side(cell, Dir::S)),
                }
            })
            .collect();
        Some(Scan { rules })
    }

    /// One rule per scanned cell; the index is the cell id.
    pub(crate) fn rules(&self) -> &[CellRule] {
        &self.rules
    }
}

/// Bits of an edge that hold the index of the state it starts from.
const FROM_BITS: u32 = 29;
/// Bits of an edge below the state it leads to.
const STATE_SHIFT: u32 = FROM_BITS + 1;
/// Bits of a state: two for each of the `n + 1` slots.
const STATE_BITS: u32 = 2 * (lab_core::MAX_N as u32 + 1);
const _: () = assert!(STATE_BITS + STATE_SHIFT <= u64::BITS);

/// One move of the automaton, packed so that sorting groups the moves by the state
/// they lead to: the target state, the index of the source state in its layer and
/// whether the move crosses the east side of the cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Edge(u64);

impl Edge {
    fn new(to: u64, from: usize, east: usize) -> Edge {
        debug_assert!(to >> STATE_BITS == 0 && east < 2);
        Edge((to << STATE_SHIFT) | ((from as u64) << 1) | east as u64)
    }

    /// The state this move leads to.
    pub(crate) fn to(self) -> u64 {
        self.0 >> STATE_SHIFT
    }

    /// Index of the state this move starts from, in the layer it was expanded from.
    pub(crate) fn from(self) -> usize {
        ((self.0 >> 1) & ((1 << FROM_BITS) - 1)) as usize
    }

    /// 1 if the move crosses the east side of the cell, else 0.
    pub(crate) fn east(self) -> usize {
        (self.0 & 1) as usize
    }
}

/// Replaces `edges` with all moves from `states` across the cell of `rule`, sorted
/// by target state. The order within one target state is by source index.
pub(crate) fn expand(rule: &CellRule, states: &[u64], edges: &mut Vec<Edge>) {
    assert!(
        states.len() <= 1 << FROM_BITS,
        "too many frontier states in one layer"
    );
    edges.clear();
    for (from, &state) in states.iter().enumerate() {
        for (east, &to) in rule.step(state).iter().enumerate() {
            if to != NO_STATE {
                edges.push(Edge::new(to, from, east));
            }
        }
    }
    edges.sort_unstable();
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A state from one glyph per slot, slot 0 first: `.` empty, `(` left, `)` right.
    fn word(text: &str) -> u64 {
        text.chars().rev().fold(0, |state, glyph| {
            let slot = match glyph {
                '.' => EMPTY,
                '(' => LEFT,
                ')' => RIGHT,
                other => panic!("unknown glyph {other:?}"),
            };
            (state << 2) | slot
        })
    }

    /// A free inner cell in column `c`.
    fn inner(c: u32) -> CellRule {
        CellRule {
            shift: 2 * c,
            open: true,
            closes: false,
            row_end: false,
            east: SideRule::Free,
            south: SideRule::Free,
        }
    }

    #[test]
    fn partners() {
        let state = word("(()())..()");
        for (left, right) in [(0, 5), (1, 2), (3, 4), (8, 9)] {
            assert_eq!(partner_above(state, 2 * left), 2 * right);
            assert_eq!(partner_below(state, 2 * right), 2 * left);
        }
    }

    #[test]
    fn a_new_path_needs_both_sides() {
        let state = word("(..).");
        assert_eq!(inner(1).step(state), [NO_STATE, word("(()).")]);
        for (east, south) in [
            (SideRule::Never, SideRule::Free),
            (SideRule::Free, SideRule::Never),
        ] {
            let rule = CellRule {
                east,
                south,
                ..inner(1)
            };
            assert_eq!(rule.step(state), [NO_STATE; 2]);
        }
    }

    #[test]
    fn a_path_goes_south_or_east() {
        // The path end arrives from the north or from the west.
        for state in [word("(.).."), word("()...")] {
            assert_eq!(inner(1).step(state), [word("()..."), word("(.)..")]);
            let wall_south = CellRule {
                south: SideRule::Never,
                ..inner(1)
            };
            assert_eq!(wall_south.step(state), [NO_STATE, word("(.)..")]);
            let must_south = CellRule {
                south: SideRule::Always,
                ..inner(1)
            };
            assert_eq!(must_south.step(state), [word("()..."), NO_STATE]);
            let must_east = CellRule {
                east: SideRule::Always,
                ..inner(1)
            };
            assert_eq!(must_east.step(state), [NO_STATE, word("(.)..")]);
        }
    }

    #[test]
    fn joined_paths_keep_a_balanced_word() {
        // Two left ends, two right ends, a right end and a left end.
        assert_eq!(inner(1).step(word(".(())")), [word("...()"), NO_STATE]);
        assert_eq!(inner(2).step(word("(()).")), [word("()..."), NO_STATE]);
        assert_eq!(inner(1).step(word("()().")), [word("(..)."), NO_STATE]);
        // Nested deeper: the partner is found past an inner pair.
        assert_eq!(inner(0).step(word("((()))")), [word("..()()"), NO_STATE]);
        assert_eq!(
            inner(0).step(word("((())())")),
            [word("..()(())"), NO_STATE]
        );
        assert_eq!(inner(4).step(word("(()())")), [word("(()).."), NO_STATE]);
        // A forced side leaves no room for a join.
        let must_east = CellRule {
            east: SideRule::Always,
            ..inner(1)
        };
        assert_eq!(must_east.step(word("()().")), [NO_STATE; 2]);
    }

    #[test]
    fn the_loop_closes_only_at_the_end() {
        let closing = CellRule {
            closes: true,
            east: SideRule::Never,
            south: SideRule::Never,
            ..inner(1)
        };
        // The two ends of one path may not meet early.
        assert_eq!(inner(1).step(word(".()..")), [NO_STATE; 2]);
        assert_eq!(closing.step(word(".()..")), [0, NO_STATE]);
        // Another path is still open, or the ends belong to different paths.
        assert_eq!(closing.step(word(".()()")), [NO_STATE; 2]);
        assert_eq!(closing.step(word("()().")), [NO_STATE; 2]);
        assert_eq!(closing.step(word(".....")), [NO_STATE; 2]);
    }

    #[test]
    fn blocked_cells_and_row_ends() {
        let blocked = CellRule {
            open: false,
            east: SideRule::Never,
            south: SideRule::Never,
            ..inner(1)
        };
        assert_eq!(blocked.step(word("(..).")), [word("(..)."), NO_STATE]);
        // After the last cell of a row the slots move up by one.
        let row_end = CellRule {
            row_end: true,
            east: SideRule::Never,
            ..inner(3)
        };
        assert_eq!(row_end.step(word("(..).")), [word(".(..)"), NO_STATE]);
        assert_eq!(row_end.step(word("(...)")), [word(".(..)"), NO_STATE]);
    }

    #[test]
    fn edges_sort_by_target_state() {
        let states = [word("(.).."), word("()...")];
        let mut edges = Vec::new();
        expand(&inner(1), &states, &mut edges);
        let seen: Vec<_> = edges
            .iter()
            .map(|edge| (edge.to(), edge.from(), edge.east()))
            .collect();
        let (south, east) = (word("()..."), word("(.).."));
        assert!(south < east);
        assert_eq!(
            seen,
            [(south, 0, 0), (south, 1, 0), (east, 0, 1), (east, 1, 1)]
        );
        // A state that uses the top slot of the largest board survives packing.
        let wide = word(".(.............()");
        let last = (1 << FROM_BITS) - 1;
        let edge = Edge::new(wide, last, 1);
        assert_eq!((edge.to(), edge.from(), edge.east()), (wide, last, 1));
    }

    #[test]
    fn scan_rules_follow_the_board() {
        let mut board = Board::open(4);
        let grid = board.grid();
        board.blocked[grid.cell(3, 2)] = true;
        board.blocked[grid.cell(3, 3)] = true;
        board.forbidden[grid.v_side(1, 1)] = true;
        board.forced[grid.h_side(0, 1)] = true;
        let scan = Scan::new(&board).expect("nothing rules a loop out");
        let rules = scan.rules();
        let rule = |r: usize, c: usize| rules[grid.cell(r, c)];
        // The scan stops at the last open cell.
        assert_eq!(rules.len(), 14);
        assert!(rule(3, 1).closes && !rule(3, 0).closes);
        assert!(rules.iter().all(|rule| rule.open));
        // A forbidden side, a forced side and a free side.
        assert_eq!(rule(1, 1).east, SideRule::Never);
        assert_eq!(rule(0, 1).south, SideRule::Always);
        assert_eq!(rule(1, 1).south, SideRule::Free);
        // The frame and blocked neighbours.
        assert_eq!(rule(0, 3).east, SideRule::Never);
        assert_eq!(rule(3, 0).south, SideRule::Never);
        assert_eq!(rule(2, 2).south, SideRule::Never);
        assert_eq!(rule(3, 1).east, SideRule::Never);
        assert!(rule(0, 3).row_end && !rule(0, 2).row_end);
        assert_eq!((rule(1, 0).shift, rule(1, 2).shift), (0, 4));

        // Blocked cells before the last open one are scanned as well.
        let mut board = Board::open(4);
        board.blocked[grid.cell(0, 0)] = true;
        board.blocked[grid.cell(0, 1)] = true;
        let scan = Scan::new(&board).expect("nothing rules a loop out");
        assert_eq!(scan.rules().len(), 16);
        assert!(!scan.rules()[0].open && !scan.rules()[1].open && scan.rules()[2].open);
        assert_eq!(scan.rules()[4].south, SideRule::Free);
    }

    #[test]
    fn boards_without_a_chance_are_not_scanned() {
        let grid = Grid::new(4);
        let rejected = |change: &dyn Fn(&mut Board)| {
            let mut board = Board::open(4);
            change(&mut board);
            Scan::new(&board).is_none()
        };
        assert!(!rejected(&|_| {}));
        // No open cell.
        assert!(rejected(&|board| board.blocked.fill(true)));
        // A forced side that is forbidden or touches a blocked cell.
        assert!(rejected(&|board| {
            board.forced[grid.v_side(1, 1)] = true;
            board.forbidden[grid.v_side(1, 1)] = true;
        }));
        assert!(rejected(&|board| {
            board.blocked[grid.cell(1, 1)] = true;
            board.blocked[grid.cell(1, 2)] = true;
            board.forced[grid.h_side(0, 1)] = true;
        }));
        // More dark than light cells, or the reverse.
        assert!(rejected(&|board| board.blocked[grid.cell(1, 2)] = true));
        assert!(rejected(&|board| board.blocked[grid.cell(1, 1)] = true));
        assert!(!rejected(&|board| {
            board.blocked[grid.cell(1, 1)] = true;
            board.blocked[grid.cell(1, 2)] = true;
        }));
        // A corner that cannot be left twice, an inner cell that must be left
        // three times.
        assert!(rejected(&|board| board.forbidden[grid.h_side(0, 0)] = true));
        assert!(rejected(&|board| {
            for side in grid
                .cell_sides(grid.cell(2, 1))
                .into_iter()
                .flatten()
                .take(3)
            {
                board.forced[side] = true;
            }
        }));
        assert!(!rejected(&|board| {
            for side in grid
                .cell_sides(grid.cell(2, 1))
                .into_iter()
                .flatten()
                .take(2)
            {
                board.forced[side] = true;
            }
        }));
    }
}
