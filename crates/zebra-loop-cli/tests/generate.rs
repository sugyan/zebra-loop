//! `zebra-loop generate`: what it prints is what the generator returns.

mod common;

use common::{command, run};
use serde_json::Value;
use zebra_loop_core::{Difficulty, Puzzle};
use zebra_loop_generator::{GENERATOR_VERSION, Generated, Params, Terrain, generate};

/// Arguments, and what the library gives for the same request.
fn cases() -> Vec<(Vec<&'static str>, Generated)> {
    let of = |n, seed, difficulty, terrain| {
        let params = Params {
            terrain,
            ..Params::default()
        };
        generate(n, seed, difficulty, &params).unwrap()
    };
    use Difficulty::{Easy, Expert, Hard, Master, Medium};
    use Terrain::{Auto, Open, Rocks, Scattered};
    let texts = [
        ("--seed 1", of(8, 1, None, Auto)),
        ("--seed 1 --difficulty easy", of(8, 1, Some(Easy), Auto)),
        (
            "-n 5 --seed 95 --difficulty medium",
            of(5, 95, Some(Medium), Auto),
        ),
        (
            "-n 6 --seed 18446744073709551615 --difficulty hard --terrain open",
            of(6, u64::MAX, Some(Hard), Open),
        ),
        (
            "-n 7 --seed 0 --difficulty expert --terrain scattered-5",
            of(7, 0, Some(Expert), Scattered(5)),
        ),
        (
            "-n 10 --seed 3 --difficulty master --terrain rocks-6",
            of(10, 3, Some(Master), Rocks(6)),
        ),
        ("-n 12 --seed 7 --terrain auto", of(12, 7, None, Auto)),
    ];
    texts
        .into_iter()
        .map(|(args, found)| (args.split(' ').collect(), found))
        .collect()
}

/// The end of the JSON: the version is its last key.
fn version_at_the_end() -> String {
    format!(",\"version\":{GENERATOR_VERSION}}}\n")
}

fn run_with(args: &[&str], more: &[&str]) -> common::Run {
    run(&[&["generate"], args, more].concat(), "")
}

#[test]
fn every_format_gives_the_puzzle_of_the_generator() {
    for (args, found) in cases() {
        assert!(found.exact);
        let art = format!("{}\n", found.puzzle);
        let compact = format!("{}\n", found.puzzle.to_compact());
        for more in [&[][..], &["--format", "art"]] {
            let run = run_with(&args, more);
            assert_eq!(run.stderr, format!("difficulty: {}\n", found.difficulty));
            assert_eq!(run.ok(), art, "{args:?}");
        }
        let run = run_with(&args, &["--format", "compact"]);
        assert_eq!(run.stderr, format!("difficulty: {}\n", found.difficulty));
        assert_eq!(run.ok(), compact);

        let run = run_with(&args, &["--format", "json"]);
        assert_eq!(run.stderr, format!("difficulty: {}\n", found.difficulty));
        let json = run.ok();
        let mut expected = serde_json::to_value(&found).unwrap();
        let keys = expected.as_object_mut().unwrap();
        keys.remove("solution");
        keys.insert("version".to_string(), GENERATOR_VERSION.into());
        assert_eq!(serde_json::from_str::<Value>(&json).unwrap(), expected);
        assert!(json.ends_with(&version_at_the_end()), "{json}");
        assert_eq!(json.lines().count(), 1);
    }
}

#[test]
fn the_solution_is_printed_on_request() {
    for (args, found) in cases() {
        let solution = format!("\n{}\n", found.solution.over(&found.puzzle));
        let with = |format| run_with(&args, &["--solution", "--format", format]).ok();
        assert_eq!(with("art"), format!("{}\n{solution}", found.puzzle));
        let compact = found.puzzle.to_compact();
        assert_eq!(with("compact"), format!("{compact}\n{solution}"));
        // This is the serde form of the generator, whole and in the same order, and then
        // the version.
        let json = serde_json::to_string(&found).unwrap();
        let fields = json.strip_suffix('}').unwrap();
        assert_eq!(with("json"), format!("{fields}{}", version_at_the_end()));
    }
}

