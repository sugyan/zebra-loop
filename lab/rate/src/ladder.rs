//! The ladder: every technique with its place, its tier and its display
//! strings, and the caps and presets built on it.
//!
//! [`LADDER`] is the single table behind all of it. The order of its entries
//! is the ladder order; positions, tier boundaries and the presets are read
//! from it, so recalibrating the ladder means editing the table (and the
//! preset constants below it) and nothing else.

use std::fmt;

use serde::{Serialize, Serializer};

/// A display string in the two languages of the sample page.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
pub struct Text {
    pub en: &'static str,
    pub ja: &'static str,
}

/// The five groups of the ladder.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Tier {
    /// Counting the sides of one cell or one clue.
    Basic,
    /// The direction of travel; only in puzzles with one-way sides or arrows.
    Flow,
    /// Reasoning on one cell or a small block and its grid points.
    Local,
    /// Reasoning on a whole region of cells.
    Regions,
    /// Proof by contradiction.
    WhatIf,
}

impl Tier {
    /// Every tier, in the order of the default ladder.
    pub const ALL: [Tier; 5] = [
        Tier::Basic,
        Tier::Flow,
        Tier::Local,
        Tier::Regions,
        Tier::WhatIf,
    ];

    /// The kebab-case id, as serialized.
    pub fn id(self) -> &'static str {
        match self {
            Tier::Basic => "basic",
            Tier::Flow => "flow",
            Tier::Local => "local",
            Tier::Regions => "regions",
            Tier::WhatIf => "what-if",
        }
    }

    /// The name shown to players.
    pub fn name(self) -> Text {
        match self {
            Tier::Basic => Text {
                en: "Basic",
                ja: "基本",
            },
            Tier::Flow => Text {
                en: "Flow",
                ja: "流れ",
            },
            Tier::Local => Text {
                en: "Local",
                ja: "まわりを見る",
            },
            Tier::Regions => Text {
                en: "Regions",
                ja: "範囲で考える",
            },
            Tier::WhatIf => Text {
                en: "What-if",
                ja: "仮定",
            },
        }
    }
}

/// A named solving technique. What each one derives is described in the
/// crate documentation; [`LADDER`] gives its place and its display strings.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Technique {
    FullCell,
    TwoExits,
    EarlyLoop,
    Count,
    Flow,
    Junction,
    InsideOutside,
    CornerAudit,
    CellPatterns,
    BlockPatterns,
    TwoWaysIn,
    ColourCount,
    WidePatterns,
    #[serde(rename = "what-if-1")]
    WhatIf1,
    #[serde(rename = "what-if-2")]
    WhatIf2,
    #[serde(rename = "what-if-4")]
    WhatIf4,
    WhatIfDeep,
}

impl Technique {
    /// The number of techniques.
    pub const COUNT: usize = 17;

    /// A fixed index in `0..COUNT` that names the technique whatever the
    /// order of the ladder is. Use [`Technique::position`] for the place on
    /// the ladder.
    pub const fn index(self) -> usize {
        self as usize
    }

    /// The place on the ladder, counted from 1.
    pub const fn position(self) -> usize {
        let mut i = 0;
        while i < LADDER.len() {
            if LADDER[i].technique as usize == self as usize {
                return i + 1;
            }
            i += 1;
        }
        panic!("every technique has an entry in LADDER")
    }

    /// The technique at a ladder position counted from 1.
    pub fn at(position: usize) -> Option<Technique> {
        let entry = LADDER.get(position.checked_sub(1)?)?;
        Some(entry.technique)
    }

