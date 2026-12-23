//! What becomes of puzzles when techniques are switched off.

use std::cmp::Ordering;
use std::io::Write;

use zebra_loop_core::Difficulty;
use zebra_loop_generator::Params;
use zebra_loop_solver::logic::Technique;
use zebra_loop_solver::logic::analysis_hooks::trace_without;

use crate::Result;
use crate::puzzles::{Rated, rated};

/// How a puzzle fares without some techniques, against the whole ladder.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fate {
    /// Solved, with the same difficulty.
    Same,
    /// Solved, with a lower difficulty. The techniques are sound and monotone, so this
    /// never happens; it is counted to show that.
    Easier(Difficulty),
    /// Solved, but it takes a harder technique.
    Harder(Difficulty),
    /// The rest of the ladder gets stuck.
    Unsolvable,
}

/// Whether the trace of the puzzle has a step of one of the techniques, and what
/// becomes of the puzzle without them.
///
/// Only the steps of the trace count as use. An easy technique that works inside the
/// rounds of a what-if only is not used in this sense, but its absence shows in the
/// fate.
pub fn examine(puzzle: &Rated, disabled: &[Technique]) -> (bool, Fate) {
    let used = disabled.iter().any(|&t| puzzle.trace.steps_of(t) > 0);
    let before = puzzle.found.difficulty;
    let fate = match trace_without(&puzzle.found.puzzle, disabled).difficulty {
        None => Fate::Unsolvable,
        Some(after) => match after.cmp(&before) {
            Ordering::Less => Fate::Easier(after),
            Ordering::Equal => Fate::Same,
            Ordering::Greater => Fate::Harder(after),
        },
    };
    (used, fate)
}

/// How many puzzles use the techniques, and how many have each fate.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tally {
    pub tested: usize,
    pub used: usize,
    pub same: usize,
    pub easier: usize,
    pub harder: usize,
    pub unsolvable: usize,
}

impl Tally {
    pub fn add(&mut self, (used, fate): (bool, Fate)) {
        self.tested += 1;
        self.used += usize::from(used);
        let number = match fate {
            Fate::Same => &mut self.same,
            Fate::Easier(_) => &mut self.easier,
            Fate::Harder(_) => &mut self.harder,
            Fate::Unsolvable => &mut self.unsolvable,
        };
        *number += 1;
    }

    pub fn of(puzzles: &[Rated], disabled: &[Technique]) -> Tally {
        let mut tally = Tally::default();
        for puzzle in puzzles {
            tally.add(examine(puzzle, disabled));
        }
        tally
    }

    /// `used / harder / unsolvable`.
    pub fn cell(&self) -> String {
        format!("{} / {} / {}", self.used, self.harder, self.unsolvable)
    }
}

/// The ids of some techniques.
pub fn names(techniques: &[Technique]) -> String {
    let ids: Vec<&str> = techniques.iter().map(|technique| technique.id()).collect();
    ids.join(", ")
}

pub fn technique_necessity(
    out: &mut dyn Write,
    n: usize,
    difficulty: Difficulty,
    samples: u64,
    params: &Params,
    disabled: &[Technique],
) -> Result {
    let mut tally = Tally::default();
    for puzzle in rated(n, samples, Some(difficulty), params)? {
        let seed = puzzle.seed;
        if !puzzle.found.exact {
            writeln!(out, "seed={seed:>3}  missed the difficulty")?;
            continue;
        }
        let (used, fate) = examine(&puzzle, disabled);
        let fate_text = match fate {
            Fate::Same => format!("same {difficulty}"),
            Fate::Easier(after) => format!("easier {difficulty}->{after}"),
            Fate::Harder(after) => format!("harder {difficulty}->{after}"),
            Fate::Unsolvable => format!("unsolvable (was {difficulty})"),
        };
        let used_text = if used { "yes" } else { "no" };
        writeln!(out, "seed={seed:>3}  used={used_text:<3}  {fate_text}")?;
        tally.add((used, fate));
    }
    writeln!(
        out,
        "\n=== Summary (n={n}, target={difficulty}, terrain={}, samples={samples}, disable=[{}]) ===",
        params.terrain,
        names(disabled)
    )?;
    let missed = samples as usize - tally.tested;
    for (label, number) in [
        ("missed the difficulty", missed),
        ("puzzles tested", tally.tested),
        ("used a disabled one", tally.used),
        ("still solved, same", tally.same),
        ("still solved, easier", tally.easier),
        ("still solved, harder", tally.harder),
        ("became unsolvable", tally.unsolvable),
    ] {
        writeln!(out, "  {:<22} {number}", format!("{label}:"))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use zebra_loop_solver::logic::LADDER;

    use super::*;
    use crate::puzzles::exact;

    fn puzzles(difficulty: Difficulty) -> Vec<Rated> {
        exact(rated(6, 25, Some(difficulty), &Params::default()).unwrap())
    }

    #[test]
    fn with_nothing_switched_off_nothing_changes() {
        for difficulty in Difficulty::ALL {
            let puzzles = puzzles(difficulty);
            let expected = Tally {
                tested: puzzles.len(),
                same: puzzles.len(),
                ..Tally::default()
            };
            assert_eq!(Tally::of(&puzzles, &[]), expected);
        }
    }

    /// A puzzle uses the techniques of its trace. One that it does not use can go,
    /// unless a what-if needs it in its rounds.
    #[test]
    fn used_is_what_the_trace_says() {
        for difficulty in Difficulty::ALL {
            let mut used_by_some = false;
            for puzzle in puzzles(difficulty) {
                for rung in LADDER {
                    let steps = puzzle.trace.steps.iter();
                    let has_step = steps.filter(|step| step.technique == rung.technique);
                    let has_step = has_step.count() > 0;
                    let (used, fate) = examine(&puzzle, &[rung.technique]);
                    assert_eq!(used, has_step);
                    assert!(!matches!(fate, Fate::Easier(_)));
                    if !used && rung.difficulty > Difficulty::Easy {
                        assert_eq!(fate, Fate::Same, "{}\n{}", rung.id, puzzle.found.puzzle);
                    }
                    used_by_some |= used && rung.difficulty == difficulty;
                }
            }
            assert!(used_by_some);
        }
    }

    #[test]
    fn without_its_top_tier_no_puzzle_stays_what_it_was() {
        for difficulty in Difficulty::ALL {
            let puzzles = puzzles(difficulty);
            let tier: Vec<Technique> = LADDER
                .iter()
                .filter(|rung| rung.difficulty == difficulty)
                .map(|rung| rung.technique)
                .collect();
            let tally = Tally::of(&puzzles, &tier);
            assert!(tally.tested > 10);
            assert_eq!(tally.used, tally.tested);
            assert_eq!(tally.harder + tally.unsolvable, tally.tested);
            // Nothing is left above the last one.
            if difficulty == Difficulty::Master {
                assert_eq!(tally.unsolvable, tally.tested);
            }
        }
    }

    #[test]
    fn a_tally_counts_every_fate() {
        let mut tally = Tally::default();
        for fate in [
            (true, Fate::Harder(Difficulty::Master)),
            (true, Fate::Unsolvable),
            (true, Fate::Unsolvable),
            (false, Fate::Same),
            (true, Fate::Easier(Difficulty::Easy)),
        ] {
            tally.add(fate);
        }
        assert_eq!(tally.cell(), "4 / 1 / 2");
        assert_eq!((tally.tested, tally.same, tally.easier), (5, 1, 1));
    }
}
