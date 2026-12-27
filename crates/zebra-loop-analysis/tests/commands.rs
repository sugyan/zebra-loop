//! The commands as they are called.

use std::process::{Command, Output};

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_zebra-loop-analysis"))
        .args(args)
        .output()
        .expect("the program starts")
}

/// What a command that succeeds prints.
fn stdout(args: &str) -> String {
    let args: Vec<&str> = args.split_whitespace().collect();
    let output = run(&args);
    let errors = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{args:?}: {errors}");
    String::from_utf8(output.stdout).expect("the output is text")
}

/// The number after `label` in the output.
fn number(output: &str, label: &str) -> usize {
    let at = output.find(label).unwrap_or_else(|| panic!("no {label}"));
    let rest = output[at + label.len()..].trim_start();
    let digits = rest.split(|c: char| !c.is_ascii_digit()).next();
    digits.and_then(|digits| digits.parse().ok()).expect(label)
}

#[test]
fn the_same_arguments_print_the_same_bytes() {
    for args in [
        "batch-difficulty -n 6 --seeds 20",
        "target-yield -n 6 --difficulty medium --samples 20",
        "technique-necessity -n 6 -d expert --samples 10 --disable what-if,area-colours",
        "explain -n 8 --seed 3 --difficulty master --terrain rocks-4",
        "explain -n 6 --seed 1 --disable line-colours",
        "texture -n 8 --seed 3 --difficulty hard",
        "texture-scan -n 6 -d hard --samples 15 --reference 77",
        "texture-scan -n 6 -d hard --samples 15 --markdown --reference 77",
        "bottleneck -n 8 -d expert 0 1 2",
        "spread -n 6 --seeds 5",
        "variety -n 5,6 --seeds 10",
        "report -n 4,6 --samples 4",
    ] {
        let first = stdout(args);
        assert!(!first.is_empty());
        assert!(first == stdout(args), "{args}");
    }
}

/// What a small run of `spread` printed when it was last looked at. To write it again
/// after a change that is meant to be:
///
/// ```text
/// cargo run --release -p zebra-loop-analysis -- spread -n 6 --seeds 12 \
///     > crates/zebra-loop-analysis/tests/data/spread.md
/// ```
const SMALL_SPREAD: &str = include_str!("data/spread.md");

#[test]
fn a_small_spread_is_the_pinned_one() {
    let spread = stdout("spread -n 6 --seeds 12");
    for (line, expected) in spread.lines().zip(SMALL_SPREAD.lines()) {
        assert_eq!(line, expected);
    }
    assert_eq!(spread, SMALL_SPREAD);
}

/// What a small run of `variety` printed when it was last looked at. The 4×4 board is in
/// it for its repeated puzzles and for its seeds with one solution at all difficulties,
/// which larger boards do not have among so few seeds. To write it again after a change
/// that is meant to be:
///
/// ```text
/// cargo run --release -p zebra-loop-analysis -- variety -n 4,6,7 --seeds 12 \
///     > crates/zebra-loop-analysis/tests/data/variety.md
/// ```
const SMALL_VARIETY: &str = include_str!("data/variety.md");

#[test]
fn a_small_variety_is_the_pinned_one() {
    let variety = stdout("variety -n 4,6,7 --seeds 12");
    for (line, expected) in variety.lines().zip(SMALL_VARIETY.lines()) {
        assert_eq!(line, expected);
    }
    assert_eq!(variety, SMALL_VARIETY);
}

/// Three cells of the tables of `variety`, worked out again from the generator. On the 4×4
/// board some seeds give the same puzzle, and some give different puzzles with the same
/// solution.
#[test]
fn variety_counts_what_the_generator_gives() {
    use std::collections::HashSet;
    use zebra_loop_core::Difficulty::{self, Easy, Hard, Medium};
    use zebra_loop_generator::{Generated, Params, generate};

    let made = |n, difficulty: Difficulty| -> Vec<Generated> {
        (0..20)
            .map(|seed| generate(n, seed, Some(difficulty), &Params::default()).unwrap())
            .collect()
    };
    let variety = stdout("variety -n 4,8 --seeds 20");
    // A cell of the first row that starts with `start`, the one after `start` being number 0.
    // The table with a row for each size is the first one.
    let cell = |start: &str, number: usize| {
        let row = variety.lines().find_map(|row| row.strip_prefix(start));
        let cells = row.unwrap_or_else(|| panic!("no row {start}"));
        cells.split('|').nth(number).unwrap().trim().to_string()
    };

    let (easy, hard) = (made(8, Easy), made(8, Hard));
    let pairs = easy.iter().zip(&hard);
    let same = pairs.filter(|(easy, hard)| easy.solution == hard.solution);
    let same = same.count();
    assert!(0 < same && same < 20, "{same}");
    assert_eq!(cell("| 8 |", 0), format!("{:.1}", 5.0 * same as f64));

    let medium = made(4, Medium);
    let different: HashSet<_> = medium.iter().map(|found| &found.puzzle).collect();
    assert!(different.len() < 20);
    assert_eq!(cell("| 4 | medium |", 0), different.len().to_string());
    let solutions: HashSet<_> = medium.iter().map(|found| &found.solution).collect();
    assert!(solutions.len() < different.len());
    assert_eq!(cell("| 4 | medium |", 2), solutions.len().to_string());
}