    /// The technique's row of [`LADDER`].
    pub fn entry(self) -> &'static Entry {
        &LADDER[self.position() - 1]
    }

    /// The kebab-case id, as serialized: `"full-cell"`, ..., `"what-if-deep"`.
    pub fn id(self) -> &'static str {
        self.entry().id
    }

    /// The technique with the given id.
    pub fn from_id(id: &str) -> Option<Technique> {
        LADDER
            .iter()
            .find(|entry| entry.id == id)
            .map(|entry| entry.technique)
    }

    pub fn tier(self) -> Tier {
        self.entry().tier
    }

    /// The short name shown to players.
    pub fn name(self) -> Text {
        self.entry().name
    }

    /// The one-sentence explanation shown to players.
    pub fn explanation(self) -> Text {
        self.entry().explanation
    }

    /// For the what-if techniques: the largest depth (number of propagation
    /// rounds until the contradiction) the technique looks at; `u32::MAX` for
    /// [`Technique::WhatIfDeep`]. `None` for every other technique.
    pub const fn what_if_depth(self) -> Option<u32> {
        match self {
            Technique::WhatIf1 => Some(1),
            Technique::WhatIf2 => Some(2),
            Technique::WhatIf4 => Some(4),
            Technique::WhatIfDeep => Some(u32::MAX),
            _ => None,
        }
    }
}

impl fmt::Display for Technique {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.id())
    }
}

/// One row of the ladder.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Entry {
    pub technique: Technique,
    pub tier: Tier,
    /// The kebab-case id.
    pub id: &'static str,
    /// A short name.
    pub name: Text,
    /// One sentence for players who have never seen the technique.
    pub explanation: Text,
}

