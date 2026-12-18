//! The window techniques: "cell-patterns", "block-patterns" and
//! "wide-patterns".
//!
//! A window is a block of cells with all of its corner points: one cell and
//! four points, 2×2 cells and nine points, 2×3 or 3×2 cells and twelve
//! points. The technique enumerates every inside/outside labelling of the
//! window's points that is consistent with what is known locally:
//!
//! - the labels and the pairwise label relations of the window's points, as
//!   the full label bookkeeping knows them (this covers the marks of the
//!   window's sides, since a `Line` makes its end points differ and a `Cross`
//!   makes them equal; points on the frame are outside);
//! - every open cell of the window has exactly two crossed sides and every
//!   blocked cell none;
//! - every counting clue all of whose sides lie in the window holds;
//! - a crossed side with a direction requirement has the point on the right
//!   of the allowed direction inside;
//! - the crossed sides do not form a closed loop inside the window, unless
//!   that loop passes through every open cell of the board.
//!
//! A side of the window that is crossed in every surviving labelling is a
//! line, one that is crossed in none is a cross. No surviving labelling is a
//! contradiction.

use std::sync::OnceLock;

use lab_core::{Clue, SideId};
use lab_engine::{Contradiction, Mark, State};

use crate::board::{BACKWARD, FORWARD, sorted};
use crate::labels::Labels;
use crate::ladder::Technique;
use crate::step::{Deduction, Focus, Step};

/// The shapes of a window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    /// One cell.
    Cell,
    /// 2×2 cells.
    Block,
    /// Two rows of three cells.
    Wide,
    /// Three rows of two cells.
    Tall,
}

impl Kind {
    pub const ALL: [Kind; 4] = [Kind::Cell, Kind::Block, Kind::Wide, Kind::Tall];

    pub fn index(self) -> usize {
        match self {
            Kind::Cell => 0,
            Kind::Block => 1,
            Kind::Wide => 2,
            Kind::Tall => 3,
        }
    }

    /// Rows and columns of cells.
    pub fn dims(self) -> (usize, usize) {
        match self {
            Kind::Cell => (1, 1),
            Kind::Block => (2, 2),
            Kind::Wide => (2, 3),
            Kind::Tall => (3, 2),
        }
    }

    /// The shapes a window technique looks at, in canonical order.
    pub fn of(technique: Technique) -> &'static [Kind] {
        match technique {
            Technique::CellPatterns => &[Kind::Cell],
            Technique::BlockPatterns => &[Kind::Block],
            Technique::WidePatterns => &[Kind::Wide, Kind::Tall],
            _ => &[],
        }
    }

    fn tables(self) -> &'static Tables {
        static TABLES: OnceLock<[Tables; 4]> = OnceLock::new();
        &TABLES.get_or_init(|| Kind::ALL.map(Tables::new))[self.index()]
    }
}

/// The most points and sides a window has.
const MAX_POINTS: usize = 12;
const MAX_SIDES: usize = 17;

/// The geometry of one window shape and its labellings.
///
/// Points are numbered row by row. Sides are numbered with the horizontal
/// segments first (those between two points of one row, which are horizontal
/// sides of the board), then the vertical ones. A *labelling* is a bit set
/// over the points: bit `i` is set if point `i` is inside the loop.
struct Tables {
    h: usize,
    w: usize,
    points: usize,
    /// Number of horizontal segments, which is the index of the first
    /// vertical one.
    n_horizontal: usize,
    /// Per side: its two end points, the top or left one first.
    side_points: Vec<[u8; 2]>,
    /// Per labelling: the sides it crosses.
    cross: Vec<u32>,
    /// Per set of open cells (bit `lr * w + lc`): the labellings that give
    /// every open cell two crossed sides and every blocked cell none.
    valid: Vec<Vec<u64>>,
    /// The same without the labellings that close a loop inside the window.
    no_loop: Vec<Vec<u64>>,
    /// The loops that fit in the window: their sides and their length.
    loops: Vec<(u32, usize)>,
}

