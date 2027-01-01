//! What holds for every puzzle that the generator returns.

mod common;

use std::collections::HashSet;

use common::{generated, params, terrains};
use zebra_loop_core::{Board, Difficulty, Line, Mark, Puzzle, Rng64, SideId};
use zebra_loop_generator::{Generated, Params, SIZES, Terrain, bottlenecks, proposed_band};
use zebra_loop_solver::exact::unique_solution;
use zebra_loop_solver::logic::{Hint, Reason, Step, Technique, hint, rating, solvable, trace};

/// The puzzle without one wall or one count, for each of them.
fn with_one_clue_less(puzzle: &Puzzle) -> Vec<Puzzle> {
    let black: Vec<usize> = puzzle.black_cells().collect();
    let walls: Vec<SideId> = puzzle.walls().collect();
    let build = |without_wall: Option<SideId>, without_count: Option<Line>| {
        let walls: Vec<SideId> = walls
            .iter()
            .copied()
            .filter(|&side| Some(side) != without_wall)
            .collect();
        let counts = |vertical| -> Vec<Option<u8>> {
            (1..puzzle.n())
                .map(|index| Line { vertical, index })
                .map(|line| puzzle.count(line).filter(|_| Some(line) != without_count))
                .collect()
        };
        Puzzle::from_ids(puzzle.n(), &black, &walls, &counts(true), &counts(false)).unwrap()
    };
    let without_a_wall = walls.iter().map(|&side| build(Some(side), None));
    let without_a_count = puzzle.counts().map(|(line, _)| build(None, Some(line)));
    without_a_wall.chain(without_a_count).collect()
}

/// Checks everything that is promised of a result. `target` is what was asked for.
fn check(n: usize, target: Option<Difficulty>, terrain: Terrain, found: &Generated) {
    let Generated {
        puzzle,
        solution,
        difficulty,
        exact,
        ..
    } = found;
    let context = format!("{target:?} {terrain}\n{puzzle}");
    assert_eq!(puzzle.n(), n);
    assert_eq!(unique_solution(puzzle).as_ref(), Ok(solution), "{context}");
    assert!(solution.satisfies(puzzle), "{context}");

    assert_eq!(rating(puzzle), Some(*difficulty), "{context}");
    let cap = target.unwrap_or(Difficulty::Master);
    assert!(*difficulty <= cap, "{context}");
    let below = Difficulty::ALL.into_iter().filter(|&d| d < cap).max();
    match target {
        None => assert!(exact, "{context}"),
        Some(_) => {
            let easier = below.is_some_and(|below| solvable(puzzle, below));
            assert_eq!(*exact, !easier, "{context}");
        }
    }
    for fewer in with_one_clue_less(puzzle) {
        assert!(!solvable(&fewer, cap), "{context}\nwithout a clue\n{fewer}");
    }

    let allowed: Vec<usize> = match terrain {
        Terrain::Auto => Terrain::auto(n)
            .iter()
            .map(|&(terrain, _)| black_cells(n, terrain))
            .collect(),
        terrain => vec![black_cells(n, terrain)],
    };
    let black = puzzle.black_cells().count();
    assert!(allowed.contains(&black), "{context}");
    assert_eq!(black % 2, n % 2, "{context}");
    for side in puzzle.walls() {
        let (a, b) = puzzle.grid().side_cells(side);
        assert!(puzzle.is_open(a) && puzzle.is_open(b), "{context}");
    }
}

fn black_cells(n: usize, terrain: Terrain) -> usize {
    match terrain {
        Terrain::Auto => panic!("it has no number"),
        Terrain::Open => n % 2,
        Terrain::Scattered(k) | Terrain::Rocks(k) => k,
    }
}

