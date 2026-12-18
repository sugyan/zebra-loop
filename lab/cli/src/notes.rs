//! The sentence shown with a step of a sample's trace.
//!
//! A sentence says which case of its technique the step is, in the words of
//! the rules: a clue is a number (数字) that counts borders at a grid point
//! (本数) or crossings of a grid line (回数), a lake is a tinted region
//! (色のついた領域), a one-way side is a ledge (段差). It is made for the
//! marks that are on the board when the step is taken, and what it says of
//! the board is true there: it names a wall or a black cell only where one
//! is in the way, and its numbers are counted on the board. A step that fits
//! none of the cases keeps the general explanation of its technique.
//!
//! Each case has a function that writes its sentence from the few facts the
//! sentence states; [`note_of`] finds the case of a step and reads the facts
//! off the board.

use lab_core::{CellId, Clue, Dir, SideId};
use lab_engine::{Mark, State};
use lab_rate::{Deduction, SubKind, Technique};

use crate::steps::Text;

fn text(en: impl Into<String>, ja: impl Into<String>) -> Text {
    Text {
        en: en.into(),
        ja: ja.into(),
    }
}

/// What keeps the loop from crossing a side, or from leaving a cell where it
/// has no side. In the order in which a sentence lists them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Blocker {
    Frame,
    Wall,
    BlackCell,
    Cross,
}

/// What blocks a side that has a cross on the board; `None` for a side the
/// loop crosses or may still cross. The side of a black cell and a wall are
/// crosses from the start, and the page draws no × on them.
fn blocker_of(board: &State, side: SideId) -> Option<Blocker> {
    let puzzle = board.puzzle();
    if board.mark(side) != Mark::Cross {
        None
    } else if !puzzle.side_is_open(side) {
        Some(Blocker::BlackCell)
    } else if puzzle.clues.contains(&Clue::Wall { side }) {
        Some(Blocker::Wall)
    } else {
        Some(Blocker::Cross)
    }
}

/// A what-if in words: what was assumed, how soon it failed, what follows.
pub(crate) fn what_if(proved: Mark, depth: u32) -> Text {
    let (assumed_en, assumed_ja, then_en, then_ja) = match proved {
        Mark::Cross => ("were a line", "線", "it gets a cross", "×"),
        _ => ("had a cross", "×", "it is a line", "線"),
    };
    let (fails_en, fails_ja) = match depth {
        0 => (
            "that breaks a rule at once".to_string(),
            "すぐにルールに反します".to_string(),
        ),
        1 => (
            "the moves this forces break a rule after one round".to_string(),
            "決まるところを1回進めただけで矛盾します".to_string(),
        ),
        rounds => (
            format!("the moves this forces break a rule after {rounds} rounds"),
            format!("決まるところを{rounds}回進めた時点で矛盾します"),
        ),
    };
    text(
        format!("Suppose the highlighted side {assumed_en}: {fails_en}. So {then_en}."),
        format!(
            "印のついた辺を{assumed_ja}だと仮定すると、{fails_ja}。だからこの辺は{then_ja}です。"
        ),
    )
}

/// "two-exits": the loop can leave the cell on two of its four sides only,
/// and `blockers` are what is in the way on the other two, in ascending
/// order.
pub(crate) fn two_exits(blockers: [Blocker; 2]) -> Text {
    use Blocker::{BlackCell, Cross, Frame, Wall};
    let (en, ja) = match blockers {
        [Frame, Frame] => ("the frame blocks", "外枠"),
        [Frame, Wall] => ("the frame and a wall block", "外枠と壁"),
        [Frame, BlackCell] => ("the frame and a black cell block", "外枠と黒マス"),
        [Frame, Cross] => ("the frame and a cross block", "外枠と×"),
        [Wall, Wall] => ("walls block", "壁"),
        [Wall, BlackCell] => ("a wall and a black cell block", "壁と黒マス"),
        [Wall, Cross] => ("a wall and a cross block", "壁と×"),
        [BlackCell, BlackCell] => ("black cells block", "黒マス"),
        [BlackCell, Cross] => ("a black cell and a cross block", "黒マスと×"),
        [Cross, Cross] => ("crosses block", "×"),
        _ => unreachable!("the blockers are in ascending order"),
    };
    text(
        format!(
            "From this cell the loop can only go two ways: {en} the other two. It has to take \
             both, so both are lines."
        ),
        format!(
            "このマスから進める方向は2つしか残っていません（{ja}のある方向へは進めません）。\
             輪はその両方を通るので、2つとも線になります。"
        ),
    )
}

/// Why a side that has no × on it is not open all the same: in brackets
/// after the count of the open sides, and only for what is there.
fn not_open(wall: bool, black_cell: bool) -> (&'static str, &'static str) {
    match (wall, black_cell) {
        (false, false) => ("", ""),
        (true, false) => (" (a wall cannot be crossed)", "（壁は越えられません）"),
        (false, true) => (
            " (a black cell cannot be entered)",
            "（黒マスには入れません）",
        ),
        (true, true) => (
            " (a wall cannot be crossed and a black cell cannot be entered)",
            "（壁は越えられず、黒マスには入れません）",
        ),
    }
}

/// "count" at a 0 on a grid point: its open borders get a cross.
pub(crate) fn post_zero() -> Text {
    text(
        "A 0 means the loop crosses none of the borders at this grid point, so the borders \
         still open here all get a cross.",
        "0 は、この交点の辺を輪が1本も横切らないという意味です。残りの辺はすべて×になります。",
    )
}

/// "count" at a number on a grid point that has all its lines.
pub(crate) fn post_reached() -> Text {
    text(
        "This number already has all its crossings, so the borders still open at this grid \
         point get a cross.",
        "この数字の本数はもうそろっているので、この交点の残りの辺は×になります。",
    )
}

/// "count" at a number on a grid point that needs every open border. `wall`
/// and `black_cell`: one of the borders at the point is a wall, is the side
/// of a black cell.
pub(crate) fn post_needs_all(wall: bool, black_cell: bool) -> Text {
    let (en, ja) = not_open(wall, black_cell);
    text(
        format!(
            "The borders still open at this grid point are exactly as many as the number \
             still needs{en}, so the loop crosses all of them."
        ),
        format!(
            "この交点でまだ横切れる辺は、数字に足りない本数とちょうど同じです{ja}。\
             輪はその全部を横切ります。"
        ),
    )
}

/// "count" at a grid line that is crossed as often as its number says.
pub(crate) fn line_reached() -> Text {
    text(
        "The loop already crosses this grid line as often as its number says, so the places \
         still open on the line get a cross.",
        "輪はこの格子線を、もう数字の回数だけ横切っています。線上の残りの場所は×になります。",
    )
}

/// "count" at a grid line that needs every open place. `wall` and
/// `black_cell`: a wall lies on the line, the line passes a black cell.
pub(crate) fn line_needs_all(wall: bool, black_cell: bool) -> Text {
    let (en, ja) = not_open(wall, black_cell);
    text(
        format!(
            "The places still open on this grid line are exactly as many as its number still \
             needs{en}, so the loop crosses at every one of them."
        ),
        format!(
            "この格子線でまだ横切れる場所は、数字に足りない回数とちょうど同じです{ja}。\
             輪はその全部で横切ります。"
        ),
    )
}

const OUTLINE_EN: &str = "The loop crosses the outline of a tinted region exactly twice, once on \
                          the way in and once on the way out.";
const OUTLINE_JA: &str =
    "輪が色のついた領域の輪郭を横切るのは、入るときと出るときのちょうど2回です。";

/// "count" at the outline of a lake with both its crossings.
pub(crate) fn outline_reached() -> Text {
    text(
        format!(
            "{OUTLINE_EN} Both crossings of this region are known, so the rest of its outline \
             gets a cross."
        ),
        format!("{OUTLINE_JA}この領域では2か所とも決まったので、輪郭の残りの辺は×になります。"),
    )
}

/// "count" at the outline of a lake of which two sides are left, crossed or
/// open.
pub(crate) fn outline_needs_all() -> Text {
    text(
        format!(
            "{OUTLINE_EN} Only two sides of this region's outline are left for the loop to \
             cross, so both are lines."
        ),
        format!(
            "{OUTLINE_JA}この領域の輪郭には通れる辺が2本しか残っていないので、\
             その2本が線になります。"
        ),
    )
}

const INTERIOR_EN: &str = "A tinted region is passed in one go, so the sides between its cells \
                           carry one line fewer than it has cells.";
