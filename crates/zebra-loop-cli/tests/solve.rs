//! `zebra-loop solve`, and how a puzzle is read.

mod common;

use std::io::Write;

use common::{PUZZLE, Run, beyond_techniques, command, open, puzzle, run, stuck_without_solution};
use zebra_loop_core::{Puzzle, Solution};
use zebra_loop_solver::exact::{solve, unique_solution};
use zebra_loop_solver::logic::{Outcome, describe, trace};

const NONE: &str = "the puzzle has no solution";
const SEVERAL: &str = "the puzzle has more than one solution";
const BEYOND: &str = "the puzzle has one solution, but the techniques do not reach it";
const NOT_DECIDED: &str =
    "not decided whether there is one solution: the search was given up after";

/// A 4×4 puzzle with exactly two solutions.
fn two_solutions() -> Puzzle {
    let counts = [None, Some(4), None];
    let puzzle = Puzzle::from_ids(4, &[], &[], &[None; 3], &counts).unwrap();
    assert_eq!(solve(&puzzle, 9).solutions.len(), 2);
    puzzle
}

/// A 2×2 board that the loop would have to cross from left to right, with the count
/// 0 between the columns.
fn contradiction() -> Puzzle {
    let puzzle = Puzzle::from_ids(2, &[], &[], &[Some(0)], &[None]).unwrap();
    assert_eq!(trace(&puzzle).outcome, Outcome::Contradiction);
    puzzle
}

fn side_list(solution: &Solution) -> String {
    let ids: Vec<String> = solution.lines().map(|side| side.to_string()).collect();
    ids.join(",")
}

/// Asserts that the run printed something and then failed.
fn fails_after_output(run: &Run, code: i32, message: &str) {
    assert_eq!(run.code, code, "{run:?}");
    assert_eq!(run.stderr, format!("error: {message}\n"));
    assert!(!run.stdout.is_empty());
}

#[test]
fn the_solution_is_printed_in_every_format() {
    let puzzle = puzzle();
    let solution = unique_solution(&puzzle).unwrap();
    let art = format!("{}\n", solution.over(&puzzle));
    let compact = format!("{}\n", side_list(&solution));
    let json = format!("{}\n", serde_json::to_string(&solution).unwrap());
    for (format, expected) in [("art", &art), ("compact", &compact), ("json", &json)] {
        let run = run(&["solve", "--format", format], PUZZLE);
        assert_eq!(run.stderr, "");
        assert_eq!(&run.ok(), expected);
    }
    assert_eq!(run(&["solve"], PUZZLE).ok(), art);
}

#[test]
fn a_puzzle_is_read_from_a_file_or_from_standard_input() {
    let expected = run(&["solve"], PUZZLE).ok();
    assert_eq!(run(&["solve", "puzzle.txt"], "").ok(), expected);
    // The file wins, so what comes in otherwise does not matter.
    assert_eq!(run(&["solve", "puzzle.txt"], "nonsense").ok(), expected);
}

#[test]
fn whatever_generate_prints_can_be_read() {
    for format in ["art", "compact", "json"] {
        for solution in [&[][..], &["--solution"]] {
            for n in ["6", "10"] {
                let args = [
                    &["generate", "-n", n, "--seed", "5", "--format", format],
                    solution,
                ];
                let args = args.concat();
                let printed = run(&args, "").ok();
                // Only the JSON has the version of the generator, which is skipped.
                assert_eq!(printed.contains("version"), format == "json", "{args:?}");
                let json = run(
                    &["generate", "-n", n, "--seed", "5", "--format", "json"],
                    "",
                )
                .ok();
                let value: serde_json::Value = serde_json::from_str(&json).unwrap();
                let puzzle: Puzzle = serde_json::from_value(value["puzzle"].clone()).unwrap();
                let solution = unique_solution(&puzzle).unwrap();

                let solved = run(&["solve"], &printed).ok();
                assert_eq!(solved, format!("{}\n", solution.over(&puzzle)), "{args:?}");
                assert!(run(&["solve", "--logic"], &printed).ok().contains(&solved));
                let rated = run(&["rate"], &printed).ok();
                let difficulty = trace(&puzzle).difficulty.unwrap();
                assert!(rated.starts_with(&format!("difficulty: {difficulty} (")));
                let hint = run(&["hint"], &printed).ok();
                assert!(hint.starts_with("[two-open-sides] "), "{hint}");
            }
        }
    }
}