impl Tables {
    fn new(kind: Kind) -> Tables {
        let (h, w) = kind.dims();
        let pw = w + 1;
        let points = (h + 1) * pw;
        let mut side_points = Vec::new();
        for lr in 0..=h {
            for lc in 0..w {
                side_points.push([(lr * pw + lc) as u8, (lr * pw + lc + 1) as u8]);
            }
        }
        let n_horizontal = side_points.len();
        for lr in 0..h {
            for lc in 0..=w {
                side_points.push([(lr * pw + lc) as u8, ((lr + 1) * pw + lc) as u8]);
            }
        }
        let horizontal = |lr: usize, lc: usize| 1u32 << (lr * w + lc);
        let vertical = |lr: usize, lc: usize| 1u32 << (n_horizontal + lr * pw + lc);

        let cross: Vec<u32> = (0..1u32 << points)
            .map(|x| {
                side_points
                    .iter()
                    .enumerate()
                    .filter(|&(_, &[a, b])| (x >> a ^ x >> b) & 1 == 1)
                    .fold(0, |mask, (s, _)| mask | 1 << s)
            })
            .collect();

        // A loop inside a window of at most two rows or two columns is the
        // ring of cells round a rectangle of two or more rows and columns.
        let mut loops = Vec::new();
        for top in 0..h {
            for bottom in top + 1..h {
                for left in 0..w {
                    for right in left + 1..w {
                        let mut mask = 0;
                        for lc in left..right {
                            mask |= vertical(top, lc + 1) | vertical(bottom, lc + 1);
                        }
                        for lr in top..bottom {
                            mask |= horizontal(lr + 1, left) | horizontal(lr + 1, right);
                        }
                        let rows = bottom - top + 1;
                        let columns = right - left + 1;
                        loops.push((mask, 2 * (rows + columns) - 4));
                    }
                }
            }
        }

        let words = (1usize << points).div_ceil(64);
        // Per cell: the labellings with exactly two, and with none, of its
        // sides crossed.
        let mut two = Vec::new();
        let mut none = Vec::new();
        for lr in 0..h {
            for lc in 0..w {
                let sides = horizontal(lr, lc)
                    | horizontal(lr + 1, lc)
                    | vertical(lr, lc)
                    | vertical(lr, lc + 1);
                let with = |count: u32| -> Vec<u64> {
                    let mut set = vec![0u64; words];
                    for (x, &crossed) in cross.iter().enumerate() {
                        if (crossed & sides).count_ones() == count {
                            set[x / 64] |= 1 << (x % 64);
                        }
                    }
                    set
                };
                two.push(with(2));
                none.push(with(0));
            }
        }
        let mut closes = vec![0u64; words];
        for (x, &crossed) in cross.iter().enumerate() {
            if loops.iter().any(|&(mask, _)| crossed & mask == mask) {
                closes[x / 64] |= 1 << (x % 64);
            }
        }
        let mut valid = Vec::new();
        let mut no_loop = Vec::new();
        for open in 0..1usize << (h * w) {
            let mut set = vec![u64::MAX; words];
            for cell in 0..h * w {
                let fits = if open >> cell & 1 == 1 {
                    &two[cell]
                } else {
                    &none[cell]
                };
                for (word, &allowed) in set.iter_mut().zip(fits) {
                    *word &= allowed;
                }
            }
            if words * 64 > 1 << points {
                set[0] &= (1u64 << (1 << points)) - 1;
            }
            no_loop.push(set.iter().zip(&closes).map(|(&s, &c)| s & !c).collect());
            valid.push(set);
        }
        Tables {
            h,
            w,
            points,
            n_horizontal,
            side_points,
            cross,
            valid,
            no_loop,
            loops,
        }
    }
}

/// "No entry" in the lists of a [`Registry`].
const END: u32 = u32::MAX;

/// A counting clue inside a window: exactly `n` of the sides in `mask` are
/// crossed.
#[derive(Clone, Copy, Debug)]
struct Inside {
    mask: u32,
    n: u32,
    next: u32,
}

/// For every window: the counting clues all of whose sides lie in it.
#[derive(Clone, Debug, Default)]
pub(crate) struct Registry {
    /// Per shape and window: the first entry of its list, or `END`.
    heads: [Vec<u32>; 4],
    entries: Vec<Inside>,
}

