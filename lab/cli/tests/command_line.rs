//! The `lab` binary from the outside: what a command writes where, and its
//! exit status. 0 says that the work was done, 1 that it was done and
//! something is wrong or missing, 2 that it could not be done.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::Value;

fn lab(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_lab"))
        .args(args)
        .output()
        .expect("the lab starts")
}

fn status(run: &Output) -> i32 {
    run.status.code().expect("an exit status")
}

fn stdout(run: &Output) -> String {
    String::from_utf8(run.stdout.clone()).expect("text")
}

fn stderr(run: &Output) -> String {
    String::from_utf8(run.stderr.clone()).expect("text")
}

/// An empty directory for the files of one test.
fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    if dir.exists() {
        std::fs::remove_dir_all(&dir).expect("the files of an earlier run go");
    }
    std::fs::create_dir_all(&dir).expect("a directory");
    dir
}

fn path_in(dir: &Path, name: &str) -> String {
    dir.join(name).to_str().expect("a plain path").to_string()
}

fn write(path: &str, text: &str) {
    std::fs::write(path, text).expect("a file to write");
}

fn read(path: &str) -> String {
    std::fs::read_to_string(path).expect("a file to read")
}

fn json(text: &str) -> Value {
    serde_json::from_str(text).expect("JSON")
}

#[test]
fn a_wrong_command_line_ends_with_status_2_and_the_usage() {
    let cases: [(&[&str], &str); 24] = [
        (&[], "no command"),
        (&["solve"], "unknown command \"solve\""),
        (&["study", "--depth", "3"], "unknown option --depth"),
        (&["study", "-x"], "unknown option -x"),
        (&["study", "--boards"], "--boards needs a value"),
        (
            &["study", "--boards", "--seed", "1"],
            "--boards needs a value",
        ),
        (
            &["study", "--boards", "-3"],
            "--boards: \"-3\" is not a number in range",
        ),
        (
            &["study", "--boards=many"],
            "--boards: \"many\" is not a number in range",
        ),
        (
            &["study", "--boards", "0"],
            "--boards, --attempts and --threads must be at least 1",
        ),
        (
            &["study", "--seed", "1", "--seed=2"],
            "--seed is given twice",
        ),
        (
            &["study", "--sizes", "6,x"],
            "--sizes: \"x\" is not a number",
        ),
        (&["study", "--sizes", "6,6"], "--sizes: 6 is listed twice"),
        (&["study", "--sizes", "1"], "--sizes: no boards of size 1"),
        (
            &["study", "--sizes", "7", "--holes", "0"],
            "there is no 7×7 board with 0 blocked cells: the open cells must be even in number",
        ),
        (
            &["study", "--sizes", "6", "--holes", "34"],
            "there is no 6×6 board with 34 blocked cells: a loop takes at least four open cells",
        ),
        (&["study", "--scale", "depth"], "unknown scale 'depth'"),
        (
            &["study", "--tiers", "regions"],
            "unknown tier 'regions': the agnostic scale has easy, medium, hard, expert, minimal",
        ),
        (
            &["study", "--variants", "rivers"],
            "unknown variant 'rivers'",
        ),
        (
            &["study", "rows.jsonl"],
            "unexpected argument \"rows.jsonl\"",
        ),
        (
            &["samples", "--candidates", "0"],
            "--boards, --attempts and --candidates must be at least 1",
        ),
        (&["samples", "out.json"], "unexpected argument \"out.json\""),
        (&["verify"], "verify takes exactly one file"),
        (
            &["verify", "a.json", "--limit", "-1"],
            "--limit: \"-1\" is not a number in range",
        ),
        (&["report"], "report takes at least one file"),
    ];
    for (args, message) in cases {
        let run = lab(args);
        assert_eq!(status(&run), 2, "{args:?}");
        assert!(run.stdout.is_empty(), "{args:?}");
        let said = stderr(&run);
        let (first, rest) = said.split_once('\n').expect("more than one line");
        assert_eq!(first, format!("lab: {message}"), "{args:?}");
        assert!(rest.starts_with("\nusage:\n  lab samples "), "{args:?}");
    }
}

#[test]
fn help_is_the_usage_on_the_standard_output() {
    for word in ["help", "--help", "-h"] {
        let run = lab(&[word]);
        assert_eq!(status(&run), 0, "{word}");
        assert!(run.stderr.is_empty(), "{word}");
        let said = stdout(&run);
        assert!(said.starts_with("usage:\n  lab samples "), "{word}");
        for command in ["lab verify FILE", "lab study ", "lab report FILE"] {
            assert!(said.contains(command), "{word}: {command}");
        }
    }
}