const INTERIOR_JA: &str = "色のついた領域はひと筆で通り抜けるので、領域の中のマスどうしの間の辺\
                           （内側の辺）に入る線は、マスの数より1本少なくなります。";

/// "3 lines", "1 line".
fn lines_en(count: usize) -> String {
    if count == 1 {
        "1 line".into()
    } else {
        format!("{count} lines")
    }
}

/// "count" at the inner sides of a lake of `cells` cells that has all its
/// lines.
pub(crate) fn interior_reached(cells: usize) -> Text {
    let lines = cells - 1;
    text(
        format!(
            "{INTERIOR_EN} This region of {cells} cells has its {}, so its other inner sides \
             get a cross.",
            lines_en(lines)
        ),
        format!(
            "{INTERIOR_JA}{cells}マスのこの領域にはもう{lines}本そろったので、\
             残りの内側の辺は×になります。"
        ),
    )
}

/// "count" at the inner sides of a lake of `cells` cells that needs every
/// inner side it has left, crossed or open.
pub(crate) fn interior_needs_all(cells: usize) -> Text {
    let lines = cells - 1;
    text(
        format!(
            "{INTERIOR_EN} This region of {cells} cells needs {} there and has no inner side to \
             spare, so every inner side it has left is a line.",
            lines_en(lines)
        ),
        format!(
            "{INTERIOR_JA}{cells}マスのこの領域に必要な{lines}本は、残っている内側の辺を全部使って\
             ちょうどなので、その全部が線になります。"
        ),
    )
}

/// The second half of a sentence about a side whose end points are known to
/// lie on different sides of the loop (`differ`) or on the same one.
fn ends(differ: bool) -> (&'static str, &'static str) {
    if differ {
        (
            "The two ends of this side lie one inside and one outside, so the loop crosses it.",
            "この辺の両端は内側と外側に分かれているので、輪はここを横切ります。",
        )
    } else {
        (
            "The two ends of this side lie on the same side of the loop, so the loop does not \
             cross it.",
            "この辺の両端はどちらも同じ側なので、輪はここを横切りません。",
        )
    }
}

/// "flow" at a side whose end points differ or agree.
pub(crate) fn flow_bank(differ: bool) -> Text {
    let (en, ja) = ends(differ);
    text(
        format!(
            "The loop runs clockwise, so the grid points on the right of a line whose direction \
             is known are inside and those on its left are outside (the frame is outside). {en}"
        ),
        format!(
            "輪は時計回りなので、向きの分かっている線の右側の交点は内側、左側の交点は外側です\
             （外枠は外側）。{ja}"
        ),
    )
}

/// "inside-outside" at a side whose end points differ or agree. `walls` and
/// `black_cells`: the puzzle has some; their sides join grid points as a side
/// with a × does. A point is known to be inside only across a line, so the
/// sentence names both what joins and what parts.
pub(crate) fn inside_outside_bank(differ: bool, walls: bool, black_cells: bool) -> Text {
    let (joined_en, joined_ja) = match (walls, black_cells) {
        (false, false) => ("a side with a cross", "×の辺"),
        (true, false) => ("a side with a cross or a wall", "×の辺や壁"),
        (false, true) => (
            "a side with a cross or the side of a black cell",
            "×の辺や黒マスの辺",
        ),
        (true, true) => (
            "a side with a cross, a wall or the side of a black cell",
            "×の辺・壁・黒マスの辺",
        ),
    };
    let (en, ja) = ends(differ);
    text(
        format!(
            "Grid points joined by {joined_en} lie on the same side of the loop, grid points \
             joined by a side with a line lie on different sides, and the frame is outside. {en}"
        ),
        format!(
            "{joined_ja}でつながった交点どうしは輪の同じ側に、線の通る辺でつながった交点どうしは\
             反対側にあり、外枠は外側です。{ja}"
        ),
    )
}

/// A ledge that could only be crossed against its direction, under any of
/// the three techniques that read marks off the labels of grid points.
pub(crate) fn barred_ledge() -> Text {
    text(
        "The loop runs clockwise, so wherever it crosses a side it has its inside on the right \
         and its outside on the left. Crossing this ledge the allowed way would need the grid \
         point on the right to be inside and the one on the left to be outside, and one of the \
         two is already known to be the other way round: the loop does not cross this ledge.",
        "輪は時計回りなので、辺を越えるときはいつも、進む向きの右側が輪の内側、左側が\
         外側です。この段差を越えられる向きで越えるには、右側の交点が内側、左側の交点が\
         外側でなければなりませんが、どちらかがすでに逆だと分かっています。\
         ですから、輪はこの段差を越えません（×）。",
    )
}

/// "junction" at a cell without a line and with three open sides, two of
/// which lead to the two ends of one path.
pub(crate) fn junction_third_way() -> Text {
    text(
        "Two of the three sides still open at this cell lead to the two ends of one line that \
         is already drawn, and using both would close a loop before every cell has been \
         visited. So the loop must use the third one, which is a line.",
        "このマスでまだ通れる3本の辺のうち2本は、すでに引かれた1本の線の両端につながって\
         います。その両方を使うと、すべてのマスを通る前に輪が閉じてしまいます。\
         だから残りの1本は必ず通ることになり、線になります。",
    )
}

/// What a "colour-count" sentence states next to the difference between the
/// two colours.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Leaving {
    /// Nothing: the difference and the marks on the boundary decide.
    Difference,
    /// The loop has to leave the region, so with as many dark as light
    /// cells at least one line leaves from each colour.
    AtLeastOnce,
    /// The region is a lake: exactly two lines leave it.
    Lake,
    /// The region is a band between the frame and one grid line with this
    /// number, or between two grid lines with these numbers: as many lines
    /// leave it as the numbers say.
    Band(usize, Option<usize>),
}

/// What a "colour-count" step proves of the open boundary sides at the cells
/// of one colour: all of them lines, all of them crosses, or nothing.
pub(crate) type Verdict = Option<Mark>;

/// The boundary of a "colour-count" region as its sentence counts it: the
/// sides that are lines and the sides that are still open, at dark and at
/// light cells.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Tally {
    pub lines: [usize; 2],
    pub open: [usize; 2],
}

