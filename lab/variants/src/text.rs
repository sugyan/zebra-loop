//! Names, rule sentences and tips of the variants, in English and Japanese.

use serde::{Serialize, Serializer};

use crate::variant::VariantId;

/// What a puzzle must have for a rule sentence or a tip to apply to it. A
/// sentence about something that is not on the board sends a newcomer looking
/// for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum When {
    /// No cell of the puzzle is blocked.
    Open,
    /// At least one cell of the puzzle is blocked.
    Blocked,
    /// The puzzle has a wall among its clues.
    Walls,
    /// The puzzle has an arrow among its clues.
    Arrows,
}

impl When {
    pub const ALL: [When; 4] = [When::Open, When::Blocked, When::Walls, When::Arrows];

    /// The word for the condition in sample files.
    pub fn id(self) -> &'static str {
        match self {
            When::Open => "open",
            When::Blocked => "blocked",
            When::Walls => "walls",
            When::Arrows => "arrows",
        }
    }
}

/// A condition is written as its [`When::id`].
impl Serialize for When {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.id())
    }
}

/// One rule sentence. It is written without `when` if it has no condition.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Rule {
    pub en: &'static str,
    pub ja: &'static str,
    /// `None` for a sentence that applies to every puzzle of the variant.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub when: Option<When>,
}

/// A consequence of the rules that is worth telling a newcomer. It is not a
/// rule of its own and is shown apart from the rules. It is written without
/// `when` if it has no condition.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Tip {
    pub en: &'static str,
    pub ja: &'static str,
    /// `None` for a tip that applies to every puzzle of the variant.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub when: Option<When>,
}

/// What the sample page shows above a board.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuleText {
    pub name_en: &'static str,
    pub name_ja: &'static str,
    /// The sentences in the order they are shown.
    pub rules: Vec<Rule>,
    pub tips: Vec<Tip>,
}

/// The base rule. Its first sentence comes in two forms, one for boards
/// without blocked cells and one for boards with them, so that black cells
/// are only mentioned where there are some.
const BASE: [Rule; 3] = [
    Rule {
        en: "Draw one closed loop that passes through every cell exactly once. The line runs from the centre of a cell to the centre of a neighbouring cell: up, down, left or right.",
        ja: "すべてのマスをちょうど1回ずつ通る、1本の輪を描きます。線はマスの中心から、上下左右のとなりのマスの中心へ進みます。",
        when: Some(When::Open),
    },
    Rule {
        en: "Draw one closed loop that passes through every cell except the black ones exactly once. The line runs from the centre of a cell to the centre of a neighbouring cell (up, down, left or right) and never enters a black cell.",
        ja: "黒マス以外のすべてのマスをちょうど1回ずつ通る、1本の輪を描きます。線はマスの中心から、上下左右のとなりのマスの中心へ進みます。黒マスには入れません。",
        when: Some(When::Blocked),
    },
    Rule {
        en: "The loop cannot cross a wall (thick line).",
        ja: "壁（太線）は越えられません。",
        when: Some(When::Walls),
    },
];

/// The tip of the base rule, first among the tips of every variant: the
/// side that would join the two ends of a chain of lines closes a loop, and
/// a loop that leaves cells out breaks the rule. The hints call it "No early
/// loop".
const NO_EARLY_LOOP: Tip = Tip {
    en: "Never close a loop early: when the two ends of one chain of lines are neighbours, the side between them gets an ×, unless that line completes the whole loop.",
    ja: "輪を早く閉じすぎてはいけません。ひとつながりの線の両端がとなり合っているとき、そのあいだの辺は×です（その1本で輪全体が完成する場合を除きます）。",
    when: None,
};

/// The tip about counting on a checkerboard, for the variants whose harder
/// puzzles need it. Like the first sentence of the base rule it comes in two
/// forms: black cells have no colour, and only a board that has some says so.
/// A variant may end both forms with an example of its own, in English and
/// in Japanese.
macro_rules! checkerboard {
    ($en:literal, $ja:literal) => {
        [
            Tip {
                en: concat!(
                    "For harder puzzles: colour the cells like a checkerboard. The loop alternates between dark and light cells, so if a part of the board has k more dark cells than light ones, the lines that leave it from dark cells outnumber those that leave it from light cells by 2k.",
                    $en
                ),
                ja: concat!(
                    "むずかしい問題のコツ：マスを市松模様（濃い・薄い）に塗り分けると、輪は濃いマスと薄いマスを交互に通ります。盤面のある範囲に濃いマスが薄いマスより k 個多ければ、その範囲から外へ出る線は、濃いマスからのほうが薄いマスからより 2k 本多くなります。",
                    $ja
                ),
                when: Some(When::Open),
            },
            Tip {
                en: concat!(
                    "For harder puzzles: colour the cells other than the black ones like a checkerboard. The loop alternates between dark and light cells, so if a part of the board has k more dark cells than light ones, the lines that leave it from dark cells outnumber those that leave it from light cells by 2k.",
                    $en
                ),
                ja: concat!(
                    "むずかしい問題のコツ：黒マス以外のマスを市松模様（濃い・薄い）に塗り分けると、輪は濃いマスと薄いマスを交互に通ります。盤面のある範囲に濃いマスが薄いマスより k 個多ければ、その範囲から外へ出る線は、濃いマスからのほうが薄いマスからより 2k 本多くなります。",
                    $ja
                ),
                when: Some(When::Blocked),
            },
        ]
    };
}