#[test]
fn a_file_that_cannot_be_read_or_written_ends_with_status_2() {
    let dir = scratch("files");
    let missing = path_in(&dir, "missing.json");
    let nowhere = path_in(&dir, "no-such-directory/out");
    let study = [
        "study",
        "--sizes=6",
        "--holes=0",
        "--boards=1",
        "--variants=walls",
        "--tiers=easy",
        "--out",
        &nowhere,
    ];
    // A sample is left out on the way, which alone would be status 1.
    let samples = [
        "samples",
        "--variants=walls",
        "--boards=1",
        "--attempts=1",
        "--candidates=1",
        "--out",
        &nowhere,
    ];
    let cases: [(&[&str], String); 4] = [
        (&["verify", &missing], format!("cannot read {missing}: ")),
        (&["report", &missing], format!("cannot read {missing}: ")),
        (&study, format!("cannot write {nowhere}: ")),
        (&samples, format!("cannot write {nowhere}: ")),
    ];
    for (args, message) in cases {
        let run = lab(args);
        assert_eq!(status(&run), 2, "{args:?}");
        assert!(run.stdout.is_empty(), "{args:?}");
        let said = stderr(&run);
        let last = said.lines().last().expect("a message");
        assert!(last.starts_with(&format!("lab: {message}")), "{said}");
        assert!(!said.contains("usage:"), "{said}");
    }
    assert!(!dir.join("no-such-directory").exists());

    // A file that is not what the command takes.
    let other = path_in(&dir, "other.json");
    for (text, verify, report) in [
        ("", "not a sample file: ", None),
        (
            "{}\n",
            "not a sample file: the file has no version",
            Some("line 1: "),
        ),
        (
            "{\"version\": 3, \"samples\": [{}]}\n",
            "unknown sample file version 3",
            Some("line 1: "),
        ),
        ("{\"version\": 2,", "not a sample file: ", Some("line 1: ")),
    ] {
        write(&other, text);
        let run = lab(&["verify", &other]);
        assert_eq!(status(&run), 2, "{text:?}");
        assert!(run.stdout.is_empty(), "{text:?}");
        let said = stderr(&run);
        assert!(
            said.starts_with(&format!("lab: {other}: {verify}")),
            "{said}"
        );
        assert_eq!(said.lines().count(), 1, "{said}");
        let Some(report) = report else {
            continue;
        };
        let run = lab(&["report", &other]);
        assert_eq!(status(&run), 2, "{text:?}");
        assert!(run.stdout.is_empty(), "{text:?}");
        let said = stderr(&run);
        assert!(
            said.starts_with(&format!("lab: {other}: {report}")),
            "{said}"
        );
        assert_eq!(said.lines().count(), 1, "{said}");
    }
}

