//! The API in plain Rust: every function gives what the library crates give, and says
//! what is wrong with what it cannot use.

mod support;

use std::error::Error;

use serde_json::Value;
use support::{marks, puzzle};
use zebra_loop_core::{Board, Difficulty, Marks, Puzzle, Solution};
use zebra_loop_generator::{GENERATOR_VERSION, Params, generate};
use zebra_loop_solver::exact::{OutOfNodes, solve_within, unique_solution};
use zebra_loop_solver::logic::{Hint, hint, next_step, rating};
use zebra_loop_wasm::api::{
    ApiError, Argument, MAX_NODES, SolveResult, from_json, generate_puzzle, generator_version,
    next_hint, rate_puzzle, solve_puzzle, to_json,
};

/// A 5x5 puzzle with one solution, of the difficulty expert.
const EXPERT: &str = "z1.5.AgAAAA.AAAAAAA.AIQhgGM";
/// A 5x5 puzzle with one solution that the ladder does not reach.
const UNRATED: &str = "z1.5.AIAAAA.AAAAAAA.GIQAAAA";
/// A 12x12 puzzle with one solution that takes the search 1087 nodes.
const LONG: &str = "z1.12.AAAAAgAAAAACAAAAAAAAAAAA.\
    AAAAgAAAAYAQQYEAAAAEEAAEIAhAAACAAAAAIIAEEQAA.AAABjAAxAAAAACgAAYA";
/// The open 10x10 board whose middle vertical line is crossed twice. It has solutions,
/// but the search takes more than a million nodes to the first of them.
const BUSY: &str = "z1.10.AAAAAAAAAAAAAAAAAA.AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA.AAABAAAAAAAAAAAA";
/// 10x10 puzzles with several solutions of which the search has found two after so many
/// nodes: a few less than the limit, and a few more.
const BELOW: (u64, &str) = (
    4959,
    "z1.10.AAAAAAAAAAAAAAAAAA.AAAAAQAAAAAgAAAAAAAAAAAAAQAAgAA.AAQAAKQAAAIQgAAA",
);
const ABOVE: (u64, &str) = (
    5027,
    "z1.10.AAAAAAAAAAAAAAAAAA.AAAAAAAAAAAgAAAAAAAAAAAAAAAAAAA.AAAwFAAYAAAAAAAA",
);

/// The same on a smaller board, where the search hardly ever takes that long.
const ABOVE_ON_9: (u64, &str) = (
    9639,
    "z1.9.AAAAAAAAAAACAAA.AAAAAAAAAAAAAAAAAAAAAAAA.AAAgAAAAAAAAAA",
);

/// The message of an error, which has the reason at its end.
fn message<T: std::fmt::Debug>(result: Result<T, ApiError>) -> String {
    let error = result.unwrap_err();
    let (message, source) = (error.to_string(), error.source().unwrap().to_string());
    assert!(message.ends_with(&source), "{message}: {source}");
    message
}

// ----- generate_puzzle -----

#[test]
fn puzzles_are_those_of_the_generator() {
    for n in [4, 5, 6, 8] {
        for (seed, difficulty) in [
            (0, None),
            (7, Some(Difficulty::Easy)),
            (7, Some(Difficulty::Medium)),
            (u64::MAX, Some(Difficulty::Hard)),
            (1 << 53, Some(Difficulty::Expert)),
            (8, Some(Difficulty::Master)),
        ] {
            let expected = generate(n, seed, difficulty, &Params::default()).unwrap();
            let name = difficulty.map(Difficulty::as_str);
            let made = generate_puzzle(n, seed, name).unwrap();
            assert_eq!(made.puzzle, expected.puzzle, "{n} {seed} {name:?}");
            assert_eq!(made.solution, expected.solution);
            assert_eq!(made.difficulty, expected.difficulty);
            assert_eq!(made.exact, expected.exact);
            assert_eq!(made.attempts, expected.attempts);
            assert_eq!(made.version, GENERATOR_VERSION);
            assert_eq!(generate_puzzle(n, seed, name).unwrap(), made);
        }
    }
    assert_eq!(generator_version(), GENERATOR_VERSION);
}