/// Generates and checks puzzles of every size, terrain and difficulty. Returns how
/// many there were and how many of them missed their difficulty.
fn check_many(sizes: impl Iterator<Item = usize>, seeds: u64, max_attempts: u32) -> (usize, usize) {
    let targets: Vec<Option<Difficulty>> = Difficulty::ALL
        .into_iter()
        .map(Some)
        .chain([None])
        .collect();
    let (mut puzzles, mut missed) = (0, 0);
    for n in sizes {
        for terrain in terrains(n) {
            for &target in &targets {
                for seed in 0..seeds {
                    let found = generated(n, 100 + seed, target, &params(terrain, max_attempts));
                    check(n, target, terrain, &found);
                    puzzles += 1;
                    missed += usize::from(!found.exact);
                }
            }
        }
    }
    (puzzles, missed)
}

#[test]
fn every_puzzle_keeps_the_promises() {
    let (puzzles, missed) = check_many(4..=9, 8, 3);
    assert!(puzzles >= 700 && missed >= 100, "{missed} of {puzzles}");
}

#[test]
fn every_puzzle_of_a_large_board_keeps_the_promises() {
    check_many(10..=12, 1, 3);
}

#[test]
#[ignore = "a larger sample, some minutes; run with --release -- --ignored"]
fn many_puzzles_keep_the_promises() {
    check_many(4..=10, 100, 5);
    check_many(11..=12, 20, 5);
}

/// A player can have come to a board in any way. As long as the marks on it are right, a
/// hint takes no technique above the difficulty of the puzzle. So below master no hint
/// supposes anything.
#[test]
fn a_hint_is_never_harder_than_the_puzzle() {
    let mut rng = Rng64::new(31);
    let mut of_the_own_difficulty = [0; 5];
    for (n, seeds) in [(6, 20), (7, 10), (8, 10)] {
        for (at, &asked) in Difficulty::ALL.iter().enumerate() {
            for seed in 0..seeds {
                let found = generated(n, seed, Some(asked), &Params::default());
                let (puzzle, solution) = (&found.puzzle, &found.solution);
                for share in [0, 1, 1, 2, 2, 3, 4] {
                    let mut board = Board::new(puzzle);
                    for side in 0..puzzle.grid().n_sides() {
                        if board.get(side) == Mark::Unknown && rng.chance(share, 10) {
                            let line = solution.has_line(side);
                            let mark = if line { Mark::Line } else { Mark::Cross };
                            board.set(side, mark).unwrap();
                        }
                    }
                    while let Hint::Step(step) = hint(puzzle, solution, &board).unwrap() {
                        let context = || format!("{step:?} {:?}\n{puzzle}", board.marks());
                        let technique = step.technique;
                        assert!(technique.difficulty() <= found.difficulty, "{}", context());
                        let supposes =
                            matches!(technique, Technique::WhatIf | Technique::DeepWhatIf);
                        assert!(!supposes || asked == Difficulty::Master, "{}", context());
                        of_the_own_difficulty[at] += usize::from(technique.difficulty() == asked);
                        for (side, mark) in step.marks {
                            board.set(side, mark).unwrap();
                        }
                    }
                    assert!(board.is_solved_by(solution));
                }
            }
        }
    }
    assert!(
        of_the_own_difficulty.iter().all(|&count| count > 50),
        "{of_the_own_difficulty:?}"
    );
}

#[test]
fn the_same_arguments_give_the_same_result() {
    for n in [4, 7, 8] {
        for terrain in terrains(n) {
            for seed in [0, 1, u64::MAX] {
                let run = || generated(n, seed, Some(Difficulty::Medium), &params(terrain, 3));
                assert_eq!(run(), run());
            }
        }
    }
}

#[test]
fn different_seeds_give_different_puzzles() {
    for difficulty in Difficulty::ALL {
        let puzzles: HashSet<Puzzle> = (0..200)
            .map(|seed| generated(8, seed, Some(difficulty), &Params::default()).puzzle)
            .collect();
        assert_eq!(puzzles.len(), 200, "{difficulty}");
    }
}