impl Registry {
    /// Collects the counters of `state` for the windows of the given shapes.
    /// Counters that are decided from the start (walls, arrows), that range
    /// over a single side or that list a side twice are left out.
    pub fn build(&mut self, state: &State, kinds: [bool; 4]) {
        let grid = state.grid();
        let n = grid.n();
        self.entries.clear();
        for kind in Kind::ALL {
            let (h, w) = kind.dims();
            let heads = &mut self.heads[kind.index()];
            heads.clear();
            if kinds[kind.index()] && h <= n && w <= n {
                heads.resize((n - h + 1) * (n - w + 1), END);
            }
        }
        let clues = &state.puzzle().clues;
        let mut ends: Vec<(bool, usize, usize)> = Vec::with_capacity(MAX_SIDES);
        for counter in state.counters() {
            if !(2..=MAX_SIDES).contains(&counter.sides.len())
                || matches!(clues[counter.clue], Clue::Wall { .. } | Clue::Arrow { .. })
            {
                continue;
            }
            // The points the sides touch, as a bounding box.
            let (mut top, mut left) = (usize::MAX, usize::MAX);
            let (mut bottom, mut right) = (0, 0);
            ends.clear();
            for &side in counter.sides {
                let (is_v, r, c) = grid.side_rc(side);
                ends.push((is_v, r, c));
                let (r0, c0) = if is_v { (r, c + 1) } else { (r + 1, c) };
                top = top.min(r0);
                left = left.min(c0);
                bottom = bottom.max(r + 1);
                right = right.max(c + 1);
            }
            for kind in Kind::ALL {
                let (h, w) = kind.dims();
                if self.heads[kind.index()].is_empty() || bottom - top > h || right - left > w {
                    continue;
                }
                let tables = kind.tables();
                for r in bottom.saturating_sub(h)..=top.min(n - h) {
                    for c in right.saturating_sub(w)..=left.min(n - w) {
                        let mut mask = 0u32;
                        let mut repeats = false;
                        for &(is_v, sr, sc) in &ends {
                            let s = if is_v {
                                tables.n_horizontal + (sr - r) * (w + 1) + (sc + 1 - c)
                            } else {
                                (sr + 1 - r) * w + (sc - c)
                            };
                            repeats |= mask >> s & 1 == 1;
                            mask |= 1 << s;
                        }
                        if repeats {
                            continue;
                        }
                        let head = &mut self.heads[kind.index()][r * (n - w + 1) + c];
                        self.entries.push(Inside {
                            mask,
                            n: counter.n as u32,
                            next: *head,
                        });
                        *head = (self.entries.len() - 1) as u32;
                    }
                }
            }
        }
    }
}

/// "Not evaluated yet" in a [`Cache`]; no signature has its top bits set.
const STALE: u64 = u64::MAX;

/// Per window: the label signature for which its last evaluation found
/// nothing. The result of a window depends on the labels of its points and on
/// fixed facts of the puzzle only, so an unchanged signature means that there
/// is still nothing to find.
#[derive(Clone, Debug, Default)]
pub(crate) struct Cache {
    quiet: [Vec<u64>; 4],
}

impl Cache {
    /// Forgets everything; for a new puzzle of size `n`.
    pub fn reset(&mut self, n: usize) {
        for kind in Kind::ALL {
            let (h, w) = kind.dims();
            let quiet = &mut self.quiet[kind.index()];
            quiet.clear();
            if h <= n && w <= n {
                quiet.resize((n - h + 1) * (n - w + 1), STALE);
            }
        }
    }
}

/// The fixed facts of a puzzle that the windows read.
pub(crate) struct Fixed<'a> {
    pub n: usize,
    pub n_open: usize,
    pub blocked: &'a [bool],
    /// Per side: the direction flags.
    pub dir: &'a [u8],
    pub registry: &'a Registry,
}

/// What one window proves: the sides to mark, by their ids on the board.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Found {
    sides: [u16; MAX_SIDES],
    lines: u32,
    crosses: u32,
}

impl Found {
    /// The proved marks in the order of the window's sides.
    pub fn marks(&self) -> impl Iterator<Item = (SideId, Mark)> + '_ {
        (0..MAX_SIDES).filter_map(|s| {
            let mark = if self.lines >> s & 1 == 1 {
                Mark::Line
            } else if self.crosses >> s & 1 == 1 {
                Mark::Cross
            } else {
                return None;
            };
            Some((usize::from(self.sides[s]), mark))
        })
    }
}