#[test]
fn a_difficulty_that_does_not_come_up_is_not_exact() {
    let made = generate_puzzle(4, 0, Some("medium")).unwrap();
    assert_eq!((made.exact, made.attempts), (false, 100));
    assert_eq!(made.difficulty, Difficulty::Easy);
}

#[test]
fn sizes_and_difficulties_that_do_not_exist_are_errors() {
    for n in [0, 3, 13, usize::MAX] {
        assert_eq!(
            message(generate_puzzle(n, 1, None)),
            format!("no puzzle: board size {n} is not in 4..=12")
        );
        let error = generate_puzzle(n, 1, Some("easy")).unwrap_err();
        assert!(matches!(error, ApiError::Generate(_)));
    }
    for name in ["", "Easy", "easy ", "fiendish"] {
        let error = generate_puzzle(6, 1, Some(name)).unwrap_err();
        assert!(matches!(&error, ApiError::Difficulty(text, _) if text == name));
    }
    assert_eq!(
        message(generate_puzzle(6, 1, Some("Easy"))),
        "unknown difficulty \"Easy\": \
         expected a difficulty: `easy`, `medium`, `hard`, `expert` or `master`"
    );
}

// ----- next_hint -----

/// The hint of the library, from a board.
fn expected_hint(puzzle: &Puzzle, solution: &Solution, marks: &Marks) -> Hint {
    let board = Board::from_marks(puzzle, marks).unwrap();
    hint(puzzle, solution, &board).unwrap()
}

#[test]
fn hints_are_those_of_the_solver() {
    let puzzle = puzzle(EXPERT);
    let solution = unique_solution(&puzzle).unwrap();

    let fresh = Marks::default();
    let first = next_step(&puzzle, &Board::new(&puzzle)).unwrap().unwrap();
    assert_eq!(
        next_hint(&puzzle, &solution, &fresh).unwrap(),
        Hint::Step(first)
    );

    for steps in 0..20 {
        let marks = marks(&puzzle, steps);
        let given = next_hint(&puzzle, &solution, &marks).unwrap();
        assert_eq!(given, expected_hint(&puzzle, &solution, &marks));
        assert!(matches!(given, Hint::Step(_)));
    }

    let done = Marks {
        lines: solution.lines().collect(),
        crosses: Vec::new(),
    };
    assert_eq!(next_hint(&puzzle, &solution, &done).unwrap(), Hint::Solved);

    // Side 0 is crossed by the loop and side 2 is not; the other marks are right.
    let wrong = Marks {
        lines: vec![2, 1],
        crosses: vec![0, 4],
    };
    let mistakes = Hint::Mistakes { sides: vec![0, 2] };
    assert_eq!(next_hint(&puzzle, &solution, &wrong).unwrap(), mistakes);
}

#[test]
fn a_hint_where_the_solver_is_stuck_is_a_line_of_the_solution() {
    let puzzle = puzzle(UNRATED);
    let solution = unique_solution(&puzzle).unwrap();
    let marks = marks(&puzzle, 10);
    let given = next_hint(&puzzle, &solution, &marks).unwrap();
    assert_eq!(given, expected_hint(&puzzle, &solution, &marks));
    let Hint::Reveal { side, .. } = given else {
        panic!("{given:?}");
    };
    assert!(solution.has_line(side) && !marks.lines.contains(&side));
}

#[test]
fn a_board_or_a_solution_of_another_puzzle_is_an_error() {
    let puzzle = puzzle(EXPERT);
    let solution = unique_solution(&puzzle).unwrap();
    let on = |lines: &[usize], crosses: &[usize]| {
        let marks = Marks {
            lines: lines.to_vec(),
            crosses: crosses.to_vec(),
        };
        next_hint(&puzzle, &solution, &marks)
    };
    // The board has 40 sides, and cell 6 is black.
    assert!(matches!(on(&[40], &[]), Err(ApiError::Board(_))));
    assert_eq!(
        message(on(&[], &[40])),
        "wrong board: side 40 is not on the board"
    );
    assert_eq!(
        message(on(&[4], &[])),
        "wrong board: side 4 is a wall or belongs to a black cell and stays a cross"
    );
    assert_eq!(
        message(on(&[0], &[0])),
        "wrong board: side 0 is marked twice"
    );

    let other = generate_puzzle(5, 1, None).unwrap().solution;
    let larger = generate_puzzle(6, 1, None).unwrap().solution;
    for wrong in [other, larger] {
        let result = next_hint(&puzzle, &wrong, &Marks::default());
        assert!(matches!(result, Err(ApiError::Hint(_))));
        assert_eq!(
            message(result),
            "no hint: the solution does not solve the puzzle"
        );
    }
}

