//! The marks that the reason of a what-if keeps are enough for the conflict, and the
//! numbers of the conflict are those of the board with these marks.

use std::collections::BTreeMap;

use zebra_loop_core::{Board, CellId, Difficulty, Line, Mark, Puzzle, Rng64, SideId};
use zebra_loop_sampler::sample_solution;
use zebra_loop_solver::logic::{
    Conflict, Consequence, Reason, Step, Technique, all_steps, next_step, trace,
};

use crate::examples::{DEEP_WHAT_IF, WHAT_IF};
use crate::naive;
use crate::picture::{draw, read};
use crate::support::{all_cases, take, thinned};

/// How many marks the rounds of some what-ifs have.
#[derive(Clone, Copy, Debug, Default)]
struct Seen {
    what_ifs: usize,
    /// In full.
    full: usize,
    /// In the reason.
    kept: usize,
}

/// Takes the kept marks round by round, with nothing else on the board but what was
/// there before the assumption, and the assumed mark. Every one is a step of its
/// technique there, and the conflict shows after the last round and not before, with
/// the numbers that it has there.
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
    let context = || format!("{rounds:?} on\n{}", draw(puzzle, &board));
    let found = naive::conflict(puzzle, &board);
    assert_eq!(found.as_ref(), Some(conflict), "{}", context());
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

/// `conflict` with the numbers that a reader counts at its place on `board`.
fn counted_again(puzzle: &Puzzle, board: &Board, conflict: &Conflict) -> Conflict {
    let grid = puzzle.grid();
    let among = |sides: &[SideId], mark: Mark| {
        let marked = sides.iter().filter(|&&side| board.get(side) == mark);
        marked.count()
    };
    let around = |cell: CellId| Vec::from_iter(grid.cell_sides(cell).into_iter().flatten());
    let on = |line: Line| Vec::from_iter(grid.line_sides(line));
    match conflict {
        &Conflict::TooManyLines { cell, .. } => Conflict::TooManyLines {
            cell,
            lines: among(&around(cell), Mark::Line),
        },
        &Conflict::TooFewSides { cell, .. } => {
            // The frame, black cells and walls are crosses.
            let sides = around(cell);
            let left = sides.len() - among(&sides, Mark::Cross);
            Conflict::TooFewSides { cell, left }
        }
        &Conflict::CountExceeded { line, .. } => Conflict::CountExceeded {
            line,
            count: puzzle.count(line).unwrap().into(),
            drawn: among(&on(line), Mark::Line),
        },
        &Conflict::CountOutOfReach { line, .. } => Conflict::CountOutOfReach {
            line,
            count: puzzle.count(line).unwrap().into(),
            drawn: among(&on(line), Mark::Line),
            open: among(&on(line), Mark::Unknown),
        },
        Conflict::EarlyLoop { cells } => {
            // From the lowest cell on along the lines, until they lead back to it.
            let next = |cell: CellId, but: &[CellId]| {
                let lines = around(cell);
                let mut lines = lines.into_iter().filter(|&s| board.get(s) == Mark::Line);
                lines.find_map(|side| {
                    let (a, b) = grid.side_cells(side);
                    Some(if a == cell { b } else { a }).filter(|cell| !but.contains(cell))
                })
            };
            let mut walked = vec![cells[0], cells[1]];
            while let Some(cell) = next(walked[walked.len() - 1], &walked) {
                walked.push(cell);
            }
            let back = grid.side_between(walked[walked.len() - 1], cells[0]);
            assert_eq!(back.map(|side| board.get(side)), Some(Mark::Line));
            Conflict::EarlyLoop { cells: walked }
        }
    }
}

/// Every what-if of the traces of the test puzzles and of puzzles that need what-ifs,
/// and every one that there is on the boards on which a trace takes one. The numbers are
/// counted on the board with the assumption and the marks that the reason lists. With
/// `--nocapture` it prints how often each kind of conflict came up, and how often with
/// other numbers.
#[test]
fn the_numbers_of_a_conflict_are_those_of_the_kept_marks() {
    let mut found: Vec<(Puzzle, Board, Reason)> = Vec::new();
    for picture in [WHAT_IF, DEEP_WHAT_IF] {
        let (puzzle, board) = read(picture);
        let step = next_step(&puzzle, &board).unwrap().unwrap();
        found.push((puzzle, board, step.reason));
    }
    let mut puzzles: Vec<Puzzle> = all_cases().into_iter().map(|case| case.puzzle).collect();
    let mut rng = Rng64::new(271);
    for (n, count) in [(6, 60), (7, 40), (8, 40), (9, 10), (10, 10)] {
        for index in 0..count {
            let solution = sample_solution(n, n % 2 + 2 * rng.index(3), &mut rng).unwrap();
            let cap = [Difficulty::Expert, Difficulty::Master][index % 2];
            puzzles.push(thinned(&solution, cap, &mut rng));
        }
    }
    for puzzle in puzzles {
        let mut board = Board::new(&puzzle);
        for step in trace(&puzzle).steps {
            if let Reason::WhatIf { .. } = step.reason {
                for technique in [Technique::WhatIf, Technique::DeepWhatIf] {
                    let steps = all_steps(&puzzle, &board, technique).unwrap();
                    let here = |step: Step| (puzzle.clone(), board.clone(), step.reason);
                    found.extend(steps.into_iter().map(here));
                }
            }
            take(&mut board, &step);
        }
    }

    let mut tally: BTreeMap<String, [usize; 2]> = BTreeMap::new();
    for (puzzle, board, reason) in &found {
        let Reason::WhatIf {
            side,
            assumed,
            rounds,
            conflict,
        } = reason
        else {
            panic!("{reason:?}");
        };
        let mut with_mark = board.clone();
        with_mark.set(*side, *assumed).unwrap();
        let mut with_all = with_mark.clone();
        for consequence in rounds.iter().flatten() {
            with_all.set(consequence.side, consequence.mark).unwrap();
        }
        let name = format!("{conflict:?}");
        let name = name.split(' ').next().unwrap().to_string();
        let [all, wrong] = tally.entry(name).or_default();
        *all += 1;
        if counted_again(puzzle, &with_all, conflict) == *conflict {
            replay(puzzle, &with_mark, rounds, conflict);
        } else {
            *wrong += 1;
        }
    }
    println!("conflicts, and those with other numbers: {tally:?}");
    assert_eq!(tally.len(), 5, "{tally:?}");
    assert!(tally.values().all(|&[all, _]| all >= 50), "{tally:?}");
    assert!(tally.values().all(|&[_, wrong]| wrong == 0), "{tally:?}");
}