/// "colour-count" at a region with `dark` dark and `light` light cells.
/// `leaving` is what the sentence states about the lines that leave it,
/// `tally` what is on its boundary, and the verdicts are what the step marks:
/// the sentence ends with the count that decides each of them.
pub(crate) fn colour_count(
    dark: usize,
    light: usize,
    leaving: Leaving,
    tally: Tally,
    at_dark: Verdict,
    at_light: Verdict,
) -> Text {
    let lake = leaving == Leaving::Lake;
    let (area_en, short_en, area_ja, short_ja, boundary_ja) = if lake {
        (
            "This tinted region",
            "the region",
            "この色のついた領域",
            "この領域",
            "この領域の輪郭",
        )
    } else {
        (
            "The area coloured like a checkerboard",
            "the area",
            "市松模様に塗り分けた範囲",
            "この範囲",
            "この範囲の境目",
        )
    };
    let boundary_en = if lake { "outline" } else { "boundary" };
    let (more_en, fewer_en, more_ja, fewer_ja) = if dark > light {
        ("dark", "light", "濃い", "薄い")
    } else {
        ("light", "dark", "薄い", "濃い")
    };
    let twice = 2 * dark.abs_diff(light);
    let (mut en, mut ja) = if dark == light {
        (
            format!(
                "{area_en} has {dark} dark and {light} light cells. The loop alternates between \
                 dark and light cells, so as many lines leave {short_en} from dark cells as \
                 from light cells."
            ),
            format!(
                "{area_ja}には、濃いマスと薄いマスが{dark}個ずつあります。輪は濃いマスと\
                 薄いマスを交互に通るので、{short_ja}から外へ出る線は、濃いマスからと\
                 薄いマスからで同じ本数になります。"
            ),
        )
    } else {
        (
            format!(
                "{area_en} has {dark} dark and {light} light cells. The loop alternates between \
                 dark and light cells, so {twice} more lines leave {short_en} from {more_en} \
                 cells than from {fewer_en} cells."
            ),
            format!(
                "{area_ja}には、濃いマスが{dark}個、薄いマスが{light}個あります。輪は濃いマスと\
                 薄いマスを交互に通るので、{short_ja}から外へ出る線は、{more_ja}マスからのほうが\
                 {fewer_ja}マスからより{twice}本多くなります。"
            ),
        )
    };
    // With the number of lines that leave the region, the difference gives
    // the number for each colour.
    let split = |total: usize| {
        let (half, difference) = (total / 2, dark.abs_diff(light));
        let (more, fewer) = (half + difference, half.saturating_sub(difference));
        if dark > light {
            (more, fewer)
        } else {
            (fewer, more)
        }
    };
    // Lines that leave from dark and from light cells, where the sentence
    // has given both numbers.
    let mut targets = None;
    match leaving {
        Leaving::Difference => {}
        Leaving::AtLeastOnce => {
            en += " The loop has to leave the area, so at least one line leaves it from each \
                   colour.";
            ja += "輪はこの範囲から必ず外へ出るので、濃いマスからも薄いマスからも1本以上出ます。";
        }
        Leaving::Lake => {
            targets = Some(split(2));
            if dark == light {
                en += " Exactly two lines leave a tinted region, so one leaves from a dark cell \
                       and one from a light cell.";
                ja += "色のついた領域から外へ出る線はちょうど2本なので、濃いマスから1本、\
                       薄いマスから1本です。";
            } else {
                en += &format!(
                    " Exactly two lines leave a tinted region, so both leave from {more_en} \
                     cells."
                );
                ja += &format!(
                    "色のついた領域から外へ出る線はちょうど2本なので、2本とも{more_ja}マスから\
                     出ます。"
                );
            }
        }
        Leaving::Band(first, second) => {
            let total = first + second.unwrap_or(0);
            let (from_dark, from_light) = split(total);
            targets = Some((from_dark, from_light));
            let (lines_en, lines_ja) = match second {
                None => (
                    format!("the grid line with the number {first}"),
                    format!("数字{first}の格子線"),
                ),
                Some(second) => (
                    format!("the grid lines with the numbers {first} and {second}"),
                    format!("数字{first}と数字{second}の格子線"),
                ),
            };
            en += &format!(
                " The loop can only leave the area across {lines_en}, so {total} lines leave \
                 it: {from_dark} from dark cells and {from_light} from light cells."
            );
            ja += &format!(
                "この範囲から外へ出るには{lines_ja}を横切るしかないので、外へ出る線は全部で\
                 {total}本、つまり濃いマスから{from_dark}本、薄いマスから{from_light}本です。"
            );
        }
    }
    // The count that decides: what is on the boundary, colour by colour.
    const COLOURS: [(&str, &str); 2] = [("dark", "濃い"), ("light", "薄い")];
    let verdicts = [at_dark, at_light];
    let Tally { lines, open } = tally;
    let lines_en = |count: usize| match count {
        1 => "1 line".to_string(),
        _ => format!("{count} lines"),
    };
    let more_en = |count: usize| match count {
        1 => "1 more line has".to_string(),
        _ => format!("{count} more lines have"),
    };
    let sides_en = |count: usize| match count {
        1 => format!("1 {boundary_en} side is"),
        _ => format!("{count} {boundary_en} sides are"),
    };
    let all_en = |count: usize| match count {
        1 => "it is a line",
        _ => "they are all lines",
    };
    let all_ja = |count: usize| match count {
        1 => "その辺は線",
        _ => "すべて線",
    };
    match (leaving, targets) {
        (Leaving::Lake | Leaving::Band(..), Some((from_dark, from_light))) => {
            ja += &format!("{boundary_ja}を見ます。");
            for (colour, target) in [from_dark, from_light].into_iter().enumerate() {
                let (name_en, name_ja) = COLOURS[colour];
                match verdicts[colour] {
                    Some(Mark::Line) => {
                        let more = target.saturating_sub(lines[colour]);
                        en += &format!(
                            " From {name_en} cells {} to leave, and exactly {} still open \
                             there: {}.",
                            more_en(more),
                            sides_en(open[colour]),
                            all_en(open[colour])
                        );
                        ja += &format!(
                            "{name_ja}マスからはあと{more}本出る必要があり、{name_ja}マスの側で\
                             まだ決まっていない辺もちょうど{}本なので、{}になります。",
                            open[colour],
                            all_ja(open[colour])
                        );
                    }
                    Some(_) if target == 0 => {
                        en += &format!(
                            " No line leaves from a {name_en} cell, so every {boundary_en} side \
                             still open at a {name_en} cell gets a cross."
                        );
                        ja += &format!(
                            "{name_ja}マスからは1本も出ないので、{name_ja}マスの側でまだ\
                             決まっていない辺はすべて×になります。"
                        );
                    }
                    Some(_) => {
                        let there = match target {
                            1 => "the 1 line is".to_string(),
                            _ => format!("all {target} lines are"),
                        };
                        en += &format!(
                            " From {name_en} cells {there} already there, so every \
                             {boundary_en} side still open at a {name_en} cell gets a cross."
                        );
                        ja += &format!(
                            "{name_ja}マスからの{target}本はもう出そろっているので、{name_ja}マスの\
                             側でまだ決まっていない辺はすべて×になります。"
                        );
                    }
                    None => {}
                }
            }
        }
        (Leaving::AtLeastOnce, _) => {
            en += " No line leaves it yet";
            ja += &format!("{boundary_ja}を見ると、まだ1本も出ていません。");
            match verdicts {
                [Some(_), Some(_)] => {
                    en += &format!(
                        ", and only one {boundary_en} side is open at a dark cell and one at a \
                         light cell: both are lines."
                    );
                    ja += "まだ決まっていない辺は、濃いマスの側に1本、薄いマスの側に1本だけなので、\
                           どちらも線になります。";
                }
                _ => {
                    let colour = usize::from(at_dark.is_none());
                    let (name_en, name_ja) = COLOURS[colour];
                    en += &format!(
                        ", and only one {boundary_en} side is open at a {name_en} cell: it is \
                         a line."
                    );
                    ja += &format!(
                        "{name_ja}マスの側でまだ決まっていない辺は1本だけなので、その辺は線に\
                         なります。"
                    );
                }
            }
        }
        _ => {
            // How many more lines have to leave from dark cells than from
            // light cells from here on; negative if it is the light cells
            // that are short.
            let short = 2 * (dark as i64 - light as i64) - (lines[0] as i64 - lines[1] as i64);
            let leave = if lines[0] == 1 { "leaves" } else { "leave" };
            en += &format!(
                " So far {} {leave} {short_en} from dark cells and {} from light cells",
                lines_en(lines[0]),
                lines[1]
            );
            ja += &format!(
                "{boundary_ja}を見ると、いまは濃いマスから{}本、薄いマスから{}本出ています。",
                lines[0], lines[1]
            );
            if short == 0 {
                // One colour has no open side left, so the other can add none.
                let closed = usize::from(open[0] != 0);
                let (closed_en, closed_ja) = COLOURS[closed];
                let (other_en, other_ja) = COLOURS[1 - closed];
                en += &format!(
                    ", which is exactly that difference. No {boundary_en} side is open at a \
                     {closed_en} cell any more, so no further line can leave from a {other_en} \
                     cell either: every {boundary_en} side still open at a {other_en} cell gets \
                     a cross."
                );
                ja += &format!(
                    "これでちょうどその差になっています。{closed_ja}マスの側には決まっていない辺が\
                     もうないので、{other_ja}マスからもこれ以上は出られません。{other_ja}マスの\
                     側でまだ決まっていない辺はすべて×になります。"
                );
            } else {
                let needy = usize::from(short < 0);
                let (needy_en, needy_ja) = COLOURS[needy];
                let (other_en, other_ja) = COLOURS[1 - needy];
                let more = short.unsigned_abs() as usize;
                en += &format!(
                    ", so from here on {} to leave from {needy_en} cells than from {other_en} \
                     cells. Exactly {} still open at {needy_en} cells: {}",
                    more_en(more),
                    sides_en(open[needy]),
                    all_en(open[needy])
                );
                ja += &format!(
                    "この先、{needy_ja}マスからは{other_ja}マスからより{more}本多く出なければ\
                     なりません。{needy_ja}マスの側でまだ決まっていない辺はちょうど{}本なので、{}に\
                     なり",
                    open[needy],
                    all_ja(open[needy])
                );
                if open[1 - needy] > 0 {
                    en += &format!(
                        ", and every {boundary_en} side still open at a {other_en} cell gets a \
                         cross."
                    );
                    ja +=
                        &format!("、{other_ja}マスの側でまだ決まっていない辺はすべて×になります。");
                } else {
                    en += ".";
                    ja += "ます。";
                }
            }
        }
    }
    text(en, ja)
}

/// The boundary of a region as "colour-count" sees it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Boundary {
    /// Dark cells minus light cells of the region.
    pub surplus: i64,
    /// Boundary sides that are lines, at dark and at light cells.
    pub lines: [i64; 2],
    /// Boundary sides that are open, at dark and at light cells.
    pub open: [i64; 2],
}

