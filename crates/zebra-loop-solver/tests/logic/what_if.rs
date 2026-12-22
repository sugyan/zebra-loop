//! The marks that the reason of a what-if keeps are enough for the conflict.

use zebra_loop_core::{Board, Mark, Puzzle};
use zebra_loop_solver::logic::{Conflict, Consequence, Reason, Technique, trace};

use crate::naive;
use crate::picture::draw;
use crate::support::{all_cases, take};

/// How many marks the rounds of some what-ifs have.
#[derive(Clone, Copy, Debug, Default)]
struct Seen {
    what_ifs: usize,
    /// In full.
    full: usize,
    /// In the reason.
    kept: usize,
}

/// The conflict without the numbers that depend on marks it does not rest on: lines
/// on a grid line that is out of reach may be missing from the reason, and are open
/// then.
fn essence(conflict: Conflict) -> Conflict {
    match conflict {
        Conflict::CountOutOfReach {
            line,
            count,
            drawn,
            open,
        } => Conflict::CountOutOfReach {
            line,
            count,
            drawn: 0,
            open: drawn + open,
        },
        conflict => conflict,
    }
}

/// Takes the kept marks round by round, with nothing else on the board but what was
/// there before the assumption, and the assumed mark. Every one is a step of its
/// technique there, and the conflict shows after the last round and not before.
fn replay(puzzle: &Puzzle, board: &Board, rounds: &[Vec<Consequence>], conflict: &Conflict) {
    let mut board = board.clone();
    for round in rounds {
        let context = || format!("{rounds:?} on\n{}", draw(puzzle, &board));
        assert_eq!(naive::conflict(puzzle, &board), None, "{}", context());
        assert!(!round.is_empty(), "{}", context());
        for consequence in round {
            let steps = naive::steps(puzzle, &board, consequence.technique).unwrap();
            let mark = (consequence.side, consequence.mark);
            let is_there = steps.iter().any(|step| step.marks.contains(&mark));
            assert!(is_there, "{consequence:?}: {}", context());
        }
        for consequence in round {
            assert_eq!(board.get(consequence.side), Mark::Unknown);
            board.set(consequence.side, consequence.mark).unwrap();
        }
    }
    let found = naive::conflict(puzzle, &board).map(essence);
    let context = || format!("{rounds:?} on\n{}", draw(puzzle, &board));
    assert_eq!(found, Some(essence(conflict.clone())), "{}", context());
}

/// Every what-if of the traces of the test puzzles. With `--nocapture` it prints how
/// many marks a reason has per size.
#[test]
fn the_kept_marks_lead_to_the_conflict() {
    let mut seen = [[Seen::default(); 2]; 11];
    for case in all_cases() {
        let puzzle = &case.puzzle;
        let mut board = Board::new(puzzle);
        for step in trace(puzzle).steps {
            if let Reason::WhatIf {
                side,
                assumed,
                rounds,
                conflict,
            } = &step.reason
            {
                let full = naive::refute(puzzle, &board, *side, *assumed).expect("a refutation");
                assert_eq!(rounds.len(), full.rounds.len());
                assert_eq!(*conflict, full.conflict);
                for (kept, full) in rounds.iter().zip(&full.rounds) {
                    assert!(kept.iter().all(|consequence| full.contains(consequence)));
                }
                let mut with_mark = board.clone();
                with_mark.set(*side, *assumed).unwrap();
                replay(puzzle, &with_mark, rounds, conflict);

                let deep = step.technique == Technique::DeepWhatIf;
                let seen = &mut seen[puzzle.n()][usize::from(deep)];
                seen.what_ifs += 1;
                seen.full += full.rounds.iter().map(Vec::len).sum::<usize>();
                seen.kept += rounds.iter().map(Vec::len).sum::<usize>();
            }
            take(&mut board, &step);
        }
    }
    for n in [6, 8, 10] {
        for (seen, technique) in seen[n].iter().zip(["what-if", "deep-what-if"]) {
            let mean = |marks: usize| marks as f64 / seen.what_ifs as f64;
            println!(
                "{n}x{n} {technique}: {} steps, {:.1} marks in full, {:.1} kept",
                seen.what_ifs,
                mean(seen.full),
                mean(seen.kept)
            );
            assert!(seen.what_ifs >= 10, "{n}: {seen:?}");
            assert!(n < 8 || seen.kept < seen.full, "{n}: {seen:?}");
        }
    }
}