#[test]
fn samples_are_written_and_verified_and_the_status_says_what_is_wrong() {
    let dir = scratch("samples");
    let file = path_in(&dir, "lakes.json");
    let run = lab(&["samples", "--variants", "lakes", "--out", &file]);
    assert_eq!(status(&run), 0, "{}", stderr(&run));
    assert!(run.stdout.is_empty());
    assert_eq!(
        stderr(&run),
        format!("lab samples: wrote 8 samples to {file}\n")
    );
    let text = read(&file);

    // Without --out the same document is the standard output.
    let run = lab(&["samples", "--variants=lakes"]);
    assert_eq!(status(&run), 0);
    assert!(run.stderr.is_empty());
    assert_eq!(stdout(&run), text);
    // Another seed gives other puzzles.
    let run = lab(&["samples", "--variants", "lakes", "--seed", "2"]);
    assert_eq!(status(&run), 0);
    assert_ne!(stdout(&run), text);

    // The file has the variant that was asked for and no other.
    let doc = json(&text);
    let variants = doc["variants"].as_array().expect("variants");
    assert_eq!(variants.len(), 1);
    assert_eq!(variants[0]["id"], "lakes");
    let samples = doc["samples"].as_array().expect("samples");
    assert_eq!(samples.len(), 8);
    let ids: Vec<&str> = samples
        .iter()
        .map(|sample| sample["id"].as_str().expect("an id"))
        .collect();
    for (id, sample) in ids.iter().zip(samples) {
        assert!(id.starts_with("lakes-"), "{id}");
        assert_eq!(sample["variant"], "lakes", "{id}");
    }

    // It passes: a line for every sample, then the sum.
    let run = lab(&["verify", &file]);
    assert_eq!(status(&run), 0, "{}", stdout(&run));
    assert!(run.stderr.is_empty());
    let said = stdout(&run);
    let lines: Vec<&str> = said.lines().collect();
    assert_eq!(lines.len(), 9, "{said}");
    for (line, id) in lines.iter().zip(&ids) {
        let start = format!("ok    {id}: unique by search (");
        assert!(line.starts_with(&start), "{line}");
    }
    assert!(lines[8].starts_with("8 samples, 0 wrong; "), "{said}");
    // The limit of the listing is an option of its own.
    let run = lab(&["verify", "--limit=0", &file]);
    assert_eq!(status(&run), 0);
    assert!(stdout(&run).ends_with("for all but 8 of them\n"));

    // A wrong sample is named, the others are still ok, and the status is 1.
    let bad = path_in(&dir, "bad.json");
    let verdict_of = |doc: &Value| {
        write(&bad, &doc.to_string());
        let run = lab(&["verify", &bad, "--limit", "0"]);
        assert!(run.stderr.is_empty(), "{}", stderr(&run));
        let said = stdout(&run);
        let ok = said
            .lines()
            .filter(|line| line.starts_with("ok    "))
            .count();
        (status(&run), ok, said)
    };
    let mut damaged = doc.clone();
    let flag = damaged["samples"][2]["solution"][0]
        .as_bool()
        .expect("a flag");
    damaged["samples"][2]["solution"][0] = (!flag).into();
    let (code, ok, said) = verdict_of(&damaged);
    assert_eq!((code, ok), (1, 7), "{said}");
    let complaint = format!(
        "WRONG {}:\n        the stored solution is not a loop: ",
        ids[2]
    );
    assert!(said.contains(&complaint), "{said}");
    assert!(said.contains("\n8 samples, 1 wrong; "), "{said}");

    // So is a sample that cannot be read.
    let mut damaged = doc.clone();
    damaged["samples"][5]["puzzle"]
        .as_object_mut()
        .expect("a puzzle")
        .remove("clues");
    let (code, ok, said) = verdict_of(&damaged);
    assert_eq!((code, ok), (1, 7), "{said}");
    let complaint = format!(
        "WRONG {}:\n        the puzzle cannot be read: missing field `clues`\n",
        ids[5]
    );
    assert!(said.contains(&complaint), "{said}");

    // A text of the variant that is not the lab's is wrong with the file.
    let mut damaged = doc.clone();
    damaged["variants"][0]["rules"][0]["en"] = "Draw two loops.".into();
    let (code, ok, said) = verdict_of(&damaged);
    assert_eq!((code, ok), (1, 8), "{said}");
    assert!(
        said.contains("\nWRONG file: the rules of the variant lakes are not the lab's\n"),
        "{said}"
    );
}

#[test]
fn a_sample_that_is_left_out_makes_the_status_1() {
    let dir = scratch("left-out");
    let mut left_out_somewhere = false;
    for seed in ["1", "2", "3"] {
        let file = path_in(&dir, &format!("walls-{seed}.json"));
        // One board and one attempt for every sample: not every tier is
        // found that way.
        let run = lab(&[
            "samples",
            "--variants=walls",
            "--boards=1",
            "--attempts=1",
            "--candidates=1",
            "--seed",
            seed,
            "--out",
            &file,
        ]);
        let said = stderr(&run);
        let left_out = said
            .lines()
            .filter(|line| line.starts_with("lab samples: left out walls-"))
            .count();
        assert_eq!(status(&run), i32::from(left_out > 0), "{said}");
        // The file is written with the samples that were made.
        let made = 8 - left_out;
        let wrote = format!("lab samples: wrote {made} samples to {file}\n");
        assert!(said.ends_with(&wrote), "{said}");
        let doc = json(&read(&file));
        assert_eq!(doc["samples"].as_array().expect("samples").len(), made);
        left_out_somewhere |= left_out > 0;
    }
    assert!(left_out_somewhere, "one board was enough for every sample");
}

/// The lines of a study as JSON, without the time each puzzle took.
fn rows_of(text: &str) -> Vec<Value> {
    text.lines()
        .map(|line| {
            let mut row = json(line);
            let fields = row.as_object_mut().expect("a row");
            assert!(fields.remove("millis").is_some());
            row
        })
        .collect()
}