/// The checkerboard tip as it stands.
const CHECKERBOARD: [Tip; 2] = checkerboard!("", "");

/// The checkerboard tips of line counts: first the count on one side of a
/// grid line, in a form for each kind of board, then the count on any part
/// of the board, which needs no second form.
const CHECKERBOARD_FORDS: [Tip; 3] = [
    Tip {
        en: "For fairly hard puzzles: colour the cells like a checkerboard. The loop alternates between dark and light cells. Now take all the cells on one side of a grid line. On a board without black cells they are as many dark as light, so the loop crosses that grid line as often from the dark cells of that side as from its light cells. A grid line with the number 4, for example, is crossed twice from dark cells and twice from light cells. Once the crossings from one colour are all drawn, every other place where the loop could cross from a cell of that colour gets an ×.",
        ja: "ややむずかしい問題のコツ：マスを市松模様（濃い・薄い）に塗り分けると、輪は濃いマスと薄いマスを交互に通ります。そこで、格子線の片側にあるマス全部を見ます。黒マスのない盤面では濃いマスと薄いマスが同数なので、輪がその格子線を横切る回数は、その側の濃いマスからと薄いマスからで同じになります。たとえば数字4の格子線は、濃いマスから2回、薄いマスから2回横切ります。片方の色からの回数がそろったら、その色のマスから横切れる残りの場所はすべて×です。",
        when: Some(When::Open),
    },
    Tip {
        en: "For fairly hard puzzles: colour the cells other than the black ones like a checkerboard. The loop alternates between dark and light cells. Now count all the cells on one side of a grid line. If they are as many dark as light, the loop crosses that grid line as often from the dark cells of that side as from its light cells. If one colour has one cell more, two more crossings come from the cells of that colour. Once the crossings from one colour are all drawn, every other place where the loop could cross from a cell of that colour gets an ×.",
        ja: "ややむずかしい問題のコツ：黒マス以外のマスを市松模様（濃い・薄い）に塗り分けると、輪は濃いマスと薄いマスを交互に通ります。そこで、格子線の片側にあるマス全部を数えます。濃いマスと薄いマスが同数なら、輪がその格子線を横切る回数は、その側の濃いマスからと薄いマスからで同じになります。どちらかの色が1個多ければ、その色のマスから横切る回数が2回多くなります。片方の色からの回数がそろったら、その色のマスから横切れる残りの場所はすべて×です。",
        when: Some(When::Blocked),
    },
    Tip {
        en: "For hard puzzles: the same count works for any part of the board, not only for one side of a grid line. If a part has k more dark cells than light ones, the lines that leave it from dark cells outnumber those that leave it from light cells by 2k. Parts worth trying: a row or column between two numbered grid lines, which as many lines leave as the two numbers say together, and a small block most of whose outline is already decided.",
        ja: "むずかしい問題のコツ：同じ数え方は、格子線の片側だけでなく、盤面のどんな範囲にも使えます。範囲の中に濃いマスが薄いマスより k 個多ければ、その範囲から外へ出る線は、濃いマスからのほうが薄いマスからより 2k 本多くなります。試しやすい範囲は、数字のある2本の格子線にはさまれた行や列（外へ出る線の数は、2つの数字の合計です）と、輪郭のほとんどがすでに決まっている小さなブロックです。",
        when: None,
    },
];

/// The checkerboard tip of lakes, with the cells by which the loop enters
/// and leaves a tinted region as its example.
const CHECKERBOARD_LAKES: [Tip; 2] = checkerboard!(
    " For example, a tinted region with as many dark cells as light ones is entered at a cell of one colour and left at a cell of the other; a region with one more cell of one colour is entered and left at cells of that colour.",
    "たとえば、濃いマスと薄いマスが同数の領域では、入口と出口の一方が濃いマス、もう一方が薄いマスになります。どちらかが1個多い領域では、入口も出口も多いほうの色のマスになります。"
);

