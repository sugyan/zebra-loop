//! The sentence shown with a step of a sample's trace, and the name the
//! step goes by.
//!
//! A sentence says which case of its technique the step is, in the words of
//! the rules: a clue is a number (数字) that counts sides at a grid point
//! (本数) or crossings of a grid line (回数), a lake is a tinted region
//! (色のついた領域), a one-way side is a ledge (段差). It is made for the
//! marks that are on the board when the step is taken, and what it says of
//! the board is true there: it names a wall or a black cell only where one
//! is in the way, and its numbers are counted on the board. A step that fits
//! none of the cases keeps the general explanation of its technique.
//!
//! Each case has a function that writes its sentence from the few facts the
//! sentence states; [`shown_with`] finds the case of a step and reads the
//! facts off the board. A step goes by the name of its technique, with two
//! exceptions: a step of "cell-patterns" whose sentence is the argument of
//! the one-way variant's first tip is named after that argument, and a step
//! of "colour-count" on all the cells on one side of a grid line with a line
//! count is named after the tips of line counts on one grid line.

use lab_core::{CellId, Clue, Dir, SideId};
use lab_engine::{Mark, Outcome, Rules, State, propagate_rounds};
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
        Mark::Cross => ("were a line", "線", "it gets an ×", "×"),
        _ => ("had an ×", "×", "it is a line", "線"),
    };
    match depth {
        0 => text(
            format!(
                "Suppose the marked side {assumed_en}: that breaks a rule at once. So \
                 {then_en}."
            ),
            format!(
                "印のついた辺を{assumed_ja}だと仮定すると、すぐにルールに反します。\
                 だからこの辺は{then_ja}です。"
            ),
        ),
        1 => text(
            format!(
                "Suppose the marked side {assumed_en} and fill in everything that follows \
                 from it at once: a rule is broken. So {then_en}."
            ),
            format!(
                "印のついた辺を{assumed_ja}だと仮定して、そこからすぐに決まるところを全部うめると、\
                 ルールに反するところが出ます。だからこの辺は{then_ja}です。"
            ),
        ),
        rounds => text(
            format!(
                "Suppose the marked side {assumed_en} and fill in what follows from it, \
                 {rounds} times over: a rule is broken. So {then_en}."
            ),
            format!(
                "印のついた辺を{assumed_ja}だと仮定して、そこから決まるところをうめることを\
                 {rounds}回くり返すと、ルールに反するところが出ます。だからこの辺は{then_ja}です。"
            ),
        ),
    }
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
        [Frame, Cross] => ("the frame and an × block", "外枠と×"),
        [Wall, Wall] => ("walls block", "壁"),
        [Wall, BlackCell] => ("a wall and a black cell block", "壁と黒マス"),
        [Wall, Cross] => ("a wall and an × block", "壁と×"),
        [BlackCell, BlackCell] => ("black cells block", "黒マス"),
        [BlackCell, Cross] => ("a black cell and an × block", "黒マスと×"),
        [Cross, Cross] => ("× marks block", "×"),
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

/// "count" at a 0 on a grid point: its open sides get an ×.
pub(crate) fn post_zero() -> Text {
    text(
        "A 0 means the loop crosses none of the sides at this grid point, so the sides still \
         open here all get an ×.",
        "0 は、この交点の辺を輪が1本も横切らないという意味です。残りの辺はすべて×になります。",
    )
}

/// "count" at a number on a grid point that has all its lines.
pub(crate) fn post_reached() -> Text {
    text(
        "This number already has all its crossings, so the sides still open at this grid \
         point get an ×.",
        "この数字の本数はもうそろっているので、この交点の残りの辺は×になります。",
    )
}

/// "count" at a number on a grid point that `needs` that many crossings
/// more, with as many sides `open` at the point: the loop crosses every one.
/// `wall` and `black_cell`: one of the sides at the point is a wall, is the
/// side of a black cell.
pub(crate) fn post_needs_all(needs: usize, open: usize, wall: bool, black_cell: bool) -> Text {
    let (why_en, why_ja) = not_open(wall, black_cell);
    let crossings = if needs == 1 { "crossing" } else { "crossings" };
    let (sides, all_en, all_ja) = match open {
        1 => ("side at its grid point is", "it", "その辺を"),
        2 => ("sides at its grid point are", "both of them", "その両方を"),
        _ => ("sides at its grid point are", "all of them", "その全部を"),
    };
    text(
        format!(
            "This number still needs {needs} {crossings} and exactly {open} {sides} still \
             open{why_en}, so the loop crosses {all_en}."
        ),
        format!(
            "この数字にはあと{needs}本必要で、この交点でまだ横切れる辺もちょうど{open}本です{why_ja}。\
             輪は{all_ja}横切ります。"
        ),
    )
}

/// "count" at a grid line that is crossed as often as its number says.
pub(crate) fn line_reached() -> Text {
    text(
        "The loop already crosses this grid line as often as its number says, so the places \
         still open on the line get an ×.",
        "輪はこの格子線を、もう数字の回数だけ横切っています。線上の残りの場所は×になります。",
    )
}