impl Boundary {
    /// What the equations of the region force on its open boundary sides at
    /// dark and at light cells: the crossed boundary sides at dark cells
    /// outnumber those at light cells by twice the surplus of dark cells,
    /// and they number at least `least` and, where `exact` gives it, exactly
    /// that. `None` if no choice of open sides does all this.
    pub(crate) fn forced(&self, least: i64, exact: Option<i64>) -> Option<[Verdict; 2]> {
        let [lines_dark, lines_light] = self.lines;
        let [open_dark, open_light] = self.open;
        // Whether every choice crosses all, and whether every choice crosses
        // none, of the open sides at dark cells; likewise at light cells.
        let mut all = [true; 2];
        let mut none = [true; 2];
        let mut possible = false;
        for x in 0..=open_dark {
            for y in 0..=open_light {
                let (from_dark, from_light) = (lines_dark + x, lines_light + y);
                let total = from_dark + from_light;
                if from_dark - from_light != 2 * self.surplus
                    || total < least
                    || exact.is_some_and(|exact| total != exact)
                {
                    continue;
                }
                possible = true;
                all[0] &= x == open_dark;
                none[0] &= x == 0;
                all[1] &= y == open_light;
                none[1] &= y == 0;
            }
        }
        let verdict = |colour: usize| {
            if self.open[colour] == 0 {
                None
            } else if all[colour] {
                Some(Mark::Line)
            } else if none[colour] {
                Some(Mark::Cross)
            } else {
                None
            }
        };
        possible.then(|| [verdict(0), verdict(1)])
    }
}

/// What a pattern step ("cell-patterns", "block-patterns", "wide-patterns")
/// takes into account in its block of cells besides the lines and crosses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Window {
    /// The cells of the block: 1, 4 (2×2) or 6 (2×3 either way).
    pub cells: usize,
    /// One of them is black.
    pub black_cell: bool,
    /// The numbers on grid points whose borders all belong to the block.
    pub numbers: usize,
    /// A tinted region has its outline, or its inner sides, wholly in the
    /// block.
    pub region: bool,
    /// A ledge lies on a side of one of the cells.
    pub ledge: bool,
}

/// A pattern step: the cells to look at, the rules that hold among them, and
/// that every way to draw their lines was gone through.
pub(crate) fn window(window: Window) -> Text {
    let Window {
        cells,
        black_cell,
        numbers,
        region,
        ledge,
    } = window;
    let alone = cells == 1;
    let (count_en, count_ja) = match cells {
        4 => ("four", "4"),
        _ => ("six", "6"),
    };
    let mut en = if alone {
        "Look at this cell alone. It needs exactly two lines".to_string()
    } else if black_cell {
        format!(
            "Look at these {count_en} cells together. Each of them that is not black needs \
             exactly two lines"
        )
    } else {
        format!("Look at these {count_en} cells together. Each of them needs exactly two lines")
    };
    let mut ja = if alone {
        "このマスだけを見ます。線はちょうど2本通ります。".to_string()
    } else if black_cell {
        format!(
            "この{count_ja}マスをまとめて見ます。黒マス以外のどのマスにも線はちょうど2本通ります。"
        )
    } else {
        format!("この{count_ja}マスをまとめて見ます。どのマスにも線はちょうど2本通ります。")
    };
    // The other rules that hold in the block, each only where it applies.
    let mut also_en: Vec<&str> = Vec::new();
    match numbers {
        0 => {}
        1 => {
            also_en.push("the number between them has to be met");
            ja += "間にある数字の本数にも合わせます。";
        }
        _ => {
            also_en.push("the numbers between them have to be met");
            ja += "間にある数字の本数にも合わせます。";
        }
    }
    if region {
        also_en.push("a tinted region is passed in one go");
        ja += "色のついた領域はひと筆で通り抜けます。";
    }
    if ledge {
        also_en.push("a ledge can only be crossed in the direction its teeth point");
        ja += "段差は決まった向きにしか越えられません。";
    }
    if !alone {
        also_en.push("no loop may close before every cell has been visited");
        ja += "すべてのマスを通る前に輪を閉じることもできません。";
    }
    match also_en.as_slice() {
        [] => {}
        [only] => en += &format!(", and {only}"),
        [first @ .., last] => {
            for clause in first {
                en += &format!(", {clause}");
            }
            en += &format!(", and {last}");
        }
    }
    let (them_en, ways_ja, way_ja) = if alone {
        ("them", "通り方", "通り方")
    } else {
        ("their lines", "線の引き方", "引き方")
    };
    en += &format!(
        ". Of all the ways to draw {them_en} that fit this, the lines and crosses on the board \
         and what is known to be inside and outside, a side that every way uses is a line, and \
         a side that no way uses gets a cross."
    );
    ja += &format!(
        "そのうえで、盤面の線と×、内側・外側について分かっていることに合う{ways_ja}をすべて調べると、\
         どの{way_ja}でも使う辺は線、どの{way_ja}でも使わない辺は×になります。"
    );
    text(en, ja)
}

fn two_exits_note(board: &State, step: &lab_rate::Step) -> Option<Text> {
    let &[cell] = step.focus.cells.as_slice() else {
        return None;
    };
    let grid = board.grid();
    let mut blockers = Vec::new();
    for d in Dir::ALL {
        match grid.cell_side(cell, d) {
            None => blockers.push(Blocker::Frame),
            Some(side) => blockers.extend(blocker_of(board, side)),
        }
    }
    blockers.sort_unstable();
    Some(two_exits(blockers.try_into().ok()?))
}

fn count_note(board: &State, step: &lab_rate::Step, kind: SubKind) -> Option<Text> {
    let &[clue] = step.focus.clues.as_slice() else {
        return None;
    };
    // A lake has two counters: its outline, then its inner sides.
    let mut counters = board.counters().filter(|counter| counter.clue == clue);
    let counter = if kind == SubKind::LakeInterior {
        counters.nth(1)?
    } else {
        counters.next()?
    };
    let all = |mark: Mark| step.marks.iter().all(|deduction| deduction.mark == mark);
    let reached = counter.lines == counter.n && all(Mark::Cross);
    let needs_all = counter.lines + counter.unknown == counter.n && all(Mark::Line);
    if !reached && !needs_all {
        return None;
    }
    let blocked_by = |blocker: Blocker| {
        let mut sides = counter.sides.iter();
        sides.any(|&side| blocker_of(board, side) == Some(blocker))
    };
    let (wall, black_cell) = (blocked_by(Blocker::Wall), blocked_by(Blocker::BlackCell));
    match (kind, &board.puzzle().clues[clue]) {
        (SubKind::Post, Clue::Post { n: 0, .. }) if reached => Some(post_zero()),
        (SubKind::Post, Clue::Post { .. }) if reached => Some(post_reached()),
        (SubKind::Post, Clue::Post { .. }) => Some(post_needs_all(wall, black_cell)),
        (SubKind::LineCount, Clue::LineCount { .. }) if reached => Some(line_reached()),
        (SubKind::LineCount, Clue::LineCount { .. }) => Some(line_needs_all(wall, black_cell)),
        (SubKind::LakeOutline, Clue::Lake { .. }) if reached => Some(outline_reached()),
        (SubKind::LakeOutline, Clue::Lake { .. }) => Some(outline_needs_all()),
        (SubKind::LakeInterior, Clue::Lake { cells }) if cells.len() == counter.n + 1 => {
            Some(if reached {
                interior_reached(cells.len())
            } else {
                interior_needs_all(cells.len())
            })
        }
        _ => None,
    }
}

fn junction_note(board: &State, step: &lab_rate::Step) -> Option<Text> {
    let &[cell] = step.focus.cells.as_slice() else {
        return None;
    };
    let &[
        Deduction {
            side: third,
            mark: Mark::Line,
        },
    ] = step.marks.as_slice()
    else {
        return None;
    };
    let grid = board.grid();
    let open = |d: Dir| {
        let side = grid.cell_side(cell, d)?;
        (board.mark(side) == Mark::Unknown).then_some((side, grid.neighbor(cell, d)?))
    };
    let open: Vec<(SideId, CellId)> = Dir::ALL.into_iter().filter_map(open).collect();
    let others: Vec<CellId> = open
        .iter()
        .filter(|&&(side, _)| side != third)
        .map(|&(_, next)| next)
        .collect();
    let &[one, other] = others.as_slice() else {
        return None;
    };
    // The two cells are the ends of one path, and that path with this cell
    // is not the whole loop.
    let closes_early = board.cell_lines(one) == 1
        && matches!(board.path_end(one), Some((end, cells)) if end == other && cells + 1 < board.n_open());
    (board.cell_lines(cell) == 0 && open.len() == 3 && closes_early).then(junction_third_way)
}

