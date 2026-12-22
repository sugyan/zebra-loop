//! The serde forms, as JSON, and the test vectors of the compact form that other
//! implementations of it are tested against.

#![cfg(feature = "serde")]

mod common;

use std::path::PathBuf;

use serde_json::{Value, json};
use zebra_loop_core::{Board, Difficulty, Marks, Puzzle, Rng64, Solution};

const PUZZLE: &str = r#"{"n":8,"black":[3,50],"walls":[12,77],"vertical":[4,null,6,null,2,8,null],"horizontal":[2,6,4,null,null,null,4]}"#;

#[test]
fn a_puzzle_has_the_documented_json() {
    let vertical = [Some(4), None, Some(6), None, Some(2), Some(8), None];
    let horizontal = [Some(2), Some(6), Some(4), None, None, None, Some(4)];
    let puzzle = Puzzle::from_ids(8, &[3, 50], &[12, 77], &vertical, &horizontal).unwrap();
    assert_eq!(serde_json::to_string(&puzzle).unwrap(), PUZZLE);
    assert_eq!(serde_json::from_str::<Puzzle>(PUZZLE).unwrap(), puzzle);
}

#[test]
fn a_solution_has_the_documented_json() {
    let text = r#"{"n":3,"lines":[0,1,4,5,6,8,9,11]}"#;
    let solution: Solution = serde_json::from_str(text).unwrap();
    assert_eq!(solution.cycle(), [0, 1, 2, 5, 8, 7, 6, 3]);
    assert!(solution.is_black(4));
    assert_eq!(serde_json::to_string(&solution).unwrap(), text);
}

#[test]
fn marks_have_the_documented_json() {
    let puzzle: Puzzle = serde_json::from_str(PUZZLE).unwrap();
    let text = r#"{"lines":[0,8],"crosses":[5]}"#;
    let marks: Marks = serde_json::from_str(text).unwrap();
    let board = Board::from_marks(&puzzle, &marks).unwrap();
    assert_eq!(serde_json::to_string(&board.marks()).unwrap(), text);
}

#[test]
fn difficulties_have_the_documented_json() {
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

// ----- vectors of the compact form -----

fn vectors_file() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/data/compact.json")
}

/// The vectors: the example, the extremes of the smallest and the largest board,
/// and random puzzles of all kinds of sizes.
fn vectors() -> String {
    let all = |n: usize, black: bool, walls: bool, count: Option<u8>| {
        let sides = 2 * n * (n - 1);
        Puzzle::new(
            n,
            vec![black; n * n],
            vec![walls; sides],
            vec![count; 2 * (n - 1)],
        )
        .unwrap()
    };
    let mut puzzles = vec![common::example()];
    for n in [2, 16] {
        puzzles.push(all(n, false, false, None));
        puzzles.push(all(n, true, true, Some(n as u8)));
    }
    let mut rng = Rng64::new(6);
    puzzles.extend((2..=16).map(|n| common::random_puzzle(n, &mut rng)));
    let lines: Vec<String> = puzzles
        .iter()
        .map(|puzzle| {
            let compact = serde_json::to_string(&puzzle.to_compact()).unwrap();
            let puzzle = serde_json::to_string(puzzle).unwrap();
            format!(r#"  {{ "compact": {compact}, "puzzle": {puzzle} }}"#)
        })
        .collect();
    format!("[\n{}\n]\n", lines.join(",\n"))
}

/// The file is what the code produces. A difference means that puzzles shared
/// before could no longer be read: that needs a new version of the form. After a
/// change of the vectors themselves, write the file again with
/// `cargo test -p zebra-loop-core --features serde -- --ignored write_compact_vectors`.
#[test]
fn compact_vectors_are_what_the_code_produces() {
    let file = std::fs::read_to_string(vectors_file()).unwrap();
    assert_eq!(file, vectors());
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

#[test]
#[ignore = "writes tests/data/compact.json"]
fn write_compact_vectors() {
    std::fs::write(vectors_file(), vectors()).unwrap();
}