// ----- solve_puzzle and rate_puzzle -----

#[test]
fn a_puzzle_is_solved_if_it_has_one_solution() {
    for compact in [EXPERT, UNRATED, LONG] {
        let puzzle = puzzle(compact);
        let solution = unique_solution(&puzzle).unwrap();
        assert_eq!(solve_puzzle(&puzzle), SolveResult::Unique { solution });
    }
    let made = generate_puzzle(8, 3, Some("master")).unwrap();
    let solution = made.solution;
    assert_eq!(solve_puzzle(&made.puzzle), SolveResult::Unique { solution });
}

#[test]
fn no_solution_and_several_are_told_apart() {
    let open = |n: usize, first: Option<u8>| {
        let mut counts = vec![None; n - 1];
        counts[0] = first;
        Puzzle::from_ids(n, &[], &[], &counts, &vec![None; n - 1]).unwrap()
    };
    assert_eq!(solve_puzzle(&open(4, None)), SolveResult::Several);
    assert_eq!(solve_puzzle(&open(10, None)), SolveResult::Several);
    // Nothing leaves the first column.
    assert_eq!(solve_puzzle(&open(4, Some(0))), SolveResult::None);
    // More dark cells than light ones.
    assert_eq!(solve_puzzle(&open(5, None)), SolveResult::None);
}

/// Without a limit this takes half a minute in a release build, and the answer would
/// be another one: the board has solutions.
#[test]
fn a_long_search_is_given_up() {
    let busy = puzzle(BUSY);
    assert_eq!(solve_puzzle(&busy), SolveResult::Unknown);
    let OutOfNodes(found) = solve_within(&busy, 2, MAX_NODES).unwrap_err();
    assert_eq!(found.nodes, MAX_NODES);
}

/// The limit decides between an answer and none, so the README names it and this
/// test holds it there.
#[test]
fn the_limit_is_where_the_readme_says() {
    for ((nodes, compact), answer) in [
        (BELOW, SolveResult::Several),
        (ABOVE, SolveResult::Unknown),
        (ABOVE_ON_9, SolveResult::Unknown),
    ] {
        let puzzle = puzzle(compact);
        let found = solve_within(&puzzle, 2, 10_000).unwrap();
        assert_eq!((found.solutions.len(), found.nodes), (2, nodes));
        assert_eq!(solve_puzzle(&puzzle), answer, "{nodes} nodes");
    }
}

/// Of 12 500 generated puzzles this one took the search longest, 1515 nodes. The limit
/// has room for three times as many.
#[test]
fn the_limit_leaves_room_for_the_puzzles_of_the_generator() {
    let made = generate_puzzle(11, 304, Some("master")).unwrap();
    let found = solve_within(&made.puzzle, 2, MAX_NODES / 3).unwrap();
    assert_eq!(found.solutions, [made.solution]);
    assert!(found.nodes > 1000, "{} nodes", found.nodes);
}

#[test]
fn ratings_are_those_of_the_solver() {
    for difficulty in Difficulty::ALL {
        let puzzle = generate_puzzle(6, 11, Some(difficulty.as_str()))
            .unwrap()
            .puzzle;
        assert_eq!(rate_puzzle(&puzzle).difficulty, Some(difficulty));
        assert_eq!(rating(&puzzle), Some(difficulty));
    }
    assert_eq!(rate_puzzle(&puzzle(UNRATED)).difficulty, None);
}

// ----- JSON -----

