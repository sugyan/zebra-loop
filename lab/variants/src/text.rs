//! Names and rule sentences of the variants, in English and Japanese.

use crate::variant::VariantId;

/// What the sample page shows above a board.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuleText {
    pub name_en: &'static str,
    pub name_ja: &'static str,
    pub rules_en: Vec<&'static str>,
    pub rules_ja: Vec<&'static str>,
}

const BASE_EN: [&str; 2] = [
    "Draw one closed loop that passes through every white cell exactly once, moving up, down, left or right.",
    "The loop cannot enter a dark cell or cross a wall (thick line).",
];

const BASE_JA: [&str; 2] = [
    "すべての白マスをちょうど1回ずつ通る、1本の輪を描きます。線は上下左右にだけ進みます。",
    "黒マスには入れず、壁（太線）は越えられません。",
];

/// The rule text of a variant: the base rule first, then the variant's own
/// sentences. The sentence about arrows is only given for puzzles that show
/// one.
pub fn rule_text(variant: VariantId, has_arrows: bool) -> RuleText {
    let (name_en, name_ja, en, ja): (_, _, &[&'static str], &[&'static str]) = match variant {
        VariantId::Walls => ("Walls only (control)", "壁のみ（対照）", &[], &[]),
        VariantId::Posts => (
            "Corner numbers",
            "交点の数字",
            &[
                "A number on a grid corner tells how many of the four lines meeting at that corner the loop crosses.",
                "Corners without a number can be anything.",
            ],
            &[
                "交点の数字は、その交点に集まる4本の境界線のうち、輪が横切る本数です。",
                "数字のない交点は何本でもかまいません。",
            ],
        ),
        VariantId::OneWay => (
            "One-way",
            "一方通行",
            &[
                "The loop is travelled clockwise, as the arrows on the frame show.",
                "A ledge (a bar with teeth) can only be crossed towards its toothed side; it may also stay uncrossed.",
                "An arrow in a cell: the loop leaves that cell in that direction.",
            ],
            &[
                "輪は時計回りの一方通行です（外枠の矢印の向き）。",
                "段差（ギザギザのある線）は、ギザギザの側へ向かう方向にしか越えられません。越えなくてもかまいません。",
                "マスの中の矢印：輪はそのマスからその向きに出ていきます。",
            ],
        ),
        VariantId::Fords => (
            "Line counts",
            "格子線の通過回数",
            &[
                "A number outside the grid tells how many times the loop crosses that grid line.",
                "Grid lines without a number can be anything.",
            ],
            &[
                "盤の外の数字は、その格子線（マスの境目の線）を輪が横切る回数です。",
                "数字のない格子線は何回でもかまいません。",
            ],
        ),
        VariantId::Lakes => (
            "Lakes",
            "ひと筆の領域",
            &[
                "Each tinted region is visited in one go: the loop enters it once, passes through all of its cells and leaves once.",
            ],
            &[
                "色のついた領域は一度で通り抜けます。輪は領域に1回だけ入り、その全マスを通ってから1回だけ出ます。",
            ],
        ),
    };
    // The arrow sentence is the last one of the one-way variant.
    let keep = |list: &[&'static str]| -> Vec<&'static str> {
        let shown = if variant == VariantId::OneWay && !has_arrows {
            list.len() - 1
        } else {
            list.len()
        };
        list[..shown].to_vec()
    };
    RuleText {
        name_en,
        name_ja,
        rules_en: [BASE_EN.to_vec(), keep(en)].concat(),
        rules_ja: [BASE_JA.to_vec(), keep(ja)].concat(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_languages_have_the_same_number_of_sentences() {
        for variant in VariantId::ALL {
            for has_arrows in [false, true] {
                let text = rule_text(variant, has_arrows);
                assert_eq!(text.rules_en.len(), text.rules_ja.len(), "{variant}");
                assert!(text.rules_en.len() >= 2);
            }
        }
    }

    #[test]
    fn the_arrow_sentence_needs_an_arrow() {
        let without = rule_text(VariantId::OneWay, false);
        let with = rule_text(VariantId::OneWay, true);
        assert_eq!(without.rules_en.len() + 1, with.rules_en.len());
        assert!(with.rules_en.last().unwrap().contains("arrow"));
        assert!(!without.rules_ja.iter().any(|s| s.contains("矢印：")));
    }
}
