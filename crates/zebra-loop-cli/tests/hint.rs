//! `zebra-loop hint`.

mod common;

use common::{PUZZLE, beyond_techniques, open, puzzle, run};
use zebra_loop_core::{Board, Marks, Puzzle, SideId, Solution};
use zebra_loop_solver::exact::unique_solution;
use zebra_loop_solver::logic::{Hint, describe, hint};

/// The hint of the library for these marks.
fn expected(puzzle: &Puzzle, lines: &[SideId], crosses: &[SideId]) -> Hint {
    let marks = Marks {
        lines: lines.to_vec(),
        crosses: crosses.to_vec(),
    };
    let board = Board::from_marks(puzzle, &marks).unwrap();
    hint(puzzle, &unique_solution(puzzle).unwrap(), &board).unwrap()
}

/// Follows the hints of the binary from an empty board on, by adding the options
/// that it prints to those of the next call. Returns the first line of each hint.
fn follow(puzzle: &Puzzle) -> Vec<String> {
    let text = puzzle.to_string();
    let mut args = vec!["hint".to_string()];
    let mut hints = Vec::new();
    loop {
        let args_now: Vec<&str> = args.iter().map(String::as_str).collect();
        let printed = run(&args_now, &text).ok();
        let mut lines = printed.lines();
        hints.push(lines.next().unwrap().to_string());
        let Some(options) = lines.next() else {
            return hints;
        };
        assert_eq!(lines.next(), None);
        args.extend(options.split(' ').map(String::from));
    }
}

#[test]
fn following_the_hints_solves_the_puzzle() {
    let hints = follow(&puzzle());
    assert_eq!(hints.last().unwrap(), "The loop is complete.");
    let Hint::Step(first) = expected(&puzzle(), &[], &[]) else {
        panic!("there is a step on an empty board");
    };
    let sentence = describe(&first, &puzzle());
    assert_eq!(hints[0], format!("[two-open-sides] {sentence}"));
    assert!(hints.iter().any(|hint| hint.starts_with("[line-colours] ")));
}

#[test]
fn a_line_is_revealed_where_the_techniques_end() {
    let puzzle = beyond_techniques();
    let hints = follow(&puzzle);
    assert_eq!(hints.last().unwrap(), "The loop is complete.");
    // The marks after the 11 steps of the trace are those that `solve` prints.
    let text = puzzle.to_string();
    let stuck = run(&["solve", "--logic", "--format", "compact"], &text).stdout;
    let options = stuck.lines().find(|line| line.starts_with("--")).unwrap();
    let args: Vec<&str> = ["hint"].into_iter().chain(options.split(' ')).collect();
    let revealed = run(&args, &text).ok();
    let sentence = "No technique has a step here, but the solution has a line between ";
    assert_eq!(revealed.lines().next(), Some(&hints[11][..]));
    let cells = hints[11].strip_prefix(sentence).unwrap();

    let ids = |list: &str| {
        list.split(',')
            .map(|id| id.parse().unwrap())
            .collect::<Vec<_>>()
    };
    let Hint::Reveal { side, .. } = expected(&puzzle, &ids(args[2]), &ids(args[4])) else {
        panic!("no technique has a step");
    };
    assert_eq!(
        revealed.lines().nth(1),
        Some(&format!("--lines {side}")[..])
    );
    let grid = puzzle.grid();
    let (a, b) = grid.side_cells(side);
    let name = |cell| {
        let (r, c) = grid.cell_rc(cell);
        format!("r{}c{}", r + 1, c + 1)
    };
    assert_eq!(cells, format!("{} and {}.", name(a), name(b)));
}

#[test]
fn wrong_marks_are_named() {
    let solution: Solution = unique_solution(&puzzle()).unwrap();
    // The loop crosses side 0 and not side 1.
    assert!(solution.has_line(0) && !solution.has_line(1));
    let hint = run(&["hint", "--lines", "1", "--crosses", "0"], PUZZLE);
    assert_eq!(
        hint.ok(),
        "The cross between r1c1 and r1c2 is wrong (side 0).\n\
         The line between r1c2 and r1c3 is wrong (side 1).\n"
    );
    // A mark that is right is not mentioned.
    let hint = run(&["hint", "--lines", "0,1"], PUZZLE);
    assert_eq!(
        hint.ok(),
        "The line between r1c2 and r1c3 is wrong (side 1).\n"
    );
}

#[test]
fn hints_are_printed_as_json() {
    let puzzle = puzzle();
    let solution = unique_solution(&puzzle).unwrap();
    let all: Vec<SideId> = solution.lines().collect();
    let list = |sides: &[SideId]| {
        let ids: Vec<String> = sides.iter().map(|side| side.to_string()).collect();
        ids.join(",")
    };
    let mut kinds = Vec::new();
    for (lines, crosses) in [
        (vec![], vec![]),
        (vec![0], vec![1]),
        (vec![1], vec![2]),
        (all, vec![]),
    ] {
        let mut args = vec!["hint", "--format", "json"];
        let (line_ids, cross_ids) = (list(&lines), list(&crosses));
        if !lines.is_empty() {
            args.extend(["--lines", &line_ids]);
        }
        if !crosses.is_empty() {
            args.extend(["--crosses", &cross_ids]);
        }
        let json = run(&args, PUZZLE).ok();
        let hint = expected(&puzzle, &lines, &crosses);
        assert_eq!(json, format!("{}\n", serde_json::to_string(&hint).unwrap()));
        let value: serde_json::Value = serde_json::from_str(&json).unwrap();
        kinds.push(value["kind"].as_str().unwrap().to_string());
    }
    assert_eq!(kinds, ["step", "step", "mistakes", "solved"]);
}

#[test]
fn marks_that_do_not_fit_are_refused() {
    let given = "side 13 is a wall or belongs to a black cell and stays a cross";
    for (args, message) in [
        (["--lines", "40"], "side 40 is not on the board"),
        (["--crosses", "1,40"], "side 40 is not on the board"),
        (["--lines", "13"], given),
        (["--lines", "3,3"], "side 3 is marked twice"),
    ] {
        run(&["hint", args[0], args[1]], PUZZLE).fails(1, message);
    }
    run(&["hint", "--lines", "3", "--crosses", "3"], PUZZLE).fails(1, "side 3 is marked twice");
    for ids in ["x", "1,,2", "-1", "1 2"] {
        let list = format!("--lines={ids}");
        assert_eq!(run(&["hint", &list], PUZZLE).code, 2, "{ids}");
    }
}

#[test]
fn a_hint_takes_a_puzzle_with_one_solution() {
    let hint = |puzzle: Puzzle| run(&["hint"], puzzle.to_string());
    hint(open(4)).fails(4, "the puzzle has more than one solution");
    hint(open(5)).fails(3, "the puzzle has no solution");
    let mut counts = [None; 9];
    counts[4] = Some(2);
    let long = Puzzle::from_ids(10, &[], &[], &counts, &[None; 9]).unwrap();
    hint(long).fails(
        5,
        "not decided whether there is one solution: \
         the search was given up after 20000 nodes, with no solution found",
    );
}