/// The rule text of a variant: the base rule, then the variant's own
/// sentences, and its tips: the one of the base rule first, the one about
/// the checkerboard last. A sentence or a tip with a condition is for the
/// puzzles in which the condition holds; the others are for every puzzle of
/// the variant.
pub fn rule_text(variant: VariantId) -> RuleText {
    let (name_en, name_ja, own, tips, checkerboard): (_, _, &[Rule], &[Tip], &[Tip]) = match variant
    {
        VariantId::Walls => (
            "Walls only (base rule)",
            "壁のみ（基本ルール）",
            &[],
            &[],
            &CHECKERBOARD,
        ),
        VariantId::Posts => (
            "Corner numbers",
            "交点の数字",
            &[
                Rule {
                    en: "A number stands on a grid point where four sides of cells meet. It tells how many of those four the loop crosses.",
                    ja: "交点の数字は、その交点に集まる4本の辺（マスとマスの境目）のうち、輪が横切る本数です。",
                    when: None,
                },
                Rule {
                    en: "Grid points without a number can have any count.",
                    ja: "数字のない交点は何本でもかまいません。",
                    when: None,
                },
            ],
            &[
                Tip {
                    en: "A 3 means the loop turns round that point. A 0 means the loop crosses none of the four sides.",
                    ja: "3 は、輪がその交点をぐるっと回り込む形です。0 は、4本とも横切りません。",
                    when: None,
                },
                Tip {
                    en: "The loop cannot cross a side that carries a wall, so a wall never adds to a number: at a 3 beside a wall the loop crosses the other three sides.",
                    ja: "壁のある辺は横切れないので、本数には入りません。壁に接した 3 は、残りの3本すべてを横切ります。",
                    when: Some(When::Walls),
                },
                Tip {
                    en: "For harder puzzles: think of every grid point as lying inside or outside the loop. The frame is outside, and the two ends of a side lie on different sides exactly when the loop crosses it. So a number counts the neighbouring grid points that lie on the other side.",
                    ja: "むずかしい問題のコツ：交点を「輪の内側」と「輪の外側」に分けて考えます。外枠は外側です。輪が横切る辺の両端は内側と外側に分かれ、横切らない辺の両端は同じ側になります。つまり数字は、上下左右のとなりの交点のうち、自分と反対側にあるものの数です。",
                    when: None,
                },
            ],
            &[],
        ),
        VariantId::OneWay => (
            "One-way",
            "一方通行",
            &[
                Rule {
                    en: "The loop is travelled clockwise (the arrows round the frame show the direction). A line that runs along the frame goes the way of the arrow beside it. The inside of the loop is always on the right-hand side of the direction of travel.",
                    ja: "輪は時計回りに進みます（外枠の矢印の向き）。外枠に沿って進む線は、そばの矢印と同じ向きになります。進む向きの右側が、いつも輪の内側です。",
                    when: None,
                },
                Rule {
                    en: "A ledge (a bar with teeth on one face) can only be crossed in the direction its teeth point, like stepping down. It may also stay uncrossed.",
                    ja: "段差（片側にギザギザのある線）は、ギザギザのとがっている向きにだけ越えられます（段を降りる向きです）。越えなくてもかまいません。",
                    when: None,
                },
                Rule {
                    en: "An arrow is a piece of the loop that is already drawn: the loop runs along it in the direction of the arrow.",
                    ja: "矢印は、はじめから引いてある輪の一部です。輪はそこを矢印の向きに進みます。",
                    when: Some(When::Arrows),
                },
            ],
            &[
                Tip {
                    en: "Every cell the loop passes through has one way in and one way out, so a ledge works like a one-way door: a cell that already has its way out cannot use a ledge that only leads out of it, and a cell that already has its way in cannot use one that only leads into it.",
                    ja: "輪が通るどのマスにも、入口が1つと出口が1つあります。段差は一方通行のドアのようなものです。出口がもう決まっているマスでは、出る向きにしか越えられない段差は使えません。入口が決まっているマスでは、入る向きにしか越えられない段差は使えません。",
                    when: None,
                },
                Tip {
                    en: "Two neighbouring parallel lines always run in opposite directions, because the strip between them is either inside the loop or outside it.",
                    ja: "となり合って並ぶ2本の線は、必ず逆向きに進みます。2本のあいだは、輪の内側か外側のどちらか一方だからです。",
                    when: None,
                },
                Tip {
                    en: "For harder puzzles: think of every grid point as lying inside or outside the loop. The frame is outside. The two ends of a side lie on the same side when the loop does not cross it (a wall, an ×) and on different sides when it does. Going over a ledge, the end of the ledge on the right of the way across is inside and the end on its left is outside. So a ledge whose right-hand end is known to be outside, or whose left-hand end is known to be inside, stays uncrossed.",
                    ja: "むずかしい問題のコツ：交点を「輪の内側」と「輪の外側」に分けて考えます。外枠は外側です。輪が横切らない辺（壁や×の辺）の両端は同じ側に、横切る辺の両端は内側と外側に分かれます。段差を越えるときは、越える向きの右手側の端が内側、左手側の端が外側になります。ですから、右手側の端が外側、または左手側の端が内側と分かっている段差は越えられません。",
                    when: None,
                },
            ],
            &[],
        ),
        VariantId::Fords => (
            "Line counts",
            "格子線の通過回数",
            &[
                Rule {
                    en: "A number outside the grid tells how many times the loop crosses that grid line, counted along the whole line from one edge of the board to the other.",
                    ja: "盤の外の数字は、その格子線（盤の端から端まで続くマスの境目の線）を輪が横切る回数です。",
                    when: None,
                },
                Rule {
                    en: "Grid lines without a number can have any count.",
                    ja: "数字のない格子線は何回でもかまいません。",
                    when: None,
                },
            ],
            &[
                Tip {
                    en: "A grid line that has been crossed as often as its number says is crossed nowhere else: every other place on it gets an ×.",
                    ja: "数字と同じ回数だけ横切った格子線は、もうほかの場所では横切れません。残りの場所はすべて×です。",
                    when: None,
                },
                Tip {
                    en: "When the places still open on a grid line are exactly as many as the crossings it still needs, the loop crosses at every one of them. A number as large as the board is wide, for example, means the loop crosses that line at every place.",
                    ja: "まだ横切れる場所の数が、足りない回数とちょうど同じなら、輪はその全部で横切ります。たとえば、盤の幅と同じ数字の格子線は、すべての場所で横切ります。",
                    when: None,
                },
                Tip {
                    en: "A place with a wall on it cannot be crossed, so it does not count as a place.",
                    ja: "壁のある場所は横切れないので、場所の数には入れません。",
                    when: Some(When::Walls),
                },
                Tip {
                    en: "A place beside a black cell cannot be crossed, so it does not count as a place.",
                    ja: "黒マスに接する場所は横切れないので、場所の数には入れません。",
                    when: Some(When::Blocked),
                },
                Tip {
                    en: "The lines that join the cells of a row (or column) are as many as its cells, less half the sum of the numbers of the two grid lines beside it (both need a number; the frame counts as 0). For example, if the grid line next to a row along the frame has the number 2, the row has just one line fewer than cells, so all its cells are joined in one straight run.",
                    ja: "行（または列）の中でマスどうしをつなぐ線の本数は、その行のマスの数から、両側の格子線の数字の合計の半分を引いた数です（両側とも数字が必要です。外枠は0と数えます）。たとえば、外枠沿いの行のとなりの格子線の数字が2なら、線はマスの数より1本少ないだけなので、その行のマスはすべてまっすぐ1本につながります。",
                    when: Some(When::Open),
                },
                Tip {
                    en: "The lines that join the cells of a row (or column) are as many as its cells other than the black ones, less half the sum of the numbers of the two grid lines beside it (both need a number; the frame counts as 0). For example, if the grid line next to a row along the frame has the number 2, the row has just one line fewer than such cells, so all of them are joined in one straight run.",
                    ja: "行（または列）の中でマスどうしをつなぐ線の本数は、その行の黒マス以外のマスの数から、両側の格子線の数字の合計の半分を引いた数です（両側とも数字が必要です。外枠は0と数えます）。たとえば、外枠沿いの行のとなりの格子線の数字が2なら、線は黒マス以外のマスの数より1本少ないだけなので、それらのマスはすべてまっすぐ1本につながります。",
                    when: Some(When::Blocked),
                },
            ],
            &CHECKERBOARD_FORDS,
        ),
        VariantId::Lakes => (
            "Lakes",
            "ひと筆の領域",
            &[Rule {
                en: "Each tinted region (a lake) is passed in one go: the loop enters it once, runs through all of its cells and leaves it once. Cells without a tint have no such condition.",
                ja: "色のついた領域は、ひと筆で通り抜けます。輪は領域に1回だけ入り、中のマスをすべて通ってから、1回だけ出ます。色のついていないマスには、この決まりはありません。",
                when: None,
            }],
            &[
                Tip {
                    en: "The loop crosses the outline of a tinted region exactly twice, once on its way in and once on its way out. A region of k cells therefore has k - 1 lines between its cells.",
                    ja: "輪が領域の輪郭を横切るのは、入るときと出るときのちょうど2回です。ですから k マスの領域では、中のマスどうしをつなぐ線はちょうど k−1 本になります。",
                    when: None,
                },
                Tip {
                    en: "A cell from which only one side leads to another cell of its region is an end of the visit: the loop enters or leaves the region there.",
                    ja: "同じ領域のマスへ進める方向が1つしかないマスは、通り抜けの端になります。輪はそのマスで領域に入るか、領域から出ます。",
                    when: None,
                },
            ],
            &CHECKERBOARD_LAKES,
        ),
    };
    RuleText {
        name_en,
        name_ja,
        rules: [&BASE[..], own].concat(),
        tips: [&[NO_EARLY_LOOP][..], tips, checkerboard].concat(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every text of a variant that a player reads, as (English, Japanese):
    /// the name first, then the rules, then the tips.
    fn texts(text: &RuleText) -> Vec<(&'static str, &'static str)> {
        let rules = text.rules.iter().map(|rule| (rule.en, rule.ja));
        let tips = text.tips.iter().map(|tip| (tip.en, tip.ja));
        [(text.name_en, text.name_ja)]
            .into_iter()
            .chain(rules)
            .chain(tips)
            .collect()
    }

    /// The one tip of the variant whose English has `words`.
    fn tip_saying(variant: VariantId, words: &str) -> Tip {
        let tips = rule_text(variant).tips;
        let found: Vec<&Tip> = tips.iter().filter(|tip| tip.en.contains(words)).collect();
        assert_eq!(found.len(), 1, "{variant}: {words}");
        *found[0]
    }

    #[test]
    fn every_text_is_there_in_both_languages() {
        for variant in VariantId::ALL {
            let all = texts(&rule_text(variant));
            for &(en, ja) in &all {
                assert!(!en.is_empty() && !ja.is_empty(), "{variant}");
                // English is plain ASCII but for the mark ×, and Japanese
                // is not, so the two are not mixed up.
                assert!(
                    en.chars().all(|c| c.is_ascii() || c == '×'),
                    "{variant}: {en}"
                );
                assert!(!ja.is_ascii(), "{variant}: {ja}");
            }
            // Rules and tips are whole sentences.
            for &(en, ja) in &all[1..] {
                assert!(en.ends_with('.'), "{variant}: {en}");
                assert!(ja.ends_with('。'), "{variant}: {ja}");
            }
        }
    }

    #[test]
    fn the_base_rule_comes_first_with_its_conditions() {
        for variant in VariantId::ALL {
            let text = rule_text(variant);
            let conditions: Vec<Option<When>> = text.rules.iter().map(|rule| rule.when).collect();
            assert_eq!(
                conditions[..3],
                [Some(When::Open), Some(When::Blocked), Some(When::Walls)],
                "{variant}"
            );
            // The two forms of the first sentence differ in the black cells.
            let (open, blocked, walls) = (text.rules[0], text.rules[1], text.rules[2]);
            assert!(!open.en.contains("black") && !open.ja.contains("黒マス"));
            assert!(blocked.en.contains("black") && blocked.ja.contains("黒マス"));
            assert!(walls.en.contains("wall") && walls.ja.contains("壁"));
            let sizes = match variant {
                VariantId::Walls => (0, 3),
                VariantId::Posts => (2, 4),
                VariantId::OneWay => (3, 4),
                VariantId::Fords => (2, 10),
                VariantId::Lakes => (1, 5),
            };
            assert_eq!((text.rules.len() - 3, text.tips.len()), sizes, "{variant}");
        }
    }

    #[test]
    fn the_tip_of_the_base_rule_comes_first_in_every_variant() {
        // Never closing a loop early is a consequence of the base rule, so
        // every variant tips it first, for every board, in the words of the
        // hints: the two ends of one chain of lines (ひとつながりの線の両端),
        // as the hint of a junction has them, and the side that gets an ×.
        for variant in VariantId::ALL {
            let tips = rule_text(variant).tips;
            assert_eq!(tips[0], NO_EARLY_LOOP, "{variant}");
            assert_eq!(tips.iter().filter(|&&tip| tip == NO_EARLY_LOOP).count(), 1);
        }
        assert_eq!(NO_EARLY_LOOP.when, None);
        let Tip { en, ja, .. } = NO_EARLY_LOOP;
        assert!(en.starts_with("Never close a loop early: "));
        assert!(en.contains("the two ends of one chain of lines are neighbours"));
        assert!(en.contains("the side between them gets an ×"));
        assert!(en.ends_with(", unless that line completes the whole loop."));
        assert!(ja.starts_with("輪を早く閉じすぎてはいけません。"));
        assert!(ja.contains("ひとつながりの線の両端がとなり合っているとき"));
        assert!(ja.contains("そのあいだの辺は×です"));
        assert!(ja.ends_with("（その1本で輪全体が完成する場合を除きます）。"));
    }

    #[test]
    fn of_a_variants_own_sentences_only_the_one_about_arrows_has_a_condition() {
        for variant in VariantId::ALL {
            let text = rule_text(variant);
            let conditional: Vec<&Rule> = text.rules[3..]
                .iter()
                .filter(|rule| rule.when.is_some())
                .collect();
            if variant == VariantId::OneWay {
                assert_eq!(conditional.len(), 1);
                assert_eq!(conditional[0].when, Some(When::Arrows));
                assert!(
                    conditional[0]
                        .en
                        .starts_with("An arrow is a piece of the loop")
                );
                assert!(conditional[0].ja.starts_with("矢印は"));
                // The arrows round the frame are on every board of the
                // variant: the sentence that points at them has no condition.
                let frame = text.rules[3];
                assert!(frame.en.contains("arrows round the frame") && frame.when.is_none());
            } else {
                assert!(conditional.is_empty(), "{variant}");
            }
        }
    }

    #[test]
    fn a_tip_speaks_of_walls_and_black_cells_only_where_the_board_has_them() {
        let (open, blocked, walls) = (Some(When::Open), Some(When::Blocked), Some(When::Walls));
        for variant in VariantId::ALL {
            let tips = rule_text(variant).tips;
            let conditions: Vec<Option<When>> = tips.iter().map(|tip| tip.when).collect();
            let expected: &[Option<When>] = match variant {
                VariantId::Walls => &[None, open, blocked],
                VariantId::Lakes => &[None, None, None, open, blocked],
                VariantId::Posts => &[None, None, walls, None],
                VariantId::OneWay => &[None, None, None, None],
                VariantId::Fords => &[
                    None, None, None, walls, blocked, open, blocked, open, blocked, None,
                ],
            };
            assert_eq!(conditions, expected, "{variant}");
            for tip in &tips {
                // One tip is about no wall and names one all the same: among
                // the sides that the loop does not cross, in brackets.
                let aside = variant == VariantId::OneWay && tip.en.contains("(a wall, an ×)");
                let of_walls = tip.when == walls || aside;
                assert_eq!(tip.en.contains("wall"), of_walls, "{variant}: {}", tip.en);
                assert_eq!(tip.ja.contains('壁'), of_walls, "{variant}: {}", tip.ja);
                // And one is for boards without black cells and names them
                // to say why the colours on one side of a grid line are
                // equal there: because the board has none.
                let none = variant == VariantId::Fords && tip.en.contains("without black cells");
                let of_black_cells = tip.when == blocked || none;
                assert_eq!(tip.en.contains("black"), of_black_cells, "{variant}");
                assert_eq!(tip.ja.contains("黒マス"), of_black_cells, "{variant}");
            }
        }
        let none = tip_saying(VariantId::Fords, "On a board without black cells");
        assert_eq!(none.when, open);
        assert_eq!(none.en.matches("black").count(), 1);
        assert_eq!(none.ja.matches("黒マス").count(), 1);
        assert!(none.ja.contains("黒マスのない盤面では"));
        let aside = tip_saying(VariantId::OneWay, "(a wall, an ×)");
        assert!(
            aside
                .en
                .contains("when the loop does not cross it (a wall, an ×) and")
        );
        assert!(aside.ja.contains("輪が横切らない辺（壁や×の辺）の両端"));
        assert_eq!(aside.en.matches("wall").count(), 1);
        assert_eq!(aside.ja.matches('壁').count(), 1);
    }

    #[test]
    fn the_harder_tips_of_points_inside_and_outside_begin_alike() {
        // Corner numbers and one-way both end their tips with the grid
        // points inside and outside the loop, which a switch of the page
        // draws; the two tips open with the same words.
        let posts = *rule_text(VariantId::Posts).tips.last().expect("a tip");
        let one_way = *rule_text(VariantId::OneWay).tips.last().expect("a tip");
        let opening = "For harder puzzles: think of every grid point as lying inside or outside the loop. The frame is outside";
        assert!(posts.en.starts_with(opening) && one_way.en.starts_with(opening));
        let opening = "むずかしい問題のコツ：交点を「輪の内側」と「輪の外側」に分けて考えます。外枠は外側です。";
        assert!(posts.ja.starts_with(opening) && one_way.ja.starts_with(opening));
        // A ledge is what the one-way tip adds, and it has no word of a
        // number.
        assert!(one_way.en.contains("ledge") && one_way.ja.contains("段差"));
        assert!(!one_way.en.contains("number") && !one_way.ja.contains("数字"));
        assert!(!posts.en.contains("ledge") && !posts.ja.contains("段差"));
    }

    #[test]
    fn the_tips_of_line_counts_are_the_counts_a_player_makes() {
        // The two counts that the easy puzzles run on, in the words of the
        // hints: a place (場所) is where the loop could cross the line, it
        // is open while it can still be crossed (まだ横切れる), and the mark
        // on one that is not crossed is ×.
        let fords = |words| tip_saying(VariantId::Fords, words);
        let reached = fords("as often as its number says");
        let needs_all = fords("When the places still open on a grid line");
        let wall = fords("A place with a wall on it");
        let black = fords("A place beside a black cell");
        assert!(reached.en.contains("as often as its number says"));
        assert!(reached.en.ends_with("every other place on it gets an ×."));
        assert!(
            reached.ja.contains("数字と同じ回数")
                && reached.ja.ends_with("残りの場所はすべて×です。")
        );
        assert!(needs_all.en.starts_with("When the places still open on a grid line are exactly as many as the crossings it still needs"));
        assert!(
            needs_all
                .ja
                .starts_with("まだ横切れる場所の数が、足りない回数とちょうど同じなら")
        );
        assert!(needs_all.en.contains("for example") && needs_all.ja.contains("たとえば"));
        assert_eq!(wall.when, Some(When::Walls));
        // A place beside a black cell is no place either, and on a board
        // without walls nothing else would say so.
        assert_eq!(black.when, Some(When::Blocked));
        assert!(
            black
                .en
                .starts_with("A place beside a black cell cannot be crossed")
        );
        assert!(black.ja.starts_with("黒マスに接する場所は横切れない"));
        assert_eq!(
            black.en.replace("beside a black cell", "with a wall on it"),
            wall.en
        );
        for tip in [reached, needs_all, wall, black] {
            assert!(
                tip.en.contains("place") && tip.ja.contains("場所"),
                "{}",
                tip.en
            );
        }
        // A crossing is counted in 回, never in 本, which counts the sides
        // at a number on a grid point; so do the tips of one grid line.
        let [line_open, line_blocked, _] = CHECKERBOARD_FORDS;
        for tip in [reached, needs_all, wall, black, line_open, line_blocked] {
            assert!(!tip.ja.contains('本'), "{}", tip.ja);
        }
    }

    #[test]
    fn the_tips_of_line_counts_come_in_their_order() {
        // The tip of the base rule, the places of a grid line, the count
        // along a row and then the colours, first on one side of a grid
        // line and then on any part of the board.
        let order = [
            "Never close a loop early",
            "as often as its number says",
            "When the places still open",
            "A place with a wall on it",
            "A place beside a black cell",
            "are as many as its cells, less",
            "are as many as its cells other than the black ones, less",
            "colour the cells like a checkerboard",
            "colour the cells other than the black ones like a checkerboard",
            "any part of the board",
        ];
        let tips = rule_text(VariantId::Fords).tips;
        assert_eq!(tips.len(), order.len());
        for (tip, words) in tips.iter().zip(order) {
            assert!(tip.en.contains(words), "{words}: {}", tip.en);
        }
    }

    #[test]
    fn line_counts_tip_the_count_along_a_row_before_one_grid_line() {
        // The count along a row is for every board, after the tips of the
        // places and before the tips of one grid line. It has two forms,
        // because a black cell is no cell of its row.
        let tips = rule_text(VariantId::Fords).tips;
        let row_at = tips
            .iter()
            .position(|tip| tip.en.starts_with("The lines that join the cells of a row"))
            .expect("a tip of a row");
        let (row, blocked) = (tips[row_at], tips[row_at + 1]);
        assert_eq!(
            (row.when, blocked.when),
            (Some(When::Open), Some(When::Blocked))
        );
        // Before it: the tip of the base rule and the four of the places.
        assert_eq!((row_at, tips[0]), (5, NO_EARLY_LOOP));
        assert!(tips[1..row_at].iter().all(|tip| tip.en.contains("place")));
        assert_eq!(&tips[row_at + 2..], &CHECKERBOARD_FORDS);
        assert!(!row.en.contains("black") && !row.ja.contains("黒マス"));
        assert_eq!(
            row.en
                .replace(
                    "its cells, less",
                    "its cells other than the black ones, less"
                )
                .replace(
                    "fewer than cells, so all its cells are",
                    "fewer than such cells, so all of them are"
                ),
            blocked.en
        );
        assert_eq!(
            row.ja
                .replace("その行のマスの数から", "その行の黒マス以外のマスの数から")
                .replace("線はマスの数より", "線は黒マス以外のマスの数より")
                .replace("その行のマスはすべて", "それらのマスはすべて"),
            blocked.ja
        );
        assert!(blocked.en != row.en && blocked.ja != row.ja);
        // The count needs a number on both grid lines beside the row, and
        // the frame stands for a grid line with the number 0.
        assert!(row.en.starts_with(
            "The lines that join the cells of a row (or column) are as many as its cells, less half the sum of the numbers of the two grid lines beside it (both need a number; the frame counts as 0)."
        ));
        assert!(row.ja.starts_with(
            "行（または列）の中でマスどうしをつなぐ線の本数は、その行のマスの数から、両側の格子線の数字の合計の半分を引いた数です（両側とも数字が必要です。外枠は0と数えます）。"
        ));
        // Its example is a row along the frame beside a grid line with the
        // number 2.
        assert!(row.en.contains(
            " For example, if the grid line next to a row along the frame has the number 2,"
        ));
        assert!(
            row.ja
                .contains("たとえば、外枠沿いの行のとなりの格子線の数字が2なら、")
        );
        // It counts the lines between cells, in 本, and no crossings, which
        // are counted in 回; it needs no checkerboard.
        assert!(row.ja.contains("本") && !row.ja.contains('回'));
        assert!(!row.en.contains("cross") && !row.ja.contains("横切"));
        assert!(!row.en.contains("dark") && !row.ja.contains("濃い"));
    }

    #[test]
    fn the_checkerboard_tip_comes_last_in_the_form_for_the_board() {
        // The form for boards with black cells leaves them out of the
        // colouring and says nothing else that the other form does not say.
        let [open, blocked] = CHECKERBOARD;
        assert_eq!(
            (open.when, blocked.when),
            (Some(When::Open), Some(When::Blocked))
        );
        assert!(open.en.contains("checkerboard") && open.ja.contains("市松模様"));
        // A variant may add an example of its own to both forms; the
        // variant without clues has the tip as it stands.
        assert!(rule_text(VariantId::Walls).tips.ends_with(&CHECKERBOARD));
        let forms = [
            (VariantId::Walls, CHECKERBOARD),
            (VariantId::Lakes, CHECKERBOARD_LAKES),
        ];
        for (variant, form) in forms {
            assert!(rule_text(variant).tips.ends_with(&form), "{variant}");
            assert_eq!(
                form[1].en.replace(" other than the black ones", ""),
                form[0].en
            );
            assert_eq!(form[1].ja.replace("黒マス以外の", ""), form[0].ja);
            for (tip, plain) in form.into_iter().zip(CHECKERBOARD) {
                assert_eq!(tip.when, plain.when);
                let en = tip.en.strip_prefix(plain.en).expect("the tip first");
                let ja = tip.ja.strip_prefix(plain.ja).expect("the tip first");
                assert_eq!(en.is_empty(), ja.is_empty(), "{variant}");
                if !en.is_empty() {
                    assert!(en.starts_with(" For example, "), "{variant}: {en}");
                    assert!(ja.starts_with("たとえば、"), "{variant}: {ja}");
                }
            }
        }
        for variant in VariantId::ALL {
            let of_colours = rule_text(variant)
                .tips
                .iter()
                .filter(|tip| tip.en.contains("checkerboard") || tip.ja.contains("市松"))
                .count();
            let shared = variant == VariantId::Fords || forms.iter().any(|&(v, _)| v == variant);
            assert_eq!(of_colours, if shared { 2 } else { 0 }, "{variant}");
        }
    }

    #[test]
    fn line_counts_tip_one_grid_line_and_then_any_part_of_the_board() {
        // Line counts end with the count on one side of a grid line, in a
        // form for each kind of board, and then the count on any part of
        // the board, for every board.
        let tips = rule_text(VariantId::Fords).tips;
        assert!(tips.ends_with(&CHECKERBOARD_FORDS));
        let [open, blocked, area] = CHECKERBOARD_FORDS;
        assert_eq!(
            (open.when, blocked.when, area.when),
            (Some(When::Open), Some(When::Blocked), None)
        );
        // The two forms of the tip of one line colour the cells alike but
        // for the black ones, and then count all the cells on one side of
        // a grid line: on a board without black cells they are as many
        // dark as light, on a board with some they need not be.
        let colouring = |text: &'static str, then: &str| text.split_once(then).expect("a count").0;
        assert_eq!(
            colouring(blocked.en, " Now ").replace(" other than the black ones", ""),
            colouring(open.en, " Now ")
        );
        assert_eq!(
            colouring(blocked.ja, "そこで").replace("黒マス以外の", ""),
            colouring(open.ja, "そこで")
        );
        assert!(
            open.en
                .contains(" Now take all the cells on one side of a grid line. On a board without black cells they are as many dark as light, so the loop crosses")
        );
        assert!(open.ja.contains(
            "そこで、格子線の片側にあるマス全部を見ます。黒マスのない盤面では濃いマスと薄いマスが同数なので、"
        ));
        assert!(blocked.en.contains(
            " Now count all the cells on one side of a grid line. If they are as many dark as light, the loop crosses"
        ));
        assert!(blocked.ja.contains(
            "そこで、格子線の片側にあるマス全部を数えます。濃いマスと薄いマスが同数なら、"
        ));
        // Both say what the equal colours give in the same words, and end
        // with where the count decides something, in the words of the
        // hint that counts the colours on one side of a grid line: the
        // other places where the loop could cross from a cell of a colour
        // (横切れる場所) get an × once the crossings of that colour are
        // drawn.
        let even = "the loop crosses that grid line as often from the dark cells of that side as from its light cells.";
        let even_ja =
            "輪がその格子線を横切る回数は、その側の濃いマスからと薄いマスからで同じになります。";
        let last = " Once the crossings from one colour are all drawn, every other place where the loop could cross from a cell of that colour gets an ×.";
        let last_ja =
            "片方の色からの回数がそろったら、その色のマスから横切れる残りの場所はすべて×です。";
        for tip in [open, blocked] {
            assert!(tip.en.starts_with("For fairly hard puzzles: "));
            assert!(tip.ja.starts_with("ややむずかしい問題のコツ："));
            assert!(
                tip.en.contains(even) && tip.ja.contains(even_ja),
                "{}",
                tip.en
            );
            assert!(
                tip.en.ends_with(last) && tip.ja.ends_with(last_ja),
                "{}",
                tip.en
            );
            assert_eq!(tip.en.matches("place").count(), 1);
            assert_eq!(tip.ja.matches("場所").count(), 1);
        }
        // The tip of any part of the board makes the claim of the tip of
        // the other variants, after the hard puzzles that need it, and
        // names two kinds of parts worth trying.
        assert!(
            area.en
                .starts_with("For hard puzzles: the same count works for any part")
        );
        assert!(area.ja.starts_with("むずかしい問題のコツ：同じ数え方は"));
        let [plain, _] = CHECKERBOARD;
        let en = "k more dark cells than light ones, the lines that leave it from dark cells outnumber those that leave it from light cells by 2k.";
        let ja = "濃いマスが薄いマスより k 個多ければ、その範囲から外へ出る線は、濃いマスからのほうが薄いマスからより 2k 本多くなります。";
        assert!(plain.en.ends_with(en) && plain.ja.ends_with(ja));
        let (claim, parts) = area.en.split_once(" Parts worth trying: ").expect("parts");
        assert!(claim.ends_with(en), "{claim}");
        let (claim_ja, parts_ja) = area.ja.split_once("試しやすい範囲は、").expect("parts");
        assert!(claim_ja.ends_with(ja), "{claim_ja}");
        assert!(parts.starts_with(
            "a row or column between two numbered grid lines, which as many lines leave as the two numbers say together, and a small block"
        ));
        assert!(parts_ja.starts_with(
            "数字のある2本の格子線にはさまれた行や列（外へ出る線の数は、2つの数字の合計です）と、"
        ));
        assert!(parts.ends_with("most of whose outline is already decided."));
        assert!(parts_ja.ends_with("輪郭のほとんどがすでに決まっている小さなブロックです。"));
    }

    #[test]
    fn what_the_loop_crosses_is_a_side_in_every_variant() {
        // The line between two cells is a side (辺) wherever the page speaks
        // of it. The English of the corner numbers used to say "border" for
        // the four of them that meet at a grid point.
        for variant in VariantId::ALL {
            for (en, _) in texts(&rule_text(variant)) {
                assert!(!en.to_lowercase().contains("border"), "{variant}: {en}");
            }
        }
        let text = rule_text(VariantId::Posts);
        assert_eq!(
            text.rules[3].en,
            "A number stands on a grid point where four sides of cells meet. It tells how many of those four the loop crosses."
        );
        assert!(text.rules[3].ja.contains("4本の辺"));
        // The tip of the base rule speaks of the side between the two ends
        // of a chain, and three of corner numbers of the sides at a point.
        let sides = text.tips.iter().filter(|tip| tip.en.contains("side"));
        assert_eq!(sides.count(), 4);
    }

    #[test]
    fn a_clue_is_never_called_a_hint() {
        // The page has a button called ヒント (Hint) that shows the next
        // step. The rules never speak of it, so here the word could only
        // stand for a clue, and the clues have names of their own (数字,
        // 矢印, 段差, 領域).
        for variant in VariantId::ALL {
            for (en, ja) in texts(&rule_text(variant)) {
                assert!(!ja.contains("ヒント"), "{variant}: {ja}");
                assert!(!en.to_lowercase().contains("hint"), "{variant}: {en}");
            }
        }
    }

    #[test]
    fn conditions_and_sentences_are_written_as_sample_files_have_them() {
        let ids: Vec<&str> = When::ALL.iter().map(|when| when.id()).collect();
        assert_eq!(ids, ["open", "blocked", "walls", "arrows"]);
        for when in When::ALL {
            assert_eq!(serde_json::to_value(when).unwrap(), when.id());
        }
        let text = rule_text(VariantId::OneWay);
        assert_eq!(
            serde_json::to_value(text.rules[2]).unwrap(),
            serde_json::json!({
                "en": "The loop cannot cross a wall (thick line).",
                "ja": "壁（太線）は越えられません。",
                "when": "walls",
            })
        );
        // A sentence without a condition has no `when` at all.
        let plain = serde_json::to_value(text.rules[3]).unwrap();
        assert_eq!(plain.as_object().unwrap().len(), 2);
        assert_eq!(plain["ja"], text.rules[3].ja);
        // A tip is written the same way.
        let tip = serde_json::to_value(text.tips[0]).unwrap();
        assert_eq!(tip.as_object().unwrap().len(), 2);
        assert_eq!(tip["en"], text.tips[0].en);
        let beside_a_wall = tip_saying(VariantId::Posts, "a side that carries a wall");
        assert_eq!(
            serde_json::to_value(beside_a_wall).unwrap(),
            serde_json::json!({
                "en": beside_a_wall.en,
                "ja": beside_a_wall.ja,
                "when": "walls",
            })
        );
    }
}