/// Reads each kind of argument from the text of another one or from no JSON at all.
#[test]
fn text_that_is_not_the_wire_form_is_an_error() {
    let puzzle = |text: &str| message(from_json::<Puzzle>(Argument::Puzzle, text));
    let solution = |text: &str| message(from_json::<Solution>(Argument::Solution, text));
    let board = |text: &str| message(from_json::<Marks>(Argument::Board, text));

    assert_eq!(
        puzzle(""),
        "wrong puzzle: EOF while parsing a value at line 1 column 0"
    );
    assert_eq!(
        solution(r#"{"n":2,"lines":[0,1"#),
        "wrong solution: EOF while parsing a list at line 1 column 19"
    );
    assert_eq!(
        board(r#"{"lines":[],"crosses":[]} x"#),
        "wrong board: trailing characters at line 1 column 27"
    );
    assert_eq!(
        board(r#"{"lines":[1],"cross":[]}"#),
        "wrong board: missing field `crosses` at line 1 column 24"
    );
    assert!(board(r#"{"lines":[-1],"crosses":[]}"#).starts_with("wrong board: invalid value"));
    assert!(puzzle("null").starts_with(
        "wrong puzzle: invalid type: null, \
         expected a puzzle: an object with `n`, `black`, `walls`, `vertical` and `horizontal`"
    ));

    // The fields by position. A puzzle has one form.
    let sequence = |argument: &str| format!("wrong {argument}: invalid type: sequence, expected");
    assert!(puzzle("[4,[],[],[2,null,2],[null,null,2]]").starts_with(&sequence("puzzle")));
    assert!(solution("[2,[0,1,2,3]]").starts_with(&sequence("solution")));
    assert!(board("[[],[]]").starts_with(&sequence("board")));

    // JSON of the right shape that is no puzzle, and no loop.
    let sized = |n: usize, vertical: &str| {
        puzzle(&format!(
            r#"{{"n":{n},"black":[],"walls":[],"vertical":{vertical},"horizontal":[null]}}"#
        ))
    };
    for n in [0, 1, 17, usize::MAX] {
        assert!(
            sized(n, "[null]").contains("size"),
            "{}",
            sized(n, "[null]")
        );
    }
    let odd = sized(2, "[1]");
    assert!(
        odd.starts_with("wrong puzzle: ") && odd.contains('1'),
        "{odd}"
    );
    let gap = solution(r#"{"n":2,"lines":[0,1,2]}"#);
    assert!(gap.starts_with("wrong solution: "), "{gap}");
}

#[test]
fn what_is_written_is_read_again() {
    let made = generate_puzzle(6, 5, None).unwrap();
    let marks = marks(&made.puzzle, 9);
    let puzzle: Puzzle = from_json(Argument::Puzzle, &to_json(&made.puzzle)).unwrap();
    let solution: Solution = from_json(Argument::Solution, &to_json(&made.solution)).unwrap();
    let board: Marks = from_json(Argument::Board, &to_json(&marks)).unwrap();
    assert_eq!(
        (puzzle, solution, board),
        (made.puzzle, made.solution, marks)
    );
}

#[test]
fn results_have_these_fields() {
    let made = generate_puzzle(4, 3, Some("easy")).unwrap();
    let (puzzle, solution) = (to_json(&made.puzzle), to_json(&made.solution));
    assert_eq!(
        to_json(&made),
        format!(
            r#"{{"puzzle":{puzzle},"solution":{solution},"difficulty":"easy","exact":true,"attempts":1,"version":{GENERATOR_VERSION}}}"#
        )
    );
    let solution = made.solution;
    let solved: Value = serde_json::from_str(&to_json(&SolveResult::Unique { solution })).unwrap();
    assert_eq!(solved["status"], "unique");
    assert_eq!(solved["solution"]["n"], 4);
    assert_eq!(to_json(&SolveResult::None), r#"{"status":"none"}"#);
    assert_eq!(to_json(&SolveResult::Several), r#"{"status":"several"}"#);
    assert_eq!(to_json(&SolveResult::Unknown), r#"{"status":"unknown"}"#);
    assert_eq!(
        to_json(&rate_puzzle(&support::puzzle(UNRATED))),
        r#"{"difficulty":null}"#
    );
}
