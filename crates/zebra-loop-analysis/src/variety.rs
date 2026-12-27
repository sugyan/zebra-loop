//! What the seeds of one size share: one seed at several difficulties, and different seeds
//! at one difficulty.

use std::collections::{BTreeSet, HashSet};
use std::hash::Hash;
use std::io::Write;

use zebra_loop_core::{Difficulty, Puzzle};
use zebra_loop_generator::{GenerateError, Params, generate};

use crate::Result;
use crate::stats::percent;
use crate::symmetry::canonical;

/// How many seeds have the same solution at several difficulties.
#[derive(Debug, PartialEq, Eq)]
struct Shared {
    easy_and_hard: usize,
    two_or_more: usize,
    all: usize,
}

impl Shared {
    /// Counts the seeds. `solutions` has a list for each difficulty, in the order of
    /// [`Difficulty::ALL`], with an item for each seed.
    fn among<T: PartialEq>(solutions: &[Vec<T>; Difficulty::ALL.len()]) -> Shared {
        let seeds = || (0..solutions[0].len()).map(|seed| solutions.each_ref().map(|s| &s[seed]));
        let easy_and_hard =
            |of: &[&T; 5]| of[Difficulty::Easy as usize] == of[Difficulty::Hard as usize];
        let two_or_more = |of: &[&T; 5]| (1..of.len()).any(|i| of[..i].contains(&of[i]));
        let all = |of: &[&T; 5]| of.iter().all(|solution| *solution == of[0]);
        Shared {
            easy_and_hard: seeds().filter(easy_and_hard).count(),
            two_or_more: seeds().filter(two_or_more).count(),
            all: seeds().filter(all).count(),
        }
    }
}

/// How many different puzzles and solutions there are in a list, and how many puzzles with
/// hardly a clue.
#[derive(Debug, PartialEq, Eq)]
struct Kinds {
    different: usize,
    /// The same, with turned and mirrored copies counted as one.
    up_to_symmetry: usize,
    /// Different solutions of the puzzles: loops with their black cells. Turned and mirrored
    /// copies count as different.
    solutions: usize,
    no_clue: usize,
    /// Those without a clue included.
    two_clues_at_most: usize,
}

impl Kinds {
    /// Counts the puzzles and their solutions, `solutions` having one for each puzzle.
    fn among<T: Eq + Hash>(puzzles: &[Puzzle], solutions: &[T]) -> Kinds {
        let clues = |puzzle: &Puzzle| puzzle.counts().count() + puzzle.walls().count();
        let with_at_most = |most| puzzles.iter().filter(|p| clues(p) <= most).count();
        let forms: BTreeSet<String> = puzzles.iter().map(Puzzle::to_compact).collect();
        let canonical: BTreeSet<String> = puzzles.iter().map(canonical).collect();
        Kinds {
            different: forms.len(),
            up_to_symmetry: canonical.len(),
            solutions: solutions.iter().collect::<HashSet<_>>().len(),
            no_clue: with_at_most(0),
            two_clues_at_most: with_at_most(2),
        }
    }
}