fn bank_note(board: &State, step: &lab_rate::Step) -> Option<Text> {
    let &[Deduction { mark, .. }] = step.marks.as_slice() else {
        return None;
    };
    let differ = mark == Mark::Line;
    let puzzle = board.puzzle();
    match step.technique {
        Technique::Flow => Some(flow_bank(differ)),
        Technique::InsideOutside => {
            let walls = puzzle
                .clues
                .iter()
                .any(|clue| matches!(clue, Clue::Wall { .. }));
            let black_cells = puzzle.blocked.contains(&true);
            Some(inside_outside_bank(differ, walls, black_cells))
        }
        _ => None,
    }
}

fn colour_count_note(board: &State, step: &lab_rate::Step, kind: SubKind) -> Option<Text> {
    let grid = board.grid();
    let puzzle = board.puzzle();
    let mut inside = vec![false; grid.n_cells()];
    let mut cells = [0usize; 2];
    for &cell in &step.focus.cells {
        inside[cell] = true;
        cells[usize::from(!grid.is_dark(cell))] += 1;
    }
    let [dark, light] = cells;
    // The boundary sides that are not crosses, by the colour of their cell
    // in the region, and what the step marks at each colour.
    let mut boundary = Boundary {
        surplus: dark as i64 - light as i64,
        lines: [0; 2],
        open: [0; 2],
    };
    let mut marked: [Vec<Mark>; 2] = [Vec::new(), Vec::new()];
    for &side in &step.focus.sides {
        let (a, b) = grid.side_cells(side);
        let colour = usize::from(!grid.is_dark(if inside[a] { a } else { b }));
        match board.mark(side) {
            Mark::Line => boundary.lines[colour] += 1,
            Mark::Unknown => {
                boundary.open[colour] += 1;
                let proved = step.marks.iter().find(|deduction| deduction.side == side);
                marked[colour].extend(proved.map(|deduction| deduction.mark));
            }
            Mark::Cross => return None,
        }
    }
    // A colour is marked as a whole or not at all.
    let verdict = |colour: usize| {
        let marks = &marked[colour];
        let whole = marks.len() as i64 == boundary.open[colour];
        match marks.first() {
            None => Some(None),
            Some(&mark) if whole && marks.iter().all(|&other| other == mark) => Some(Some(mark)),
            Some(_) => None,
        }
    };
    let verdicts = [verdict(0)?, verdict(1)?];
    if marked[0].len() + marked[1].len() != step.marks.len() {
        return None;
    }
    let number = |&clue: &usize| match puzzle.clues[clue] {
        Clue::LineCount { n, .. } => Some(usize::from(n)),
        _ => None,
    };
    let (leaving, least, exact) = match (kind, step.focus.clues.as_slice()) {
        (SubKind::Lake, [_]) => (Leaving::Lake, 2, Some(2)),
        (SubKind::Band, [first]) => {
            let first = number(first)?;
            (Leaving::Band(first, None), 2, Some(first))
        }
        (SubKind::Band, [first, second]) => {
            let (first, second) = (number(first)?, number(second)?);
            (Leaving::Band(first, Some(second)), 2, Some(first + second))
        }
        (SubKind::Rectangle | SubKind::Band | SubKind::Cut, []) => {
            if boundary.forced(0, None) == Some(verdicts) {
                (Leaving::Difference, 0, None)
            } else {
                (Leaving::AtLeastOnce, 2, None)
            }
        }
        _ => return None,
    };
    // The sentence gives its reasons in full: they force the marks of the
    // step, and where it tells how many lines leave from each colour, the
    // numbers come out.
    let exact = exact.map(|total| total as i64);
    let comes_out = exact.is_none_or(|total| total % 2 == 0 && total / 2 >= boundary.surplus.abs());
    let even = leaving != Leaving::AtLeastOnce || dark == light;
    let count = |sides: i64| usize::try_from(sides).expect("a count of sides");
    let tally = Tally {
        lines: boundary.lines.map(count),
        open: boundary.open.map(count),
    };
    // Where the loop only has to leave, the sentence says that no line
    // leaves the region yet.
    let nothing_yet = leaving != Leaving::AtLeastOnce || tally.lines == [0, 0];
    (comes_out && even && nothing_yet && boundary.forced(least, exact) == Some(verdicts))
        .then(|| colour_count(dark, light, leaving, tally, verdicts[0], verdicts[1]))
}

fn window_note(board: &State, step: &lab_rate::Step) -> Option<Text> {
    let grid = board.grid();
    let puzzle = board.puzzle();
    let cells = &step.focus.cells;
    let places: Vec<(usize, usize)> = cells.iter().map(|&cell| grid.cell_rc(cell)).collect();
    let top = places.iter().map(|&(r, _)| r).min()?;
    let bottom = places.iter().map(|&(r, _)| r).max()?;
    let left = places.iter().map(|&(_, c)| c).min()?;
    let right = places.iter().map(|&(_, c)| c).max()?;
    let (rows, columns) = (bottom - top + 1, right - left + 1);
    // One cell, 2×2 cells, or 2×3 cells either way, with every cell of it.
    let block = matches!((rows, columns), (1, 1) | (2, 2) | (2, 3) | (3, 2));
    // On a board of six cells or fewer a loop inside the block could be the
    // whole loop, and the sentence says that none may close.
    if !block || cells.len() != rows * columns || board.n_open() <= 6 {
        return None;
    }
    // A side belongs to the block if both its ends are corners of its cells.
    let in_block = |side: SideId| {
        let (p, q) = grid.side_points(side);
        [p, q].into_iter().all(|point| {
            let (r, c) = grid.point_rc(point);
            (top..=bottom + 1).contains(&r) && (left..=right + 1).contains(&c)
        })
    };
    let mut seen = Window {
        cells: cells.len(),
        black_cell: cells.iter().any(|&cell| puzzle.blocked[cell]),
        numbers: 0,
        region: false,
        ledge: false,
    };
    // The counts that the technique holds every way to: those of two sides
    // or more that lie in the block with all their sides.
    for counter in board.counters() {
        if counter.sides.len() < 2 || !counter.sides.iter().all(|&side| in_block(side)) {
            continue;
        }
        match puzzle.clues[counter.clue] {
            Clue::Wall { .. } | Clue::Arrow { .. } => {}
            Clue::Post { .. } => seen.numbers += 1,
            Clue::Lake { .. } => seen.region = true,
            _ => return None,
        }
    }
    let mut clues = puzzle.clues.iter();
    seen.ledge = clues.any(|clue| matches!(clue, Clue::OneWay { side, .. } if in_block(*side)));
    Some(window(seen))
}

/// The sentence shown with a step that is taken on `board`: the marks of the
/// puzzle and of the steps before it. It is the sentence of the case the
/// step is, or the explanation of its technique where it is none of them.
pub fn note_of(board: &State, step: &lab_rate::Step) -> Text {
    if let Some(depth) = step.depth {
        return what_if(step.marks[0].mark, depth);
    }
    let specific = match (step.technique, step.kind) {
        (Technique::TwoExits, _) => two_exits_note(board, step),
        (Technique::Count, Some(kind)) => count_note(board, step, kind),
        (Technique::Junction, _) => junction_note(board, step),
        (
            Technique::Flow | Technique::InsideOutside | Technique::CornerAudit,
            Some(SubKind::OneWay),
        ) => Some(barred_ledge()),
        (Technique::Flow | Technique::InsideOutside, Some(SubKind::Bank)) => bank_note(board, step),
        (Technique::ColourCount, Some(kind)) => colour_count_note(board, step, kind),
        (Technique::CellPatterns | Technique::BlockPatterns | Technique::WidePatterns, None) => {
            window_note(board, step)
        }
        _ => None,
    };
    specific.unwrap_or_else(|| step.technique.explanation().into())
}

#[cfg(test)]
mod proof;

#[cfg(test)]
mod tests {
    use super::*;
    use lab_core::Puzzle;
    use lab_rate::{Focus, LADDER, Step};