#[test]
fn line_ends_of_windows_and_blank_lines_do_not_matter() {
    let expected = run(&["solve"], PUZZLE).ok();
    let compact = puzzle().to_compact();
    let json = serde_json::to_string_pretty(&puzzle()).unwrap();
    for text in [PUZZLE, &compact, &json] {
        for text in [
            text.replace('\n', "\r\n"),
            format!("{text}\n\n  \n\n"),
            format!("\r\n\r\n{}\r\n\r\n", text.trim_end().replace('\n', "\r\n")),
        ] {
            assert_eq!(run(&["solve"], &text).ok(), expected, "{text:?}");
        }
    }
}

#[test]
fn the_steps_are_those_of_the_logic_solver() {
    for seed in ["1", "2", "3"] {
        let args = [
            "generate",
            "-n",
            "7",
            "--difficulty",
            "master",
            "--seed",
            seed,
        ];
        let art = run(&args, "").ok();
        let puzzle: Puzzle = art.parse().unwrap();
        let trace = trace(&puzzle);
        let printed = run(&["solve", "--logic"], &art).ok();
        let (steps, rest) = printed.split_once("\n\n").unwrap();
        assert_eq!(steps.lines().count(), trace.steps.len());
        for ((index, line), step) in steps.lines().enumerate().zip(&trace.steps) {
            let sentence = describe(step, &puzzle);
            let (number, text) = line.split_once(". ").unwrap();
            assert_eq!(number, format!("{:>2}", index + 1));
            assert_eq!(text, format!("[{}] {sentence}", step.technique.id()));
        }
        let solution = unique_solution(&puzzle).unwrap();
        let count = trace.steps.len();
        let end = format!(
            "{}\n\ndifficulty: master ({count} steps)\n",
            solution.over(&puzzle)
        );
        assert_eq!(rest, end);
        // The numbers are right-aligned on two columns.
        assert!((10..100).contains(&count), "{count}");
    }
}

#[test]
fn a_trace_is_printed_in_the_other_formats() {
    let puzzle = puzzle();
    let trace = trace(&puzzle);
    let json = format!("{}\n", serde_json::to_string(&trace).unwrap());
    let logic = |format| run(&["solve", "--logic", "--format", format], PUZZLE).ok();
    assert_eq!(logic("json"), json);
    // Only the board differs between these two.
    let solution = unique_solution(&puzzle).unwrap();
    let art = solution.over(&puzzle).to_string();
    assert_eq!(
        logic("compact"),
        logic("art").replace(&art, &side_list(&solution))
    );
}

#[test]
fn a_trace_that_gets_stuck_shows_how_far_it_came() {
    let puzzle = beyond_techniques();
    let compact = puzzle.to_compact();
    let trace = trace(&puzzle);
    assert_eq!((trace.outcome, trace.steps.len()), (Outcome::Stuck, 11));
    let logic = |format| run(&["solve", "--logic", "--format", format], &compact);

    let art = logic("art");
    fails_after_output(&art, 6, BEYOND);
    let end = "

  +---+---+---+---+---+
  | ┌   ╴   ╷   ╶   ┐ |
4 +   +   +   +   +   +
  | ╵   .   ╵   .   ╵ |
2 +   +   +   +   +   +
  | ╷   .   .   .   ╷ |
  +   +   +   + x +   +
  | │ x ╷   ╷ x ┌   ┘ |
4 +   +   +   +   +   +
  | └   ┘ x └   ┘   # |
  +---+---+---+---+---+

not solvable by the techniques (stuck after 11 steps)
";
    let steps = art.stdout.strip_suffix(end).unwrap();
    assert_eq!(steps.lines().count(), 11);

    let marks = logic("compact");
    fails_after_output(&marks, 6, BEYOND);
    let end = "

--lines 0,3,15,16,18,20,22,24,30,34,35,36,37,38 --crosses 12,14,17,33

not solvable by the techniques (stuck after 11 steps)
";
    assert_eq!(marks.stdout.strip_suffix(end), Some(steps));

    let json = logic("json");
    fails_after_output(&json, 6, BEYOND);
    assert_eq!(
        json.stdout,
        format!("{}\n", serde_json::to_string(&trace).unwrap())
    );

    // It has a solution all the same.
    let solution = unique_solution(&puzzle).unwrap();
    let expected = format!("{}\n", solution.over(&puzzle));
    assert_eq!(run(&["solve"], &compact).ok(), expected);
}

