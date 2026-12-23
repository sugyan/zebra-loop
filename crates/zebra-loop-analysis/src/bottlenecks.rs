//! The two ways to count bottlenecks: the top-tier steps of a trace, which is what the
//! generator can filter by, and the rounds of `compute_bottlenecks`.

use std::io::Write;

use zebra_loop_core::Difficulty;
use zebra_loop_solver::logic::bottleneck::{BottleneckProfile, Sweep, compute_bottlenecks};

use crate::Result;
use crate::puzzles::Rated;
use crate::stats::{median, percent, percentile, share};

/// The numbers of one puzzle.
pub struct Counted {
    /// The steps of the trace that take a technique of the puzzle's difficulty.
    pub top_steps: usize,
    /// The rounds of these techniques.
    pub at_once: BottleneckProfile,
    /// The same with exhaustive rounds.
    pub exhaustive: BottleneckProfile,
}

impl Counted {
    pub fn of(puzzle: &Rated) -> Counted {
        let profile = |sweep| {
            compute_bottlenecks(&puzzle.found.puzzle, sweep).expect("the ladder solves the puzzle")
        };
        Counted {
            top_steps: puzzle.top_steps(),
            at_once: profile(Sweep::AtOnce),
            exhaustive: profile(Sweep::Exhaustive),
        }
    }
}

/// One line for each of some puzzles.
pub fn show(out: &mut dyn Write, n: usize, puzzles: &[Rated]) -> Result {
    writeln!(out, "=== Bottleneck count (n={n}) ===")?;
    writeln!(
        out,
        "  {:>6}  {:<7}  {:>5}  {:>3}  {:>3}  {:>5}  {:>10}  {:>11}  rounds (width->cascade)",
        "seed", "tier", "bneck", "rel", "bld", "width", "traceSteps", "exhaustive"
    )?;
    for puzzle in puzzles {
        let counted = Counted::of(puzzle);
        let profile = &counted.at_once;
        let rounds = profile.rounds.iter();
        let rounds: Vec<String> = rounds
            .map(|round| format!("{}->{}", round.width, round.cascade))
            .collect();
        writeln!(
            out,
            "  {:>6}  {:<7}  {:>5}  {:>3}  {:>3}  {:>5}  {:>10}  {:>11}  [{}]{}",
            puzzle.seed,
            profile.top,
            profile.bottlenecks(),
            profile.releases(),
            profile.buildup_rounds(),
            profile.total_top_steps(),
            counted.top_steps,
            counted.exhaustive.bottlenecks(),
            rounds.join(", "),
            if puzzle.found.exact { "" } else { "  (missed)" },
        )?;
    }
    Ok(())
}

/// The head of the table that [`count_row`] fills.
pub fn write_count_head(out: &mut dyn Write) -> Result {
    writeln!(
        out,
        "| n | Difficulty | puzzles | count 1 | 2 | 3 | 4 | 5 or more | median, max \
         | width: quartiles | width 1, % | cascade: quartiles | cascade 0, % |"
    )?;
    writeln!(
        out,
        "|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|"
    )?;
    Ok(())
}

/// How the counts of one size and difficulty are spread, with the widths and cascades
/// of all rounds.
pub fn count_row(n: usize, difficulty: Difficulty, counted: &[Counted]) -> String {
    if counted.is_empty() {
        return format!("| {n} | {difficulty} | 0 | | | | | | | | | | |");
    }
    let counts: Vec<usize> = counted.iter().map(|c| c.at_once.bottlenecks()).collect();
    let mut histogram = [0; 5];
    for &count in &counts {
        histogram[count.clamp(1, 5) - 1] += 1;
    }
    let rounds = || counted.iter().flat_map(|c| &c.at_once.rounds);
    let widths: Vec<usize> = rounds().map(|round| round.width).collect();
    let cascades: Vec<usize> = rounds().map(|round| round.cascade).collect();
    let quartiles = |values: &[usize]| {
        let quartile = |percent| percentile(values, percent).to_string();
        [25, 50, 75].map(quartile).join(" ")
    };
    format!(
        "| {n} | {difficulty} | {} | {} | {}, {} | {} | {} | {} | {} |",
        counted.len(),
        histogram.map(|count: usize| count.to_string()).join(" | "),
        median(&counts),
        percentile(&counts, 100),
        quartiles(&widths),
        share(&widths, |&width| width == 1),
        quartiles(&cascades),
        share(&cascades, |&cascade| cascade == 0),
    )
}