#[test]
fn a_study_writes_a_line_for_every_puzzle_and_a_report_makes_tables_of_them() {
    let dir = scratch("study");
    let file = path_in(&dir, "rows.jsonl");
    let study = [
        "study",
        "--sizes",
        "6",
        "--holes=0,2",
        "--boards",
        "2",
        "--variants",
        "walls,lakes",
        "--tiers",
        "easy,hard",
    ];
    let run = lab(&[&study[..], &["--out", &file]].concat());
    assert_eq!(status(&run), 0, "{}", stderr(&run));
    assert!(run.stdout.is_empty());
    let wrote = format!("lab study: wrote 16 puzzles to {file}\n");
    assert!(stderr(&run).ends_with(&wrote), "{}", stderr(&run));
    // Two sizes of board, two boards each, two variants, two tiers.
    let rows = rows_of(&read(&file));
    assert_eq!(rows.len(), 16);
    for (number, row) in rows.iter().enumerate() {
        assert_eq!(row["n"], 6);
        assert_eq!(row["holes"], [0, 2][number / 8]);
        assert_eq!(row["board"], (number / 4) as u64 % 2);
        assert_eq!(row["config"], ["walls", "lakes"][number / 2 % 2]);
        assert_eq!(row["target"], ["easy", "hard"][number % 2]);
        assert_eq!(row["scale"], "agnostic");
    }
    // The same rows on the standard output, however many threads make them.
    let run = lab(&[&study[..], &["--threads", "1"]].concat());
    assert_eq!(status(&run), 0);
    assert_eq!(rows_of(&stdout(&run)), rows);
    // Another seed gives other boards.
    let run = lab(&[&study[..], &["--seed", "2"]].concat());
    assert_eq!(status(&run), 0);
    assert_ne!(rows_of(&stdout(&run)), rows);

    // The tables, on the standard output or in a file.
    let run = lab(&["report", &file]);
    assert_eq!(status(&run), 0);
    assert!(run.stderr.is_empty());
    let tables = stdout(&run);
    assert!(tables.starts_with("## "), "{tables}");
    assert!(tables.contains("| walls | "), "{tables}");
    let out = path_in(&dir, "tables.md");
    let run = lab(&["report", &file, "--out", &out]);
    assert_eq!(status(&run), 0);
    assert!(run.stdout.is_empty());
    assert_eq!(read(&out), tables);

    // The runs of a report must not share a board.
    let run = lab(&["report", &file, &file]);
    assert_eq!(status(&run), 2);
    assert!(run.stdout.is_empty());
    let said = stderr(&run);
    assert!(
        said.starts_with("lab: two rows for board 0 of 6×6 with walls aiming at easy"),
        "{said}"
    );
    assert!(!said.contains("usage:"), "{said}");
    // A run on other boards goes with it.
    let more = path_in(&dir, "more.jsonl");
    let run = lab(&[
        "study", "--sizes", "6", "--holes", "4", "--boards", "2", "--out", &more,
    ]);
    assert_eq!(status(&run), 0);
    let run = lab(&["report", &file, &more]);
    assert_eq!(status(&run), 0, "{}", stderr(&run));
    assert!(stdout(&run).contains("6×6, 4 blocked cells"));

    // A line that is cut short is named with its file.
    let text = read(&file);
    let cut = path_in(&dir, "cut.jsonl");
    write(&cut, &text[..text.len() - 20]);
    let run = lab(&["report", &cut]);
    assert_eq!(status(&run), 2);
    assert!(run.stdout.is_empty());
    let said = stderr(&run);
    assert!(
        said.starts_with(&format!("lab: {cut}: line 16: ")),
        "{said}"
    );
}

#[test]
fn a_board_that_cannot_be_drawn_makes_the_status_1() {
    // Twenty blocked cells leave few 6×6 boards with a loop through the rest.
    let run = lab(&[
        "study",
        "--sizes=6",
        "--holes=20",
        "--boards=5",
        "--variants=walls",
        "--tiers=easy",
    ]);
    let said = stderr(&run);
    let undrawn = said
        .lines()
        .filter(|line| line.starts_with("lab study: found no 6×6 board with 20 blocked cells"))
        .count();
    assert_eq!(status(&run), i32::from(undrawn > 0), "{said}");
    // A line for every board that was drawn.
    assert_eq!(stdout(&run).lines().count(), 5 - undrawn);
    assert!(undrawn > 0, "every board was drawn");
}