/// The ladder, cheapest technique first. The position of a technique is its
/// index in this table plus one.
///
/// Three things have to hold for any order: [`Technique::FullCell`] comes
/// before [`Technique::EarlyLoop`] and [`Technique::Junction`] (both rely on it
/// for a cell that has become full), the what-if techniques come in the order
/// of their depths, and they are the last entries (a trace turns to the
/// what-ifs of a cap when all its other techniques have nothing left, and
/// tries no other technique after them). A unit test checks all three.
pub const LADDER: [Entry; Technique::COUNT] = [
    Entry {
        technique: Technique::FullCell,
        tier: Tier::Basic,
        id: "full-cell",
        name: Text {
            en: "Full cell",
            ja: "線が2本のマス",
        },
        explanation: Text {
            en: "A cell that already has two lines is finished, so each of its other sides gets an ×.",
            ja: "線が2本入ったマスはもう完成なので、残りの辺はすべて×になります。",
        },
    },
    Entry {
        technique: Technique::TwoExits,
        tier: Tier::Basic,
        id: "two-exits",
        name: Text {
            en: "Two open sides",
            ja: "通れる辺が2つだけ",
        },
        explanation: Text {
            en: "A cell from which the loop can only go two ways, because the frame, a wall, a black cell or an × blocks the others, must use both of them, so both are lines.",
            ja: "外枠・壁・黒マス・×のある方向を除くと、進める方向が2つしか残っていないマスは、その2つとも線になります。",
        },
    },
    Entry {
        technique: Technique::EarlyLoop,
        tier: Tier::Basic,
        id: "early-loop",
        name: Text {
            en: "No early loop",
            ja: "早すぎる輪",
        },
        explanation: Text {
            en: "A line here would close a loop before every cell has been visited, so this side gets an ×.",
            ja: "ここに線を引くと、すべてのマスを通る前に輪が閉じてしまうので、この辺は×になります。",
        },
    },
    Entry {
        technique: Technique::Count,
        tier: Tier::Basic,
        id: "count",
        name: Text {
            en: "Exact count",
            ja: "数がちょうど合う",
        },
        explanation: Text {
            en: "When a clue already has all the lines it asks for, its other sides get an ×, and when it needs every side it has left, they all become lines.",
            ja: "手がかりが求める本数の線がそろったら残りの辺は×になり、残りの辺を全部使わないと足りないときは全部が線になります。",
        },
    },
    Entry {
        technique: Technique::Flow,
        tier: Tier::Flow,
        id: "flow",
        name: Text {
            en: "Direction of travel",
            ja: "進む向き",
        },
        explanation: Text {
            en: "The loop runs clockwise, so along a stretch that touches the frame or passes an arrow or a ledge the inside is on its right: a side between an inside point and an outside point is a line, a side between two points on the same side gets an ×, and so does a ledge that could only be crossed the wrong way.",
            ja: "輪は時計回りなので、外枠に接する線や、矢印・段差を通る線は右手が内側になり、内側の交点と外側の交点にはさまれた辺は線、同じ側の交点どうしにはさまれた辺は×、逆向きにしか通れない段差も×になります。",
        },
    },
    Entry {
        technique: Technique::Junction,
        tier: Tier::Local,
        id: "junction",
        name: Text {
            en: "Ways through a cell",
            ja: "マスの通り方",
        },
        explanation: Text {
            en: "A cell needs two lines, and a way through it is ruled out if it enters a cell that already has two lines or if it would close a loop before every cell has been visited: a side that every remaining way uses is a line, and a side that none of them uses gets an ×.",
            ja: "そのマスの通り方のうち、すでに線が2本あるマスへ入るものと、すべてのマスを通る前に輪が閉じてしまうものは選べないので、残ったどの通り方でも使う辺は線、どの通り方でも使わない辺は×になります。",
        },
    },
    Entry {
        technique: Technique::InsideOutside,
        tier: Tier::Local,
        id: "inside-outside",
        name: Text {
            en: "Inside and outside",
            ja: "内側と外側",
        },
        explanation: Text {
            en: "Grid points joined by a side with an × lie on the same side of the loop, and the frame is outside: a side between two points on the same side gets an ×, a side between an inside point and an outside point is a line.",
            ja: "×の辺でつながった交点どうしは輪の同じ側にあり、外枠は外側なので、同じ側の交点にはさまれた辺は×、内側と外側の交点にはさまれた辺は線になります。",
        },
    },
    Entry {
        technique: Technique::CornerAudit,
        tier: Tier::Local,
        id: "corner-audit",
        name: Text {
            en: "Corner check",
            ja: "四隅のチェック",
        },
        explanation: Text {
            en: "Exactly two lines pass through a cell, so when two opposite corners of a cell lie on the same side of the loop, its other two corners lie on different sides.",
            ja: "マスにはちょうど2本の線が通るので、マスの向かい合う2つの交点が輪の同じ側にあれば、残りの2つの交点は内側と外側に分かれます。",
        },
    },
    Entry {
        technique: Technique::CellPatterns,
        tier: Tier::Local,
        id: "cell-patterns",
        name: Text {
            en: "Cell patterns",
            ja: "マスのパターン",
        },
        explanation: Text {
            en: "Look at one cell alone, which needs exactly two lines: of all the ways to draw them that fit the board and what is known to be inside and outside, a side that every way uses is a line, and a side that no way uses gets an ×.",
            ja: "1つのマスだけを見て、盤面と、内側・外側について分かっていることに合う2本の線の通り方をすべて調べると、どの通り方でも使う辺は線、どの通り方でも使わない辺は×になります。",
        },
    },
    Entry {
        technique: Technique::BlockPatterns,
        tier: Tier::Local,
        id: "block-patterns",
        name: Text {
            en: "Block patterns",
            ja: "2×2のパターン",
        },
        explanation: Text {
            en: "Look at the four cells of a 2×2 block together, each of which needs exactly two lines: of all the ways to draw their lines that fit the board, the rules for what lies inside the block and what is known to be inside and outside, a side that every way uses is a line, and a side that no way uses gets an ×.",
            ja: "2×2の4マスをまとめて見て、盤面と、ブロックの中にあるものについてのルール、内側・外側について分かっていることに合う線の引き方をすべて調べると、どの引き方でも使う辺は線、どの引き方でも使わない辺は×になります。",
        },
    },
    Entry {
        technique: Technique::TwoWaysIn,
        tier: Tier::Regions,
        id: "two-ways-in",
        name: Text {
            en: "Two ways in",
            ja: "出入口は2つ",
        },
        explanation: Text {
            en: "When a part of the board is joined to the rest by only two sides, the loop has to go in through one and come out through the other, so both are lines.",
            ja: "盤面のある部分が残りの部分と2本の辺でしかつながっていないとき、輪は片方から入ってもう片方から出るしかないので、その2本は線になります。",
        },
    },
    Entry {
        technique: Technique::ColourCount,
        tier: Tier::Regions,
        id: "colour-count",
        name: Text {
            en: "Colour count",
            ja: "市松の数え上げ",
        },
        explanation: Text {
            en: "Colour the cells like a chessboard: the loop alternates between dark and light cells, so the numbers of dark and light cells in a region fix how many more lines leave it from dark cells than from light cells.",
            ja: "マスを市松模様に塗り分けると輪は濃いマスと薄いマスを交互に通るので、ある範囲の濃いマスと薄いマスの数の差から、濃いマスから外へ出る線が薄いマスから外へ出る線より何本多いかが決まります。",
        },
    },
    Entry {
        technique: Technique::WidePatterns,
        tier: Tier::Regions,
        id: "wide-patterns",
        name: Text {
            en: "Wide patterns",
            ja: "2×3のパターン",
        },
        explanation: Text {
            en: "Look at the six cells of a 2×3 block together, each of which needs exactly two lines: of all the ways to draw their lines that fit the board, the rules for what lies inside the block and what is known to be inside and outside, a side that every way uses is a line, and a side that no way uses gets an ×.",
            ja: "2×3の6マスをまとめて見て、盤面と、ブロックの中にあるものについてのルール、内側・外側について分かっていることに合う線の引き方をすべて調べると、どの引き方でも使う辺は線、どの引き方でも使わない辺は×になります。",
        },
    },
    Entry {
        technique: Technique::WhatIf1,
        tier: Tier::WhatIf,
        id: "what-if-1",
        name: Text {
            en: "What if? (one step)",
            ja: "仮定（1手先）",
        },
        explanation: Text {
            en: "Suppose a side is a line (or has an ×): if that breaks a rule at once or after one round of forced moves, the opposite is true.",
            ja: "ある辺を線（または×）だと仮定して、すぐに、あるいは決まるところを1回進めただけで矛盾するなら、その辺は仮定の逆になります。",
        },
    },
    Entry {
        technique: Technique::WhatIf2,
        tier: Tier::WhatIf,
        id: "what-if-2",
        name: Text {
            en: "What if? (two steps)",
            ja: "仮定（2手先）",
        },
        explanation: Text {
            en: "Suppose a side is a line (or has an ×): if two rounds of forced moves lead to a contradiction, the opposite is true.",
            ja: "ある辺を線（または×）だと仮定して、決まるところを2回進めると矛盾するなら、その辺は仮定の逆になります。",
        },
    },
    Entry {
        technique: Technique::WhatIf4,
        tier: Tier::WhatIf,
        id: "what-if-4",
        name: Text {
            en: "What if? (four steps)",
            ja: "仮定（4手先）",
        },
        explanation: Text {
            en: "Suppose a side is a line (or has an ×): if three or four rounds of forced moves lead to a contradiction, the opposite is true.",
            ja: "ある辺を線（または×）だと仮定して、決まるところを3回か4回進めると矛盾するなら、その辺は仮定の逆になります。",
        },
    },
    Entry {
        technique: Technique::WhatIfDeep,
        tier: Tier::WhatIf,
        id: "what-if-deep",
        name: Text {
            en: "What if? (deep)",
            ja: "仮定（深読み）",
        },
        explanation: Text {
            en: "Suppose a side is a line (or has an ×) and follow the forced moves as far as they go: if they end in a contradiction, the opposite is true.",
            ja: "ある辺を線（または×）だと仮定して、決まるところをどこまでも進めていき、いつか矛盾するなら、その辺は仮定の逆になります。",
        },
    },
];