/// These print times too, so only their tables are looked at.
#[test]
fn the_commands_with_times_have_a_row_for_everything() {
    let rows = |args| {
        stdout(args)
            .lines()
            .filter(|l| l.starts_with("| 6 "))
            .count()
    };
    assert_eq!(rows("cost -n 6 --seeds 3"), 5);
    assert_eq!(rows("bands -n 6 --seeds 3"), 4);
    assert_eq!(rows("bands -n 6 --seeds 3 --filter band,steps,rounds"), 12);
    let terrains = stdout("terrains -n 6 -d hard --seeds 3");
    for name in ["open", "scattered-2", "scattered-6", "rocks-2", "rocks-6"] {
        let rows = terrains.lines();
        let rows = rows.filter(|line| line.starts_with(&format!("| {name} |")));
        assert_eq!(rows.count(), 2, "{name}");
    }
}

/// `explain` and `texture` are about the puzzle that the generator gives for the
/// arguments, and agree with each other about it.
#[test]
fn a_puzzle_is_that_of_the_generator() {
    use zebra_loop_core::Difficulty;
    use zebra_loop_generator::{Params, Terrain, generate};

    let params = Params {
        terrain: Terrain::Rocks(4),
        ..Params::default()
    };
    let found = generate(8, 5, Some(Difficulty::Master), &params).unwrap();
    let args = "-n 8 --seed 5 --difficulty master --terrain rocks-4";
    let explained = stdout(&format!("explain {args}"));
    assert!(explained.starts_with(&found.puzzle.to_string()));
    assert!(explained.contains(&found.puzzle.to_compact()));
    assert!(explained.contains("difficulty: master"));
    assert_eq!(number(&explained, "attempts:"), found.attempts as usize);
    let texture = stdout(&format!("texture {args}"));
    assert!(texture.starts_with(&found.puzzle.to_string()));
    let stalls = number(&explained, "forced stalls:");
    assert_eq!(number(&texture, "forced stalls (bursts):"), stalls);
}

/// Without `what-if`, an expert puzzle that needs it is a master puzzle, or none.
#[test]
fn a_technique_can_be_taken_away_from_a_puzzle() {
    let args = "explain -n 6 --seed 3 --difficulty expert";
    let whole = stdout(args);
    let without = stdout(&format!("{args} --disable what-if"));
    assert!(whole.contains(". [what-if]") && whole.contains("difficulty: expert"));
    assert!(!without.contains(". [what-if]") && without.contains("difficulty: master"));
    assert!(without.contains("disable=[what-if]"));
    assert!(without.contains("with every technique: expert"));
}

#[test]
fn a_scan_counts_what_it_lists() {
    let scan = stdout("texture-scan -n 5 -d expert --samples 12 --max-attempts 10");
    let (on_target, missed) = (number(&scan, "on target:"), number(&scan, "missed:"));
    assert_eq!(on_target + missed, 12);
    assert!(on_target > 0 && missed > 0);
    let necessity =
        stdout("technique-necessity -n 5 -d expert -s 12 -m 10 --disable what-if,area-colours");
    assert_eq!(number(&necessity, "puzzles tested:"), on_target);
    assert_eq!(number(&necessity, "used a disabled one:"), on_target);
}

/// The progress of a long run and the message of an error are not worth its output or its
/// exit code.
#[test]
#[cfg(target_os = "linux")]
fn messages_that_cannot_be_written_change_nothing_else() {
    for (args, code) in [
        ("report -n 5,6 --samples 2", 0),
        ("explain -n 5 --seed 1 --terrain scattered-2", 1),
    ] {
        let args: Vec<&str> = args.split(' ').collect();
        let full = std::fs::File::create("/dev/full").unwrap();
        let output = Command::new(env!("CARGO_BIN_EXE_zebra-loop-analysis"))
            .args(&args)
            .stderr(full)
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(code), "{args:?}");
        let heard = run(&args);
        assert!(!heard.stderr.is_empty(), "{args:?}");
        assert!(output.stdout == heard.stdout, "{args:?}");
    }
}

#[test]
fn what_cannot_be_done_is_said() {
    for (args, code, message) in [
        ("batch-difficulty -n 3", 2, "not in 4..=12"),
        ("explain -n 8", 2, "--seed"),
        (
            "explain -n 8 --seed 1 --disable guess",
            2,
            "not a technique",
        ),
        ("explain -n 8 --seed 1 --difficulty cruel", 2, "cruel"),
        (
            "explain -n 8 --seed 1 --terrain sea",
            2,
            "expected a terrain",
        ),
        (
            "explain -n 8 --seed 1 --terrain rocks-04",
            2,
            "without a sign and without leading zeros",
        ),
        ("target-yield -n 6 -d hard --samples 0", 2, "0 is not in"),
        ("variety -n 6,13 --seeds 2", 2, "not in 4..=12"),
        ("variety -n 6 --seeds 0", 2, "0 is not in"),
        (
            "explain -n 8 --seed 1 --terrain rocks-3",
            1,
            "3 black cells",
        ),
    ] {
        let output = run(&args.split(' ').collect::<Vec<_>>());
        let errors = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(), Some(code), "{args}: {errors}");
        assert!(errors.contains(message), "{args}: {errors}");
        assert!(output.stdout.is_empty());
    }
}
