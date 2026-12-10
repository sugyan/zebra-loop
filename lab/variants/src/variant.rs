//! The rule variants: which clues a solved board could show, and in which order
//! they are tried for removal.

use std::fmt;
use std::str::FromStr;

use lab_core::{Clue, Dir, Grid, Loop, PointId, Rng64, SideId};
use serde::Serialize;

use crate::lakes::{LakeOptions, cut_lakes};
use crate::slots::{Draft, Slot};

/// A rule variant under study. Blocked cells belong to the board in every
/// variant; walls are available to all of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum VariantId {
    /// Walls only: the control.
    Walls,
    /// Numbers on grid points.
    Posts,
    /// One-way sides, with arrows in the tutorial profile.
    OneWay,
    /// Crossing counts of full grid lines.
    Fords,
    /// Groups of cells that are visited in one go.
    Lakes,
}

impl VariantId {
    pub const ALL: [VariantId; 5] = [
        VariantId::Walls,
        VariantId::Posts,
        VariantId::OneWay,
        VariantId::Fords,
        VariantId::Lakes,
    ];

    /// The id used in file names, sample files and on the command line.
    pub fn id(self) -> &'static str {
        match self {
            VariantId::Walls => "walls",
            VariantId::Posts => "posts",
            VariantId::OneWay => "oneway",
            VariantId::Fords => "fords",
            VariantId::Lakes => "lakes",
        }
    }
}

impl fmt::Display for VariantId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.id())
    }
}

impl FromStr for VariantId {
    type Err = String;

    fn from_str(s: &str) -> Result<VariantId, String> {
        VariantId::ALL
            .into_iter()
            .find(|v| v.id() == s)
            .ok_or_else(|| format!("unknown variant '{s}'"))
    }
}

/// Which post digits are tried for removal first. Clues tried later survive
/// more often.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PostBias {
    /// One random order over all posts.
    None,
    /// Twos first, then ones, then zeros and threes.
    KeepThrees,
    /// Zeros and threes first, then twos, then ones.
    DropThrees,
}

/// What a side crossed by the loop may show in the one-way variant.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OneWayProfile {
    /// Arrows first ("the loop leaves this cell here"), weakening to one-way
    /// sides. For first puzzles.
    Tutorial,
    /// One-way sides only.
    Standard,
}

/// The removal order of the one-way variant.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OneWayOrder {
    /// One random order over all slots.
    Random,
    /// The sides the loop does not cross first, the crossed ones last.
    UnusedFirst,
    /// The crossed sides first, the others last.
    UsedFirst,
}

/// The knobs of [`draft`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Options {
    pub post_bias: PostBias,
    pub oneway_profile: OneWayProfile,
    pub oneway_order: OneWayOrder,
    /// Chance in percent that a side the loop does not cross may keep a one-way
    /// mark instead of a wall (a *dead* one-way side).
    pub dead_percent: u8,
    pub lakes: LakeOptions,
}

impl Default for Options {
    fn default() -> Options {
        Options {
            post_bias: PostBias::None,
            oneway_profile: OneWayProfile::Standard,
            oneway_order: OneWayOrder::UnusedFirst,
            dead_percent: 100,
            lakes: LakeOptions::default(),
        }
    }
}

