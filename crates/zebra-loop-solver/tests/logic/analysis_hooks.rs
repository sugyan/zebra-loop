//! What the feature `analysis-hooks` adds: traces without some of the techniques.

use zebra_loop_core::{Board, Difficulty, Mark, Puzzle, Rng64};
use zebra_loop_solver::logic::analysis_hooks::trace_without;
use zebra_loop_solver::logic::{LADDER, Reason, Technique, Trace, trace};

use crate::support::{agrees, all_cases, take, techniques};

/// Every technique but the easy ones.
fn harder_techniques() -> Vec<Technique> {
    let is_harder = |technique: &Technique| technique.difficulty() > Difficulty::Easy;
    techniques().filter(is_harder).collect()
}

/// Whether every mark at the end of `less` is there at the end of `more`.
fn is_part(puzzle: &Puzzle, less: &Trace, more: &Trace) -> bool {
    let less = Board::from_marks(puzzle, &less.marks).unwrap();
    let more = Board::from_marks(puzzle, &more.marks).unwrap();
    (0..less.grid().n_sides())
        .all(|side| less.get(side) == Mark::Unknown || less.get(side) == more.get(side))
}

#[test]
fn with_every_technique_it_is_the_normal_trace() {
    for case in all_cases() {
        assert_eq!(trace_without(&case.puzzle, &[]), trace(&case.puzzle));
    }
}

/// A technique that is switched off takes no step and no part in the rounds of a
/// what-if. What is left is sound and reaches no mark that the ladder does not reach.
#[test]
fn a_technique_that_is_off_is_not_used_and_adds_no_mark() {
    let mut worse = [0; LADDER.len()];
    for case in all_cases() {
        let puzzle = &case.puzzle;
        let whole = trace(puzzle);
        for technique in techniques() {
            let without = trace_without(puzzle, &[technique]);
            for step in &without.steps {
                assert_ne!(step.technique, technique);
                if let Reason::WhatIf { rounds, .. } = &step.reason {
                    let mut used = rounds.iter().flatten();
                    assert!(used.all(|mark| mark.technique != technique));
                }
            }
            let end = Board::from_marks(puzzle, &without.marks).unwrap();
            assert!(agrees(&end, &case.solution), "{technique}\n{puzzle}");
            assert!(is_part(puzzle, &without, &whole), "{technique}\n{puzzle}");
            // It takes at least as hard a technique, if the puzzle is solved at all.
            let solved = without.solved;
            assert!(!solved || without.difficulty >= whole.difficulty);
            let same = without.difficulty == whole.difficulty;
            worse[technique.position()] += usize::from(whole.solved && !same);
        }
    }
    // There is a puzzle that misses each of them, but for `what-if`: `deep-what-if`, which
    // is of the same difficulty, does its work.
    for technique in techniques() {
        let missed = worse[technique.position()] > 0;
        assert_eq!(missed, technique != Technique::WhatIf, "{worse:?}");
    }
}

/// The less there is to work with, the fewer marks, whatever is off already.
#[test]
fn switching_off_more_never_adds_a_mark() {
    let mut rng = Rng64::new(21);
    let mut fewer = 0;
    for case in all_cases() {
        let puzzle = &case.puzzle;
        for _ in 0..4 {
            let mut disabled = harder_techniques();
            rng.shuffle(&mut disabled);
            disabled.truncate(4);
            // Both in the order in which they are switched off.
            let traces: Vec<Trace> = (0..=disabled.len())
                .map(|count| trace_without(puzzle, &disabled[..count]))
                .collect();
            for pair in traces.windows(2) {
                assert!(
                    is_part(puzzle, &pair[1], &pair[0]),
                    "{disabled:?}\n{puzzle}"
                );
                fewer += usize::from(pair[0].marks != pair[1].marks);
            }
        }
    }
    assert!(fewer > 50, "{fewer}");
}

/// Where a trace has its first `what-if`, one without that technique has the same
/// step, as a `deep-what-if` of few rounds.
#[test]
fn deep_what_if_stands_in_for_what_if() {
    let mut compared = 0;
    for case in all_cases() {
        let whole = trace(&case.puzzle);
        let without = trace_without(&case.puzzle, &[Technique::WhatIf]);
        let at = whole
            .steps
            .iter()
            .position(|step| step.technique == Technique::WhatIf);
        let Some(at) = at else {
            assert_eq!(whole, without);
            continue;
        };
        assert_eq!(whole.steps[..at], without.steps[..at]);
        let (expected, step) = (&whole.steps[at], &without.steps[at]);
        assert_eq!(step.technique, Technique::DeepWhatIf);
        assert_eq!(
            (&step.marks, &step.reason),
            (&expected.marks, &expected.reason)
        );
        // Nothing is lost, and both are of one difficulty.
        assert_eq!(without.marks, whole.marks);
        assert_eq!(without.difficulty, whole.difficulty);
        compared += 1;
    }
    assert!(compared > 15, "{compared}");
}

/// Without any what-if the trace ends where the first of them would come.
#[test]
fn several_techniques_can_be_off_at_once() {
    let off = [Technique::WhatIf, Technique::DeepWhatIf];
    let mut stuck = 0;
    for case in all_cases() {
        let puzzle = &case.puzzle;
        let without = trace_without(puzzle, &off);
        let mut board = Board::new(puzzle);
        for step in &trace(puzzle).steps {
            if off.contains(&step.technique) {
                stuck += 1;
                assert!(!without.solved);
                break;
            }
            take(&mut board, step);
        }
        assert_eq!(without.marks, board.marks());
    }
    assert!(stuck > 20, "{stuck}");
}