#[test]
fn a_difficulty_that_is_not_reached_is_reported() {
    let args = ["-n", "4", "--seed", "1", "--difficulty", "master"];
    let found = generate(4, 1, Some(Difficulty::Master), &Params::default()).unwrap();
    assert!(!found.exact);
    let run = run_with(&args, &[]);
    assert_eq!(
        run.stderr,
        format!(
            "difficulty: {} (no master puzzle in 100 attempts)\n",
            found.difficulty
        )
    );
    assert_eq!(run.ok(), format!("{}\n", found.puzzle));
    let json: Value = serde_json::from_str(&run_with(&args, &["--format", "json"]).ok()).unwrap();
    assert_eq!(json["exact"], false);
    assert_eq!(json["version"], GENERATOR_VERSION);
}

#[test]
fn a_seed_is_drawn_and_printed_if_none_is_given() {
    let mut seeds = Vec::new();
    for _ in 0..3 {
        let random = run_with(&["-n", "5"], &[]);
        let (first, rest) = random.stderr.split_once('\n').unwrap();
        let seed = first.strip_prefix("seed: ").unwrap().to_string();
        let again = run_with(&["-n", "5", "--seed", &seed], &[]);
        assert_eq!((&again.stderr[..], &again.stdout), (rest, &random.stdout));
        seeds.push(seed);
    }
    assert!(seeds[0] != seeds[1] && seeds[1] != seeds[2]);
    // The JSON of a seed that was drawn has the version too.
    let json = run_with(&["-n", "5", "--format", "json"], &[]).ok();
    assert!(json.ends_with(&version_at_the_end()), "{json}");
}

#[test]
#[cfg(target_os = "linux")]
fn a_puzzle_does_not_depend_on_its_notes() {
    for args in [
        &["generate", "-n", "6", "--seed", "1"][..],
        &[
            "generate",
            "-n",
            "4",
            "--seed",
            "1",
            "--difficulty",
            "master",
        ],
    ] {
        let full = std::fs::File::create("/dev/full").unwrap();
        let output = command(args).stderr(full).output().unwrap();
        assert_eq!(output.status.code(), Some(0), "{args:?}");
        let printed = String::from_utf8(output.stdout).unwrap();
        assert_eq!(printed, run(args, "").ok());
    }
    // The seed that was drawn is a note as well.
    let full = std::fs::File::create("/dev/full").unwrap();
    let output = command(&["generate", "-n", "5"])
        .stderr(full)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0));
    let printed = String::from_utf8(output.stdout).unwrap();
    assert_eq!(printed.parse::<Puzzle>().unwrap().n(), 5);
}

#[test]
fn the_default_size_is_8() {
    let art = run_with(&[], &[]).ok();
    assert_eq!(art.parse::<Puzzle>().unwrap().n(), 8);
}

#[test]
fn arguments_that_cannot_be_are_refused() {
    let refused = |args: &[&str], message: &str| run_with(args, &[]).fails_as_usage(message);
    for n in ["3", "13", "0"] {
        let reason = format!("board size {n} is not in 4..=12");
        refused(
            &["-n", n],
            &format!("invalid value '{n}' for '-n <SIZE>': {reason}"),
        );
    }
    refused(
        &["-n", "x"],
        "invalid value 'x' for '-n <SIZE>': expected a number",
    );
    refused(
        &["--difficulty", "fiendish"],
        "invalid value 'fiendish' for '--difficulty <LEVEL>': \
         expected a difficulty: `easy`, `medium`, `hard`, `expert` or `master`",
    );
    for terrain in [
        "rocks",
        "rocks-",
        "rocks-x",
        "scattered--2",
        "scattered-+4",
        "scattered-04",
        "auto-2",
        "Open",
        "",
    ] {
        refused(
            &["--terrain", terrain],
            &format!(
                "invalid value '{terrain}' for '--terrain <TERRAIN>': expected a terrain: \
                 `auto`, `open`, `scattered-K` or `rocks-K` with a number K, \
                 written without a sign and without leading zeros"
            ),
        );
    }
    let seed = run_with(&["--seed", "18446744073709551616"], &[]);
    assert_eq!((seed.code, &seed.stdout[..]), (2, ""));
    assert_eq!(run(&[], "").code, 2);
    assert_eq!(run(&["draw"], "").code, 2);
}

#[test]
fn a_terrain_that_does_not_fit_the_size_is_an_error_of_the_generator() {
    for (args, message) in [
        (
            "--terrain rocks-3",
            "a board of size 8 cannot have 3 black cells: it takes an even number up to 60",
        ),
        (
            "-n 5 --terrain scattered-23",
            "a board of size 5 cannot have 23 black cells: it takes an odd number up to 21",
        ),
    ] {
        let args: Vec<&str> = args.split(' ').chain(["--seed", "1"]).collect();
        run_with(&args, &[]).fails(1, message);
    }
}
