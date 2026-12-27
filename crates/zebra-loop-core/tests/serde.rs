//! The serde forms, as JSON, and the test vectors of the compact form that other
//! implementations of it are tested against.

#![cfg(feature = "serde")]

mod common;

use std::path::PathBuf;

use serde_json::{Value, json};
use zebra_loop_core::{Board, Difficulty, Line, Mark, Marks, Puzzle, Solution};

const PUZZLE: &str = r#"{"n":8,"black":[3,50],"walls":[12,77],"vertical":[4,null,6,null,2,8,null],"horizontal":[2,6,4,null,null,null,4]}"#;

#[test]
fn a_puzzle_has_the_documented_json() {
    let vertical = [Some(4), None, Some(6), None, Some(2), Some(8), None];
    let horizontal = [Some(2), Some(6), Some(4), None, None, None, Some(4)];
    let puzzle = Puzzle::from_ids(8, &[3, 50], &[12, 77], &vertical, &horizontal).unwrap();
    assert_eq!(serde_json::to_string(&puzzle).unwrap(), PUZZLE);
    assert_eq!(serde_json::from_str::<Puzzle>(PUZZLE).unwrap(), puzzle);
    // The same puzzle, read from a text with its ids and its fields in another order.
    let shuffled = r#"{"horizontal":[2,6,4,null,null,null,4],"vertical":[4,null,6,null,2,8,null],"walls":[77,12],"black":[50,3],"n":8}"#;
    let same: Puzzle = serde_json::from_str(shuffled).unwrap();
    assert_eq!(same, puzzle);
    assert_eq!(serde_json::to_string(&same).unwrap(), PUZZLE);
}

#[test]
fn a_solution_has_the_documented_json() {
    let text = r#"{"n":3,"lines":[0,1,4,5,6,8,9,11]}"#;
    let solution: Solution = serde_json::from_str(text).unwrap();
    assert_eq!(solution.cycle(), [0, 1, 2, 5, 8, 7, 6, 3]);
    assert!(solution.is_black(4));
    assert_eq!(serde_json::to_string(&solution).unwrap(), text);
    // The same loop, read from another text.
    let shuffled = r#"{"lines":[11,0,9,1,8,4,6,5],"n":3}"#;
    let same: Solution = serde_json::from_str(shuffled).unwrap();
    assert_eq!(same, solution);
    assert_eq!(serde_json::to_string(&same).unwrap(), text);
}