/// A set of techniques a solver may use.
///
/// The usual cap is a ladder position: [`Cap::through`] allows every technique
/// up to and including one of them, and a [`Technique`] converts into that
/// cap. [`Cap::with`] adds single techniques, which is how the presets skip
/// rungs.
///
/// The guarantees of the crate (the result does not depend on the order in
/// which techniques are applied; a larger cap never solves less) hold for
/// every prefix of the ladder and for the presets. They can fail for a set
/// that contains [`Technique::EarlyLoop`] or [`Technique::Junction`] without
/// [`Technique::FullCell`].
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Cap(u32);

impl Cap {
    /// No technique at all: only the givens are marked.
    pub const NONE: Cap = Cap(0);

    /// The whole ladder.
    pub const FULL: Cap = Cap((1 << Technique::COUNT) - 1);

    /// Every technique up to and including `technique` in ladder order.
    pub const fn through(technique: Technique) -> Cap {
        let last = technique.position();
        let mut bits = 0;
        let mut i = 0;
        while i < last {
            bits |= 1 << LADDER[i].technique.index();
            i += 1;
        }
        Cap(bits)
    }

    /// The one technique alone.
    pub const fn only(technique: Technique) -> Cap {
        Cap(1 << technique.index())
    }

    /// This cap plus one technique.
    pub const fn with(self, technique: Technique) -> Cap {
        Cap(self.0 | 1 << technique.index())
    }