/// Evaluates the window of shape `kind` whose top-left cell is `(r, c)`.
///
/// `labels` is a snapshot of the label classes; it may be older than the
/// marks of `state` (the result is then sound but may miss something that a
/// fresh snapshot gives). Only `Unknown` sides are reported.
pub(crate) fn evaluate(
    kind: Kind,
    r: usize,
    c: usize,
    fixed: &Fixed<'_>,
    labels: &Labels,
    state: &State,
    cache: &mut Cache,
) -> Result<Option<Found>, Contradiction> {
    let t = kind.tables();
    let (h, w, n) = (t.h, t.w, fixed.n);
    let quiet = &mut cache.quiet[kind.index()][r * (n - w + 1) + c];

    // The label classes of the window's points. `rep` is the first point of
    // the window in the same class, or `KNOWN` for a point with a known
    // label; `odd` tells whether the label differs from that of `rep` (for a
    // known label: whether the point is inside).
    const KNOWN: usize = 15;
    let mut class = [0u16; MAX_POINTS];
    let mut inside = [false; MAX_POINTS];
    let mut rep = [0usize; MAX_POINTS];
    let mut odd = [false; MAX_POINTS];
    let mut signature = 0u64;
    let mut i = 0;
    for lr in 0..=h {
        let row = (r + lr) * (n + 1) + c;
        for lc in 0..=w {
            class[i] = labels.class[row + lc];
            inside[i] = labels.inside[row + lc];
            if class[i] == 0 {
                rep[i] = KNOWN;
                odd[i] = inside[i];
            } else {
                rep[i] = (0..i).find(|&j| class[j] == class[i]).unwrap_or(i);
                odd[i] = inside[i] != inside[rep[i]];
            }
            signature |= ((rep[i] as u64) << 1 | u64::from(odd[i])) << (5 * i);
            i += 1;
        }
    }
    if signature == *quiet {
        return Ok(None);
    }

    // The sides of the window on the board, the `Unknown` ones among them
    // (the candidates), and the direction requirements as pairs of a side and
    // the point that has to be inside when the side is crossed.
    let mut found = Found::default();
    let mut candidates = 0u32;
    let mut required = [(0u32, 0u32); 2 * MAX_SIDES];
    let mut n_required = 0;
    let mut look = |s: usize, side: usize| {
        found.sides[s] = side as u16;
        if state.mark(side) == Mark::Unknown {
            candidates |= 1 << s;
        }
        let flags = fixed.dir[side];
        if flags != 0 {
            let [a, b] = t.side_points[s];
            // Going forward across a horizontal side the right hand is at its
            // left end, across a vertical side at its bottom end.
            let (right, left) = if s < t.n_horizontal { (a, b) } else { (b, a) };
            if flags & FORWARD != 0 {
                required[n_required] = (1 << s, 1 << right);
                n_required += 1;
            }
            if flags & BACKWARD != 0 {
                required[n_required] = (1 << s, 1 << left);
                n_required += 1;
            }
        }
    };
    for lr in 0..=h {
        let pr = r + lr;
        if pr == 0 || pr == n {
            continue;
        }
        let first = n * (n - 1) + (pr - 1) * n + c;
        for lc in 0..w {
            look(lr * w + lc, first + lc);
        }
    }
    for lr in 0..h {
        for lc in 0..=w {
            let pc = c + lc;
            if pc == 0 || pc == n {
                continue;
            }
            look(
                t.n_horizontal + lr * (w + 1) + lc,
                (r + lr) * (n - 1) + pc - 1,
            );
        }
    }
    if candidates == 0 {
        *quiet = signature;
        return Ok(None);
    }

    let mut open = 0;
    for lr in 0..h {
        for lc in 0..w {
            if !fixed.blocked[(r + lr) * n + c + lc] {
                open |= 1 << (lr * w + lc);
            }
        }
    }
    // A loop inside the window is fine if it is the whole solution.
    let whole = t.loops.iter().any(|&(_, len)| len == fixed.n_open);
    let valid = if whole {
        &t.valid[open]
    } else {
        &t.no_loop[open]
    };

    // The labellings that respect the classes: a fixed part plus any
    // combination of the classes without a known label.
    let mut start = 0u32;
    let mut flips = [0u32; MAX_POINTS];
    let mut slot = [0usize; MAX_POINTS];
    let mut free = 0;
    for i in 0..t.points {
        if odd[i] {
            start |= 1 << i;
        }
        if rep[i] == i {
            slot[i] = free;
            flips[free] = 1 << i;
            free += 1;
        } else if rep[i] != KNOWN {
            flips[slot[rep[i]]] |= 1 << i;
        }
    }
    let head = fixed.registry.heads[kind.index()][r * (n - w + 1) + c];

    let mut x = start;
    let mut always = u32::MAX;
    let mut ever = 0u32;
    let mut alive = false;
    'labellings: for step in 0..1u32 << free {
        if step != 0 {
            // Gray code: one class changes sides per step.
            x ^= flips[step.trailing_zeros() as usize];
        }
        if valid[(x >> 6) as usize] >> (x & 63) & 1 == 0 {
            continue;
        }
        let crossed = t.cross[x as usize];
        if whole
            && t.loops
                .iter()
                .any(|&(mask, len)| crossed & mask == mask && len != fixed.n_open)
        {
            continue;
        }
        for &(side, right) in &required[..n_required] {
            if crossed & side != 0 && x & right == 0 {
                continue 'labellings;
            }
        }
        let mut entry = head;
        while entry != END {
            let inside = fixed.registry.entries[entry as usize];
            if (crossed & inside.mask).count_ones() != inside.n {
                continue 'labellings;
            }
            entry = inside.next;
        }
        alive = true;
        always &= crossed;
        ever |= crossed;
        if always & candidates == 0 && ever & candidates == candidates {
            // Every candidate is crossed in one labelling and not in another.
            *quiet = signature;
            return Ok(None);
        }
    }
    if !alive {
        return Err(Contradiction);
    }
    found.lines = always & candidates;
    found.crosses = !ever & candidates;
    if found.lines | found.crosses == 0 {
        *quiet = signature;
        return Ok(None);
    }
    Ok(Some(found))
}