/// The seeds that the README names under "What seeds share".
#[test]
fn the_seeds_of_the_readme_share_what_it_says() {
    let hard = |seed| generated(6, seed, Some(Difficulty::Hard), &Params::default());
    assert!(hard(16).exact);
    assert_eq!(hard(16).puzzle, hard(89).puzzle);

    let easy = |seed| generated(6, seed, Some(Difficulty::Easy), &Params::default());
    assert!(easy(22).exact && easy(56).exact);
    assert_eq!(easy(22).solution, easy(56).solution);
    assert_ne!(easy(22).puzzle, easy(56).puzzle);

    let bare = generated(6, 0, Some(Difficulty::Expert), &Params::default());
    assert!(bare.exact);
    let puzzle = bare.puzzle;
    assert_eq!(puzzle.counts().count() + puzzle.walls().count(), 0);
    assert!(puzzle.black_cells().count() > 0);
}

/// More attempts never change what the earlier ones gave, and `attempts` says which
/// one the result is from or that all were used up.
#[test]
fn attempts_are_counted_and_limited() {
    let target = Some(Difficulty::Medium);
    let (mut used, mut missed) = (HashSet::new(), 0);
    for seed in 0..40 {
        let long = generated(6, seed, target, &params(Terrain::Open, 200));
        assert!(long.exact, "{seed}");
        used.insert(long.attempts);
        for max_attempts in 1..long.attempts + 3 {
            let short = generated(6, seed, target, &params(Terrain::Open, max_attempts));
            if max_attempts < long.attempts {
                assert!(!short.exact);
                assert_eq!(short.attempts, max_attempts);
                check(6, target, Terrain::Open, &short);
                missed += 1;
            } else {
                assert_eq!(short, long);
            }
        }
    }
    assert!(used.len() > 5 && missed > 100, "{used:?} {missed}");
}

/// On a 6×6 board with 18 scattered black cells about one attempt in thirteen finds no
/// board with a loop. It ends the call, which returns the best puzzle so far, as one with
/// so few attempts would have done.
#[test]
fn an_attempt_without_a_loop_keeps_the_puzzle_that_was_found() {
    let terrain = Terrain::Scattered(18);
    let target = Some(Difficulty::Hard);
    for seed in 0..10 {
        let one = generated(6, seed, target, &params(terrain, 1));
        check(6, target, terrain, &one);
        assert_eq!((one.exact, one.attempts), (false, 1));
        let many = generated(6, seed, target, &params(terrain, 100));
        check(6, target, terrain, &many);
        assert!(!many.exact && (2..100).contains(&many.attempts), "{seed}");
        // The attempt that failed is counted, and nothing comes after it.
        let before = params(terrain, many.attempts - 1);
        let before = generated(6, seed, target, &before);
        assert_eq!(before.attempts, many.attempts - 1);
        assert_eq!(
            Generated {
                attempts: many.attempts,
                ..before
            },
            many
        );
        // Easy puzzles need no second attempt.
        let easy = Some(Difficulty::Easy);
        for max_attempts in [1, 100] {
            let found = generated(6, seed, easy, &params(terrain, max_attempts));
            assert_eq!((found.exact, found.attempts), (true, 1));
        }
    }
}

/// For these seeds the default number of attempts is enough from 5×5 boards up, for
/// expert and master puzzles from 6×6 boards up. A few other seeds end without the
/// difficulty that was asked for: the README has how often, under "Terrain".
#[test]
fn the_default_parameters_reach_every_difficulty() {
    for n in 5..=10 {
        let hardest = if n < 6 {
            Difficulty::Hard
        } else {
            Difficulty::Master
        };
        for difficulty in Difficulty::ALL.into_iter().filter(|&d| d <= hardest) {
            for seed in 0..20 {
                let found = generated(n, seed, Some(difficulty), &Params::default());
                assert_eq!(found.difficulty, difficulty, "{n} {seed}");
                assert!(found.exact);
            }
        }
    }
}