    /// The techniques of either cap.
    pub const fn union(self, other: Cap) -> Cap {
        Cap(self.0 | other.0)
    }

    pub const fn contains(self, technique: Technique) -> bool {
        self.0 & 1 << technique.index() != 0
    }

    /// True if every technique of `other` is in `self`.
    pub const fn includes(self, other: Cap) -> bool {
        self.0 & other.0 == other.0
    }

    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// The techniques of the cap in ladder order.
    pub fn techniques(self) -> impl Iterator<Item = Technique> {
        LADDER
            .iter()
            .map(|entry| entry.technique)
            .filter(move |&technique| self.contains(technique))
    }

    /// The technique of the cap that is highest on the ladder.
    pub fn top(self) -> Option<Technique> {
        self.techniques().last()
    }

    /// The largest what-if depth the cap allows; `None` without a what-if
    /// technique.
    pub fn what_if_depth(self) -> Option<u32> {
        self.techniques().filter_map(Technique::what_if_depth).max()
    }
}

/// A ladder position as a cap: everything up to and including the technique.
impl From<Technique> for Cap {
    fn from(technique: Technique) -> Cap {
        Cap::through(technique)
    }
}

impl fmt::Debug for Cap {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Cap")?;
        f.debug_list()
            .entries(self.techniques().map(Technique::id))
            .finish()
    }
}

/// The ids of the techniques, in ladder order.
impl Serialize for Cap {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_seq(self.techniques())
    }
}

/// A named cap for the puzzle generator.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Preset {
    /// The kebab-case id.
    pub id: &'static str,
    pub name: Text,
    pub cap: Cap,
}

/// Through "count", plus "flow" (which only acts in puzzles with a one-way
/// side or an arrow).
pub const EASY: Preset = Preset {
    id: "easy",
    name: Text {
        en: "Easy",
        ja: "かんたん",
    },
    cap: Cap::through(Technique::Count).with(Technique::Flow),
};

/// Through "block-patterns" and "two-ways-in", plus "what-if-1".
pub const MEDIUM: Preset = Preset {
    id: "medium",
    name: Text {
        en: "Medium",
        ja: "ふつう",
    },
    cap: Cap::through(Technique::BlockPatterns)
        .with(Technique::TwoWaysIn)
        .with(Technique::WhatIf1),
};

/// Everything through "what-if-2".
pub const HARD: Preset = Preset {
    id: "hard",
    name: Text {
        en: "Hard",
        ja: "むずかしい",
    },
    cap: Cap::through(Technique::WhatIf2),
};

/// Everything through "what-if-4".
pub const EXPERT: Preset = Preset {
    id: "expert",
    name: Text {
        en: "Expert",
        ja: "エキスパート",
    },
    cap: Cap::through(Technique::WhatIf4),
};