#[test]
fn marks_have_the_documented_json() {
    let puzzle: Puzzle = serde_json::from_str(PUZZLE).unwrap();
    let text = r#"{"lines":[0,8],"crosses":[5,9]}"#;
    let marks: Marks = serde_json::from_str(text).unwrap();
    let board = Board::from_marks(&puzzle, &marks).unwrap();
    assert_eq!(serde_json::to_string(&board.marks()).unwrap(), text);
    // The same marks, read from a text with their ids and their fields in another order.
    let shuffled = r#"{"crosses":[9,5],"lines":[8,0]}"#;
    let same: Marks = serde_json::from_str(shuffled).unwrap();
    let same = Board::from_marks(&puzzle, &same).unwrap();
    assert_eq!(same, board);
    assert_eq!(serde_json::to_string(&same.marks()).unwrap(), text);
    // A cross on a given is read and not written: side 12 carries a wall.
    let with_given: Marks = serde_json::from_str(r#"{"lines":[0,8],"crosses":[5,9,12]}"#).unwrap();
    let same = Board::from_marks(&puzzle, &with_given).unwrap();
    assert_eq!(same, board);
    assert_eq!(serde_json::to_string(&same.marks()).unwrap(), text);
    let line_on_given: Marks = serde_json::from_str(r#"{"lines":[0,8,12],"crosses":[]}"#).unwrap();
    assert!(Board::from_marks(&puzzle, &line_on_given).is_err());
}

#[test]
fn a_single_mark_has_the_documented_json() {
    for (mark, text) in [
        (Mark::Unknown, r#""unknown""#),
        (Mark::Line, r#""line""#),
        (Mark::Cross, r#""cross""#),
    ] {
        assert_eq!(serde_json::to_string(&mark).unwrap(), text);
        assert_eq!(serde_json::from_str::<Mark>(text).unwrap(), mark);
    }
    for wrong in [r#""Line""#, r#""wall""#, "1", "null"] {
        assert!(serde_json::from_str::<Mark>(wrong).is_err(), "{wrong}");
    }
}

#[test]
fn a_grid_line_has_the_documented_json() {
    for (vertical, index, text) in [
        (true, 3, r#"{"vertical":true,"index":3}"#),
        (false, 1, r#"{"vertical":false,"index":1}"#),
    ] {
        let line = Line { vertical, index };
        assert_eq!(serde_json::to_string(&line).unwrap(), text);
        assert_eq!(serde_json::from_str::<Line>(text).unwrap(), line);
    }
    for wrong in [
        r#"{"vertical":true}"#,
        r#"{"index":3}"#,
        r#"{"vertical":1,"index":3}"#,
        r#"{"vertical":true,"index":-1}"#,
    ] {
        assert!(serde_json::from_str::<Line>(wrong).is_err(), "{wrong}");
    }
}

#[test]
fn difficulties_have_the_documented_json() {
    // The names are written out: a level that is renamed everywhere passes the loop.
    assert_eq!(
        serde_json::to_string(&Difficulty::ALL).unwrap(),
        r#"["easy","medium","hard","expert","master"]"#
    );
    for level in Difficulty::ALL {
        let text = serde_json::to_string(&level).unwrap();
        assert_eq!(text, format!("\"{level}\""));
        assert_eq!(serde_json::from_str::<Difficulty>(&text).unwrap(), level);
    }
    assert!(serde_json::from_str::<Difficulty>("\"Easy\"").is_err());
}

#[test]
fn random_puzzles_round_trip() {
    for puzzle in common::random_puzzles() {
        let text = serde_json::to_string(&puzzle).unwrap();
        assert_eq!(serde_json::from_str::<Puzzle>(&text).unwrap(), puzzle);
    }
}

#[test]
fn loops_round_trip() {
    for solution in common::all_loops(6, &[false; 36]) {
        let text = serde_json::to_string(&solution).unwrap();
        assert_eq!(serde_json::from_str::<Solution>(&text).unwrap(), solution);
    }
}

#[test]
fn invalid_puzzles_are_refused_with_the_reason() {
    let valid: Value = serde_json::from_str(PUZZLE).unwrap();
    let cases = [
        ("n", json!(17), "board size 17 is not in 2..=16"),
        ("n", json!(-1), "invalid value: integer `-1`"),
        ("black", json!([3, 64]), "cell 64 is not on the board"),
        ("black", json!([3, 3]), "cell 3 is listed twice"),
        ("walls", json!([112]), "side 112 is not on the board"),
        ("walls", json!([1, 1]), "side 1 is listed twice"),
        ("vertical", json!([2]), "1 vertical counts for 7"),
        ("horizontal", json!([]), "0 horizontal counts for 7"),
        (
            "vertical",
            json!([null, null, 3, null, null, null, null]),
            "the count 3 of vertical line 3 is odd",
        ),
        (
            "horizontal",
            json!([10, null, null, null, null, null, null]),
            "the count 10 of horizontal line 1 is larger than 8",
        ),
        (
            "horizontal",
            json!([256, null, null, null, null, null, null]),
            "invalid value: integer `256`",
        ),
    ];
    for (key, value, reason) in cases {
        let mut puzzle = valid.clone();
        puzzle[key] = value;
        let error = serde_json::from_value::<Puzzle>(puzzle)
            .unwrap_err()
            .to_string();
        assert!(error.contains(reason), "{error}");
    }
    for key in ["n", "black", "walls", "vertical", "horizontal"] {
        let mut puzzle = valid.clone();
        puzzle.as_object_mut().unwrap().remove(key);
        let error = serde_json::from_value::<Puzzle>(puzzle)
            .unwrap_err()
            .to_string();
        assert_eq!(error, format!("missing field `{key}`"));
    }
}

#[test]
fn invalid_solutions_are_refused_with_the_reason() {
    let cases = [
        (
            json!({"n": 1, "lines": []}),
            "board size 1 is not in 2..=16",
        ),
        (
            json!({"n": 2, "lines": [0, 1, 2, 4]}),
            "side 4 is not on the board",
        ),
        (json!({"n": 2, "lines": [0, 0]}), "side 0 is listed twice"),
        (
            json!({"n": 2, "lines": [0, 1, 2]}),
            "cell 1 has 1 lines instead of 2",
        ),
        (json!({"n": 2, "lines": []}), "the board has no open cell"),
        (
            // Rings in two opposite corners.
            json!({"n": 4, "lines": [0, 3, 12, 13, 8, 11, 22, 23]}),
            "more than one loop: the first one covers 4 of 8 open cells",
        ),
    ];
    for (value, reason) in cases {
        let error = serde_json::from_value::<Solution>(value).unwrap_err();
        assert_eq!(error.to_string(), reason);
    }
}

/// Reads `form` with another field added, and then without each of its own.
fn assert_only_missing_fields_are_noticed<T>(form: Value)
where
    T: serde::de::DeserializeOwned + PartialEq + std::fmt::Debug,
{
    let plain: T = serde_json::from_value(form.clone()).unwrap();
    let mut extended = form.clone();
    extended["wals"] = json!([1, 2]);
    assert_eq!(serde_json::from_value::<T>(extended).unwrap(), plain);
    for key in form.as_object().unwrap().keys() {
        let mut renamed = form.clone();
        let fields = renamed.as_object_mut().unwrap();
        let value = fields.remove(key).unwrap();
        fields.insert(format!("{key}s"), value);
        let error = serde_json::from_value::<T>(renamed).unwrap_err();
        assert_eq!(error.to_string(), format!("missing field `{key}`"));
    }
}

#[test]
fn unknown_fields_are_ignored_and_missing_ones_refused() {
    assert_only_missing_fields_are_noticed::<Puzzle>(serde_json::from_str(PUZZLE).unwrap());
    assert_only_missing_fields_are_noticed::<Solution>(json!({"n": 2, "lines": [0, 1, 2, 3]}));
    assert_only_missing_fields_are_noticed::<Marks>(json!({"lines": [0], "crosses": [1]}));
    assert_only_missing_fields_are_noticed::<Line>(json!({"vertical": true, "index": 3}));
}

/// One value has one form: an array with the fields by position is not read, and
/// neither is anything else that is no object. The error says what is.
#[test]
fn only_an_object_is_read() {
    fn error<T: serde::de::DeserializeOwned>(text: &str) -> String {
        let error = |result: serde_json::Result<T>| result.err().unwrap().to_string();
        let message = error(serde_json::from_str(text));
        // The same as a part of a value that has been read already, without the place.
        let value = serde_json::from_str(text).unwrap();
        assert!(message.starts_with(&error(serde_json::from_value(value))));
        message
    }
    let puzzle = "a puzzle: an object with `n`, `black`, `walls`, `vertical` and `horizontal`";
    let solution = "a solution: an object with `n` and `lines`";
    let marks = "the marks of a board: an object with `lines` and `crosses`";
    let line = "a grid line: an object with `vertical` and `index`";
    for (message, expected) in [
        (error::<Puzzle>("[2,[],[],[null],[null]]"), puzzle),
        (error::<Solution>("[2,[0,1,2,3]]"), solution),
        (error::<Marks>("[[],[]]"), marks),
        (error::<Line>("[true,3]"), line),
    ] {
        let start = format!("invalid type: sequence, expected {expected} at line 1 ");
        assert!(message.starts_with(&start), "{message}");
    }
    for (text, found) in [
        ("null", "null"),
        ("5", "integer `5`"),
        (r#""z1""#, r#"string "z1""#),
    ] {
        for (message, expected) in [
            (error::<Puzzle>(text), puzzle),
            (error::<Solution>(text), solution),
            (error::<Marks>(text), marks),
            (error::<Line>(text), line),
        ] {
            let start = format!("invalid type: {found}, expected {expected} at line 1 ");
            assert!(message.starts_with(&start), "{message}");
        }
    }
}

// ----- vectors of the compact form -----

fn vectors_file() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/data/compact.json")
}

/// The file is what the code produces. A `compact` that differs beside the same
/// `puzzle` means that puzzles shared before could no longer be read: that needs
/// a new version of the form. A difference in a `puzzle` alone is a change of the
/// JSON. After any change that is meant, write the file again with the example
/// `compact_vectors`.
#[test]
fn compact_vectors_are_what_the_code_produces() {
    let file = std::fs::read_to_string(vectors_file()).unwrap();
    assert_eq!(file, common::vectors::vectors());
}

#[test]
fn compact_vectors_are_read_as_their_puzzles() {
    let file = std::fs::read_to_string(vectors_file()).unwrap();
    let vectors: Vec<Value> = serde_json::from_str(&file).unwrap();
    assert_eq!(vectors.len(), 20);
    for vector in vectors {
        let puzzle: Puzzle = serde_json::from_value(vector["puzzle"].clone()).unwrap();
        let compact = vector["compact"].as_str().unwrap();
        assert_eq!(Puzzle::from_compact(compact), Ok(puzzle), "{compact}");
    }
}