/// The clues that the window of `h` by `w` cells at row `r` and column `c`
/// holds every labelling to, in ascending order: the counting clues that
/// lie in the window with all their sides, as the [`Registry`] has them, and
/// the one-way sides among the sides of the window. A side lies in the
/// window if both its end points are points of the window.
fn window_clues(state: &State, r: usize, c: usize, h: usize, w: usize) -> Vec<usize> {
    let grid = state.grid();
    let clues = &state.puzzle().clues;
    let inside = |side: SideId| {
        let (p, q) = grid.side_points(side);
        [p, q].into_iter().all(|point| {
            let (pr, pc) = grid.point_rc(point);
            (r..=r + h).contains(&pr) && (c..=c + w).contains(&pc)
        })
    };
    let mut found = Vec::new();
    for counter in state.counters() {
        let registered = (2..=MAX_SIDES).contains(&counter.sides.len())
            && !matches!(clues[counter.clue], Clue::Wall { .. } | Clue::Arrow { .. });
        if registered && counter.sides.iter().all(|&side| inside(side)) {
            found.push(counter.clue);
        }
    }
    for requirement in state.requirements() {
        let one_way = matches!(clues[requirement.clue], Clue::OneWay { .. });
        if one_way && inside(requirement.directed.side) {
            found.push(requirement.clue);
        }
    }
    found.sort_unstable();
    found.dedup();
    found
}

