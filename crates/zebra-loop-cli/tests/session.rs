//! Sessions in a terminal, with everything that the commands print: the golden file
//! `tests/data/session.txt` and the examples of the README.
//!
//! If the output changes on purpose, this writes both files again:
//!
//! ```text
//! cargo test -p zebra-loop-cli --test session -- --ignored
//! ```

mod common;

use std::path::PathBuf;

use common::run;

const FILES: [&str; 2] = ["tests/data/session.txt", "README.md"];

fn path(file: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(file)
}

fn read(file: &str) -> String {
    std::fs::read_to_string(path(file)).unwrap()
}

/// What a terminal shows after this line has been entered in `tests/data`: one
/// command, or several joined by pipes. Notes on standard error come before the
/// answer, errors after it.
fn enter(line: &str) -> String {
    let (mut messages, mut answer) = (String::new(), String::new());
    for command in line.split(" | ") {
        let words: Vec<&str> = command.split(' ').collect();
        assert_eq!(words[0], "zebra-loop", "{line}");
        let run = run(&words[1..], &answer);
        messages += &run.stderr;
        answer = run.stdout;
    }
    if messages.starts_with("error: ") {
        answer + &messages
    } else {
        messages + &answer
    }
}

/// The text with the output after every line `$ zebra-loop ...` made anew, up to the
/// next such line, the end of the code block or the end of the text.
fn replay(text: &str) -> String {
    let mut replayed = String::new();
    let mut in_output = false;
    for line in text.lines() {
        if line.starts_with("$ ") || line.starts_with("```") {
            in_output = false;
        }
        if !in_output {
            replayed += line;
            replayed += "\n";
        }
        if let Some(command) = line.strip_prefix("$ ") {
            replayed += &enter(command);
            in_output = true;
        }
    }
    replayed
}

#[test]
fn the_sessions_go_as_they_are_written() {
    for file in FILES {
        let text = read(file);
        assert!(text.contains("\n$ zebra-loop "), "{file} has no session");
        let replayed = replay(&text);
        for (line, (now, before)) in replayed.lines().zip(text.lines()).enumerate() {
            assert_eq!(now, before, "{file}, line {}", line + 1);
        }
        assert_eq!(replayed, text, "{file}");
    }
}

#[test]
#[ignore = "writes the output in the golden file and in the README again"]
fn write_the_sessions() {
    for file in FILES {
        std::fs::write(path(file), replay(&read(file))).unwrap();
    }
}
