//! Clue slots and their reduction.
//!
//! A solved board is first dressed with every clue a variant could show. Each
//! clue position is a [`Slot`] with alternatives from strong to weak, and
//! [`reduce`] weakens the slots one by one for as long as a predicate (a *cap*)
//! still accepts the puzzle.

use lab_core::{Clue, Puzzle};

/// One alternative for a clue position.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SlotOption {
    /// Strength class, 0 being the strongest. Every loop that satisfies an
    /// option also satisfies every option of a higher level in the same slot;
    /// options of one level are alternatives that do not imply each other.
    pub level: u8,
    /// `None` stands for "no clue here".
    pub clue: Option<Clue>,
}

/// One clue position with its alternatives, sorted by level. The last option
/// is "no clue" and is alone on the highest level.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Slot {
    pub options: Vec<SlotOption>,
}

impl Slot {
    /// A slot whose clues weaken one another in the given order, followed by
    /// "no clue".
    ///
    /// # Panics
    /// If there are more than 255 clues: every option needs a level of its own.
    pub fn chain(clues: impl IntoIterator<Item = Clue>) -> Slot {
        let level = |index: usize| u8::try_from(index).expect("a slot has at most 255 clues");
        let mut options: Vec<SlotOption> = clues
            .into_iter()
            .enumerate()
            .map(|(i, clue)| SlotOption {
                level: level(i),
                clue: Some(clue),
            })
            .collect();
        options.push(SlotOption {
            level: level(options.len()),
            clue: None,
        });
        Slot { options }
    }

    /// A slot from `(level, clue)` pairs, to which "no clue" is added on a level
    /// of its own.
    ///
    /// # Panics
    /// If the pairs are empty, if their levels are not ascending, or if the
    /// last level is 255, which leaves no level for "no clue".
    pub fn with_levels(clues: impl IntoIterator<Item = (u8, Clue)>) -> Slot {
        let mut options: Vec<SlotOption> = clues
            .into_iter()
            .map(|(level, clue)| SlotOption {
                level,
                clue: Some(clue),
            })
            .collect();
        assert!(!options.is_empty(), "a slot needs at least one clue");
        assert!(
            options.windows(2).all(|w| w[0].level <= w[1].level),
            "slot options must be sorted by level"
        );
        let last = options[options.len() - 1].level;
        options.push(SlotOption {
            level: last
                .checked_add(1)
                .expect("the levels of clues are below 255"),
            clue: None,
        });
        Slot { options }
    }
}

/// A board, its slots, and the option currently chosen in each slot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Draft {
    pub n: usize,
    pub blocked: Vec<bool>,
    pub slots: Vec<Slot>,
    /// Per slot: index into its options.
    pub choice: Vec<usize>,
}

impl Draft {
    /// A draft with every slot at its strongest option.
    pub fn new(n: usize, blocked: Vec<bool>, slots: Vec<Slot>) -> Draft {
        let choice = vec![0; slots.len()];
        Draft {
            n,
            blocked,
            slots,
            choice,
        }
    }

    /// The clue a slot currently shows.
    pub fn clue(&self, slot: usize) -> Option<&Clue> {
        self.slots[slot].options[self.choice[slot]].clue.as_ref()
    }

    /// The level of the option a slot currently shows.
    pub fn level(&self, slot: usize) -> u8 {
        self.slots[slot].options[self.choice[slot]].level
    }

    /// The puzzle made of the currently chosen clues, in slot order.
    pub fn puzzle(&self) -> Puzzle {
        let mut puzzle = Puzzle::new(self.n, self.blocked.clone());
        puzzle.clues = (0..self.slots.len())
            .filter_map(|slot| self.clue(slot).cloned())
            .collect();
        puzzle
    }

    /// Number of slots that currently show a clue.
    pub fn n_clues(&self) -> usize {
        (0..self.slots.len())
            .filter(|&slot| self.clue(slot).is_some())
            .count()
    }
}