/// The presets from the most restrictive to the most permissive. Their
/// boundaries are provisional.
pub const PRESETS: [Preset; 4] = [EASY, MEDIUM, HARD, EXPERT];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_technique_has_one_row() {
        let mut seen = [0; Technique::COUNT];
        for (i, entry) in LADDER.iter().enumerate() {
            seen[entry.technique.index()] += 1;
            assert_eq!(entry.technique.position(), i + 1);
            assert_eq!(Technique::at(i + 1), Some(entry.technique));
            assert_eq!(Technique::from_id(entry.id), Some(entry.technique));
        }
        assert_eq!(seen, [1; Technique::COUNT]);
        assert_eq!(Technique::at(0), None);
        assert_eq!(Technique::at(Technique::COUNT + 1), None);
        assert_eq!(Technique::from_id("guess"), None);
    }

    #[test]
    fn the_order_respects_what_the_techniques_rely_on() {
        let full = Technique::FullCell.position();
        assert!(full < Technique::EarlyLoop.position());
        assert!(full < Technique::Junction.position());
        let what_ifs: Vec<(usize, u32)> = LADDER
            .iter()
            .filter_map(|e| Some((e.technique.position(), e.technique.what_if_depth()?)))
            .collect();
        assert_eq!(what_ifs.len(), 4);
        assert!(
            what_ifs.windows(2).all(|pair| pair[0].1 < pair[1].1),
            "what-if techniques must come in the order of their depths"
        );
        // A trace looks for what-ifs once, after every other technique of the
        // cap; a technique behind a what-if would never get its turn.
        let last = Technique::COUNT - what_ifs.len() + 1..=Technique::COUNT;
        assert!(
            what_ifs.iter().map(|&(position, _)| position).eq(last),
            "what-if techniques must be the last entries of the ladder"
        );
    }

    #[test]
    fn default_positions() {
        let ids: Vec<&str> = LADDER.iter().map(|entry| entry.id).collect();
        assert_eq!(
            ids,
            [
                "full-cell",
                "two-exits",
                "early-loop",
                "count",
                "flow",
                "junction",
                "inside-outside",
                "corner-audit",
                "cell-patterns",
                "block-patterns",
                "two-ways-in",
                "colour-count",
                "wide-patterns",
                "what-if-1",
                "what-if-2",
                "what-if-4",
                "what-if-deep",
            ]
        );
        let tiers: Vec<Tier> = LADDER.iter().map(|entry| entry.tier).collect();
        let boundaries: Vec<usize> = Tier::ALL
            .iter()
            .map(|tier| tiers.iter().filter(|t| *t == tier).count())
            .collect();
        assert_eq!(boundaries, [4, 1, 5, 3, 4]);
    }

    #[test]
    fn display_strings_are_complete() {
        for entry in &LADDER {
            for text in [entry.name, entry.explanation] {
                assert!(!text.en.is_empty() && !text.ja.is_empty(), "{}", entry.id);
                assert!(text.en.is_ascii() || text.en.contains('×'), "{}", entry.id);
                assert!(!text.ja.is_ascii(), "{}", entry.id);
            }
            // One sentence each.
            assert_eq!(
                entry.explanation.en.matches(". ").count(),
                0,
                "{}",
                entry.id
            );
            assert!(entry.explanation.en.ends_with('.'), "{}", entry.id);
            assert_eq!(
                entry.explanation.ja.matches('。').count(),
                1,
                "{}",
                entry.id
            );
            assert!(entry.explanation.ja.ends_with('。'), "{}", entry.id);
        }
        for tier in Tier::ALL {
            assert!(!tier.name().en.is_empty() && !tier.name().ja.is_empty());
        }
    }

    #[test]
    fn a_clue_is_never_called_a_hint() {
        // The sample page shows these texts when its Hint button (ヒント) is
        // pressed. The word stands for that button and never for a clue,
        // which is a 手がかり.
        for entry in &LADDER {
            for text in [entry.name, entry.explanation] {
                assert!(!text.ja.contains("ヒント"), "{}: {}", entry.id, text.ja);
                assert!(
                    !text.en.to_lowercase().contains("hint"),
                    "{}: {}",
                    entry.id,
                    text.en
                );
            }
        }
        assert!(Technique::Count.explanation().ja.starts_with("手がかりが"));
    }

    #[test]
    fn the_mark_is_written_and_to_cross_is_what_the_loop_does() {
        // In the rules the loop crosses a side, and the page calls the mark
        // on a side it does not cross ×, in both languages. An explanation
        // that spoke of "a cross" would use the verb of the rules as a noun.
        let mut marks = 0;
        for entry in &LADDER {
            let en = entry.explanation.en;
            let words: Vec<&str> = en
                .split(|c: char| !c.is_ascii_alphabetic())
                .filter(|word| !word.is_empty())
                .collect();
            let noun = words.windows(2).any(|pair| {
                matches!(pair[0], "a" | "the" | "with") && matches!(pair[1], "cross" | "crosses")
            });
            assert!(!noun, "{}: {en}", entry.id);
            if en.contains("an ×") {
                marks += 1;
                assert!(entry.explanation.ja.contains('×'), "{}", entry.id);
            }
        }
        // All but three explanations speak of the mark: "corner-audit",
        // "two-ways-in" and "colour-count" say what they look at only.
        assert_eq!(marks, Technique::COUNT - 3);
        let full = Technique::FullCell.explanation().en;
        assert!(full.ends_with("so each of its other sides gets an ×."));
    }

    #[test]
    fn two_exits_is_named_by_its_open_sides() {
        // A way out (出口) is the side by which the loop leaves a cell, and
        // a cell has one: so the rules of the one-way variant use the word.
        // The two sides that this technique finds open are both used, one
        // of them to come in by.
        let name = Technique::TwoExits.name();
        assert_eq!((name.en, name.ja), ("Two open sides", "通れる辺が2つだけ"));
        for entry in &LADDER {
            assert!(!entry.name.ja.contains("出口"), "{}", entry.id);
            let en = entry.name.en.to_lowercase();
            assert!(!en.contains("exit"), "{}: {}", entry.id, entry.name.en);
        }
        // The id is the one of the published tables.
        assert_eq!(Technique::TwoExits.id(), "two-exits");
    }

    #[test]
    fn caps_are_prefixes_and_sets() {
        assert_eq!(Cap::through(Technique::WhatIfDeep), Cap::FULL);
        assert!(Cap::NONE.is_empty());
        let cap = Cap::through(Technique::Count);
        assert_eq!(cap.techniques().count(), 4);
        assert!(cap.contains(Technique::EarlyLoop) && !cap.contains(Technique::Flow));
        assert_eq!(cap.top(), Some(Technique::Count));
        assert_eq!(Cap::from(Technique::Count), cap);
        assert_eq!(cap.what_if_depth(), None);
        assert_eq!(Cap::only(Technique::Flow).techniques().count(), 1);
        assert!(Cap::FULL.includes(cap) && !cap.includes(Cap::FULL));
        assert_eq!(cap.union(Cap::only(Technique::Flow)), EASY.cap);
        assert_eq!(Cap::FULL.what_if_depth(), Some(u32::MAX));
        assert_eq!(
            format!("{:?}", Cap::through(Technique::TwoExits)),
            r#"Cap["full-cell", "two-exits"]"#
        );
    }

    #[test]
    fn presets_nest() {
        assert_eq!(EASY.cap, Cap::through(Technique::Flow));
        assert!(MEDIUM.cap.includes(EASY.cap));
        assert!(HARD.cap.includes(MEDIUM.cap));
        assert!(EXPERT.cap.includes(HARD.cap));
        assert!(!MEDIUM.cap.contains(Technique::ColourCount));
        assert!(!MEDIUM.cap.contains(Technique::WidePatterns));
        assert_eq!(MEDIUM.cap.what_if_depth(), Some(1));
        assert_eq!(HARD.cap.what_if_depth(), Some(2));
        assert_eq!(EXPERT.cap.what_if_depth(), Some(4));
        assert_eq!(MEDIUM.cap.techniques().count(), 12);
        let ids: Vec<&str> = PRESETS.iter().map(|preset| preset.id).collect();
        assert_eq!(ids, ["easy", "medium", "hard", "expert"]);
    }
}
