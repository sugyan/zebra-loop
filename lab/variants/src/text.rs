//! Names, rule sentences and tips of the variants, in English and Japanese.

use serde::{Serialize, Serializer};

use crate::variant::VariantId;

/// What a puzzle must have for a rule sentence to apply to it. A sentence
/// about something that is not on the board sends a newcomer looking for it.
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
/// rule of its own and is shown apart from the rules.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Tip {
    pub en: &'static str,
    pub ja: &'static str,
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

/// The rule text of a variant: the base rule, then the variant's own
/// sentences, and its tips. A sentence with a condition is for the puzzles in
/// which the condition holds; the other sentences are for every puzzle of the
/// variant.
pub fn rule_text(variant: VariantId) -> RuleText {
    let (name_en, name_ja, own, tips): (_, _, &[Rule], &[Tip]) = match variant {
        VariantId::Walls => ("Walls only (base rule)", "壁のみ（基本ルール）", &[], &[]),
        VariantId::Posts => (
            "Corner numbers",
            "交点の数字",
            &[
                Rule {
                    en: "A number on a grid point tells how many of the four cell borders that meet at that point the loop crosses.",
                    ja: "交点の数字は、その交点に集まる4本の辺（マスとマスの境目）のうち、輪が横切る本数です。",
                    when: None,
                },
                Rule {
                    en: "Grid points without a number can have any count.",
                    ja: "数字のない交点は何本でもかまいません。",
                    when: None,
                },
            ],
            &[Tip {
                en: "A 3 means the loop turns round that point; a wall counts as one of the four borders, but it can never be crossed.",
                ja: "3 は、輪がその交点をぐるっと回り込む形です。壁も4本のうちの1本に数えますが、越えることはできません。",
            }],
        ),
        VariantId::OneWay => (
            "One-way",
            "一方通行",
            &[
                Rule {
                    en: "The loop is travelled clockwise (the arrows round the frame show the direction). The inside of the loop is always on the right-hand side of the direction of travel.",
                    ja: "輪は時計回りに進みます（外枠の矢印の向き）。進む向きの右側が、いつも輪の内側です。",
                    when: None,
                },
                Rule {
                    en: "A ledge (a bar with teeth on one face) can only be crossed from its flat face to its toothed face, like stepping down. It may also stay uncrossed.",
                    ja: "段差（片側にギザギザのある線）は、平らな側からギザギザの側へ降りる向きにだけ越えられます。越えなくてもかまいません。",
                    when: None,
                },
                Rule {
                    en: "An arrow is a piece of the loop that is already drawn: the loop runs along it in the direction of the arrow.",
                    ja: "矢印は、はじめから引いてある輪の一部です。輪はそこを矢印の向きに進みます。",
                    when: Some(When::Arrows),
                },
            ],
            &[Tip {
                en: "Two neighbouring parallel lines always run in opposite directions, because the strip between them is either inside the loop or outside it.",
                ja: "となり合って並ぶ2本の線は、必ず逆向きに進みます。2本のあいだは、輪の内側か外側のどちらか一方だからです。",
            }],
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
            &[],
        ),
        VariantId::Lakes => (
            "Lakes",
            "ひと筆の領域",
            &[Rule {
                en: "Each tinted region is passed in one go: the loop enters it once, runs through all of its cells and leaves it once.",
                ja: "色のついた領域は、ひと筆で通り抜けます。輪は領域に1回だけ入り、中のマスをすべて通ってから、1回だけ出ます。",
                when: None,
            }],
            &[],
        ),
    };
    RuleText {
        name_en,
        name_ja,
        rules: [&BASE[..], own].concat(),
        tips: tips.to_vec(),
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

    #[test]
    fn every_text_is_there_in_both_languages() {
        for variant in VariantId::ALL {
            let all = texts(&rule_text(variant));
            for &(en, ja) in &all {
                assert!(!en.is_empty() && !ja.is_empty(), "{variant}");
                // English is plain ASCII and Japanese is not, so the two are
                // not mixed up.
                assert!(en.is_ascii(), "{variant}: {en}");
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
                VariantId::Walls => (0, 0),
                VariantId::Posts => (2, 1),
                VariantId::OneWay => (3, 1),
                VariantId::Fords => (2, 0),
                VariantId::Lakes => (1, 0),
            };
            assert_eq!((text.rules.len() - 3, text.tips.len()), sizes, "{variant}");
        }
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
        let tip = serde_json::to_value(text.tips[0]).unwrap();
        assert_eq!(tip.as_object().unwrap().len(), 2);
        assert_eq!(tip["en"], text.tips[0].en);
    }
}