/// Counts every puzzle that `generate` returns, also those that miss the difficulty.
pub fn variety(out: &mut dyn Write, sizes: &[usize], seeds: u64) -> Result {
    let mut shared_rows = Vec::new();
    let mut kinds_rows = Vec::new();
    for &n in sizes {
        let mut solutions = [const { Vec::new() }; Difficulty::ALL.len()];
        for (difficulty, solutions) in Difficulty::ALL.into_iter().zip(&mut solutions) {
            let made = (0..seeds)
                .map(|seed| generate(n, seed, Some(difficulty), &Params::default()))
                .collect::<Result<Vec<_>, GenerateError>>()?;
            let (puzzles, of_these): (Vec<_>, Vec<_>) = made
                .into_iter()
                .map(|found| (found.puzzle, found.solution))
                .unzip();
            let kinds = Kinds::among(&puzzles, &of_these);
            *solutions = of_these;
            kinds_rows.push(format!(
                "| {n} | {difficulty} | {} | {} | {} | {} | {} |",
                kinds.different,
                kinds.up_to_symmetry,
                kinds.solutions,
                kinds.no_clue,
                kinds.two_clues_at_most,
            ));
        }
        let shared = Shared::among(&solutions);
        let share = |part| percent(part, solutions[0].len());
        shared_rows.push(format!(
            "| {n} | {} | {} | {} |",
            share(shared.easy_and_hard),
            share(shared.two_or_more),
            share(shared.all),
        ));
    }
    writeln!(out, "Puzzles of the default parameters, {seeds} seeds\n")?;
    writeln!(
        out,
        "One seed at several difficulties: seeds with the same solution there, %\n"
    )?;
    writeln!(
        out,
        "| n | easy and hard | two or more of the five | all five |"
    )?;
    writeln!(out, "|---:|---:|---:|---:|")?;
    for row in shared_rows {
        writeln!(out, "{row}")?;
    }
    writeln!(out, "\nDifferent seeds at one difficulty\n")?;
    writeln!(
        out,
        "| n | Difficulty | different puzzles | up to turning and mirroring \
         | different solutions | no clue | two clues at most |"
    )?;
    writeln!(out, "|---:|---|---:|---:|---:|---:|---:|")?;
    for row in kinds_rows {
        writeln!(out, "{row}")?;
    }
    writeln!(out)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::symmetry::{mirrored, transposed};

    /// Counts seeds whose solutions at the five difficulties are these letters.
    fn shared(seeds: &[&str]) -> [usize; 3] {
        let at = |level: usize| seeds.iter().map(|seed| seed.as_bytes()[level]).collect();
        let shared = Shared::among(&[0, 1, 2, 3, 4].map(at));
        [shared.easy_and_hard, shared.two_or_more, shared.all]
    }

    #[test]
    fn a_seed_counts_where_its_solutions_are_equal() {
        assert_eq!(shared(&["abcde"]), [0, 0, 0]);
        assert_eq!(shared(&["abade"]), [1, 1, 0]);
        assert_eq!(shared(&["aacde"]), [0, 1, 0]);
        assert_eq!(shared(&["abcdb"]), [0, 1, 0]);
        assert_eq!(shared(&["aaaab"]), [1, 1, 0]);
        assert_eq!(shared(&["aaaaa"]), [1, 1, 1]);
        // Two seeds with the same solutions have nothing to do with it.
        assert_eq!(shared(&["abcde", "abcde", "abade", "aaaaa"]), [2, 2, 1]);
    }

    /// A 4×4 board without black cells, with these walls and counts of the vertical lines.
    fn puzzle(walls: &[usize], vertical: [Option<u8>; 3]) -> Puzzle {
        Puzzle::from_ids(4, &[], walls, &vertical, &[None; 3]).unwrap()
    }

    /// The counts that have nothing to do with the solutions.
    fn kinds(puzzles: &[Puzzle]) -> [usize; 4] {
        let kinds = Kinds::among(puzzles, &vec![(); puzzles.len()]);
        [
            kinds.different,
            kinds.up_to_symmetry,
            kinds.no_clue,
            kinds.two_clues_at_most,
        ]
    }

    #[test]
    fn copies_count_once() {
        let one = puzzle(&[0, 1, 5], [None; 3]);
        let other = puzzle(&[0, 1, 6], [None; 3]);
        assert_eq!(kinds(std::slice::from_ref(&one)), [1, 1, 0, 0]);
        assert_eq!(kinds(&[one.clone(), one.clone()]), [1, 1, 0, 0]);
        assert_eq!(kinds(&[one.clone(), mirrored(&one)]), [2, 1, 0, 0]);
        assert_eq!(kinds(&[transposed(&one), one.clone()]), [2, 1, 0, 0]);
        assert_eq!(kinds(&[one.clone(), other, one]), [2, 2, 0, 0]);
    }

    #[test]
    fn a_solution_of_several_puzzles_counts_once() {
        let one = puzzle(&[0, 1, 5], [None; 3]);
        let other = puzzle(&[0, 1, 6], [None; 3]);
        // The puzzles have the solutions of these letters.
        let counts = |puzzles: &[&Puzzle], solutions: &str| {
            let puzzles: Vec<Puzzle> = puzzles.iter().copied().cloned().collect();
            let kinds = Kinds::among(&puzzles, solutions.as_bytes());
            [kinds.different, kinds.solutions]
        };
        assert_eq!(counts(&[&one], "a"), [1, 1]);
        assert_eq!(counts(&[&one, &one], "aa"), [1, 1]);
        assert_eq!(counts(&[&one, &other], "aa"), [2, 1]);
        assert_eq!(counts(&[&one, &other], "ab"), [2, 2]);
        assert_eq!(counts(&[&one, &other, &one], "aba"), [2, 2]);
        assert_eq!(counts(&[&one, &other, &mirrored(&one)], "aab"), [3, 2]);
    }

    #[test]
    fn clues_are_counts_and_walls() {
        let bare = puzzle(&[], [None; 3]);
        assert_eq!(kinds(&[bare.clone(), bare]), [1, 1, 2, 2]);
        for (walls, vertical, few) in [
            (&[0][..], [None; 3], 1),
            (&[], [Some(2), None, None], 1),
            (&[0], [Some(2), None, None], 1),
            (&[0, 1], [None; 3], 1),
            (&[0, 1], [Some(2), None, None], 0),
            (&[0], [Some(2), Some(2), None], 0),
            (&[], [Some(2); 3], 0),
        ] {
            let puzzle = puzzle(walls, vertical);
            assert_eq!(kinds(&[puzzle]), [1, 1, 0, few], "{walls:?} {vertical:?}");
        }
    }
}