/// The complete clue set of a solved board for one variant, every slot at its
/// strongest option, together with the order in which [`crate::reduce`] should
/// visit the slots.
///
/// With every slot at its strongest option each side the loop does not cross
/// is a wall, so the puzzle is solved by "a cell with two exits uses both".
pub fn draft(
    variant: VariantId,
    lp: &Loop,
    opts: &Options,
    rng: &mut Rng64,
) -> (Draft, Vec<usize>) {
    let grid = lp.grid();
    let mut b = Builder::default();
    let unused: Vec<SideId> = open_sides(lp).filter(|&s| !lp.lines[s]).collect();
    match variant {
        VariantId::Walls => {
            let walls = b.walls(&unused);
            b.then(walls, rng);
        }
        VariantId::Posts => {
            let walls = b.walls(&unused);
            b.then(walls, rng);
            let mut by_digit: [Vec<usize>; 5] = Default::default();
            for point in 0..grid.n_points() {
                if let Some(n) = post_number(lp, point) {
                    let slot = b.push(Slot::chain([Clue::Post { point, n }]));
                    by_digit[n as usize].push(slot);
                }
            }
            let [d0, d1, d2, d3, d4] = by_digit;
            let extremes = [d0, d3, d4].concat();
            match opts.post_bias {
                PostBias::None => b.then([extremes, d1, d2].concat(), rng),
                PostBias::KeepThrees => {
                    b.then(d2, rng);
                    b.then(d1, rng);
                    b.then(extremes, rng);
                }
                PostBias::DropThrees => {
                    b.then(extremes, rng);
                    b.then(d2, rng);
                    b.then(d1, rng);
                }
            }
        }
        VariantId::OneWay => {
            let anchored = anchored_points(lp);
            let forward = lp.forward();
            let mut used_slots = Vec::new();
            let mut unused_slots = Vec::new();
            for side in open_sides(lp) {
                let (p, q) = grid.side_points(side);
                // The direction of a crossing is fixed in advance where an end
                // point is known to be outside: a one-way mark there would be
                // either empty or a wall in disguise.
                let fixed = anchored[p] || anchored[q];
                match forward[side] {
                    Some(fwd) => {
                        let one_way = Clue::OneWay { side, forward: fwd };
                        let arrow = arrow_across(grid, side, fwd);
                        let slot = match (opts.oneway_profile, fixed) {
                            (OneWayProfile::Tutorial, false) => Slot::chain([arrow, one_way]),
                            (OneWayProfile::Tutorial, true) => Slot::chain([arrow]),
                            (OneWayProfile::Standard, false) => Slot::chain([one_way]),
                            (OneWayProfile::Standard, true) => continue,
                        };
                        used_slots.push(b.push(slot));
                    }
                    None => {
                        let wall = Clue::Wall { side };
                        let keep = !fixed && rng.chance(u64::from(opts.dead_percent), 100);
                        let slot = if keep {
                            let first = rng.chance(1, 2);
                            Slot::with_levels([
                                (0, wall),
                                (
                                    1,
                                    Clue::OneWay {
                                        side,
                                        forward: first,
                                    },
                                ),
                                (
                                    1,
                                    Clue::OneWay {
                                        side,
                                        forward: !first,
                                    },
                                ),
                            ])
                        } else {
                            Slot::chain([wall])
                        };
                        unused_slots.push(b.push(slot));
                    }
                }
            }
            match opts.oneway_order {
                OneWayOrder::Random => b.then([unused_slots, used_slots].concat(), rng),
                OneWayOrder::UnusedFirst => {
                    b.then(unused_slots, rng);
                    b.then(used_slots, rng);
                }
                OneWayOrder::UsedFirst => {
                    b.then(used_slots, rng);
                    b.then(unused_slots, rng);
                }
            }
        }
        VariantId::Fords => {
            let walls = b.walls(&unused);
            b.then(walls, rng);
            let mut counts = Vec::new();
            for vertical in [true, false] {
                for index in 1..grid.n() {
                    let n = grid
                        .line_sides(vertical, index)
                        .into_iter()
                        .filter(|&s| lp.lines[s])
                        .count() as u8;
                    counts.push(b.push(Slot::chain([Clue::LineCount { vertical, index, n }])));
                }
            }
            b.then(counts, rng);
        }
        VariantId::Lakes => {
            let walls = b.walls(&unused);
            b.then(walls, rng);
            let lakes: Vec<usize> = cut_lakes(lp, &opts.lakes, rng)
                .into_iter()
                .map(|cells| b.push(Slot::chain([Clue::Lake { cells }])))
                .collect();
            b.then(lakes, rng);
        }
    }
    (Draft::new(lp.n, lp.blocked.clone(), b.slots), b.order)
}

#[derive(Default)]
struct Builder {
    slots: Vec<Slot>,
    order: Vec<usize>,
}

impl Builder {
    fn push(&mut self, slot: Slot) -> usize {
        self.slots.push(slot);
        self.slots.len() - 1
    }

    /// One wall-or-nothing slot per side.
    fn walls(&mut self, sides: &[SideId]) -> Vec<usize> {
        sides
            .iter()
            .map(|&side| self.push(Slot::chain([Clue::Wall { side }])))
            .collect()
    }

    /// Appends a group of slots to the removal order, shuffled.
    fn then(&mut self, mut group: Vec<usize>, rng: &mut Rng64) {
        rng.shuffle(&mut group);
        self.order.append(&mut group);
    }
}

/// The sides between two open cells, ascending.
fn open_sides(lp: &Loop) -> impl Iterator<Item = SideId> + '_ {
    let grid = lp.grid();
    (0..grid.n_sides()).filter(move |&s| {
        let (a, b) = grid.side_cells(s);
        !lp.blocked[a] && !lp.blocked[b]
    })
}