/// The head of the table that [`cross_row`] fills.
pub fn write_cross_head(out: &mut dyn Write) -> Result {
    writeln!(
        out,
        "| n | Difficulty | puzzles | 1 step: 1 round | 2 steps: 1 round | 2 rounds \
         | 3 or more steps: 1 round | 2 rounds | 3 or more | 1 step, % | 1 round, % \
         | 1 round among 2 or more steps, % | 1 exhaustive round, % |"
    )?;
    writeln!(
        out,
        "|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|"
    )?;
    Ok(())
}

/// Puzzles by their top-tier steps (1, 2, 3 or more) and their rounds (the same).
///
/// # Panics
/// If a puzzle has more rounds than steps.
pub fn cross_table(numbers: impl IntoIterator<Item = (usize, usize)>) -> [[usize; 3]; 3] {
    let mut table = [[0; 3]; 3];
    for (steps, rounds) in numbers {
        assert!(
            (1..=steps).contains(&rounds),
            "{rounds} rounds, {steps} steps"
        );
        table[steps.min(3) - 1][rounds.min(3) - 1] += 1;
    }
    table
}

/// The two counts of the puzzles of one size and difficulty against each other.
pub fn cross_row(n: usize, difficulty: Difficulty, counted: &[Counted]) -> String {
    let numbers = counted.iter();
    let numbers = numbers.map(|c| (c.top_steps, c.at_once.bottlenecks()));
    let [one, two, more] = cross_table(numbers);
    let all = counted.len();
    let exhaustive = counted.iter().filter(|c| c.exhaustive.bottlenecks() == 1);
    format!(
        "| {n} | {difficulty} | {all} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} |",
        one[0],
        two[0],
        two[1],
        more[0],
        more[1],
        more[2],
        percent(one[0], all),
        percent(one[0] + two[0] + more[0], all),
        percent(two[0] + more[0], all - one[0]),
        percent(exhaustive.count(), all),
    )
}

#[cfg(test)]
mod tests {
    use zebra_loop_solver::logic::bottleneck::BottleneckRound;

    use super::*;

    fn counted(top_steps: usize, rounds: &[(usize, usize)], exhaustive: usize) -> Counted {
        let profile = |rounds: Vec<BottleneckRound>| BottleneckProfile {
            top: Difficulty::Hard,
            rounds,
        };
        let round = |&(width, cascade)| BottleneckRound { width, cascade };
        Counted {
            top_steps,
            at_once: profile(rounds.iter().map(round).collect()),
            exhaustive: profile(vec![round(&(1, 1)); exhaustive]),
        }
    }

    #[test]
    fn steps_against_rounds() {
        let numbers = [
            (1, 1),
            (2, 1),
            (2, 2),
            (2, 2),
            (3, 1),
            (7, 2),
            (5, 4),
            (3, 3),
        ];
        let table = cross_table(numbers);
        assert_eq!(table, [[1, 0, 0], [1, 2, 0], [1, 1, 2]]);
    }

    #[test]
    #[should_panic(expected = "2 rounds, 1 steps")]
    fn there_are_never_more_rounds_than_steps() {
        cross_table([(1, 2)]);
    }

    #[test]
    fn rows_of_hand_made_counts() {
        let puzzles = [
            counted(1, &[(1, 9)], 1),
            counted(4, &[(2, 0), (3, 5)], 1),
            counted(2, &[(1, 4), (1, 6)], 2),
            counted(9, &[(1, 1); 6], 5),
            counted(3, &[(1, 1)], 1),
        ];
        assert_eq!(
            cross_row(8, Difficulty::Hard, &puzzles),
            "| 8 | hard | 5 | 1 | 0 | 1 | 1 | 1 | 1 | 20.0 | 40.0 | 25.0 | 60.0 |"
        );
        assert_eq!(
            count_row(8, Difficulty::Hard, &puzzles),
            "| 8 | hard | 5 | 2 | 2 | 0 | 0 | 1 | 2, 6 | 1 1 1 | 83.3 | 1 1 5 | 8.3 |"
        );
    }
}
