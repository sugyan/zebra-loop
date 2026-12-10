//! The switchable propagation rules.

use std::fmt;
use std::ops::{BitAnd, BitOr, BitOrAssign, Sub};

/// A set of propagation rules. Every rule can be switched on and off on its own;
/// [`crate::propagate()`] applies exactly the rules of the set it is given.
///
/// The three presets [`Rules::BASIC`], [`Rules::FLOW`] and [`Rules::ALL`] are the
/// scales measurements are reported on. Rules outside the presets
/// ([`Rules::EXTRA`]) are never switched on implicitly.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Rules(u16);

impl Rules {
    /// No rule at all.
    pub const NONE: Rules = Rules(0);

    /// A cell with two `Line` sides: its other sides become `Cross`. A cell whose
    /// `Line` and `Unknown` sides number exactly two: its `Unknown` sides become
    /// `Line`. Contradiction: more than two `Line` sides, or fewer than two sides
    /// that are not `Cross`.
    pub const CELL: Rules = Rules(1 << 0);

    /// An `Unknown` side that would join the two ends of one path becomes `Cross`,
    /// unless the path already covers every open cell (the side then closes the
    /// full loop). Contradiction: a loop that misses an open cell has been closed.
    ///
    /// The rule relies on the path bookkeeping and therefore abstains while some
    /// cell has more than two `Line` sides (a state [`Rules::CELL`] rejects).
    pub const LOOP: Rules = Rules(1 << 1);

    /// A counter with `Line == n`: its `Unknown` sides become `Cross`; with
    /// `Line + Unknown == n`: its `Unknown` sides become `Line`. Contradiction:
    /// `Line > n` or `Line + Unknown < n`.
    pub const EXACT: Rules = Rules(1 << 2);

    /// Label bookkeeping: the end points of a `Line` side have different labels.
    pub const LABEL_LINE: Rules = Rules(1 << 3);

    /// Label bookkeeping: the end points of a `Cross` side that belongs to a cell
    /// with two `Line` sides have equal labels (the flow follows the stretch).
    pub const LABEL_FULL: Rules = Rules(1 << 4);

    /// Label bookkeeping: the end points of every `Cross` side have equal labels,
    /// walls and the sides of blocked cells included. A superset of
    /// [`Rules::LABEL_FULL`].
    pub const LABEL_CROSS: Rules = Rules(1 << 5);

    /// Label bookkeeping: for an open cell with corners `a`, `b`, `c`, `d` in
    /// clockwise order, if `a` and `c` are known equal then `b` and `d` differ, and
    /// if `b` and `d` are known equal then `a` and `c` differ. (A cell has exactly
    /// two crossed sides, so its corners are neither all equal nor alternating.)
    pub const LABEL_DIAG: Rules = Rules(1 << 6);

    /// A side whose end points are known equal becomes `Cross`; known different:
    /// `Line`. Contradiction: a decided side whose mark disagrees with the known
    /// relation of its end points.
    pub const BANK: Rules = Rules(1 << 7);

    /// For a direction requirement on side `s` with allowed direction `dir`:
    ///
    /// - label bookkeeping: if `s` is `Line`, the end point on the right of `dir`
    ///   is inside and the other one outside (this anchors a floating class;
    ///   labels that contradict it are a contradiction);
    /// - if `s` is `Unknown` and a crossing would have to go the other way (the
    ///   right-of-`dir` end point is known outside, or the left-of-`dir` end point
    ///   is known inside), `s` becomes `Cross`.
    ///
    /// The side of an arrow must be crossed and is `Line` from the start, so for
    /// an arrow the first half applies: labels that rule its direction out are a
    /// contradiction.
    pub const ONEWAY: Rules = Rules(1 << 8);

    /// Not part of any preset. A cell with fewer than two `Line` sides has to be
    /// completed by one or two of its `Unknown` sides. A completion is *viable*
    /// unless one of its sides leads into a cell that already has two `Line`
    /// sides, or it closes a loop that misses an open cell: for a cell at the end
    /// of a path, the side to the other end of that path; for a cell without
    /// `Line` sides, two sides leading to the two ends of one path. Sides that are
    /// part of every viable completion become `Line`, `Unknown` sides that are part
    /// of none become `Cross`. Contradiction: no viable completion, or a loop that
    /// misses an open cell has been closed.
    ///
    /// The rule derives everything [`Rules::LOOP`] derives. Like that rule it
    /// abstains while some cell has more than two `Line` sides.
    pub const JUNCTION: Rules = Rules(1 << 9);

    /// `CELL | LOOP | EXACT`.
    pub const BASIC: Rules = Rules(Self::CELL.0 | Self::LOOP.0 | Self::EXACT.0);

    /// `BASIC | LABEL_LINE | LABEL_FULL | BANK | ONEWAY`.
    pub const FLOW: Rules = Rules(
        Self::BASIC.0 | Self::LABEL_LINE.0 | Self::LABEL_FULL.0 | Self::BANK.0 | Self::ONEWAY.0,
    );

    /// `FLOW | LABEL_CROSS | LABEL_DIAG`: every rule of the presets, and the rule
    /// set of the exact solver.
    pub const ALL: Rules = Rules(Self::FLOW.0 | Self::LABEL_CROSS.0 | Self::LABEL_DIAG.0);

    /// The sound rules that are not part of [`Rules::ALL`].
    pub const EXTRA: Rules = Rules(Self::JUNCTION.0);