/// The number a post at `point` would show: how many of the four sides meeting
/// there the loop crosses. `None` unless the point is surrounded by four open
/// cells.
pub fn post_number(lp: &Loop, point: PointId) -> Option<u8> {
    let grid = lp.grid();
    let cells = grid.point_cells(point);
    if !cells.iter().all(|c| c.is_some_and(|c| !lp.blocked[c])) {
        return None;
    }
    let crossed = grid
        .point_sides(point)
        .into_iter()
        .flatten()
        .filter(|&s| lp.lines[s])
        .count();
    Some(crossed as u8)
}

/// The arrow that says "the loop leaves through `side`", for a loop that
/// crosses the side forward (`forward`) or backward.
fn arrow_across(grid: Grid, side: SideId, forward: bool) -> Clue {
    let (first, second) = grid.side_cells(side);
    let ahead = if grid.is_v_side(side) { Dir::E } else { Dir::S };
    if forward {
        Clue::Arrow {
            cell: first,
            dir: ahead,
        }
    } else {
        Clue::Arrow {
            cell: second,
            dir: ahead.opposite(),
        }
    }
}

/// Per point: true if the point is outside the loop whatever the loop is. These
/// are the points of the outer frame and the corners of blocked cells that are
/// connected to it through blocked cells.
pub fn anchored_points(lp: &Loop) -> Vec<bool> {
    let grid = lp.grid();
    let mut anchored: Vec<bool> = (0..grid.n_points())
        .map(|p| grid.is_border_point(p))
        .collect();
    let blocked: Vec<usize> = (0..grid.n_cells()).filter(|&c| lp.blocked[c]).collect();
    loop {
        let mut grew = false;
        for &cell in &blocked {
            let corners = grid.cell_points(cell);
            if corners.iter().any(|&p| anchored[p]) && !corners.iter().all(|&p| anchored[p]) {
                for p in corners {
                    anchored[p] = true;
                }
                grew = true;
            }
        }
        if !grew {
            return anchored;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SNAKE: &str = "
        ┌──┐
        │┌┐│
        ││││
        └┘└┘
    ";

    #[test]
    fn ids_round_trip() {
        for v in VariantId::ALL {
            assert_eq!(v.id().parse::<VariantId>(), Ok(v));
            assert_eq!(v.to_string(), v.id());
        }
        assert!("rivers".parse::<VariantId>().is_err());
    }

    #[test]
    fn arrows_point_downstream() {
        let lp = Loop::from_ascii(SNAKE).unwrap();
        let grid = lp.grid();
        let forward = lp.forward();
        for (side, crossing) in forward.iter().enumerate() {
            if let Some(fwd) = *crossing {
                let arrow = arrow_across(grid, side, fwd);
                assert!(lp.satisfies(&arrow), "side {side}");
                let against = arrow_across(grid, side, !fwd);
                assert!(!lp.satisfies(&against), "side {side}");
            }
        }
    }

    #[test]
    fn post_numbers_count_crossed_sides() {
        let lp = Loop::from_ascii(SNAKE).unwrap();
        let grid = lp.grid();
        // The centre point: every side but the one below it is crossed.
        assert_eq!(post_number(&lp, grid.point(2, 2)), Some(3));
        // One row up: the sides above and below the point.
        assert_eq!(post_number(&lp, grid.point(1, 2)), Some(2));
        // Points on the frame have no post.
        assert_eq!(post_number(&lp, grid.point(0, 2)), None);
        for point in 0..grid.n_points() {
            if let Some(n) = post_number(&lp, point) {
                assert!(lp.satisfies(&Clue::Post { point, n }));
            }
        }
    }

    #[test]
    fn corners_of_blocked_cells_on_the_frame_are_anchored() {
        let lp = Loop::from_ascii(
            "
            #┌─┐
            ┌┘┌┘
            │#└┐
            └──┘
            ",
        )
        .unwrap();
        let grid = lp.grid();
        let anchored = anchored_points(&lp);
        // The blocked corner cell (0, 0) touches the frame, so its inner corner
        // is anchored; the blocked cell (2, 1) lies free.
        assert!(anchored[grid.point(1, 1)]);
        assert!(!anchored[grid.point(2, 2)]);
        assert!(!anchored[grid.point(3, 1)]);
        let inside = lp.inside();
        for p in 0..grid.n_points() {
            assert!(!(anchored[p] && inside[p]), "point {p}");
        }
    }
}