    /// A step of the given shape on an empty board of 4×4 cells, with its
    /// sentence.
    fn note(technique: Technique, kind: Option<SubKind>, marks: &[(SideId, Mark)]) -> Text {
        let board = State::new(&Puzzle::new(4, vec![false; 16]));
        let marks = marks.iter().map(|&(side, mark)| Deduction { side, mark });
        let step = Step {
            technique,
            kind,
            marks: marks.collect(),
            focus: Focus::default(),
            depth: None,
        };
        note_of(&board, &step)
    }

    #[test]
    fn a_pattern_step_names_the_rules_that_hold_in_its_block() {
        let plain = Window {
            cells: 4,
            black_cell: false,
            numbers: 0,
            region: false,
            ledge: false,
        };
        let ways = "Of all the ways to draw their lines that fit this, the lines and crosses on \
                    the board and what is known to be inside and outside, a side that every way \
                    uses is a line, and a side that no way uses gets a cross.";
        let note = window(plain);
        assert_eq!(
            note.en,
            format!(
                "Look at these four cells together. Each of them needs exactly two lines, and \
                 no loop may close before every cell has been visited. {ways}"
            )
        );
        assert_eq!(
            note.ja,
            "この4マスをまとめて見ます。どのマスにも線はちょうど2本通ります。\
             すべてのマスを通る前に輪を閉じることもできません。\
             そのうえで、盤面の線と×、内側・外側について分かっていることに合う線の引き方を\
             すべて調べると、どの引き方でも使う辺は線、どの引き方でも使わない辺は×になります。"
        );
        // A number, a tinted region, a ledge and a black cell are named
        // where the block has one, in this order.
        let full = Window {
            cells: 6,
            black_cell: true,
            numbers: 2,
            region: true,
            ledge: true,
        };
        let note = window(full);
        assert_eq!(
            note.en,
            format!(
                "Look at these six cells together. Each of them that is not black needs exactly \
                 two lines, the numbers between them have to be met, a tinted region is passed \
                 in one go, a ledge can only be crossed in the direction its teeth point, and \
                 no loop may close before every cell has been visited. {ways}"
            )
        );
        assert_eq!(
            note.ja,
            "この6マスをまとめて見ます。黒マス以外のどのマスにも線はちょうど2本通ります。\
             間にある数字の本数にも合わせます。色のついた領域はひと筆で通り抜けます。\
             段差は決まった向きにしか越えられません。\
             すべてのマスを通る前に輪を閉じることもできません。\
             そのうえで、盤面の線と×、内側・外側について分かっていることに合う線の引き方を\
             すべて調べると、どの引き方でも使う辺は線、どの引き方でも使わない辺は×になります。"
        );
        // One cell has no number between its cells and closes no loop.
        let cell = Window {
            cells: 1,
            black_cell: false,
            numbers: 0,
            region: false,
            ledge: true,
        };
        let note = window(cell);
        assert_eq!(
            note.en,
            "Look at this cell alone. It needs exactly two lines, and a ledge can only be \
             crossed in the direction its teeth point. Of all the ways to draw them that fit \
             this, the lines and crosses on the board and what is known to be inside and \
             outside, a side that every way uses is a line, and a side that no way uses gets a \
             cross."
        );
        assert_eq!(
            note.ja,
            "このマスだけを見ます。線はちょうど2本通ります。\
             段差は決まった向きにしか越えられません。\
             そのうえで、盤面の線と×、内側・外側について分かっていることに合う通り方を\
             すべて調べると、どの通り方でも使う辺は線、どの通り方でも使わない辺は×になります。"
        );
        let one = Window {
            numbers: 1,
            ..plain
        };
        assert!(
            window(one)
                .en
                .contains("two lines, the number between them has to be met, and no loop")
        );
    }

    #[test]
    fn what_ifs_say_what_was_assumed() {
        let cross = what_if(Mark::Cross, 0);
        assert_eq!(
            cross.en,
            "Suppose the highlighted side were a line: that breaks a rule at once. So it gets a cross."
        );
        assert!(cross.ja.contains("線だと仮定") && cross.ja.ends_with("×です。"));
        let line = what_if(Mark::Line, 3);
        assert_eq!(
            line.en,
            "Suppose the highlighted side had a cross: the moves this forces break a rule after 3 rounds. So it is a line."
        );
        assert!(line.ja.contains("×だと仮定") && line.ja.contains("3回"));
        assert!(what_if(Mark::Line, 1).en.contains("after one round"));
        // The assumption is the one "if" of the Japanese sentence.
        assert_eq!(
            what_if(Mark::Cross, 1).ja,
            "印のついた辺を線だと仮定すると、決まるところを1回進めただけで矛盾します。だからこの辺は×です。"
        );
        for depth in 0..4 {
            assert_eq!(what_if(Mark::Line, depth).ja.matches("と、").count(), 1);
        }
    }

    #[test]
    fn two_exits_names_what_blocks_the_other_two_ways() {
        use Blocker::{BlackCell, Cross, Frame, Wall};
        let text = two_exits([Frame, Cross]);
        assert_eq!(
            text.en,
            "From this cell the loop can only go two ways: the frame and a cross block the other two. It has to take both, so both are lines."
        );
        assert_eq!(
            text.ja,
            "このマスから進める方向は2つしか残っていません（外枠と×のある方向へは進めません）。輪はその両方を通るので、2つとも線になります。"
        );
        // Every pair has its own words, and they name nothing that is not
        // in the way.
        let all = [Frame, Wall, BlackCell, Cross];
        let mut seen = Vec::new();
        for (i, &first) in all.iter().enumerate() {
            for &second in &all[i..] {
                let text = two_exits([first, second]);
                let named = |blocker: Blocker| first == blocker || second == blocker;
                assert_eq!(text.en.contains("frame"), named(Frame), "{}", text.en);
                assert_eq!(text.ja.contains("外枠"), named(Frame), "{}", text.ja);
                assert_eq!(text.en.contains("wall"), named(Wall), "{}", text.en);
                assert_eq!(text.ja.contains('壁'), named(Wall), "{}", text.ja);
                assert_eq!(text.en.contains("black cell"), named(BlackCell));
                assert_eq!(text.ja.contains("黒マス"), named(BlackCell));
                assert_eq!(text.en.contains("cross"), named(Cross), "{}", text.en);
                assert_eq!(text.ja.contains('×'), named(Cross), "{}", text.ja);
                assert!(!seen.contains(&text));
                seen.push(text);
            }
        }
        assert_eq!(seen.len(), 10);
    }

    #[test]
    fn a_count_says_why_a_side_is_not_open_only_where_there_is_one() {
        let plain = post_needs_all(false, false);
        assert_eq!(
            plain.en,
            "The borders still open at this grid point are exactly as many as the number still needs, so the loop crosses all of them."
        );
        assert_eq!(
            plain.ja,
            "この交点でまだ横切れる辺は、数字に足りない本数とちょうど同じです。輪はその全部を横切ります。"
        );
        let wall = line_needs_all(true, false);
        assert_eq!(
            wall.en,
            "The places still open on this grid line are exactly as many as its number still needs (a wall cannot be crossed), so the loop crosses at every one of them."
        );
        assert_eq!(
            wall.ja,
            "この格子線でまだ横切れる場所は、数字に足りない回数とちょうど同じです（壁は越えられません）。輪はその全部で横切ります。"
        );
        let both = post_needs_all(true, true);
        assert!(
            both.en
                .contains(" (a wall cannot be crossed and a black cell cannot be entered),")
        );
        assert!(
            both.ja
                .contains("（壁は越えられず、黒マスには入れません）。")
        );
        for wall in [false, true] {
            for black_cell in [false, true] {
                for text in [
                    post_needs_all(wall, black_cell),
                    line_needs_all(wall, black_cell),
                ] {
                    assert_eq!(text.en.contains("wall"), wall, "{}", text.en);
                    assert_eq!(text.ja.contains('壁'), wall, "{}", text.ja);
                    assert_eq!(text.en.contains("black cell"), black_cell, "{}", text.en);
                    assert_eq!(text.ja.contains("黒マス"), black_cell, "{}", text.ja);
                }
            }
        }
        // A number on a grid point counts borders, one on a grid line
        // crossings: 本数 and 回数, as the rules have it.
        for text in [post_reached(), post_needs_all(false, false)] {
            assert!(text.en.contains("grid point") && text.ja.contains("交点"));
            assert!(text.ja.contains("本数") && !text.ja.contains("回数"));
        }
        for text in [line_reached(), line_needs_all(false, false)] {
            assert!(text.en.contains("grid line") && text.ja.contains("格子線"));
            assert!(text.ja.contains("回数") && !text.ja.contains("本数"));
        }
        assert!(post_zero().en.starts_with("A 0 means") && post_zero().ja.starts_with("0 は"));
    }