/// The steps of a window technique.
///
/// Places: the windows by their top-left cell in ascending order; for
/// "wide-patterns" the 2×3 window of a cell before its 3×2 window. The focus
/// of a step is the window, with the clues it holds every labelling to.
pub(crate) fn window_steps(
    technique: Technique,
    fixed: &Fixed<'_>,
    labels: &Labels,
    state: &State,
    cache: &mut Cache,
    all: bool,
    out: &mut Vec<Step>,
) -> Result<(), Contradiction> {
    let n = fixed.n;
    let grid = state.grid();
    for r in 0..n {
        for c in 0..n {
            for &kind in Kind::of(technique) {
                let (h, w) = kind.dims();
                if r + h > n || c + w > n {
                    continue;
                }
                let Some(found) = evaluate(kind, r, c, fixed, labels, state, cache)? else {
                    continue;
                };
                let mut marks: Vec<Deduction> = found
                    .marks()
                    .map(|(side, mark)| Deduction { side, mark })
                    .collect();
                marks.sort_unstable_by_key(|deduction| deduction.side);
                let cells = (0..h)
                    .flat_map(|lr| (0..w).map(move |lc| (lr, lc)))
                    .map(|(lr, lc)| grid.cell(r + lr, c + lc))
                    .collect();
                let points = (0..=h)
                    .flat_map(|lr| (0..=w).map(move |lc| (lr, lc)))
                    .map(|(lr, lc)| grid.point(r + lr, c + lc))
                    .collect();
                out.push(Step {
                    technique,
                    kind: None,
                    marks,
                    focus: Focus {
                        cells: sorted(cells),
                        points: sorted(points),
                        clues: window_clues(state, r, c, h, w),
                        ..Focus::default()
                    },
                    depth: None,
                });
                if !all {
                    return Ok(());
                }
            }
        }
    }
    Ok(())
}

/// Evaluates every window of the given shapes once and sets what they prove.
/// Returns whether a mark was set.
pub(crate) fn apply_windows(
    kinds: &[Kind],
    fixed: &Fixed<'_>,
    labels: &Labels,
    state: &mut State,
    cache: &mut Cache,
) -> Result<bool, Contradiction> {
    let n = fixed.n;
    let mut progress = false;
    for &kind in kinds {
        let (h, w) = kind.dims();
        if h > n || w > n {
            continue;
        }
        for r in 0..=n - h {
            for c in 0..=n - w {
                let Some(found) = evaluate(kind, r, c, fixed, labels, state, cache)? else {
                    continue;
                };
                for (side, mark) in found.marks() {
                    state.set(side, mark);
                    progress = true;
                }
            }
        }
    }
    Ok(progress)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shapes() {
        for (kind, points, sides, loops) in [
            (Kind::Cell, 4, 4, 0),
            (Kind::Block, 9, 12, 1),
            (Kind::Wide, 12, 17, 3),
            (Kind::Tall, 12, 17, 3),
        ] {
            let t = kind.tables();
            assert_eq!(t.points, points);
            assert_eq!(t.side_points.len(), sides);
            assert_eq!(t.loops.len(), loops);
            assert_eq!(t.cross.len(), 1 << points);
            assert_eq!(t.valid.len(), 1 << (t.h * t.w));
        }
        let lengths: Vec<usize> = Kind::Wide.tables().loops.iter().map(|l| l.1).collect();
        assert_eq!(lengths, [4, 6, 4]);
    }

    /// The labellings of an open cell: one corner apart from the other three
    /// (8 turns) or two neighbouring corners apart from the other two (4
    /// straights).
    #[test]
    fn a_cell_has_twelve_labellings() {
        let t = Kind::Cell.tables();
        assert_eq!(t.valid[1][0].count_ones(), 12);
        assert_eq!(t.valid[0][0].count_ones(), 2);
        assert_eq!(t.no_loop[1], t.valid[1]);
    }

    /// The loop of a 2×2 block has its centre on one side and the eight outer
    /// points on the other.
    #[test]
    fn a_block_loop_is_recognised() {
        let t = Kind::Block.tables();
        let all_open = (1 << 4) - 1;
        let count = |sets: &[Vec<u64>]| -> u32 {
            sets[all_open].iter().map(|word| word.count_ones()).sum()
        };
        assert_eq!(count(&t.valid) - count(&t.no_loop), 2);
        for centre_in in [0b000010000usize, 0b111101111] {
            assert_eq!(t.valid[all_open][centre_in / 64] >> (centre_in % 64) & 1, 1);
            assert_eq!(
                t.no_loop[all_open][centre_in / 64] >> (centre_in % 64) & 1,
                0
            );
            let (mask, len) = t.loops[0];
            assert_eq!((t.cross[centre_in], len), (mask, 4));
        }
    }
}