/// Weakens the slots of `draft` in the given order for as long as `ok` accepts
/// the puzzle, and returns the number of slots that changed.
///
/// For each slot the options of a higher level than the current one are tried
/// from the end of the list towards the current one, that is from the weakest
/// level upwards and within one level the later option first, and the first
/// accepted one is kept. If `ok` is monotone (a puzzle with stronger clues and
/// the same solution is accepted whenever the weaker one is) one pass leaves a
/// draft in which no single slot can be weakened any further.
///
/// `ok` must accept the draft as it comes in; this is not checked.
pub fn reduce(draft: &mut Draft, order: &[usize], ok: &mut dyn FnMut(&Puzzle) -> bool) -> usize {
    let mut changed = 0;
    for &slot in order {
        let current = draft.choice[slot];
        let level = draft.slots[slot].options[current].level;
        for candidate in (0..draft.slots[slot].options.len()).rev() {
            if draft.slots[slot].options[candidate].level <= level {
                break;
            }
            draft.choice[slot] = candidate;
            if ok(&draft.puzzle()) {
                changed += 1;
                break;
            }
            draft.choice[slot] = current;
        }
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wall(side: usize) -> Clue {
        Clue::Wall { side }
    }

    #[test]
    fn chain_ends_with_no_clue() {
        let slot = Slot::chain([wall(0), wall(1)]);
        let levels: Vec<u8> = slot.options.iter().map(|o| o.level).collect();
        assert_eq!(levels, [0, 1, 2]);
        assert!(slot.options[2].clue.is_none());
    }

    #[test]
    fn no_clue_has_a_level_of_its_own_up_to_the_last_one() {
        let slot = Slot::chain((0..255).map(wall));
        let levels: Vec<u8> = slot.options.iter().map(|o| o.level).collect();
        assert_eq!(levels, (0..=255).collect::<Vec<u8>>());
        assert!(slot.options[255].clue.is_none());
        let slot = Slot::with_levels([(7, wall(0)), (254, wall(1))]);
        let levels: Vec<u8> = slot.options.iter().map(|o| o.level).collect();
        assert_eq!(levels, [7, 254, 255]);
    }

    #[test]
    #[should_panic(expected = "at most 255 clues")]
    fn a_chain_of_256_clues_is_refused() {
        Slot::chain((0..256).map(wall));
    }

    #[test]
    #[should_panic(expected = "below 255")]
    fn a_clue_on_level_255_is_refused() {
        Slot::with_levels([(0, wall(0)), (255, wall(1))]);
    }

    #[test]
    fn with_levels_keeps_alternatives_on_one_level() {
        let slot = Slot::with_levels([(0, wall(0)), (1, wall(1)), (1, wall(2))]);
        let levels: Vec<u8> = slot.options.iter().map(|o| o.level).collect();
        assert_eq!(levels, [0, 1, 1, 2]);
    }

    #[test]
    fn reduce_prefers_the_weakest_accepted_option() {
        let slots = vec![
            Slot::chain([wall(0)]),
            Slot::with_levels([(0, wall(1)), (1, wall(2)), (1, wall(3))]),
            Slot::chain([wall(4)]),
        ];
        let mut draft = Draft::new(3, vec![false; 9], slots);
        // Accept puzzles that still name side 0 and one of the sides 1 to 3
        // other than side 2.
        let mut ok = |p: &Puzzle| {
            let has = |s: usize| p.clues.contains(&wall(s));
            has(0) && (has(1) || has(3))
        };
        let changed = reduce(&mut draft, &[0, 1, 2], &mut ok);
        assert_eq!(changed, 2);
        assert_eq!(draft.choice, [0, 2, 1]);
        assert_eq!(draft.puzzle().clues, [wall(0), wall(3)]);
        assert_eq!(draft.n_clues(), 2);
        // A second pass finds nothing more.
        assert_eq!(reduce(&mut draft, &[0, 1, 2], &mut ok), 0);
    }

    #[test]
    fn reduce_tries_the_later_option_of_a_level_first() {
        let slots = vec![Slot::with_levels([
            (0, wall(1)),
            (1, wall(2)),
            (1, wall(3)),
        ])];
        let mut draft = Draft::new(3, vec![false; 9], slots);
        let mut tried = Vec::new();
        let mut ok = |p: &Puzzle| {
            tried.push(p.clues.clone());
            p.clues.contains(&wall(2)) || p.clues.contains(&wall(3))
        };
        assert_eq!(reduce(&mut draft, &[0], &mut ok), 1);
        assert_eq!(draft.puzzle().clues, [wall(3)]);
        // No clue at all first, then the later of the two walls of level 1;
        // the earlier one is never tried.
        assert_eq!(tried, [vec![], vec![wall(3)]]);
    }

    #[test]
    fn reduce_never_moves_sideways() {
        let slots = vec![Slot::with_levels([
            (0, wall(1)),
            (1, wall(2)),
            (1, wall(3)),
        ])];
        let mut draft = Draft::new(3, vec![false; 9], slots);
        draft.choice[0] = 1;
        let mut ok = |p: &Puzzle| p.clues.contains(&wall(3));
        assert_eq!(reduce(&mut draft, &[0], &mut ok), 0);
        assert_eq!(draft.choice, [1]);
    }
}