/// "count" at a grid line that `needs` that many crossings more, with as
/// many places `open` on it: the loop crosses at every one. `wall` and
/// `black_cell`: a wall lies on the line, the line passes a black cell.
pub(crate) fn line_needs_all(needs: usize, open: usize, wall: bool, black_cell: bool) -> Text {
    let (why_en, why_ja) = not_open(wall, black_cell);
    let crossings = if needs == 1 { "crossing" } else { "crossings" };
    let (places, all_en, all_ja) = match open {
        1 => ("place on it is", "there", "そこで"),
        2 => ("places on it are", "at both of them", "その両方で"),
        _ => ("places on it are", "at every one of them", "その全部で"),
    };
    text(
        format!(
            "This grid line still needs {needs} {crossings} and exactly {open} {places} still \
             open{why_en}, so the loop crosses {all_en}."
        ),
        format!(
            "この格子線はあと{needs}回横切る必要があり、まだ横切れる場所もちょうど{open}か所です{why_ja}。\
             輪は{all_ja}横切ります。"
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
             gets an ×."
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
             get an ×.",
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

/// What a sentence says of the two ends of a side that the labels of the
/// grid points decide.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Ends {
    /// One is inside the loop and one outside: the loop crosses the side.
    Differ,
    /// Both are inside.
    Inside,
    /// Both are outside.
    Outside,
    /// Both on the same side, and it is not known which.
    Same,
}

/// The second half of a sentence about a side whose two ends are known.
fn ends(ends: Ends) -> (&'static str, &'static str) {
    match ends {
        Ends::Differ => (
            "The two ends of this side lie one inside and one outside, so the loop crosses it.",
            "この辺の両端は内側と外側に分かれているので、輪はここを横切ります。",
        ),
        Ends::Inside => (
            "Both ends of this side are inside the loop, so the loop does not cross it.",
            "この辺の両端はどちらも輪の内側なので、輪はここを横切りません。",
        ),
        Ends::Outside => (
            "Both ends of this side are outside the loop, so the loop does not cross it.",
            "この辺の両端はどちらも輪の外側なので、輪はここを横切りません。",
        ),
        Ends::Same => (
            "The two ends of this side lie on the same side of the loop, so the loop does not \
             cross it.",
            "この辺の両端はどちらも同じ側なので、輪はここを横切りません。",
        ),
    }
}

/// "flow" at a side whose two ends are known.
pub(crate) fn flow_bank(known: Ends) -> Text {
    let (en, ja) = ends(known);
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
pub(crate) fn inside_outside_bank(known: Ends, walls: bool, black_cells: bool) -> Text {
    let (joined_en, joined_ja) = match (walls, black_cells) {
        (false, false) => ("a side with an ×", "×の辺"),
        (true, false) => ("a side with an × or a wall", "×の辺や壁"),
        (false, true) => (
            "a side with an × or the side of a black cell",
            "×の辺や黒マスの辺",
        ),
        (true, true) => (
            "a side with an ×, a wall or the side of a black cell",
            "×の辺・壁・黒マスの辺",
        ),
    };
    let (en, ja) = ends(known);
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

/// What bars a ledge: the grid point that crossing it would leave on the
/// wrong hand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Barred {
    /// A point known to be inside would lie on the left.
    InsideOnLeft,
    /// A point known to be outside would lie on the right.
    OutsideOnRight,
    /// One of the two, and it is not known which.
    Either,
}

/// A ledge that could only be crossed against its direction, under any of
/// the three techniques that read marks off the labels of grid points.
pub(crate) fn barred_ledge(known: Barred) -> Text {
    let (en, ja) = match known {
        Barred::InsideOnLeft => (
            "a grid point on the left that is known to be inside",
            "内側だと分かっている交点が左手側に",
        ),
        Barred::OutsideOnRight => (
            "a grid point on the right that is known to be outside",
            "外側だと分かっている交点が右手側に",
        ),
        Barred::Either => (
            "a grid point on the wrong hand, one known to be inside on the left or one known \
             to be outside on the right",
            "内側だと分かっている交点が左手側に、または外側だと分かっている交点が右手側に",
        ),
    };
    text(
        format!(
            "The loop runs clockwise: where it crosses a side, the end of that side on its right \
             is inside the loop and the end on its left is outside. Going over this ledge the \
             way its teeth point would leave {en}. So the loop does not cross it."
        ),
        format!(
            "輪は時計回りなので、辺を越えるとき、その辺の右手側の端は輪の内側、左手側の端は外側に\
             なります。この段差をギザギザの向きに越えると、{ja}来てしまいます。\
             ですから、輪はこの段差を越えません（×）。"
        ),
    )
}

/// "junction" at a cell without a line and with three open sides, two of
/// which lead to the two ends of one path. A path of several cells is one
/// chain of lines; "one line" could be taken for a single piece of it.
pub(crate) fn junction_third_way() -> Text {
    text(
        "Two of the three sides still open at this cell lead to the two ends of one chain of \
         lines that is already drawn, and using both would close a loop before every cell has \
         been visited. So the loop must use the third one, which is a line.",
        "このマスでまだ通れる3本の辺のうち2本は、すでに引かれたひとつながりの線の両端に\
         つながっています。その両方を使うと、すべてのマスを通る前に輪が閉じてしまいます。\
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
    /// The region is a band between two grid lines with these numbers: as
    /// many lines leave it as the numbers say. A band between the frame and
    /// one grid line has a sentence of its own, [`line_side`].
    Band(usize, usize),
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
/// the sentence ends with the count that decides each of them. The open
/// sides it counts are those of the boundary, which it calls the outline: a
/// cell of the region has open sides towards other cells of it as well.
pub(crate) fn colour_count(
    dark: usize,
    light: usize,
    leaving: Leaving,
    tally: Tally,
    at_dark: Verdict,
    at_light: Verdict,
) -> Text {
    // The two colours: in a sentence, at its head, and in Japanese.
    const COLOURS: [(&str, &str, &str); 2] = [("dark", "Dark", "濃い"), ("light", "Light", "薄い")];
    let (area_en, short_en, area_ja) = if leaving == Leaving::Lake {
        ("This tinted region", "the region", "この色のついた領域")
    } else {
        ("The checkerboard area", "the area", "市松模様の範囲")
    };
    // In English, that the loop has to leave the area is part of the
    // sentence about the difference.
    let (must_en, left_en, once_en) = if leaving == Leaving::AtLeastOnce {
        (" and has to leave the area", "it", ": at least one each.")
    } else {
        ("", short_en, ".")
    };
    let mut en = format!(
        "{area_en} has {dark} dark and {light} light cells. The loop alternates between dark \
         and light cells{must_en}, so "
    );
    let mut ja = format!(
        "{area_ja}は、濃いマス{dark}個・薄いマス{light}個です。輪は濃いマスと薄いマスを交互に\
         通るので、外へ出る線"
    );
    // The colour with more cells, where there is one.
    let more = usize::from(light > dark);
    if dark == light {
        en += &format!("as many lines leave {left_en} from dark as from light cells{once_en}");
        ja += "の本数は濃いマスと薄いマスで同じです。";
    } else {
        let twice = 2 * dark.abs_diff(light);
        let (more_en, fewer_en) = (COLOURS[more].0, COLOURS[1 - more].0);
        en += &format!(
            "{twice} more lines leave {left_en} from {more_en} than from {fewer_en} \
             cells{once_en}"
        );
        ja += &format!(
            "は{}マスからのほうが{twice}本多くなります。",
            COLOURS[more].2
        );
    }
    // With the number of lines that leave the region, the difference gives
    // the number for each colour.
    let split = |total: usize| {
        let (half, difference) = (total / 2, dark.abs_diff(light));
        let mut from = [half + difference, half.saturating_sub(difference)];
        if more == 1 {
            from.reverse();
        }
        from
    };
    // Lines that leave from dark and from light cells, where the sentence
    // gives both numbers.
    let mut targets = None;
    match leaving {
        Leaving::Difference => {}
        Leaving::AtLeastOnce => {
            ja += "輪はこの範囲から必ず外へ出るので、どちらからも1本以上出ます。";
        }
        Leaving::Lake => {
            targets = Some(split(2));
            en += " Exactly two lines leave a tinted region";
            ja += "色のついた領域から出る線はちょうど2本なので、";
            if dark == light {
                en += ": one from a dark cell and one from a light cell.";
                ja += "濃いマスから1本、薄いマスから1本です。";
            } else {
                en += &format!(", so both leave from {} cells.", COLOURS[more].0);
                ja += &format!("2本とも{}マスから出ます。", COLOURS[more].2);
            }
        }
        Leaving::Band(first, second) => {
            let total = first + second;
            let [from_dark, from_light] = split(total);
            targets = Some([from_dark, from_light]);
            let (lines_en, lines_ja) = (
                format!("the grid lines with the numbers {first} and {second}"),
                format!("数字{first}と数字{second}の格子線"),
            );
            let (from_en, from_ja) = if from_dark == from_light {
                (
                    format!("{from_dark} from each colour"),
                    format!("濃いマスと薄いマスから{from_dark}本ずつ"),
                )
            } else {
                (
                    format!("{from_dark} from dark and {from_light} from light cells"),
                    format!("濃いマスから{from_dark}本、薄いマスから{from_light}本"),
                )
            };
            en += &format!(" Lines can only leave it across {lines_en}, so {total} do: {from_en}.");
            ja += &format!(
                "外へは{lines_ja}でしか出られないので、出る線は全部で{total}本、{from_ja}です。"
            );
        }
    }
    // The count that decides: what is on the outline, colour by colour.
    let verdicts = [at_dark, at_light];
    let Tally { lines, open } = tally;
    // The open sides that all become lines, by their number.
    let all_lines = |count: usize| match count {
        1 => ("it is a line".to_string(), "その辺は線".to_string()),
        2 => ("both are lines".to_string(), "その2本は線".to_string()),
        _ => (
            format!("all {count} are lines"),
            format!("その{count}本は線"),
        ),
    };
    let sides_en = |count: usize| match count {
        1 => "1 side".to_string(),
        _ => format!("{count} sides"),
    };
    match (leaving, targets) {
        (Leaving::Lake | Leaving::Band(..), Some(targets)) => {
            for colour in 0..2 {
                let (name_en, head_en, name_ja) = COLOURS[colour];
                let target = targets[colour];
                match verdicts[colour] {
                    Some(Mark::Line) => {
                        let needs = target.saturating_sub(lines[colour]);
                        let (all_en, all_ja) = all_lines(open[colour]);
                        en += &format!(
                            " {head_en} cells need {needs} more, and the outline has exactly {} \
                             still open there: {all_en}.",
                            sides_en(open[colour])
                        );
                        ja += &format!(
                            "{name_ja}マスからはあと{needs}本必要で、{name_ja}マス側の輪郭でまだ\
                             決まっていない辺もちょうど{}本なので、{all_ja}です。",
                            open[colour]
                        );
                    }
                    Some(_) => {
                        // The lines of the colour are all drawn, or it has none.
                        let (drawn_en, drawn_ja) = match target {
                            0 => (
                                format!("None leaves from a {name_en} cell"),
                                format!("{name_ja}マスからは1本も出ない"),
                            ),
                            1 => (
                                format!("The one line from a {name_en} cell is already drawn"),
                                format!("{name_ja}マスからの1本はもう出ている"),
                            ),
                            2 => (
                                format!("Both lines from {name_en} cells are already drawn"),
                                format!("{name_ja}マスからの2本はもう出そろっている"),
                            ),
                            _ => (
                                format!(
                                    "All {target} lines from {name_en} cells are already drawn"
                                ),
                                format!("{name_ja}マスからの{target}本はもう出そろっている"),
                            ),
                        };
                        en += &format!(
                            " {drawn_en}, so every side of the outline still open there gets \
                             an ×."
                        );
                        ja += &format!(
                            "{drawn_ja}ので、{name_ja}マス側の輪郭でまだ決まっていない辺は×です。"
                        );
                    }
                    None => {}
                }
            }
        }
        (Leaving::AtLeastOnce, _) => {
            en += " None leaves it yet, and the outline has only one side still open at a ";
            ja += "まだ1本も出ていません。";
            match verdicts {
                [Some(_), Some(_)] => {
                    en += "dark cell and one at a light cell: both are lines.";
                    ja += "輪郭でまだ決まっていない辺は濃いマス側に1本、薄いマス側に1本だけなので、\
                           どちらも線です。";
                }
                _ => {
                    let (name_en, _, name_ja) = COLOURS[usize::from(at_dark.is_none())];
                    en += &format!("{name_en} cell: it is a line.");
                    ja += &format!(
                        "{name_ja}マス側の輪郭でまだ決まっていない辺は1本だけなので、\
                         その辺は線です。"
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
                " So far {} {leave} from dark and {} from light cells, ",
                lines[0], lines[1]
            );
            ja += &format!(
                "いまは濃いマスから{}本、薄いマスから{}本",
                lines[0], lines[1]
            );
            if short == 0 {
                // One colour has no open side left, so the other can add none.
                let closed = usize::from(open[0] != 0);
                let (closed_en, _, closed_ja) = COLOURS[closed];
                let (other_en, _, other_ja) = COLOURS[1 - closed];
                let (there_en, there_ja) = if dark == light {
                    ("the same number already", "もう同じ本数です")
                } else {
                    ("exactly that difference", "ちょうどその差です")
                };
                en += &format!(
                    "which is {there_en}. The outline has no side still open at a {closed_en} \
                     cell, so no more can leave from a {other_en} cell either: any side still \
                     open there gets an ×."
                );
                ja += &format!(
                    "で、{there_ja}。{closed_ja}マス側の輪郭にはまだ決まっていない辺がないので、\
                     {other_ja}マスからもこれ以上は出られません。{other_ja}マス側でまだ\
                     決まっていない辺は×です。"
                );
            } else {
                let needy = usize::from(short < 0);
                let (needy_en, _, needy_ja) = COLOURS[needy];
                let (other_en, _, other_ja) = COLOURS[1 - needy];
                let needs = short.unsigned_abs();
                let (all_en, all_ja) = all_lines(open[needy]);
                en += &format!(
                    "so {needy_en} cells still need {needs} more than {other_en} ones. The \
                     outline has exactly {} still open at {needy_en} cells: {all_en}",
                    sides_en(open[needy])
                );
                ja += &format!(
                    "。これから出る線は、{needy_ja}マスからのほうが{needs}本多くなければ\
                     なりません。{needy_ja}マス側の輪郭でまだ決まっていない辺はちょうど{}本\
                     なので、{all_ja}",
                    open[needy]
                );
                if open[1 - needy] > 0 {
                    en += &format!(", and any still open at a {other_en} cell gets an ×.");
                    ja += &format!("、{other_ja}マス側でまだ決まっていない辺は×です。");
                } else {
                    en += ".";
                    ja += "です。";
                }
            }
        }
    }
    text(en, ja)
}

/// The name a step of "colour-count" goes by where its sentence is
/// [`line_side`]: the words of the tips of line counts on one grid line.
pub(crate) fn line_name() -> Text {
    text("Colours along a line", "格子線の色分け")
}

/// A number of crossings in English, as in "crossed twice".
fn times(count: usize) -> String {
    match count {
        1 => "once".into(),
        2 => "twice".into(),
        _ => format!("{count} times"),
    }
}

/// "colour-count" on all the cells on one side of a grid line with the
/// number `number`: `dark` dark and `light` light cells, and `from` the
/// crossings of the line from dark and from light cells, as the tip of one
/// grid line splits the number: as many from each colour, or twice the
/// surplus more from the colour with more cells. The places of the line, by
/// the colour of their cell on this side, are `tally`: those the loop
/// crosses and those still open. The verdicts are what the step marks at
/// the open places of each colour, as for [`colour_count`].
pub(crate) fn line_side(
    number: usize,
    [dark, light]: [usize; 2],
    from: [usize; 2],
    tally: Tally,
    at_dark: Verdict,
    at_light: Verdict,
) -> Text {
    // The two colours: in a sentence, at its head, and in Japanese.
    const COLOURS: [(&str, &str, &str); 2] = [("dark", "Dark", "濃い"), ("light", "Light", "薄い")];
    let mut en = format!(
        "The checkerboard area is one whole side of the grid line with the number {number}: \
         {dark} dark and {light} light cells."
    );
    let mut ja = format!(
        "市松模様の範囲は、数字{number}の格子線の片側にあるマス全部で、濃いマス{dark}個・\
         薄いマス{light}個です。"
    );
    let surplus = dark.abs_diff(light);
    let more = usize::from(light > dark);
    if surplus == 0 {
        let [from_dark, from_light] = from;
        en += &format!(
            " As the colours are equal, the loop crosses this grid line {} from dark cells and \
             {} from light cells.",
            times(from_dark),
            times(from_light)
        );
        ja += &format!(
            "同数なので、輪がこの格子線を横切る{number}回は、濃いマスから{from_dark}回、\
             薄いマスから{from_light}回です。"
        );
    } else {
        let (more_en, _, more_ja) = COLOURS[more];
        let (fewer_en, _, fewer_ja) = COLOURS[1 - more];
        let as_en = if surplus == 1 {
            format!("As there is one more {more_en} cell")
        } else {
            format!("As there are {surplus} more {more_en} cells")
        };
        let (most, fewest) = (from[more], from[1 - more]);
        let fewer = if fewest == 0 {
            format!("never from {fewer_en} cells")
        } else {
            format!("{} from {fewer_en} cells", times(fewest))
        };
        en += &format!(
            " {as_en}, the loop crosses this grid line {} from {more_en} cells and {fewer}.",
            times(most)
        );
        ja += &format!("{more_ja}マスが{surplus}個多いので、輪がこの格子線を横切る{number}回は、");
        ja += &if fewest == 0 {
            format!("すべて{more_ja}マスからです。")
        } else {
            format!("{more_ja}マスから{most}回、{fewer_ja}マスから{fewest}回です。")
        };
    }
    // What decides the marks: the crossings of a colour are all drawn, or
    // its open places are exactly as many as the crossings it still needs.
    let Tally { lines, open } = tally;
    for (colour, verdict) in [at_dark, at_light].into_iter().enumerate() {
        let (name_en, head_en, name_ja) = COLOURS[colour];
        let target = from[colour];
        match verdict {
            Some(Mark::Line) => {
                let needs = target.saturating_sub(lines[colour]);
                let places = open[colour];
                let crossings = if needs == 1 { "crossing" } else { "crossings" };
                let (open_en, all_ja) = match places {
                    1 => (
                        "exactly 1 place is still open for one: it is a line".to_string(),
                        "そこは線です".to_string(),
                    ),
                    2 => (
                        "exactly 2 places are still open for them: both are lines".to_string(),
                        "その2か所は線です".to_string(),
                    ),
                    _ => (
                        format!(
                            "exactly {places} places are still open for them: all {places} are \
                             lines"
                        ),
                        format!("その{places}か所は線です"),
                    ),
                };
                en += &format!(" {head_en} cells still need {needs} {crossings} and {open_en}.");
                ja += &format!(
                    "{name_ja}マスからはあと{needs}回必要で、{name_ja}マスからまだ横切れる場所も\
                     ちょうど{places}か所なので、{all_ja}。"
                );
            }
            Some(_) => {
                let (drawn_en, drawn_ja) = match target {
                    0 => (
                        format!("No crossing comes from a {name_en} cell"),
                        format!("{name_ja}マスからは横切らない"),
                    ),
                    1 => (
                        format!("The one crossing from a {name_en} cell is already drawn"),
                        format!("{name_ja}マスからの1回はもう引かれている"),
                    ),
                    2 => (
                        format!("Both crossings from {name_en} cells are already drawn"),
                        format!("{name_ja}マスからの2回はもう引かれている"),
                    ),
                    _ => (
                        format!("All {target} crossings from {name_en} cells are already drawn"),
                        format!("{name_ja}マスからの{target}回はもう引かれている"),
                    ),
                };
                let other = if target == 0 {
                    "every place where it could still cross"
                } else {
                    "every other place where it could cross"
                };
                en += &format!(" {drawn_en}, so {other} from a {name_en} cell gets an ×.");
                ja += &format!("{drawn_ja}ので、{name_ja}マスからまだ横切れる場所は×です。");
            }
            None => {}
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

/// How a step at one cell follows from "one way in, one way out".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Door {
    /// The marked side is the only one the loop can come in by: a line.
    In,
    /// The marked side is the only one the loop can leave by: a line.
    Out,
    /// The line that is drawn leaves the cell, and the marked sides could
    /// only be left by as well: crosses.
    OutTaken,
    /// The line that is drawn comes into the cell, and the marked sides
    /// could only be come in by as well: crosses.
    InTaken,
}

/// Why sides can be used one way only: a ledge lies on one of them, a grid
/// point beside one of them is known to be inside or outside.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct OneWayOnly {
    pub ledge: bool,
    pub point: bool,
}

/// The name a step of "cell-patterns" goes by where its sentence is one of
/// [`door`]: the words of the tip whose argument it is.
pub(crate) fn door_name() -> Text {
    text("One way in, one way out", "入口と出口は1つずつ")
}

/// A step at one cell of a puzzle with directions. `drawn`: the cell has a
/// line already; `marked`: how many sides the step marks.
pub(crate) fn door(door: Door, drawn: bool, marked: usize, why: OneWayOnly) -> Text {
    let (why_en, why_ja) = match (why.ledge, why.point) {
        (true, false) => (
            " (a ledge is crossed only the way its teeth point)",
            "（段差はギザギザの向きにしか越えられません）",
        ),
        (false, true) => (
            " (beside a grid point known to be inside or outside the direction is fixed)",
            "（内側・外側の分かっている交点の横では、進む向きが決まります）",
        ),
        (true, true) => (
            " (a ledge is crossed only the way its teeth point, and beside a grid point known \
             to be inside or outside the direction is fixed)",
            "（段差はギザギザの向きにしか越えられず、内側・外側の分かっている交点の横では\
             進む向きが決まります）",
        ),
        (false, false) => ("", ""),
    };
    // The words of the two roles: what the other sides can only do, and
    // what is left for the marked side.
    let (only_en, only_ja, role_en, role_ja, drawn_en, drawn_ja) = match door {
        Door::In | Door::OutTaken => (
            "leave",
            "出る向き",
            "comes in",
            "入口",
            "leaves this cell",
            "このマスから出ていきます",
        ),
        Door::Out | Door::InTaken => (
            "come in",
            "入る向き",
            "leaves",
            "出口",
            "comes into this cell",
            "このマスに入ってきます",
        ),
    };
    match door {
        Door::In | Door::Out => {
            let (first_en, first_ja) = if drawn {
                (
                    format!(
                        "The line that is drawn {drawn_en}, and through every other side still \
                         open here the loop could only {only_en} as well{why_en}"
                    ),
                    format!(
                        "引いてある線は{drawn_ja}。まだ通れるほかの辺も、どれも{only_ja}にしか\
                         使えません{why_ja}。"
                    ),
                )
            } else {
                (
                    format!(
                        "Through every other side still open here the loop could only \
                         {only_en}{why_en}"
                    ),
                    format!(
                        "このマスでまだ通れるほかの辺は、どれも{only_ja}にしか使えません{why_ja}。"
                    ),
                )
            };
            text(
                format!(
                    "The loop goes into every cell it passes once and out of it once. \
                     {first_en}, so it {role_en} through the marked side: a line."
                ),
                format!(
                    "輪は、通るどのマスにも1回入り、1回出ます。{first_ja}\
                     だから印のついた辺が{role_ja}になり、線になります。"
                ),
            )
        }
        Door::OutTaken | Door::InTaken => {
            let (taken_en, taken_ja) = if door == Door::OutTaken {
                ("way out", "出口")
            } else {
                ("way in", "入口")
            };
            let (sides_en, get_en) = if marked == 1 {
                ("the marked side", "it gets an ×")
            } else {
                ("the marked sides", "they get an ×")
            };
            text(
                format!(
                    "This cell already has its {taken_en}: the line that is drawn {drawn_en}. \
                     Through {sides_en} the loop could only {only_en} as well{why_en}, so \
                     {get_en}."
                ),
                format!(
                    "このマスの{taken_ja}はもう決まっています（引いてある線が{drawn_ja}）。\
                     印のついた辺も{only_ja}にしか使えないので{why_ja}、×になります。"
                ),
            )
        }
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
    /// The numbers on grid points whose sides all belong to the block.
    pub numbers: usize,
    /// A tinted region has its outline, or its inner sides, wholly in the
    /// block.
    pub region: bool,
    /// A ledge lies on a side of one of the cells.
    pub ledge: bool,
}

/// A pattern step: the cells to look at, the rules that hold among them,
/// that every way to draw their lines was gone through, and what all those
/// ways have in common. `lines` and `crosses`: how many sides the step marks
/// with each.
pub(crate) fn window(window: Window, lines: usize, crosses: usize) -> Text {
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
    let (mut en, mut ja) = if alone {
        (
            "Try every way to give this cell its two lines that ".to_string(),
            "このマスに線を2本通す通り方のうち、".to_string(),
        )
    } else if black_cell {
        (
            format!(
                "Try every way to give each of these {count_en} cells that is not black its \
                 two lines that "
            ),
            format!("この{count_ja}マス（黒マス以外）に線を2本ずつ通す引き方のうち、"),
        )
    } else {
        (
            format!("Try every way to give each of these {count_en} cells its two lines that "),
            format!("この{count_ja}マスに線を2本ずつ通す引き方のうち、"),
        )
    };
    // The rules that hold in the block, each only where it applies.
    let mut rules_en: Vec<&str> = Vec::new();
    match numbers {
        0 => {}
        1 => {
            rules_en.push("meets the number between them");
            ja += "間の数字に合い、";
        }
        _ => {
            rules_en.push("meets the numbers between them");
            ja += "間の数字に合い、";
        }
    }
    if region {
        rules_en.push("passes a tinted region in one go");
        ja += "色のついた領域をひと筆で通り、";
    }
    if ledge {
        rules_en.push("crosses a ledge only the way its teeth point");
        ja += "段差を決まった向きにだけ越え、";
    }
    if !alone {
        rules_en.push("closes no loop early");
        ja += "輪を早く閉じず、";
    }
    if !rules_en.is_empty() {
        en += &rules_en.join(", ");
        en += " and ";
    }
    en += "agrees with the board and with what is known to be inside and outside: ";
    ja += "盤面と、内側・外側について分かっていることに合うものをすべて試します。";
    let (end_en, end_ja) = match (lines, crosses) {
        (1, 0) => (
            "the marked side is a line in every one of them.",
            "印のついた辺は、そのどれでも線になります。",
        ),
        (_, 0) => (
            "the marked sides are lines in every one of them.",
            "印のついた辺は、そのどれでも線になります。",
        ),
        (0, 1) => (
            "the marked side is a line in none of them, so it gets an ×.",
            "印のついた辺は、そのどれでも線にならないので、×になります。",
        ),
        (0, _) => (
            "the marked sides are lines in none of them, so they get an ×.",
            "印のついた辺は、そのどれでも線にならないので、×になります。",
        ),
        _ => (
            "the sides marked as lines are lines in every one of them, the sides marked with an \
             × in none.",
            "線の印のついた辺はそのどれでも線になり、×の印のついた辺はどれでも線になりません。",
        ),
    };
    en += end_en;
    ja += end_ja;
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
    // What the clue still needs, and the sides that are left for it.
    let (needs, open) = (counter.n.saturating_sub(counter.lines), counter.unknown);
    match (kind, &board.puzzle().clues[clue]) {
        (SubKind::Post, Clue::Post { n: 0, .. }) if reached => Some(post_zero()),
        (SubKind::Post, Clue::Post { .. }) if reached => Some(post_reached()),
        (SubKind::Post, Clue::Post { .. }) => Some(post_needs_all(needs, open, wall, black_cell)),
        (SubKind::LineCount, Clue::LineCount { .. }) if reached => Some(line_reached()),
        (SubKind::LineCount, Clue::LineCount { .. }) => {
            Some(line_needs_all(needs, open, wall, black_cell))
        }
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

/// The board with all that the bookkeeping of a label technique knows of
/// its grid points; `None` if the board contradicts itself.
fn with_labels(board: &State, technique: Technique) -> Option<State> {
    let flow = Rules::LABEL_LINE
        .union(Rules::LABEL_FULL)
        .union(Rules::ONEWAY)
        .union(Rules::BANK);
    let rules = match technique {
        Technique::Flow => flow,
        Technique::InsideOutside => flow.union(Rules::LABEL_CROSS),
        _ => flow.union(Rules::LABEL_CROSS).union(Rules::LABEL_DIAG),
    };
    let mut labelled = board.clone();
    // No round: the labels are closed and no mark is set.
    let sweep = propagate_rounds(&mut labelled, rules, 0);
    (sweep.outcome != Outcome::Contradiction).then_some(labelled)
}

fn bank_note(board: &State, step: &lab_rate::Step) -> Option<Text> {
    let &[Deduction { side, mark }] = step.marks.as_slice() else {
        return None;
    };
    let labels = with_labels(board, step.technique)?;
    let (p, q) = board.grid().side_points(side);
    let known = match (labels.label(p), labels.label(q)) {
        (Some(true), Some(true)) => Ends::Inside,
        (Some(false), Some(false)) => Ends::Outside,
        (Some(_), Some(_)) => Ends::Differ,
        _ if mark == Mark::Line => Ends::Differ,
        _ => Ends::Same,
    };
    // The sentence and the mark say the same of the two ends.
    if (known == Ends::Differ) != (mark == Mark::Line) {
        return None;
    }
    let puzzle = board.puzzle();
    match step.technique {
        Technique::Flow => Some(flow_bank(known)),
        Technique::InsideOutside => {
            let walls = puzzle
                .clues
                .iter()
                .any(|clue| matches!(clue, Clue::Wall { .. }));
            let black_cells = puzzle.blocked.contains(&true);
            Some(inside_outside_bank(known, walls, black_cells))
        }
        _ => None,
    }
}

fn barred_note(board: &State, step: &lab_rate::Step) -> Text {
    let ledge = match step.focus.clues.as_slice() {
        &[clue] => board.puzzle().clues.get(clue),
        _ => None,
    };
    let Some(&Clue::OneWay { side, forward }) = ledge else {
        return barred_ledge(Barred::Either);
    };
    let grid = board.grid();
    // The right and the left hand of someone who crosses the ledge the way
    // it allows.
    let (mut right, mut left) = (grid.side_right_point(side), grid.side_left_point(side));
    if !forward {
        std::mem::swap(&mut right, &mut left);
    }
    let known = with_labels(board, step.technique).map(|labels| {
        (
            labels.label(left) == Some(true),
            labels.label(right) == Some(false),
        )
    });
    barred_ledge(match known {
        Some((true, false)) => Barred::InsideOnLeft,
        Some((false, true)) => Barred::OutsideOnRight,
        _ => Barred::Either,
    })
}

/// A side of a cell that the loop may still use, with what it can be used
/// for: to come into the cell, to leave it.
struct Way {
    side: SideId,
    mark: Mark,
    /// Whether the loop can come in, can leave, through the side.
    can: [bool; 2],
    /// Whether it is a ledge or an arrow that keeps it from doing so.
    by_clue: [bool; 2],
}

/// The sides of `cell` without a cross, with what the directions of ledges
/// and arrows and the labels of `labels` leave them to be used for.
fn ways(labels: &State, cell: CellId) -> Vec<Way> {
    let grid = labels.grid();
    let puzzle = labels.puzzle();
    // Whether a clue lets its side be crossed forward only, backward only.
    let fixed = |side: SideId| {
        puzzle.clues.iter().find_map(|clue| match *clue {
            Clue::OneWay { side: on, forward } if on == side => Some(forward),
            Clue::Arrow { cell: from, dir } if grid.cell_side(from, dir) == Some(side) => {
                Some(grid.side_cells(side).0 == from)
            }
            _ => None,
        })
    };
    let mut ways = Vec::new();
    for d in Dir::ALL {
        let Some(side) = grid.cell_side(cell, d) else {
            continue;
        };
        let mark = labels.mark(side);
        if mark == Mark::Cross {
            continue;
        }
        let first = grid.side_cells(side).0 == cell;
        let (mut can, mut by_clue) = ([true; 2], [false; 2]);
        for (role, leaving) in [false, true].into_iter().enumerate() {
            // Leaving the first cell of a side crosses it forward.
            let forward = first == leaving;
            if fixed(side).is_some_and(|only| only != forward) {
                (can[role], by_clue[role]) = (false, true);
                continue;
            }
            let (mut right, mut left) = (grid.side_right_point(side), grid.side_left_point(side));
            if !forward {
                std::mem::swap(&mut right, &mut left);
            }
            can[role] = labels.label(right) != Some(false) && labels.label(left) != Some(true);
        }
        ways.push(Way {
            side,
            mark,
            can,
            by_clue,
        });
    }
    ways
}

/// A step of "cell-patterns" as "one way in, one way out", where it is that.
fn door_note(board: &State, step: &lab_rate::Step) -> Option<Text> {
    let &[cell] = step.focus.cells.as_slice() else {
        return None;
    };
    let labels = with_labels(board, Technique::CornerAudit)?;
    let ways = ways(&labels, cell);
    let marked = |way: &&Way| {
        step.marks
            .iter()
            .any(|deduction| deduction.side == way.side)
    };
    let drawn: Vec<&Way> = ways.iter().filter(|way| way.mark == Mark::Line).collect();
    let all = |mark: Mark| step.marks.iter().all(|deduction| deduction.mark == mark);
    let why = |sides: &[&Way], role: usize| OneWayOnly {
        ledge: sides.iter().any(|way| way.by_clue[role]),
        point: sides.iter().any(|way| !way.by_clue[role]),
    };
    if step.marks.len() == 1 && all(Mark::Line) && drawn.len() <= 1 {
        // The marked side is the only one that can play a role.
        let door = ways.iter().find(marked)?;
        let others: Vec<&Way> = ways
            .iter()
            .filter(|way| way.mark == Mark::Unknown && way.side != door.side)
            .collect();
        for (role, case) in [Door::In, Door::Out].into_iter().enumerate() {
            let only = door.can[role]
                && !others.is_empty()
                && others.iter().all(|way| !way.can[role])
                && drawn.iter().all(|way| !way.can[role]);
            if only {
                return Some(self::door(case, !drawn.is_empty(), 1, why(&others, role)));
            }
        }
        None
    } else if all(Mark::Cross) {
        // The role the marked sides could play is taken by the drawn line.
        let &[line] = drawn.as_slice() else {
            return None;
        };
        let crossed: Vec<&Way> = ways.iter().filter(marked).collect();
        if crossed.len() != step.marks.len() {
            return None;
        }
        // The line cannot come in (cannot leave), and nor can the sides.
        for (role, case) in [Door::OutTaken, Door::InTaken].into_iter().enumerate() {
            if !line.can[role] && crossed.iter().all(|way| !way.can[role]) {
                return Some(self::door(case, true, crossed.len(), why(&crossed, role)));
            }
        }
        None
    } else {
        None
    }
}

/// What a sentence of "colour-count" counts on the board: the dark and the
/// light cells of the region, its boundary, and what the step marks at the
/// open boundary sides of each colour. `None` if the step marks the open
/// sides of a colour other than all alike, or other sides, or if a side of
/// its focus has an ×.
fn colour_count_facts(
    board: &State,
    step: &lab_rate::Step,
) -> Option<(usize, usize, Boundary, [Verdict; 2])> {
    let grid = board.grid();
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
    Some((dark, light, boundary, verdicts))
}

/// The counts of the open and the decided boundary sides of a sentence.
fn tally_of(boundary: &Boundary) -> Tally {
    let count = |sides: i64| usize::try_from(sides).expect("a count of sides");
    Tally {
        lines: boundary.lines.map(count),
        open: boundary.open.map(count),
    }
}

/// A step of "colour-count" on all the cells on one side of one grid line
/// that carries a line count, which it rests on: the sentence of the tips of
/// one grid line. `None` for any other step, and where the number does not
/// split between the colours or the counts do not force the marks.
fn line_note(board: &State, step: &lab_rate::Step) -> Option<Text> {
    let &[clue] = step.focus.clues.as_slice() else {
        return None;
    };
    let Clue::LineCount { n: number, .. } = board.puzzle().clues[clue] else {
        return None;
    };
    if step.kind != Some(SubKind::Band) {
        return None;
    }
    let (dark, light, boundary, verdicts) = colour_count_facts(board, step)?;
    let number = i64::from(number);
    let splits = number % 2 == 0 && number / 2 >= boundary.surplus.abs();
    (splits && boundary.forced(2, Some(number)) == Some(verdicts)).then(|| {
        // Half the number from each colour, and twice the surplus more
        // from the colour with more cells.
        let half = number / 2;
        let from = [half + boundary.surplus, half - boundary.surplus].map(|count| count as usize);
        let tally = tally_of(&boundary);
        line_side(
            number as usize,
            [dark, light],
            from,
            tally,
            verdicts[0],
            verdicts[1],
        )
    })
}

fn colour_count_note(board: &State, step: &lab_rate::Step, kind: SubKind) -> Option<Text> {
    let puzzle = board.puzzle();
    let (dark, light, boundary, verdicts) = colour_count_facts(board, step)?;
    let number = |&clue: &usize| match puzzle.clues[clue] {
        Clue::LineCount { n, .. } => Some(usize::from(n)),
        _ => None,
    };
    let (leaving, least, exact) = match (kind, step.focus.clues.as_slice()) {
        (SubKind::Lake, [_]) => (Leaving::Lake, 2, Some(2)),
        (SubKind::Band, [first, second]) => {
            let (first, second) = (number(first)?, number(second)?);
            (Leaving::Band(first, second), 2, Some(first + second))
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
    let tally = tally_of(&boundary);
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
    let marked = |mark: Mark| {
        let marks = step.marks.iter();
        marks.filter(|deduction| deduction.mark == mark).count()
    };
    Some(window(seen, marked(Mark::Line), marked(Mark::Cross)))
}

/// What the page shows with a step.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shown {
    /// The name the step goes by.
    pub technique: Text,
    pub note: Text,
}

/// The name and the sentence shown with a step that is taken on `board`: the
/// marks of the puzzle and of the steps before it. The sentence is that of
/// the case the step is, or the explanation of its technique where it is
/// none of them. The name is that of the technique, [`door_name`] for a
/// step of "cell-patterns" that is the door argument, or [`line_name`] for a
/// step of "colour-count" on one side of a numbered grid line.
pub fn shown_with(board: &State, step: &lab_rate::Step) -> Shown {
    let named = |note: Text| Shown {
        technique: step.technique.name().into(),
        note,
    };
    if let Some(depth) = step.depth {
        return named(what_if(step.marks[0].mark, depth));
    }
    let specific = match (step.technique, step.kind) {
        (Technique::TwoExits, _) => two_exits_note(board, step),
        (Technique::Count, Some(kind)) => count_note(board, step, kind),
        (Technique::Junction, _) => junction_note(board, step),
        (
            Technique::Flow | Technique::InsideOutside | Technique::CornerAudit,
            Some(SubKind::OneWay),
        ) => Some(barred_note(board, step)),
        (Technique::Flow | Technique::InsideOutside, Some(SubKind::Bank)) => bank_note(board, step),
        (Technique::ColourCount, Some(kind)) => {
            if let Some(note) = line_note(board, step) {
                return Shown {
                    technique: line_name(),
                    note,
                };
            }
            colour_count_note(board, step, kind)
        }
        (Technique::CellPatterns, None) => {
            if let Some(note) = door_note(board, step) {
                return Shown {
                    technique: door_name(),
                    note,
                };
            }
            window_note(board, step)
        }
        (Technique::BlockPatterns | Technique::WidePatterns, None) => window_note(board, step),
        _ => None,
    };
    named(specific.unwrap_or_else(|| step.technique.explanation().into()))
}

#[cfg(test)]
mod proof;

#[cfg(test)]
mod tests {
    use super::*;
    use lab_core::Puzzle;
    use lab_rate::{Focus, LADDER, Step};
    use lab_variants::{VariantId, rule_text};

    /// A step of the given shape on an empty board of 4×4 cells, with its
    /// sentence. It goes by the name of its technique.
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
        let shown = shown_with(&board, &step);
        assert_eq!(shown.technique, technique.name().into());
        shown.note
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
        let note = window(plain, 1, 0);
        assert_eq!(
            note.en,
            "Try every way to give each of these four cells its two lines that closes no loop early and agrees with the board and with what is known to be inside and outside: the marked side is a line in every one of them."
        );
        assert_eq!(
            note.ja,
            "この4マスに線を2本ずつ通す引き方のうち、輪を早く閉じず、盤面と、内側・外側について分かっていることに合うものをすべて試します。印のついた辺は、そのどれでも線になります。"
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
        let note = window(full, 2, 3);
        assert_eq!(
            note.en,
            "Try every way to give each of these six cells that is not black its two lines that meets the numbers between them, passes a tinted region in one go, crosses a ledge only the way its teeth point, closes no loop early and agrees with the board and with what is known to be inside and outside: the sides marked as lines are lines in every one of them, the sides marked with an × in none."
        );
        assert_eq!(
            note.ja,
            "この6マス（黒マス以外）に線を2本ずつ通す引き方のうち、間の数字に合い、色のついた領域をひと筆で通り、段差を決まった向きにだけ越え、輪を早く閉じず、盤面と、内側・外側について分かっていることに合うものをすべて試します。線の印のついた辺はそのどれでも線になり、×の印のついた辺はどれでも線になりません。"
        );
        // One cell has no number between its cells and closes no loop.
        let cell = Window {
            cells: 1,
            black_cell: false,
            numbers: 0,
            region: false,
            ledge: true,
        };
        let note = window(cell, 0, 1);
        assert_eq!(
            note.en,
            "Try every way to give this cell its two lines that crosses a ledge only the way its teeth point and agrees with the board and with what is known to be inside and outside: the marked side is a line in none of them, so it gets an ×."
        );
        assert_eq!(
            note.ja,
            "このマスに線を2本通す通り方のうち、段差を決まった向きにだけ越え、盤面と、内側・外側について分かっていることに合うものをすべて試します。印のついた辺は、そのどれでも線にならないので、×になります。"
        );
        let one = Window {
            numbers: 1,
            ..plain
        };
        let note = window(one, 3, 0);
        assert!(note.en.contains(
            "two lines that meets the number between them, closes no loop early and agrees"
        ));
        assert!(
            note.en
                .ends_with("the marked sides are lines in every one of them.")
        );
        assert!(
            window(one, 0, 2)
                .en
                .ends_with("the marked sides are lines in none of them, so they get an ×.")
        );
    }

    #[test]
    fn a_step_at_one_cell_says_which_way_is_left() {
        let why = |ledge: bool, point: bool| OneWayOnly { ledge, point };
        // The only way in: every other open side can only be left by.
        let text = door(Door::In, false, 1, why(true, false));
        assert_eq!(
            text.en,
            "The loop goes into every cell it passes once and out of it once. Through every other side still open here the loop could only leave (a ledge is crossed only the way its teeth point), so it comes in through the marked side: a line."
        );
        assert_eq!(
            text.ja,
            "輪は、通るどのマスにも1回入り、1回出ます。このマスでまだ通れるほかの辺は、どれも出る向きにしか使えません（段差はギザギザの向きにしか越えられません）。だから印のついた辺が入口になり、線になります。"
        );
        // The only way out, in a cell whose line comes in.
        let text = door(Door::Out, true, 1, why(false, true));
        assert_eq!(
            text.en,
            "The loop goes into every cell it passes once and out of it once. The line that is drawn comes into this cell, and through every other side still open here the loop could only come in as well (beside a grid point known to be inside or outside the direction is fixed), so it leaves through the marked side: a line."
        );
        assert_eq!(
            text.ja,
            "輪は、通るどのマスにも1回入り、1回出ます。引いてある線はこのマスに入ってきます。まだ通れるほかの辺も、どれも入る向きにしか使えません（内側・外側の分かっている交点の横では、進む向きが決まります）。だから印のついた辺が出口になり、線になります。"
        );
        // The way out is taken by the line that is drawn.
        let text = door(Door::OutTaken, true, 2, why(true, true));
        assert_eq!(
            text.en,
            "This cell already has its way out: the line that is drawn leaves this cell. Through the marked sides the loop could only leave as well (a ledge is crossed only the way its teeth point, and beside a grid point known to be inside or outside the direction is fixed), so they get an ×."
        );
        assert_eq!(
            text.ja,
            "このマスの出口はもう決まっています（引いてある線がこのマスから出ていきます）。印のついた辺も出る向きにしか使えないので（段差はギザギザの向きにしか越えられず、内側・外側の分かっている交点の横では進む向きが決まります）、×になります。"
        );
        let text = door(Door::InTaken, true, 1, why(true, false));
        assert!(text.en.starts_with(
            "This cell already has its way in: the line that is drawn comes into this cell. Through the marked side the loop could only come in as well"
        ));
        assert!(text.en.ends_with(", so it gets an ×."));
        assert!(text.ja.starts_with(
            "このマスの入口はもう決まっています（引いてある線がこのマスに入ってきます）。印のついた辺も入る向きにしか使えないので"
        ));
    }

    #[test]
    fn the_door_argument_goes_by_the_words_of_its_tip() {
        let name = door_name();
        assert_eq!(name, text("One way in, one way out", "入口と出口は1つずつ"));
        // The first tip of the one-way variant after that of the base rule
        // states the argument in the same words, so a player finds the tip
        // from the step.
        let tips = rule_text(VariantId::OneWay).tips;
        let tip = tips
            .iter()
            .find(|tip| tip.en.contains("one way in and one way out"))
            .expect("the tip of the door");
        assert!(tip.ja.contains("入口が1つと出口が1つ"), "{}", tip.ja);
        // It is the name of no technique: the ladder keeps "cell-patterns"
        // under its own.
        for entry in &LADDER {
            assert_ne!(Text::from(entry.name), name, "{}", entry.id);
        }
    }

    #[test]
    fn no_early_loop_goes_by_the_words_of_its_tip() {
        // Every variant tips the step first, in the words of the hints: a
        // loop closed early, the two ends of one chain of lines as the hint
        // of a junction has them, and the × the side gets.
        let explanation = Text::from(Technique::EarlyLoop.explanation());
        let junction = junction_third_way();
        for variant in VariantId::ALL {
            let tip = rule_text(variant).tips[0];
            assert!(tip.en.starts_with("Never close a loop early"), "{variant}");
            for words in ["close a loop", "gets an ×"] {
                assert!(
                    tip.en.contains(words) && explanation.en.contains(words),
                    "{words}"
                );
            }
            let words = "two ends of one chain of lines";
            assert!(tip.en.contains(words) && junction.en.contains(words));
            let words = "ひとつながりの線の両端";
            assert!(tip.ja.contains(words) && junction.ja.contains(words));
            // The Japanese of the step says that the loop closes (輪が閉じて
            // しまう) and that the side is ×, and the tip says it, too.
            assert!(explanation.ja.contains("輪が閉じて") && tip.ja.contains("閉じすぎて"));
            assert!(explanation.ja.contains("×") && tip.ja.contains("辺は×です"));
        }
    }

    #[test]
    fn the_third_way_through_a_cell_names_a_chain_of_lines() {
        let text = junction_third_way();
        assert_eq!(
            text.en,
            "Two of the three sides still open at this cell lead to the two ends of one chain of lines that is already drawn, and using both would close a loop before every cell has been visited. So the loop must use the third one, which is a line."
        );
        assert_eq!(
            text.ja,
            "このマスでまだ通れる3本の辺のうち2本は、すでに引かれたひとつながりの線の両端につながっています。その両方を使うと、すべてのマスを通る前に輪が閉じてしまいます。だから残りの1本は必ず通ることになり、線になります。"
        );
        // The chain may be many cells long: nothing calls it one line.
        assert!(!text.en.contains("one line") && !text.ja.contains("1本の線"));
    }

    #[test]
    fn what_ifs_say_what_was_assumed() {
        // The side is the one the page marks, in the words of the pattern
        // steps (印のついた辺): "the marked side".
        for depth in 0..4 {
            for proved in [Mark::Line, Mark::Cross] {
                let text = what_if(proved, depth);
                assert!(
                    text.en.starts_with("Suppose the marked side "),
                    "{}",
                    text.en
                );
                assert!(text.ja.starts_with("印のついた辺を"), "{}", text.ja);
            }
        }
        let cross = what_if(Mark::Cross, 0);
        assert_eq!(
            cross.en,
            "Suppose the marked side were a line: that breaks a rule at once. So it gets an ×."
        );
        assert!(cross.ja.contains("線だと仮定") && cross.ja.ends_with("×です。"));
        let line = what_if(Mark::Line, 3);
        assert_eq!(
            line.en,
            "Suppose the marked side had an × and fill in what follows from it, 3 times over: a rule is broken. So it is a line."
        );
        assert!(line.ja.contains("×だと仮定") && line.ja.contains("3回"));
        assert!(
            what_if(Mark::Line, 1)
                .en
                .contains("fill in everything that follows from it at once")
        );
        // The assumption is the one "if" of the Japanese sentence.
        assert_eq!(
            what_if(Mark::Cross, 1).ja,
            "印のついた辺を線だと仮定して、そこからすぐに決まるところを全部うめると、ルールに反するところが出ます。だからこの辺は×です。"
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
            "From this cell the loop can only go two ways: the frame and an × block the other two. It has to take both, so both are lines."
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
                assert_eq!(text.en.contains('×'), named(Cross), "{}", text.en);
                assert_eq!(text.ja.contains('×'), named(Cross), "{}", text.ja);
                assert!(!seen.contains(&text));
                seen.push(text);
            }
        }
        assert_eq!(seen.len(), 10);
    }

    #[test]
    fn a_count_that_needs_every_side_quotes_both_numbers() {
        // A grid line: the crossings it is short of, and the places left.
        let line = line_needs_all(5, 5, false, false);
        assert_eq!(
            line.en,
            "This grid line still needs 5 crossings and exactly 5 places on it are still open, so the loop crosses at every one of them."
        );
        assert_eq!(
            line.ja,
            "この格子線はあと5回横切る必要があり、まだ横切れる場所もちょうど5か所です。輪はその全部で横切ります。"
        );
        // A number on a grid point: the same two counts, of its sides.
        let post = post_needs_all(3, 3, false, false);
        assert_eq!(
            post.en,
            "This number still needs 3 crossings and exactly 3 sides at its grid point are still open, so the loop crosses all of them."
        );
        assert_eq!(
            post.ja,
            "この数字にはあと3本必要で、この交点でまだ横切れる辺もちょうど3本です。輪はその全部を横切ります。"
        );
        // One and two are said as one and two.
        let one = line_needs_all(1, 1, false, false);
        assert_eq!(
            one.en,
            "This grid line still needs 1 crossing and exactly 1 place on it is still open, so the loop crosses there."
        );
        assert_eq!(
            one.ja,
            "この格子線はあと1回横切る必要があり、まだ横切れる場所もちょうど1か所です。輪はそこで横切ります。"
        );
        let two = line_needs_all(2, 2, false, false);
        assert!(two.en.ends_with(", so the loop crosses at both of them."));
        assert!(two.ja.ends_with("輪はその両方で横切ります。"));
        let one = post_needs_all(1, 1, false, false);
        assert_eq!(
            one.en,
            "This number still needs 1 crossing and exactly 1 side at its grid point is still open, so the loop crosses it."
        );
        assert_eq!(
            one.ja,
            "この数字にはあと1本必要で、この交点でまだ横切れる辺もちょうど1本です。輪はその辺を横切ります。"
        );
        let two = post_needs_all(2, 2, false, false);
        assert!(two.en.ends_with(", so the loop crosses both of them."));
        assert!(two.ja.ends_with("輪はその両方を横切ります。"));
        // Each number stands where it is counted.
        let odd = line_needs_all(4, 6, false, false);
        assert!(odd.en.contains("needs 4 crossings and exactly 6 places"));
        assert!(odd.ja.contains("あと4回") && odd.ja.contains("ちょうど6か所"));
        let odd = post_needs_all(2, 3, false, false);
        assert!(odd.en.contains("needs 2 crossings and exactly 3 sides"));
        assert!(odd.ja.contains("あと2本") && odd.ja.contains("ちょうど3本"));
    }

    #[test]
    fn a_count_says_why_a_side_is_not_open_only_where_there_is_one() {
        let wall = line_needs_all(5, 5, true, false);
        assert_eq!(
            wall.en,
            "This grid line still needs 5 crossings and exactly 5 places on it are still open (a wall cannot be crossed), so the loop crosses at every one of them."
        );
        assert_eq!(
            wall.ja,
            "この格子線はあと5回横切る必要があり、まだ横切れる場所もちょうど5か所です（壁は越えられません）。輪はその全部で横切ります。"
        );
        let both = post_needs_all(1, 1, true, true);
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
                    post_needs_all(2, 2, wall, black_cell),
                    line_needs_all(4, 4, wall, black_cell),
                ] {
                    assert_eq!(text.en.contains("wall"), wall, "{}", text.en);
                    assert_eq!(text.ja.contains('壁'), wall, "{}", text.ja);
                    assert_eq!(text.en.contains("black cell"), black_cell, "{}", text.en);
                    assert_eq!(text.ja.contains("黒マス"), black_cell, "{}", text.ja);
                }
            }
        }
        // A number on a grid point counts sides, one on a grid line
        // crossings: 本 and 回, as the 本数 and 回数 of the rules.
        for text in [post_reached(), post_needs_all(2, 2, false, false)] {
            assert!(text.en.contains("grid point") && text.ja.contains("交点"));
            assert!(text.ja.contains('本') && !text.ja.contains('回'));
        }
        for text in [line_reached(), line_needs_all(4, 4, false, false)] {
            assert!(text.en.contains("grid line") && text.ja.contains("格子線"));
            assert!(text.ja.contains('回') && !text.ja.contains('本'));
        }
        assert!(post_zero().en.starts_with("A 0 means") && post_zero().ja.starts_with("0 は"));
        // What meets at a grid point are sides (辺), as everywhere else.
        assert_eq!(
            post_zero().en,
            "A 0 means the loop crosses none of the sides at this grid point, so the sides still open here all get an ×."
        );
        assert_eq!(
            post_reached().en,
            "This number already has all its crossings, so the sides still open at this grid point get an ×."
        );
    }

    #[test]
    fn the_counts_of_a_tinted_region_give_its_numbers() {
        let reached = interior_reached(4);
        assert!(reached.en.ends_with(
            " This region of 4 cells has its 3 lines, so its other inner sides get an ×."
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
            flow_bank(Ends::Differ).ja,
            "輪は時計回りなので、向きの分かっている線の右側の交点は内側、左側の交点は外側です（外枠は外側）。この辺の両端は内側と外側に分かれているので、輪はここを横切ります。"
        );
        assert_eq!(
            flow_bank(Ends::Inside).en,
            "The loop runs clockwise, so the grid points on the right of a line whose direction is known are inside and those on its left are outside (the frame is outside). Both ends of this side are inside the loop, so the loop does not cross it."
        );
        assert_eq!(
            inside_outside_bank(Ends::Outside, false, false).ja,
            "×の辺でつながった交点どうしは輪の同じ側に、線の通る辺でつながった交点どうしは反対側にあり、外枠は外側です。この辺の両端はどちらも輪の外側なので、輪はここを横切りません。"
        );
        assert_eq!(
            inside_outside_bank(Ends::Differ, true, true).en,
            "Grid points joined by a side with an ×, a wall or the side of a black cell lie on the same side of the loop, grid points joined by a side with a line lie on different sides, and the frame is outside. The two ends of this side lie one inside and one outside, so the loop crosses it."
        );
        // Walls and black cells are named where the puzzle has them.
        for walls in [false, true] {
            for black_cells in [false, true] {
                let text = inside_outside_bank(Ends::Differ, walls, black_cells);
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
        // Without its ledge among the clues the step cannot say which point
        // is on the wrong hand.
        assert_eq!(barred[0], barred_ledge(Barred::Either));
        assert_eq!(
            barred_ledge(Barred::InsideOnLeft).en,
            "The loop runs clockwise: where it crosses a side, the end of that side on its right is inside the loop and the end on its left is outside. Going over this ledge the way its teeth point would leave a grid point on the left that is known to be inside. So the loop does not cross it."
        );
        assert_eq!(
            barred_ledge(Barred::OutsideOnRight).ja,
            "輪は時計回りなので、辺を越えるとき、その辺の右手側の端は輪の内側、左手側の端は外側になります。この段差をギザギザの向きに越えると、外側だと分かっている交点が右手側に来てしまいます。ですから、輪はこの段差を越えません（×）。"
        );
        assert!(barred.iter().all(|text| *text == barred[0]));
        assert!(barred[0].en.contains("ledge") && barred[0].ja.contains("段差"));
    }

    #[test]
    fn a_barred_ledge_is_explained_in_the_words_of_its_tip() {
        // The last tip of the one-way variant states what these sentences
        // apply, and a player who has read it meets its words again: the
        // end of a side on the right and on the left of the way across,
        // inside and outside.
        let tip = *rule_text(VariantId::OneWay).tips.last().expect("a tip");
        for known in [Barred::InsideOnLeft, Barred::OutsideOnRight, Barred::Either] {
            let text = barred_ledge(known);
            for words in ["the end on its left is outside", "is inside", "ledge"] {
                assert!(tip.en.contains(words), "{words}: {}", tip.en);
                assert!(text.en.contains(words), "{words}: {}", text.en);
            }
            for words in ["右手側の端", "左手側の端", "内側", "外側", "段差"] {
                assert!(tip.ja.contains(words), "{words}: {}", tip.ja);
                assert!(text.ja.contains(words), "{words}: {}", text.ja);
            }
        }
        // The tip ends with the two findings that bar a ledge.
        assert!(tip.en.ends_with(
            "So a ledge whose right-hand end is known to be outside, or whose left-hand end is known to be inside, stays uncrossed."
        ));
        assert!(tip.ja.ends_with(
            "ですから、右手側の端が外側、または左手側の端が内側と分かっている段差は越えられません。"
        ));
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
            "The checkerboard area has 3 dark and 3 light cells. The loop alternates between dark and light cells and has to leave the area, so as many lines leave it from dark as from light cells: at least one each. None leaves it yet, and the outline has only one side still open at a dark cell: it is a line."
        );
        assert_eq!(
            text.ja,
            "市松模様の範囲は、濃いマス3個・薄いマス3個です。輪は濃いマスと薄いマスを交互に通るので、外へ出る線の本数は濃いマスと薄いマスで同じです。輪はこの範囲から必ず外へ出るので、どちらからも1本以上出ます。まだ1本も出ていません。濃いマス側の輪郭でまだ決まっていない辺は1本だけなので、その辺は線です。"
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
            " None leaves it yet, and the outline has only one side still open at a dark cell and one at a light cell: both are lines."
        ));
        assert!(text.ja.ends_with(
            "まだ1本も出ていません。輪郭でまだ決まっていない辺は濃いマス側に1本、薄いマス側に1本だけなので、どちらも線です。"
        ));
        // One light cell more: two more lines from light cells. As many
        // leave from each colour so far, so the light cells are two short,
        // and two sides are open there.
        let text = colour_count(
            4,
            5,
            Leaving::Difference,
            tally([2, 2], [1, 2]),
            cross,
            line,
        );
        assert_eq!(
            text.en,
            "The checkerboard area has 4 dark and 5 light cells. The loop alternates between dark and light cells, so 2 more lines leave the area from light than from dark cells. So far 2 leave from dark and 2 from light cells, so light cells still need 2 more than dark ones. The outline has exactly 2 sides still open at light cells: both are lines, and any still open at a dark cell gets an ×."
        );
        assert_eq!(
            text.ja,
            "市松模様の範囲は、濃いマス4個・薄いマス5個です。輪は濃いマスと薄いマスを交互に通るので、外へ出る線は薄いマスからのほうが2本多くなります。いまは濃いマスから2本、薄いマスから2本。これから出る線は、薄いマスからのほうが2本多くなければなりません。薄いマス側の輪郭でまだ決まっていない辺はちょうど2本なので、その2本は線、濃いマス側でまだ決まっていない辺は×です。"
        );
        // The area of a count is not called by the words of a tinted
        // region, which a board of that variant has next to it.
        assert!(!text.en.contains("tinted") && !text.ja.contains("色の"));
        assert!(!text.ja.contains("色をつけた"));
        // One line leaves from a dark cell already: three short.
        let text = colour_count(
            4,
            5,
            Leaving::Difference,
            tally([1, 0], [2, 3]),
            cross,
            line,
        );
        assert!(text.en.ends_with(
            " So far 1 leaves from dark and 0 from light cells, so light cells still need 3 more than dark ones. The outline has exactly 3 sides still open at light cells: all 3 are lines, and any still open at a dark cell gets an ×."
        ));
        assert!(text.ja.ends_with(
            "いまは濃いマスから1本、薄いマスから0本。これから出る線は、薄いマスからのほうが3本多くなければなりません。薄いマス側の輪郭でまだ決まっていない辺はちょうど3本なので、その3本は線、濃いマス側でまだ決まっていない辺は×です。"
        ));
        // Nothing is open at the other colour: nothing is said of it.
        let text = colour_count(6, 6, Leaving::Difference, tally([2, 3], [1, 0]), line, None);
        assert!(text.en.ends_with(
            " So far 2 leave from dark and 3 from light cells, so dark cells still need 1 more than light ones. The outline has exactly 1 side still open at dark cells: it is a line."
        ));
        assert!(text.ja.ends_with(
            "これから出る線は、濃いマスからのほうが1本多くなければなりません。濃いマス側の輪郭でまだ決まっていない辺はちょうど1本なので、その辺は線です。"
        ));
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
            " So far 1 leaves from dark and 1 from light cells, which is the same number already. The outline has no side still open at a dark cell, so no more can leave from a light cell either: any side still open there gets an ×."
        ));
        assert!(text.ja.ends_with(
            "いまは濃いマスから1本、薄いマスから1本で、もう同じ本数です。濃いマス側の輪郭にはまだ決まっていない辺がないので、薄いマスからもこれ以上は出られません。薄いマス側でまだ決まっていない辺は×です。"
        ));
        let text = colour_count(
            5,
            4,
            Leaving::Difference,
            tally([4, 2], [2, 0]),
            cross,
            None,
        );
        assert!(text.en.contains(
            " So far 4 leave from dark and 2 from light cells, which is exactly that difference. The outline has no side still open at a light cell, so no more can leave from a dark cell either"
        ));
        assert!(text.ja.contains(
            "いまは濃いマスから4本、薄いマスから2本で、ちょうどその差です。薄いマス側の輪郭にはまだ決まっていない辺がないので、濃いマスからもこれ以上は出られません。"
        ));
        // A tinted region is left by exactly two lines.
        let text = colour_count(3, 4, Leaving::Lake, tally([0, 1], [2, 2]), cross, None);
        assert_eq!(
            text.en,
            "This tinted region has 3 dark and 4 light cells. The loop alternates between dark and light cells, so 2 more lines leave the region from light than from dark cells. Exactly two lines leave a tinted region, so both leave from light cells. None leaves from a dark cell, so every side of the outline still open there gets an ×."
        );
        assert_eq!(
            text.ja,
            "この色のついた領域は、濃いマス3個・薄いマス4個です。輪は濃いマスと薄いマスを交互に通るので、外へ出る線は薄いマスからのほうが2本多くなります。色のついた領域から出る線はちょうど2本なので、2本とも薄いマスから出ます。濃いマスからは1本も出ないので、濃いマス側の輪郭でまだ決まっていない辺は×です。"
        );
        let text = colour_count(4, 4, Leaving::Lake, tally([0, 1], [2, 1]), None, cross);
        assert!(text.en.ends_with(
            " Exactly two lines leave a tinted region: one from a dark cell and one from a light cell. The one line from a light cell is already drawn, so every side of the outline still open there gets an ×."
        ));
        assert!(text.ja.ends_with(
            "色のついた領域から出る線はちょうど2本なので、濃いマスから1本、薄いマスから1本です。薄いマスからの1本はもう出ているので、薄いマス側の輪郭でまだ決まっていない辺は×です。"
        ));
        // A band between two grid lines: their numbers give the lines that
        // leave it, and the difference splits them between the colours.
        let text = colour_count(5, 3, Leaving::Band(2, 4), tally([3, 1], [2, 1]), line, None);
        assert!(text.en.ends_with(
            " so 4 more lines leave the area from dark than from light cells. Lines can only leave it across the grid lines with the numbers 2 and 4, so 6 do: 5 from dark and 1 from light cells. Dark cells need 2 more, and the outline has exactly 2 sides still open there: both are lines."
        ));
        assert!(text.ja.ends_with(
            "外へ出る線は濃いマスからのほうが4本多くなります。外へは数字2と数字4の格子線でしか出られないので、出る線は全部で6本、濃いマスから5本、薄いマスから1本です。濃いマスからはあと2本必要で、濃いマス側の輪郭でまだ決まっていない辺もちょうど2本なので、その2本は線です。"
        ));
        let text = colour_count(
            10,
            10,
            Leaving::Band(8, 6),
            tally([7, 6], [2, 1]),
            None,
            line,
        );
        assert!(text.en.ends_with(
            " Lines can only leave it across the grid lines with the numbers 8 and 6, so 14 do: 7 from each colour. Light cells need 1 more, and the outline has exactly 1 side still open there: it is a line."
        ));
        assert!(text.ja.ends_with(
            "外へは数字8と数字6の格子線でしか出られないので、出る線は全部で14本、濃いマスと薄いマスから7本ずつです。薄いマスからはあと1本必要で、薄いマス側の輪郭でまだ決まっていない辺もちょうど1本なので、その辺は線です。"
        ));
    }

    #[test]
    fn a_colour_count_says_how_many_lines_are_drawn_as_one_would() {
        // One line, both lines, all five lines: and they are drawn.
        let cross = Some(Mark::Cross);
        let said = |leaving: Leaving, lines: [usize; 2]| {
            let tally = Tally {
                lines,
                open: [2, 2],
            };
            colour_count(8, 8, leaving, tally, cross, None)
        };
        let one = said(Leaving::Lake, [1, 0]);
        assert!(one.en.ends_with(
            " one from a dark cell and one from a light cell. The one line from a dark cell is already drawn, so every side of the outline still open there gets an ×."
        ));
        assert!(one.ja.ends_with(
            "濃いマスからの1本はもう出ているので、濃いマス側の輪郭でまだ決まっていない辺は×です。"
        ));
        let two = said(Leaving::Band(2, 2), [2, 0]);
        assert!(two.en.ends_with(
            " Both lines from dark cells are already drawn, so every side of the outline still open there gets an ×."
        ));
        assert!(two.ja.ends_with(
            "濃いマスからの2本はもう出そろっているので、濃いマス側の輪郭でまだ決まっていない辺は×です。"
        ));
        let five = said(Leaving::Band(6, 4), [5, 3]);
        assert!(five.en.ends_with(
            " All 5 lines from dark cells are already drawn, so every side of the outline still open there gets an ×."
        ));
        assert!(five.ja.ends_with(
            "濃いマスからの5本はもう出そろっているので、濃いマス側の輪郭でまだ決まっていない辺は×です。"
        ));
        for text in [one, two, five] {
            assert!(!text.en.contains("already there") && !text.en.contains("all 2"));
        }
    }

    #[test]
    fn a_colour_count_counts_open_sides_on_the_outline() {
        // A cell of the area has open sides towards other cells of the area
        // too, so a sentence that counts open sides says where: on the
        // outline (輪郭), which the page draws round the area. It is not
        // called a boundary (境目), the word of the rules for a side.
        let line = Some(Mark::Line);
        let cross = Some(Mark::Cross);
        let tally = |lines: [usize; 2], open: [usize; 2]| Tally { lines, open };
        let sentences = [
            colour_count(
                3,
                3,
                Leaving::AtLeastOnce,
                tally([0, 0], [1, 3]),
                line,
                None,
            ),
            colour_count(
                2,
                2,
                Leaving::AtLeastOnce,
                tally([0, 0], [1, 1]),
                line,
                line,
            ),
            colour_count(
                4,
                5,
                Leaving::Difference,
                tally([2, 2], [1, 2]),
                cross,
                line,
            ),
            colour_count(6, 6, Leaving::Difference, tally([2, 3], [1, 0]), line, None),
            colour_count(
                5,
                4,
                Leaving::Difference,
                tally([4, 2], [2, 0]),
                cross,
                None,
            ),
            colour_count(3, 4, Leaving::Lake, tally([0, 1], [2, 2]), cross, None),
            colour_count(4, 4, Leaving::Lake, tally([0, 1], [1, 2]), line, cross),
            colour_count(5, 3, Leaving::Band(2, 4), tally([3, 1], [2, 1]), line, None),
            colour_count(
                10,
                10,
                Leaving::Band(8, 6),
                tally([7, 6], [2, 1]),
                cross,
                line,
            ),
        ];
        for text in &sentences {
            assert!(text.en.contains("outline"), "{}", text.en);
            assert!(text.ja.contains("輪郭"), "{}", text.ja);
            assert!(!text.en.contains("boundary"), "{}", text.en);
            assert!(!text.ja.contains("境目"), "{}", text.ja);
            // The Japanese gives every number that the English gives in
            // figures.
            let numbers = |text: &str| -> Vec<String> {
                let runs = text.split(|c: char| !c.is_ascii_digit());
                runs.filter(|run| !run.is_empty())
                    .map(str::to_string)
                    .collect()
            };
            let (en, ja) = (numbers(&text.en), numbers(&text.ja));
            assert!(en.len() >= 2, "{}", text.en);
            for number in &en {
                assert!(ja.contains(number), "{number} in {}", text.ja);
            }
        }
    }

    #[test]
    fn one_side_of_a_numbered_grid_line_is_counted_in_the_words_of_its_tip() {
        let line = Some(Mark::Line);
        let cross = Some(Mark::Cross);
        let tally = |lines: [usize; 2], open: [usize; 2]| Tally { lines, open };
        // As many dark as light cells: the number is split in two halves,
        // and the colour whose half is drawn gets its × marks.
        let text = line_side(4, [8, 8], [2, 2], tally([2, 1], [3, 1]), cross, None);
        assert_eq!(
            text.en,
            "The checkerboard area is one whole side of the grid line with the number 4: 8 dark and 8 light cells. As the colours are equal, the loop crosses this grid line twice from dark cells and twice from light cells. Both crossings from dark cells are already drawn, so every other place where it could cross from a dark cell gets an ×."
        );
        assert_eq!(
            text.ja,
            "市松模様の範囲は、数字4の格子線の片側にあるマス全部で、濃いマス8個・薄いマス8個です。同数なので、輪がこの格子線を横切る4回は、濃いマスから2回、薄いマスから2回です。濃いマスからの2回はもう引かれているので、濃いマスからまだ横切れる場所は×です。"
        );
        // The colour that needs every place it has left.
        let needs = line_side(4, [8, 8], [2, 2], tally([2, 1], [0, 1]), None, line);
        let (head_en, _) = text.en.split_at(text.en.find(" Both").expect("a verdict"));
        let (head_ja, _) = text
            .ja
            .split_at(text.ja.find("濃いマスからの").expect("a verdict"));
        assert_eq!(
            needs.en,
            format!(
                "{head_en} Light cells still need 1 crossing and exactly 1 place is still open for one: it is a line."
            )
        );
        assert_eq!(
            needs.ja,
            format!(
                "{head_ja}薄いマスからはあと1回必要で、薄いマスからまだ横切れる場所もちょうど1か所なので、そこは線です。"
            )
        );
        let more = line_side(8, [10, 10], [4, 4], tally([4, 0], [2, 4]), cross, line);
        assert!(more.en.ends_with(
            " the loop crosses this grid line 4 times from dark cells and 4 times from light cells. All 4 crossings from dark cells are already drawn, so every other place where it could cross from a dark cell gets an ×. Light cells still need 4 crossings and exactly 4 places are still open for them: all 4 are lines."
        ));
        assert!(more.ja.ends_with(
            "濃いマスからの4回はもう引かれているので、濃いマスからまだ横切れる場所は×です。薄いマスからはあと4回必要で、薄いマスからまだ横切れる場所もちょうど4か所なので、その4か所は線です。"
        ));
        // One light cell more, on a board with black cells: two more
        // crossings from light cells.
        let text = line_side(4, [7, 8], [1, 3], tally([1, 1], [2, 2]), None, line);
        assert!(text.en.starts_with(
            "The checkerboard area is one whole side of the grid line with the number 4: 7 dark and 8 light cells. As there is one more light cell, the loop crosses this grid line 3 times from light cells and once from dark cells."
        ));
        assert!(text.ja.starts_with(
            "市松模様の範囲は、数字4の格子線の片側にあるマス全部で、濃いマス7個・薄いマス8個です。薄いマスが1個多いので、輪がこの格子線を横切る4回は、薄いマスから3回、濃いマスから1回です。"
        ));
        assert!(text.en.ends_with(
            " Light cells still need 2 crossings and exactly 2 places are still open for them: both are lines."
        ));
        // Every crossing from the colour with more cells, and none from the
        // other; two cells more.
        let text = line_side(2, [5, 4], [2, 0], tally([0, 0], [3, 2]), None, cross);
        assert!(text.en.contains(
            " As there is one more dark cell, the loop crosses this grid line twice from dark cells and never from light cells. No crossing comes from a light cell, so every place where it could still cross from a light cell gets an ×."
        ));
        assert!(text.ja.ends_with(
            "濃いマスが1個多いので、輪がこの格子線を横切る2回は、すべて濃いマスからです。薄いマスからは横切らないので、薄いマスからまだ横切れる場所は×です。"
        ));
        let text = line_side(6, [8, 6], [5, 1], tally([1, 1], [2, 1]), None, None);
        assert!(text.en.ends_with(
            " As there are 2 more dark cells, the loop crosses this grid line 5 times from dark cells and once from light cells."
        ));
        assert!(text.ja.ends_with(
            "濃いマスが2個多いので、輪がこの格子線を横切る6回は、濃いマスから5回、薄いマスから1回です。"
        ));
        // Crossings are counted in 回 and places in か所, as in the tips of
        // the grid lines, never in 本 or on an outline (輪郭).
        let text = line_side(2, [8, 8], [1, 1], tally([1, 0], [2, 3]), cross, None);
        assert!(
            text.en
                .contains("once from dark cells and once from light cells")
        );
        assert!(
            text.en
                .contains("The one crossing from a dark cell is already drawn")
        );
        for text in [&text, &more, &needs] {
            assert!(
                !text.ja.contains('本') && !text.ja.contains("輪郭"),
                "{}",
                text.ja
            );
            assert!(text.ja.contains("場所") && text.en.contains("place"));
            assert!(!text.en.contains("outline"), "{}", text.en);
        }
    }

    #[test]
    fn a_count_on_one_side_of_a_grid_line_goes_by_the_words_of_its_tip() {
        let name = line_name();
        assert_eq!(name, text("Colours along a line", "格子線の色分け"));
        // The tips of one grid line speak of the colours of the cells on
        // one side of a grid line in the same words, in both forms, and
        // end with where the count decides something as the sentence of a
        // colour whose crossings are all drawn has it: every other place
        // where the loop could cross from a cell of that colour (横切れる
        // 場所) gets an ×.
        let tips = rule_text(VariantId::Fords).tips;
        let forms: Vec<_> = tips
            .iter()
            .filter(|tip| tip.en.contains("colour the cells"))
            .collect();
        assert_eq!(forms.len(), 2);
        let cross = Some(Mark::Cross);
        let tally = Tally {
            lines: [2, 1],
            open: [3, 1],
        };
        let drawn = line_side(4, [8, 8], [2, 2], tally, cross, None);
        for tip in forms {
            assert!(tip.en.contains("grid line") && tip.en.starts_with("For fairly hard puzzles"));
            assert!(tip.ja.contains("格子線") && tip.ja.contains("塗り分け"));
            let words = "格子線の片側にあるマス全部";
            assert!(tip.ja.contains(words) && drawn.ja.contains(words));
            for words in [
                "every other place where",
                "could cross from a",
                "gets an ×.",
            ] {
                assert!(tip.en.contains(words), "{words}: {}", tip.en);
                assert!(drawn.en.contains(words), "{words}: {}", drawn.en);
            }
            for words in ["マスから", "横切れる", "場所", "×です。"] {
                assert!(tip.ja.contains(words), "{words}: {}", tip.ja);
                assert!(drawn.ja.contains(words), "{words}: {}", drawn.ja);
            }
        }
        // It is the name of no technique: the ladder keeps "colour-count"
        // under its own.
        for entry in &LADDER {
            assert_ne!(Text::from(entry.name), name, "{}", entry.id);
        }
        assert_ne!(name, door_name());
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
        let why = |ledge: bool, point: bool| OneWayOnly { ledge, point };
        let (both, ledge, point) = (why(true, true), why(true, false), why(false, true));
        let mut sentences = vec![
            what_if(Mark::Line, 0),
            what_if(Mark::Cross, 2),
            two_exits([Frame, Wall]),
            two_exits([BlackCell, Cross]),
            post_zero(),
            post_reached(),
            post_needs_all(2, 2, true, true),
            line_reached(),
            line_needs_all(3, 3, true, true),
            outline_reached(),
            outline_needs_all(),
            interior_reached(3),
            interior_needs_all(3),
            flow_bank(Ends::Differ),
            flow_bank(Ends::Same),
            inside_outside_bank(Ends::Differ, true, true),
            inside_outside_bank(Ends::Inside, false, false),
            inside_outside_bank(Ends::Outside, false, false),
            barred_ledge(Barred::InsideOnLeft),
            barred_ledge(Barred::OutsideOnRight),
            barred_ledge(Barred::Either),
            door(Door::In, false, 1, both),
            door(Door::Out, true, 1, point),
            door(Door::OutTaken, true, 1, ledge),
            door(Door::InTaken, true, 2, point),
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
            line_side(4, [4, 4], [2, 2], tally([1, 0], [1, 2]), line, line),
            line_side(2, [5, 4], [2, 0], tally([0, 0], [3, 2]), None, cross),
            colour_count(4, 4, Leaving::Band(4, 2), tally([2, 0], [1, 3]), line, line),
        ];
        // No sentence of a case speaks of a clue, which is a number in the
        // rules, or of a lake, which is a tinted region there, or calls
        // anything a hint: ヒント is the button that shows the sentence. And
        // none calls the mark a cross: it is × in both languages.
        for text in &sentences {
            proof::keeps_to_the_words_of_the_rules(text, "a case");
        }
        let crossed: Vec<&Text> = sentences
            .iter()
            .filter(|text| text.en.contains('×'))
            .collect();
        assert!(crossed.len() > 12, "{}", crossed.len());
        assert!(crossed.iter().all(|text| text.ja.contains('×')));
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
            assert!(!en.contains("a cross"), "{}", text.en);
        }
    }
}