#[test]
fn a_puzzle_without_exactly_one_solution_is_refused() {
    for (puzzle, code, message, end) in [
        (two_solutions(), 4, SEVERAL, "stuck"),
        (open(6), 4, SEVERAL, "stuck"),
        (stuck_without_solution(), 3, NONE, "stuck"),
        (open(5), 3, NONE, "contradiction"),
        (contradiction(), 3, NONE, "contradiction"),
    ] {
        let text = puzzle.to_string();
        for format in ["art", "compact", "json"] {
            run(&["solve", "--format", format], &text).fails(code, message);
        }
        let logic = run(&["solve", "--logic"], &text);
        fails_after_output(&logic, code, message);
        let steps = trace(&puzzle).steps.len();
        let s = if steps == 1 { "" } else { "s" };
        let last = format!("not solvable by the techniques ({end} after {steps} step{s})");
        assert_eq!(logic.stdout.lines().last(), Some(&last[..]));
    }
}

#[test]
fn the_search_gives_up_after_the_limit() {
    // This puzzle takes some nodes. One less than it takes is not enough.
    let puzzle = Puzzle::from_compact("z1.6.AAAAAAA.AAAAAEASUAA.AAYADAAAAA").unwrap();
    let nodes = solve(&puzzle, 2).nodes;
    assert!(nodes > 2);
    let text = puzzle.to_string();
    let limited = |limit: u64, more: &[&str]| {
        let limit = limit.to_string();
        run(&[&["solve", "--limit", &limit], more].concat(), &text)
    };
    let solved = run(&["solve"], &text).ok();
    assert_eq!(limited(nodes, &[]).ok(), solved);
    assert_eq!(limited(0, &[]).ok(), solved);
    let found = solve(&puzzle, 1).nodes;
    let so_far = if found < nodes { "one" } else { "no" };
    let message = format!(
        "{NOT_DECIDED} {} nodes, with {so_far} solution found",
        nodes - 1
    );
    limited(nodes - 1, &[]).fails(5, &message);
    limited(1, &[]).fails(5, &format!("{NOT_DECIDED} 1 node, with no solution found"));

    // The techniques do not solve it, so with `--logic` the search says why.
    let logic = limited(nodes - 1, &["--logic"]);
    fails_after_output(&logic, 5, &message);
    fails_after_output(&limited(nodes, &["--logic"]), 6, BEYOND);
    // Where they do, there is nothing to search for.
    let easy = run(&["solve", "--logic", "--limit", "1"], PUZZLE);
    assert_eq!(easy, run(&["solve", "--logic"], PUZZLE));
}

#[test]
fn there_is_a_limit_by_default_and_none_with_0() {
    // Two solutions are found after some 60 000 nodes.
    let mut counts = [None; 9];
    counts[2] = Some(2);
    let puzzle = Puzzle::from_ids(10, &[], &[], &counts, &[None; 9]).unwrap();
    let text = puzzle.to_compact();
    let message = format!("{NOT_DECIDED} 20000 nodes, with no solution found");
    run(&["solve"], &text).fails(5, &message);
    run(&["solve", "--limit", "0"], &text).fails(4, SEVERAL);
}

#[test]
fn input_that_is_no_puzzle_is_refused() {
    let broken = PUZZLE.replace('#', "o");
    for (text, reason) in [
        ("", "the text is blank"),
        (" \n\n", "the text is blank"),
        (
            "hello",
            "line 1, column 1: expected the frame `+---+...---+`",
        ),
        (&broken, "line 7, column 13: expected a cell `.` or `#`"),
        ("z1.5", "expected 5 parts separated by `.`, found 2"),
        ("z9.5.A.A.A", "expected a text that starts with `z1.`"),
        ("{\"n\": 5}", "missing field `black`"),
        (
            "{\"n\": 5",
            "EOF while parsing an object at line 1 column 7",
        ),
    ] {
        for command in ["solve", "rate", "hint"] {
            run(&[command], text).fails(1, &format!("failed to parse puzzle: {reason}"));
        }
    }
    let twice = format!("{PUZZLE}\n{PUZZLE}");
    // A second drawing of the same puzzle is not a second puzzle.
    assert_eq!(run(&["solve"], &twice), run(&["solve"], PUZZLE));
    let other = format!("{PUZZLE}\n{}", open(5));
    let reason = "line 14, column 1: expected nothing after the frame";
    run(&["solve"], &other).fails(1, &format!("failed to parse puzzle: {reason}"));
}

