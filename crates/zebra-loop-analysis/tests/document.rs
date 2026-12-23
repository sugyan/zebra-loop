//! The tables of `docs/logic-solver-analysis.md` are what the commands print.

use std::process::Command;

const DOCUMENT: &str = include_str!("../../../docs/logic-solver-analysis.md");

/// What a small run of `report` printed when it was last looked at. To write it again
/// after a change that is meant to be:
///
/// ```text
/// cargo run --release -p zebra-loop-analysis -- report -n 6,8 --samples 12 \
///     > crates/zebra-loop-analysis/tests/data/report.md
/// ```
const SMALL_REPORT: &str = include_str!("data/report.md");

fn stdout(args: &[&str]) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_zebra-loop-analysis"))
        .args(args)
        .output()
        .expect("the program starts");
    assert!(output.status.success());
    String::from_utf8(output.stdout).expect("the output is text")
}

/// The part of the document that `command` writes.
fn generated(command: &str) -> &'static str {
    let begin = format!("<!-- BEGIN GENERATED (zebra-loop-analysis {command}) -->\n");
    let start = DOCUMENT.find(&begin).expect(command) + begin.len();
    let end = DOCUMENT[start..].find("<!-- END GENERATED -->");
    &DOCUMENT[start..start + end.expect("the part ends")]
}

fn headings(text: &str) -> Vec<&str> {
    text.lines().filter(|line| line.starts_with('#')).collect()
}

#[test]
fn a_small_report_is_the_pinned_one() {
    let report = stdout(&["report", "-n", "6,8", "--samples", "12"]);
    for (line, expected) in report.lines().zip(SMALL_REPORT.lines()) {
        assert_eq!(line, expected);
    }
    assert_eq!(report, SMALL_REPORT);
}

/// The lists of the grindiest and smoothest puzzles are those of `texture-scan`, which
/// takes seconds where the whole report takes minutes.
#[test]
fn the_document_lists_the_puzzles_of_texture_scan() {
    let document = generated("report");
    for difficulty in ["medium", "hard", "expert", "master"] {
        let call = format!("texture-scan -n 8 -d {difficulty} -s 300 --top 10 --markdown");
        let section = stdout(&call.split(' ').collect::<Vec<_>>());
        assert!(section.starts_with(&format!("### {difficulty}\n")));
        assert!(document.contains(&section), "{section}");
    }
}

#[test]
fn the_document_has_every_section_of_the_report() {
    assert_eq!(headings(generated("report")), headings(SMALL_REPORT));
}

/// Takes some minutes.
#[test]
#[ignore = "the full run"]
fn the_document_is_what_report_prints() {
    assert_eq!(generated("report"), stdout(&["report"]));
}

/// The columns before those with times.
#[test]
#[ignore = "takes some minutes"]
fn the_document_has_the_costs_that_bands_prints() {
    let command = "bands -n 6,8,10 --seeds 300 --filter band,steps,rounds";
    let without_times = |text: &str| -> Vec<String> {
        let rows = text.lines().filter(|line| line.starts_with('|'));
        rows.map(|row| row.split(" | ").take(8).collect::<Vec<_>>().join(" | "))
            .collect()
    };
    let expected = without_times(&stdout(&command.split(' ').collect::<Vec<_>>()));
    assert!(expected.len() > 30);
    assert_eq!(without_times(generated(command)), expected);
}

/// The commands that the document names are there under these names.
#[test]
fn the_document_names_commands_that_exist() {
    let commands = DOCUMENT.replace("\\\n", "");
    let named = commands.lines().filter_map(|line| {
        let (_, call) = line.split_once("-p zebra-loop-analysis -- ")?;
        call.split_whitespace().next()
    });
    let named: Vec<&str> = named.collect();
    assert!(named.len() >= 8);
    for command in named {
        assert!(!stdout(&[command, "--help"]).is_empty());
    }
}