    #[test]
    fn the_counts_of_a_tinted_region_give_its_numbers() {
        let reached = interior_reached(4);
        assert!(reached.en.ends_with(
            " This region of 4 cells has its 3 lines, so its other inner sides get a cross."
        ));
        assert!(
            reached
                .ja
                .ends_with("4マスのこの領域にはもう3本そろったので、残りの内側の辺は×になります。")
        );
        let needs_all = interior_needs_all(2);
        assert!(needs_all.en.ends_with(
            " This region of 2 cells needs 1 line there and has no inner side to spare, so every inner side it has left is a line."
        ));
        assert!(needs_all.ja.ends_with(
            "2マスのこの領域に必要な1本は、残っている内側の辺を全部使ってちょうどなので、その全部が線になります。"
        ));
        // The rules call it a tinted region, in both languages; each count
        // starts with the rule it comes from and ends with its case.
        let outline = [outline_reached(), outline_needs_all()];
        let interior = [reached, needs_all];
        for text in outline.iter().chain(&interior) {
            assert!(text.en.contains("tinted region"), "{}", text.en);
            assert!(text.ja.contains("色のついた領域"), "{}", text.ja);
        }
        assert!(outline.iter().all(|text| text.en.starts_with(OUTLINE_EN)));
        assert!(interior.iter().all(|text| text.ja.starts_with(INTERIOR_JA)));
        // The rule names the inner sides that its two cases speak of.
        assert!(INTERIOR_JA.contains("（内側の辺）"));
        assert!(
            interior.iter().all(
                |text| text.ja.contains("内側の辺を全部") || text.ja.contains("残りの内側の辺")
            )
        );
        assert_ne!(outline[0], outline[1]);
        assert_ne!(interior[0], interior[1]);
    }

    #[test]
    fn a_bank_says_where_the_knowledge_comes_from_and_then_the_case() {
        assert_eq!(
            flow_bank(true).ja,
            "輪は時計回りなので、向きの分かっている線の右側の交点は内側、左側の交点は外側です（外枠は外側）。この辺の両端は内側と外側に分かれているので、輪はここを横切ります。"
        );
        assert_eq!(
            flow_bank(false).en,
            "The loop runs clockwise, so the grid points on the right of a line whose direction is known are inside and those on its left are outside (the frame is outside). The two ends of this side lie on the same side of the loop, so the loop does not cross it."
        );
        assert_eq!(
            inside_outside_bank(false, false, false).ja,
            "×の辺でつながった交点どうしは輪の同じ側に、線の通る辺でつながった交点どうしは反対側にあり、外枠は外側です。この辺の両端はどちらも同じ側なので、輪はここを横切りません。"
        );
        assert_eq!(
            inside_outside_bank(true, true, true).en,
            "Grid points joined by a side with a cross, a wall or the side of a black cell lie on the same side of the loop, grid points joined by a side with a line lie on different sides, and the frame is outside. The two ends of this side lie one inside and one outside, so the loop crosses it."
        );
        // Walls and black cells are named where the puzzle has them.
        for walls in [false, true] {
            for black_cells in [false, true] {
                let text = inside_outside_bank(true, walls, black_cells);
                assert_eq!(text.en.contains("wall"), walls, "{}", text.en);
                assert_eq!(text.ja.contains('壁'), walls, "{}", text.ja);
                assert_eq!(text.en.contains("black cell"), black_cells, "{}", text.en);
                assert_eq!(text.ja.contains("黒マス"), black_cells, "{}", text.ja);
                // A point is inside only across a line: every form says
                // what parts two grid points, not only what joins them.
                assert!(
                    text.en
                        .contains("joined by a side with a line lie on different sides")
                );
                assert!(text.ja.contains("線の通る辺でつながった交点どうしは反対側"));
            }
        }
    }

    #[test]
    fn a_barred_ledge_has_one_sentence_under_the_three_techniques() {
        let barred = [
            Technique::Flow,
            Technique::InsideOutside,
            Technique::CornerAudit,
        ]
        .map(|technique| note(technique, Some(SubKind::OneWay), &[(0, Mark::Cross)]));
        assert_eq!(barred[0], barred_ledge());
        assert!(barred.iter().all(|text| *text == barred[0]));
        assert!(barred[0].en.contains("ledge") && barred[0].ja.contains("段差"));
    }

    #[test]
    fn a_colour_count_gives_the_numbers_of_its_region() {
        let line = Some(Mark::Line);
        let cross = Some(Mark::Cross);
        let tally = |lines: [usize; 2], open: [usize; 2]| Tally { lines, open };
        // As many dark as light cells, and the loop has to leave.
        let text = colour_count(
            3,
            3,
            Leaving::AtLeastOnce,
            tally([0, 0], [1, 3]),
            line,
            None,
        );
        assert_eq!(
            text.en,
            "The area coloured like a checkerboard has 3 dark and 3 light cells. The loop alternates between dark and light cells, so as many lines leave the area from dark cells as from light cells. The loop has to leave the area, so at least one line leaves it from each colour. No line leaves it yet, and only one boundary side is open at a dark cell: it is a line."
        );
        assert_eq!(
            text.ja,
            "市松模様に塗り分けた範囲には、濃いマスと薄いマスが3個ずつあります。輪は濃いマスと薄いマスを交互に通るので、この範囲から外へ出る線は、濃いマスからと薄いマスからで同じ本数になります。輪はこの範囲から必ず外へ出るので、濃いマスからも薄いマスからも1本以上出ます。この範囲の境目を見ると、まだ1本も出ていません。濃いマスの側でまだ決まっていない辺は1本だけなので、その辺は線になります。"
        );
        let text = colour_count(
            2,
            2,
            Leaving::AtLeastOnce,
            tally([0, 0], [1, 1]),
            line,
            line,
        );
        assert!(text.en.ends_with(
            " No line leaves it yet, and only one boundary side is open at a dark cell and one at a light cell: both are lines."
        ));
        assert!(text.ja.ends_with(
            "この範囲の境目を見ると、まだ1本も出ていません。まだ決まっていない辺は、濃いマスの側に1本、薄いマスの側に1本だけなので、どちらも線になります。"
        ));
        // One light cell more: two more lines from light cells. One line
        // leaves from a dark cell already, so the light cells are three
        // short, and three sides are open there.
        let text = colour_count(
            4,
            5,
            Leaving::Difference,
            tally([1, 0], [2, 3]),
            cross,
            line,
        );
        assert_eq!(
            text.en,
            "The area coloured like a checkerboard has 4 dark and 5 light cells. The loop alternates between dark and light cells, so 2 more lines leave the area from light cells than from dark cells. So far 1 line leaves the area from dark cells and 0 from light cells, so from here on 3 more lines have to leave from light cells than from dark cells. Exactly 3 boundary sides are still open at light cells: they are all lines, and every boundary side still open at a dark cell gets a cross."
        );
        assert_eq!(
            text.ja,
            "市松模様に塗り分けた範囲には、濃いマスが4個、薄いマスが5個あります。輪は濃いマスと薄いマスを交互に通るので、この範囲から外へ出る線は、薄いマスからのほうが濃いマスからより2本多くなります。この範囲の境目を見ると、いまは濃いマスから1本、薄いマスから0本出ています。この先、薄いマスからは濃いマスからより3本多く出なければなりません。薄いマスの側でまだ決まっていない辺はちょうど3本なので、すべて線になり、濃いマスの側でまだ決まっていない辺はすべて×になります。"
        );
        // The area of a count is not called by the words of a tinted
        // region, which a board of that variant has next to it.
        assert!(!text.en.contains("tinted") && !text.ja.contains("色の"));
        assert!(!text.ja.contains("色をつけた"));
        // The difference is there already and one colour has no side left.
        let text = colour_count(
            3,
            3,
            Leaving::Difference,
            tally([1, 1], [0, 2]),
            None,
            cross,
        );
        assert!(text.en.ends_with(
            " So far 1 line leaves the area from dark cells and 1 from light cells, which is exactly that difference. No boundary side is open at a dark cell any more, so no further line can leave from a light cell either: every boundary side still open at a light cell gets a cross."
        ));
        assert!(text.ja.ends_with(
            "この範囲の境目を見ると、いまは濃いマスから1本、薄いマスから1本出ています。これでちょうどその差になっています。濃いマスの側には決まっていない辺がもうないので、薄いマスからもこれ以上は出られません。薄いマスの側でまだ決まっていない辺はすべて×になります。"
        ));
        // A tinted region is left by exactly two lines.
        let text = colour_count(3, 4, Leaving::Lake, tally([0, 1], [2, 2]), cross, None);
        assert_eq!(
            text.en,
            "This tinted region has 3 dark and 4 light cells. The loop alternates between dark and light cells, so 2 more lines leave the region from light cells than from dark cells. Exactly two lines leave a tinted region, so both leave from light cells. No line leaves from a dark cell, so every outline side still open at a dark cell gets a cross."
        );
        assert_eq!(
            text.ja,
            "この色のついた領域には、濃いマスが3個、薄いマスが4個あります。輪は濃いマスと薄いマスを交互に通るので、この領域から外へ出る線は、薄いマスからのほうが濃いマスからより2本多くなります。色のついた領域から外へ出る線はちょうど2本なので、2本とも薄いマスから出ます。この領域の輪郭を見ます。濃いマスからは1本も出ないので、濃いマスの側でまだ決まっていない辺はすべて×になります。"
        );
        let text = colour_count(4, 4, Leaving::Lake, tally([0, 1], [2, 1]), None, cross);
        assert!(text.en.contains(
            " so one leaves from a dark cell and one from a light cell. From light cells the 1 line is already there, so every outline side still open at a light cell gets a cross."
        ));
        assert!(text.ja.contains(
            "濃いマスから1本、薄いマスから1本です。この領域の輪郭を見ます。薄いマスからの1本はもう出そろっているので、薄いマスの側でまだ決まっていない辺はすべて×になります。"
        ));
        // A band: the numbers of its grid lines give the lines that leave
        // it, and the difference splits them between the colours.
        let text = colour_count(
            5,
            3,
            Leaving::Band(6, None),
            tally([3, 1], [2, 1]),
            line,
            None,
        );
        assert!(text.en.contains(
            " so 4 more lines leave the area from dark cells than from light cells. The loop can only leave the area across the grid line with the number 6, so 6 lines leave it: 5 from dark cells and 1 from light cells. From dark cells 2 more lines have to leave, and exactly 2 boundary sides are still open there: they are all lines."
        ));
        assert!(text.ja.contains(
            "濃いマスからのほうが薄いマスからより4本多くなります。この範囲から外へ出るには数字6の格子線を横切るしかないので、外へ出る線は全部で6本、つまり濃いマスから5本、薄いマスから1本です。この範囲の境目を見ます。濃いマスからはあと2本出る必要があり、濃いマスの側でまだ決まっていない辺もちょうど2本なので、すべて線になります。"
        ));
        let text = colour_count(
            10,
            10,
            Leaving::Band(8, Some(6)),
            tally([7, 6], [2, 1]),
            None,
            line,
        );
        assert!(text.en.contains(
            " The loop can only leave the area across the grid lines with the numbers 8 and 6, so 14 lines leave it: 7 from dark cells and 7 from light cells. "
        ));
        assert!(text.ja.contains(
            "この範囲から外へ出るには数字8と数字6の格子線を横切るしかないので、外へ出る線は全部で14本、つまり濃いマスから7本、薄いマスから7本です。"
        ));
        assert!(text.en.ends_with(
            " From light cells 1 more line has to leave, and exactly 1 boundary side is still open there: it is a line."
        ));
        assert!(text.ja.ends_with(
            "薄いマスからはあと1本出る必要があり、薄いマスの側でまだ決まっていない辺もちょうど1本なので、その辺は線になります。"
        ));
    }

