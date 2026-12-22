//! The engine and the solver against `lab-engine`, from which they were ported:
//! the same solutions in the same order, the same number of nodes, and the same
//! marks after the same number of rounds.
//!
//! `tests/data/lab.txt` holds what `lab-engine` found. The product does not
//! depend on the lab, so the file was written once, by a program that used the
//! lab crates. It has 396 puzzles of sizes 4 to 10 with walls, black cells and
//! line counts. Most were read off loops that `lab-frontier` drew uniformly and
//! thinned out, three quarters of them until no clue could go without a second
//! solution; some then lost a few clues more, or got one that does not fit. The
//! others are boards without clues, boards that are settled before the search,
//! and twelve on which the search runs out of patience. Puzzles that take more
//! than 5000 nodes were left out.
//!
//! Every line that does not start with `#` is a puzzle, with fields separated
//! by spaces:
//!
//! 1. the puzzle in its compact form;
//! 2. the nodes of `solve` with a limit of [`LIMIT`];
//! 3. the solutions it found, separated by commas, or `-`: one bit per side, 1
//!    if the loop crosses it, in hexadecimal digits with the highest bit first;
//! 4. to 7. for each of [`RULES`], what `propagate_rounds` made of the initial
//!    state: the rounds, a colon, and `x` for a contradiction or two bits per
//!    side, `10` for `Line`, `01` for `Cross` and `00` for `Unknown`.

use zebra_loop_core::{Mark, Puzzle, SideId};
use zebra_loop_solver::engine::{Outcome, Rules, State, propagate, propagate_rounds};
use zebra_loop_solver::exact::{OutOfNodes, PATIENCE, solve, solve_within};

const LIMIT: usize = 12;

const RULES: [Rules; 4] = [
    Rules::BASIC,
    Rules::FLOW,
    Rules::ALL,
    Rules::ALL.union(Rules::JUNCTION),
];

/// The first `len` bits of a string of hexadecimal digits.
fn bits(hex: &str, len: usize) -> Vec<bool> {
    assert_eq!(hex.len(), len.div_ceil(4));
    let digits = hex.chars().map(|c| c.to_digit(16).unwrap());
    let mut bits: Vec<bool> = digits
        .flat_map(|digit| [8, 4, 2, 1].map(|bit| digit & bit != 0))
        .collect();
    assert!(bits[len..].iter().all(|&bit| !bit));
    bits.truncate(len);
    bits
}

/// The puzzles of the data file, each with the other fields of its line.
fn cases() -> Vec<(Puzzle, Vec<&'static str>)> {
    let lines = include_str!("data/lab.txt").lines();
    lines
        .filter(|line| !line.starts_with('#'))
        .map(|line| {
            let mut fields = line.split(' ');
            let puzzle = Puzzle::from_compact(fields.next().unwrap()).unwrap();
            (puzzle, fields.collect())
        })
        .collect()
}

#[test]
fn solve_finds_what_the_lab_found_in_as_many_nodes() {
    let cases = cases();
    assert_eq!(cases.len(), 396);
    let (mut none, mut one, mut several, mut probing) = (0, 0, 0, 0);
    for (puzzle, fields) in &cases {
        let n_sides = puzzle.grid().n_sides();
        let nodes: u64 = fields[0].parse().unwrap();
        let solutions: Vec<Vec<SideId>> = match fields[1] {
            "-" => Vec::new(),
            loops => loops
                .split(',')
                .map(|lines| {
                    let lines = bits(lines, n_sides);
                    (0..n_sides).filter(|&side| lines[side]).collect()
                })
                .collect(),
        };
        let found = solve(puzzle, LIMIT);
        let loops: Vec<Vec<SideId>> = found
            .solutions
            .iter()
            .map(|solution| solution.lines().collect())
            .collect();
        assert_eq!(loops, solutions, "\n{puzzle}");
        assert_eq!(found.nodes, nodes, "\n{puzzle}");
        // The same with just enough nodes, and one node fewer are not enough.
        assert_eq!(solve_within(puzzle, LIMIT, nodes).as_ref(), Ok(&found));
        if nodes > 0 {
            let Err(OutOfNodes(part)) = solve_within(puzzle, LIMIT, nodes - 1) else {
                panic!("{} nodes are enough for\n{puzzle}", nodes - 1);
            };
            assert_eq!(part.nodes, nodes - 1);
            assert!(found.solutions.starts_with(&part.solutions));
        }
        match solutions.len() {
            0 => none += 1,
            1 => one += 1,
            _ => several += 1,
        }
        probing += usize::from(nodes > u64::from(PATIENCE));
    }
    assert!(none > 100 && one > 150 && several > 100 && probing > 20);
}

#[test]
fn propagation_marks_what_the_lab_marked_in_as_many_rounds() {
    let (mut fixpoints, mut contradictions) = (0, 0);
    for (puzzle, fields) in cases() {
        let sides = 0..puzzle.grid().n_sides();
        assert_eq!(fields.len(), 2 + RULES.len());
        for (rules, field) in RULES.into_iter().zip(&fields[2..]) {
            let (rounds, marks) = field.split_once(':').unwrap();
            let mut state = State::new(&puzzle);
            let sweep = propagate_rounds(&mut state, rules, u32::MAX);
            assert_eq!(sweep.rounds.to_string(), rounds, "{rules}\n{puzzle}");
            let result = propagate(&mut State::new(&puzzle), rules);
            if marks == "x" {
                assert_eq!(sweep.outcome, Outcome::Contradiction, "{rules}\n{puzzle}");
                assert!(result.is_err(), "{rules}\n{puzzle}");
                contradictions += 1;
                continue;
            }
            assert_eq!(sweep.outcome, Outcome::Fixpoint, "{rules}\n{puzzle}");
            assert!(result.is_ok(), "{rules}\n{puzzle}");
            let expected: Vec<Mark> = bits(marks, 2 * sides.len())
                .chunks(2)
                .map(|bits| match bits {
                    [false, false] => Mark::Unknown,
                    [true, false] => Mark::Line,
                    [false, true] => Mark::Cross,
                    _ => panic!("a side is both"),
                })
                .collect();
            let marks: Vec<Mark> = sides.clone().map(|side| state.mark(side)).collect();
            assert_eq!(marks, expected, "{rules}\n{puzzle}");
            fixpoints += 1;
        }
    }
    assert!(
        fixpoints > 1000 && contradictions > 50,
        "{fixpoints} / {contradictions}"
    );
}