/// Whoever does not want to suppose anything can take every puzzle up to expert, and a
/// master puzzle always takes a supposition, whatever difficulty was asked for.
#[test]
fn master_puzzles_take_a_what_if_and_no_others_do() {
    let mut seen = [0; 2];
    for target in Difficulty::ALL.into_iter().map(Some).chain([None]) {
        for (n, seeds) in [(5, 40), (6, 40), (7, 20), (8, 20), (10, 5)] {
            for seed in 0..seeds {
                let found = generated(n, seed, target, &Params::default());
                let is_what_if = |step: &Step| matches!(step.reason, Reason::WhatIf { .. });
                let supposes = trace(&found.puzzle).steps.iter().any(is_what_if);
                let is_master = found.difficulty == Difficulty::Master;
                assert_eq!(supposes, is_master, "{target:?} {seed}\n{}", found.puzzle);
                seen[usize::from(supposes)] += 1;
            }
        }
    }
    assert!(seen.iter().all(|&count| count > 100), "{seen:?}");
}

/// A difficulty that a size does not have is no error.
#[test]
fn a_missed_difficulty_gives_the_hardest_puzzle_found() {
    let found = generated(4, 1, Some(Difficulty::Medium), &Params::default());
    assert_eq!((found.difficulty, found.exact), (Difficulty::Easy, false));
    assert_eq!(found.attempts, 100);
    check(4, Some(Difficulty::Medium), Terrain::Auto, &found);
}

/// Every difficulty above easy has a band from 6×6 boards up, and it is never narrow.
#[test]
fn the_proposed_bands_end_at_twice_their_start() {
    for n in SIZES {
        for difficulty in Difficulty::ALL {
            let band = proposed_band(n, difficulty);
            let has_one = n >= 6 && difficulty > Difficulty::Easy;
            assert_eq!(band.is_some(), has_one, "{n} {difficulty}");
            if let Some(band) = band {
                assert!(*band.start() >= 2, "{n} {difficulty}");
                assert_eq!(*band.end(), 2 * band.start(), "{n} {difficulty}");
            }
        }
    }
}

/// The numbers of the bands. A band decides which puzzle a seed gives.
#[test]
fn the_proposed_bands_are_these() {
    use Difficulty::{Easy, Expert, Hard, Master, Medium};
    for n in SIZES {
        let wider_on_large_boards = match n {
            ..=8 => 2..=4,
            9 | 10 => 3..=6,
            _ => 4..=8,
        };
        for (difficulty, expected) in [
            (Easy, None),
            (Medium, Some(2..=4)),
            (Hard, Some(wider_on_large_boards.clone())),
            (Expert, Some(2..=4)),
            (Master, Some(wider_on_large_boards)),
        ] {
            let expected = expected.filter(|_| n >= 6);
            assert_eq!(proposed_band(n, difficulty), expected, "{n} {difficulty}");
        }
    }
}

#[test]
fn bottlenecks_are_the_steps_of_the_own_difficulty() {
    for difficulty in Difficulty::ALL {
        for seed in 0..10 {
            let puzzle = generated(8, seed, Some(difficulty), &Params::default()).puzzle;
            let trace = trace(&puzzle);
            let own = |d: &&zebra_loop_solver::logic::TechniqueCount| {
                d.technique.difficulty() == difficulty
            };
            let steps: usize = trace.counts.iter().filter(own).map(|c| c.steps).sum();
            assert_eq!(bottlenecks(&puzzle), Some(steps));
            assert!(steps > 0);
        }
    }
    // The four are there at once: one round in the solver's profile, whose tests have the
    // same puzzle.
    let hard = generated(7, 613, Some(Difficulty::Hard), &Params::default()).puzzle;
    assert_eq!(
        hard.to_compact(),
        "z1.7.AAAAAAgAAA.AAAAAAAAAAAEAAA.GMYwEIMAxgA"
    );
    assert_eq!(bottlenecks(&hard), Some(4));

    let stuck = Puzzle::from_ids(6, &[], &[], &[None; 5], &[None; 5]).unwrap();
    assert_eq!(bottlenecks(&stuck), None);
}