    #[test]
    fn what_the_reasons_of_a_colour_count_force() {
        // Two dark cells more than light ones, one line out of a dark cell
        // and three open sides there: all three are needed.
        let boundary = Boundary {
            surplus: 2,
            lines: [1, 0],
            open: [3, 2],
        };
        let (line, cross) = (Some(Mark::Line), Some(Mark::Cross));
        assert_eq!(boundary.forced(0, None), Some([line, cross]));
        // As many dark as light cells and nothing known: nothing follows,
        // unless the number of lines that leave is known.
        let boundary = Boundary {
            surplus: 0,
            lines: [0, 0],
            open: [2, 1],
        };
        assert_eq!(boundary.forced(0, None), Some([None, None]));
        assert_eq!(boundary.forced(2, None), Some([None, line]));
        assert_eq!(boundary.forced(2, Some(2)), Some([None, line]));
        assert_eq!(boundary.forced(0, Some(0)), Some([cross, cross]));
        // No way to cross the open sides fits.
        assert_eq!(boundary.forced(2, Some(4)), None);
    }

    #[test]
    fn a_step_that_fits_no_case_keeps_the_explanation_of_its_technique() {
        let explained = |technique: Technique| -> Text { technique.explanation().into() };
        let mark = [(0, Mark::Line)];
        // The techniques without cases.
        for technique in [
            Technique::FullCell,
            Technique::EarlyLoop,
            Technique::TwoWaysIn,
        ] {
            assert_eq!(note(technique, None, &mark), explained(technique));
        }
        assert_eq!(
            note(Technique::CornerAudit, Some(SubKind::Bank), &mark),
            explained(Technique::CornerAudit)
        );
        // A step that does not say where it was taken, or on which clue.
        for technique in [Technique::TwoExits, Technique::Junction] {
            assert_eq!(note(technique, None, &mark), explained(technique));
        }
        for kind in [SubKind::Post, SubKind::LineCount, SubKind::LakeOutline] {
            assert_eq!(
                note(Technique::Count, Some(kind), &mark),
                explained(Technique::Count)
            );
        }
        assert_eq!(
            note(Technique::ColourCount, Some(SubKind::Lake), &mark),
            explained(Technique::ColourCount)
        );
    }

    #[test]
    fn the_sentences_keep_to_the_words_of_the_rules() {
        use Blocker::{BlackCell, Cross, Frame, Wall};
        let line = Some(Mark::Line);
        let cross = Some(Mark::Cross);
        let tally = |lines: [usize; 2], open: [usize; 2]| Tally { lines, open };
        let mut sentences = vec![
            what_if(Mark::Line, 0),
            what_if(Mark::Cross, 2),
            two_exits([Frame, Wall]),
            two_exits([BlackCell, Cross]),
            post_zero(),
            post_reached(),
            post_needs_all(true, true),
            line_reached(),
            line_needs_all(true, true),
            outline_reached(),
            outline_needs_all(),
            interior_reached(3),
            interior_needs_all(3),
            flow_bank(true),
            flow_bank(false),
            inside_outside_bank(true, true, true),
            inside_outside_bank(false, false, false),
            barred_ledge(),
            junction_third_way(),
            colour_count(
                2,
                2,
                Leaving::AtLeastOnce,
                tally([0, 0], [1, 2]),
                line,
                None,
            ),
            colour_count(
                3,
                2,
                Leaving::Difference,
                tally([0, 0], [2, 1]),
                line,
                cross,
            ),
            colour_count(
                3,
                3,
                Leaving::Difference,
                tally([1, 1], [0, 2]),
                None,
                cross,
            ),
            colour_count(2, 2, Leaving::Lake, tally([0, 1], [1, 2]), line, cross),
            colour_count(3, 2, Leaving::Lake, tally([0, 0], [2, 1]), line, cross),
            colour_count(
                4,
                4,
                Leaving::Band(4, None),
                tally([1, 0], [1, 2]),
                line,
                line,
            ),
            colour_count(
                4,
                4,
                Leaving::Band(4, Some(2)),
                tally([2, 0], [1, 3]),
                line,
                line,
            ),
        ];
        // No sentence of a case speaks of a clue, which is a number in the
        // rules, or of a lake, which is a tinted region there, or calls
        // anything a hint: ヒント is the button that shows the sentence.
        for text in &sentences {
            for word in ["ヒント", "手がかり", "湖"] {
                assert!(!text.ja.contains(word), "{}", text.ja);
            }
            let en = text.en.to_lowercase();
            for word in ["hint", "clue", "lake"] {
                assert!(!en.contains(word), "{}", text.en);
            }
        }
        // The explanations of the techniques, which the other steps keep,
        // speak of no lake and no hint either.
        sentences.extend(LADDER.iter().map(|entry| Text::from(entry.explanation)));
        for text in &sentences {
            assert!(!text.en.is_empty() && !text.ja.is_empty());
            assert!(
                !text.ja.contains("ヒント") && !text.ja.contains('湖'),
                "{}",
                text.ja
            );
            let en = text.en.to_lowercase();
            assert!(!en.contains("hint") && !en.contains("lake"), "{}", text.en);
        }
    }
}