#[test]
fn input_that_cannot_be_read_is_an_error() {
    for command in ["solve", "rate", "hint"] {
        let missing = run(&[command, "missing.txt"], PUZZLE);
        assert_eq!((missing.code, &missing.stdout[..]), (1, ""));
        let start = "error: cannot read missing.txt: ";
        assert!(missing.stderr.starts_with(start), "{}", missing.stderr);
        assert_eq!(missing.stderr.lines().count(), 1);
    }
    run(&["solve"], b"\xff\xfe+\0").fails(
        1,
        "cannot read standard input: stream did not contain valid UTF-8",
    );
}

#[test]
fn a_reader_that_stops_early_is_no_error() {
    let mut child = command(&["solve", "--logic"]).spawn().unwrap();
    drop(child.stdout.take());
    // The run waits for the puzzle, so nothing has been printed before this.
    child
        .stdin
        .take()
        .unwrap()
        .write_all(PUZZLE.as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert_eq!(String::from_utf8(output.stderr).unwrap(), "");
    assert_eq!(output.status.code(), Some(0));
}

/// How `solve --logic` ends if nobody reads its output.
fn code_without_a_reader(puzzle: &str) -> i32 {
    let mut child = command(&["solve", "--logic"]).spawn().unwrap();
    drop(child.stdout.take());
    child
        .stdin
        .take()
        .unwrap()
        .write_all(puzzle.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap().status.code().unwrap()
}

/// The output that fits the buffer of 8 KiB is written when the outcome is known. A
/// longer one meets the closed pipe before that.
#[test]
fn a_reader_that_stops_early_hides_the_outcome_behind_a_long_output() {
    // 10×10, with several solutions, and the solver takes many steps before it is stuck.
    let long = "{\"n\":10,\"black\":[6,7],\
                \"walls\":[7,17,26,55,101,104,117,132,134,140,162,171],\
                \"vertical\":[6,4,6,8,null,6,null,6,null],\
                \"horizontal\":[8,4,6,4,6,6,4,4,null]}";
    let read = run(&["solve", "--logic"], long);
    assert!(read.stdout.len() > 8192, "{} bytes", read.stdout.len());
    assert_eq!(read.code, 4);
    assert_eq!(code_without_a_reader(long), 0);

    let short = two_solutions().to_string();
    let read = run(&["solve", "--logic"], &short);
    assert!(read.stdout.len() < 8192, "{} bytes", read.stdout.len());
    assert_eq!(read.code, 4);
    assert_eq!(code_without_a_reader(&short), 4);
}

#[test]
#[cfg(target_os = "linux")]
fn messages_that_cannot_be_written_leave_the_exit_code() {
    for (args, code) in [
        (&["solve", "missing.txt"][..], 1),
        (&["solve", "--limit", "1", "puzzle.txt"], 5),
        (&["rate", "beyond.txt"], 6),
        (&["generate", "-n", "5", "--terrain", "scattered-2"], 1),
    ] {
        let full = std::fs::File::create("/dev/full").unwrap();
        let output = command(args).stderr(full).output().unwrap();
        assert_eq!(output.status.code(), Some(code), "{args:?}");
        let printed = String::from_utf8(output.stdout).unwrap();
        assert_eq!(printed, run(args, "").stdout, "{args:?}");
    }
}

#[test]
#[cfg(target_os = "linux")]
fn output_that_cannot_be_written_is_an_error() {
    let beyond = beyond_techniques().to_string();
    let without_solution = stuck_without_solution().to_string();
    let two = two_solutions().to_string();
    // The codes with which these runs end if the output can be written.
    for (args, puzzle, code) in [
        (&["solve"][..], PUZZLE, 0),
        (&["solve", "--logic"], PUZZLE, 0),
        (&["solve", "--logic"], &without_solution, 3),
        (&["solve", "--logic", "--format", "json"], &two, 4),
        (&["solve", "--logic", "--limit", "1"], &beyond, 5),
        (&["solve", "--logic"], &beyond, 6),
        (&["rate"], &beyond, 6),
    ] {
        assert_eq!(run(args, puzzle).code, code, "{args:?}");
        let full = std::fs::File::create("/dev/full").unwrap();
        let mut child = command(args).stdout(full).spawn().unwrap();
        let mut stdin = child.stdin.take().unwrap();
        stdin.write_all(puzzle.as_bytes()).unwrap();
        drop(stdin);
        let output = child.wait_with_output().unwrap();
        let message = String::from_utf8(output.stderr).unwrap();
        assert!(
            message.starts_with("error: cannot write the output: ") && message.lines().count() == 1,
            "{args:?}: {message}"
        );
        assert_eq!(output.status.code(), Some(1), "{args:?}");
    }
}