    /// Every single rule with its name: the nine preset rules first, then the
    /// extra ones.
    pub const NAMED: [(Rules, &'static str); 10] = [
        (Self::CELL, "CELL"),
        (Self::LOOP, "LOOP"),
        (Self::EXACT, "EXACT"),
        (Self::LABEL_LINE, "LABEL_LINE"),
        (Self::LABEL_FULL, "LABEL_FULL"),
        (Self::LABEL_CROSS, "LABEL_CROSS"),
        (Self::LABEL_DIAG, "LABEL_DIAG"),
        (Self::BANK, "BANK"),
        (Self::ONEWAY, "ONEWAY"),
        (Self::JUNCTION, "JUNCTION"),
    ];

    /// Rules whose only effect is on point labels plus the labelling half of
    /// `ONEWAY`: a side has to be looked at again when its mark changes.
    pub(crate) const WATCH_LABEL_SIDES: Rules =
        Rules(Self::LABEL_LINE.0 | Self::LABEL_CROSS.0 | Self::ONEWAY.0);
    /// Rules that derive side marks from the tallies and paths of a cell.
    pub(crate) const WATCH_MARK_CELLS: Rules =
        Rules(Self::CELL.0 | Self::LOOP.0 | Self::JUNCTION.0);
    /// Rules that derive side marks from point labels.
    pub(crate) const WATCH_MARK_SIDES: Rules = Rules(Self::BANK.0 | Self::ONEWAY.0);

    /// The raw bit set; bit `i` is the `i`-th entry of [`Rules::NAMED`].
    pub const fn bits(self) -> u16 {
        self.0
    }

    /// The rule set with the given raw bits; unknown bits are dropped.
    pub const fn from_bits(bits: u16) -> Rules {
        Rules(bits & (Self::ALL.0 | Self::EXTRA.0))
    }

    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// True if every rule of `other` is in `self`.
    pub const fn contains(self, other: Rules) -> bool {
        self.0 & other.0 == other.0
    }

    /// True if `self` and `other` share at least one rule.
    pub const fn intersects(self, other: Rules) -> bool {
        self.0 & other.0 != 0
    }

    pub const fn union(self, other: Rules) -> Rules {
        Rules(self.0 | other.0)
    }

    /// The rules of `self` that are not in `other`.
    pub const fn without(self, other: Rules) -> Rules {
        Rules(self.0 & !other.0)
    }

    /// The single rules of the set, in the order of [`Rules::NAMED`].
    pub fn iter(self) -> impl Iterator<Item = Rules> {
        Self::NAMED
            .into_iter()
            .map(|(rule, _)| rule)
            .filter(move |&rule| self.contains(rule))
    }
}

impl BitOr for Rules {
    type Output = Rules;

    fn bitor(self, other: Rules) -> Rules {
        self.union(other)
    }
}

impl BitOrAssign for Rules {
    fn bitor_assign(&mut self, other: Rules) {
        self.0 |= other.0;
    }
}

impl BitAnd for Rules {
    type Output = Rules;

    fn bitand(self, other: Rules) -> Rules {
        Rules(self.0 & other.0)
    }
}

impl Sub for Rules {
    type Output = Rules;

    fn sub(self, other: Rules) -> Rules {
        self.without(other)
    }
}

/// `CELL|LOOP|EXACT`, or `NONE` for the empty set.
impl fmt::Display for Rules {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.is_empty() {
            return f.write_str("NONE");
        }
        let mut first = true;
        for (rule, name) in Self::NAMED {
            if self.contains(rule) {
                if !first {
                    f.write_str("|")?;
                }
                f.write_str(name)?;
                first = false;
            }
        }
        Ok(())
    }
}

impl fmt::Debug for Rules {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Rules({self})")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn presets_nest() {
        assert!(Rules::FLOW.contains(Rules::BASIC));
        assert!(Rules::ALL.contains(Rules::FLOW));
        assert!(!Rules::FLOW.contains(Rules::LABEL_CROSS));
        assert!(!Rules::FLOW.contains(Rules::LABEL_DIAG));
        assert!(!Rules::ALL.intersects(Rules::EXTRA));
        assert_eq!(Rules::ALL.iter().count(), 9);
    }

    #[test]
    fn named_covers_every_bit_once() {
        let mut seen = Rules::NONE;
        for (i, (rule, name)) in Rules::NAMED.into_iter().enumerate() {
            assert_eq!(rule.bits(), 1 << i, "{name}");
            assert!(!seen.intersects(rule));
            seen |= rule;
        }
        assert_eq!(seen, Rules::ALL | Rules::EXTRA);
        assert_eq!(Rules::from_bits(u16::MAX), seen);
    }

    #[test]
    fn set_operations() {
        let rules = Rules::BASIC | Rules::BANK;
        assert!(rules.contains(Rules::CELL | Rules::BANK));
        assert!(!rules.contains(Rules::CELL | Rules::ONEWAY));
        assert_eq!(rules - Rules::BASIC, Rules::BANK);
        assert_eq!(rules & Rules::FLOW, rules);
        assert_eq!((rules & Rules::LABEL_DIAG), Rules::NONE);
        assert!(Rules::NONE.is_empty());
        assert!(Rules::ALL.contains(Rules::NONE));
    }

    #[test]
    fn display_lists_names() {
        assert_eq!(Rules::BASIC.to_string(), "CELL|LOOP|EXACT");
        assert_eq!(Rules::NONE.to_string(), "NONE");
        assert_eq!(format!("{:?}", Rules::JUNCTION), "Rules(JUNCTION)");
    }
}
