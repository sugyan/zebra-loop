//! Puzzles of fixed seeds: in `tests/data/golden.txt` on given terrains, with their
//! solutions, and in `tests/data/auto.txt` what the default parameters give. And the
//! check of the command that writes both files again: under the same generator version, a
//! record that stays in a file may not give anything else.

mod common;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::io::ErrorKind;
use std::path::Path;
use std::sync::LazyLock;

use common::{generated, params};
use zebra_loop_core::Difficulty::{self, Easy, Expert, Hard, Master, Medium};
use zebra_loop_core::{Rng64, sub_seed};
use zebra_loop_generator::{GENERATOR_VERSION, Params, SIZES, Terrain};

use Terrain::{Auto, Open, Rocks, Scattered};

/// Size, seed, difficulty and terrain of every pinned puzzle. All of them are made
/// with at most 20 attempts and without a band.
const CASES: &[(usize, u64, Difficulty, Terrain)] = &[
    (4, 0, Easy, Auto),
    (4, 1, Easy, Scattered(2)),
    (4, 1, Hard, Open),
    // No attempt gives this difficulty: the first of the easy puzzles.
    (4, 3, Medium, Rocks(2)),
    (5, 0, Easy, Rocks(5)),
    (5, 1, Medium, Open),
    (5, 2, Hard, Scattered(3)),
    (6, 0, Easy, Open),
    (6, 1, Medium, Scattered(2)),
    (6, 2, Medium, Rocks(4)),
    (6, 3, Hard, Auto),
    (6, 4, Expert, Auto),
    (6, 5, Expert, Scattered(2)),
    (6, 6, Master, Open),
    (6, 12, Master, Rocks(4)),
    (7, 0, Easy, Scattered(5)),
    (7, 1, Medium, Auto),
    (7, 2, Hard, Rocks(5)),
    (8, 0, Easy, Auto),
    (8, 1, Easy, Rocks(8)),
    (8, 2, Medium, Open),
    (8, 3, Medium, Scattered(6)),
    (8, 4, Hard, Auto),
    (8, u64::MAX, Hard, Rocks(4)),
    (8, 5, Expert, Rocks(6)),
    (8, 6, Expert, Open),
    (8, 7, Master, Scattered(4)),
    (8, 8, Master, Auto),
    (9, 0, Easy, Open),
    (9, 1, Medium, Rocks(7)),
    (9, 2, Hard, Scattered(7)),
    (10, 0, Easy, Auto),
    (10, 1, Medium, Scattered(10)),
    (10, 2, Medium, Auto),
    (10, 3, Hard, Open),
    (10, 4, Hard, Rocks(12)),
    (10, 5, Expert, Scattered(8)),
    (10, 6, Expert, Auto),
    (10, 7, Master, Rocks(6)),
    (10, 8, Master, Open),
    (12, 0, Hard, Auto),
];

fn golden() -> String {
    let mut text = format!(
        "\
# Puzzles of generator version {GENERATOR_VERSION}. Read by tests/golden.rs.
#
# A seed that is stored somewhere has to give the same puzzle for as long as
# GENERATOR_VERSION stays the same. So if a puzzle of this file has to change, that
# constant has to go up first. Then this writes the file again:
#
# cargo test -p zebra-loop-generator --test golden -- --ignored
#
# It refuses as long as a record that the file has before and after gives another
# puzzle, difficulty or number of attempts and the constant has not gone up. Records may
# be added and taken out under the same version, but not all at once. One that is taken
# out, or whose size, seed, difficulty or terrain is written in another way, is not
# compared.
#
# One record per puzzle: size, seed, difficulty and terrain that were asked for, the
# attempts it took, the difficulty of the puzzle and its compact form, then the art of
# the solution.
"
    );
    for &(n, seed, difficulty, terrain) in CASES {
        let found = generated(n, seed, Some(difficulty), &params(terrain, 20));
        writeln!(
            text,
            "\n{n} {seed} {difficulty} {terrain} -> {} {} {}\n{}",
            found.attempts,
            found.difficulty,
            found.puzzle.to_compact(),
            found.solution
        )
        .expect("writing to a string does not fail");
    }
    text
}

/// How many seeds from 0 on are pinned for each size with the default parameters.
const AUTO_SEEDS: u64 = 48;

/// What the default parameters give: one line per puzzle. The difficulties take turns,
/// and one call in six asks for none.
///
/// # Panics
/// If an entry of a list of [`Terrain::auto`] is not the terrain of any of the puzzles,
/// so that nobody would notice if it changed.
fn auto() -> String {
    let mut text = format!(
        "\
# Puzzles of generator version {GENERATOR_VERSION} with the default parameters. Read by
# tests/golden.rs. What the header of golden.txt says holds here too, and the same
# command writes this file.
#
# One line per puzzle: size, seed and difficulty that were asked for (`any`: none), the
# attempts it took, the difficulty of the puzzle and its compact form.
"
    );
    for n in SIZES {
        let list = Terrain::auto(n);
        let mut seen = vec![false; list.len()];
        text.push('\n');
        for seed in 0..AUTO_SEEDS {
            let targets = [
                None,
                Some(Easy),
                Some(Medium),
                Some(Hard),
                Some(Expert),
                Some(Master),
            ];
            let target = targets[seed as usize % targets.len()];
            let found = generated(n, seed, target, &Params::default());
            let asked = target.map_or("any", Difficulty::as_str);
            writeln!(
                text,
                "{n} {seed} {asked} -> {} {} {}",
                found.attempts,
                found.difficulty,
                found.puzzle.to_compact()
            )
            .expect("writing to a string does not fail");
            // Of a puzzle that was missed, the attempt that it is from is not known.
            if found.exact {
                let mut rng = Rng64::new(sub_seed(seed, u64::from(found.attempts - 1)));
                let terrain = Auto.choose(n, &mut rng);
                let entry = list.iter().position(|&(entry, _)| entry == terrain);
                seen[entry.expect("the terrain is on the list")] = true;
            }
        }
        let unseen = list.iter().zip(&seen).filter(|&(_, &seen)| !seen);
        let unseen: Vec<String> = unseen.map(|((entry, _), _)| entry.to_string()).collect();
        assert!(
            unseen.is_empty(),
            "{n}: more seeds are needed for {unseen:?}"
        );
    }
    text
}

/// The two files as they are in the repository.
const PINNED_GOLDEN: &str = include_str!("data/golden.txt");
const PINNED_AUTO: &str = include_str!("data/auto.txt");

/// The two files as the code gives them, made once for all tests.
static GOLDEN: LazyLock<String> = LazyLock::new(golden);
static AUTO: LazyLock<String> = LazyLock::new(auto);

/// How many changed puzzles an error names. It counts the others.
const NAMED: usize = 5;

/// The generator version that the first line of a pinned file names.
fn version(text: &str) -> Option<u32> {
    let (_, rest) = text.lines().next()?.split_once("generator version ")?;
    let end = rest.find(|c: char| !c.is_ascii_digit());
    rest[..end.unwrap_or(rest.len())].parse().ok()
}

/// The records of a pinned file: what was asked for, and what it gave. The art of a
/// solution is left out, since it follows from the puzzle.
fn records(text: &str) -> impl Iterator<Item = (&str, &str)> {
    text.lines()
        .filter(|line| !line.starts_with('#'))
        .filter_map(|line| line.split_once(" -> "))
}

/// Whether the text `new` may take the place of `old` in the pinned file `name`: under a
/// higher version always, under the same one if no record that both have gives another
/// puzzle, number of attempts or difficulty. Records that only one of them has are not
/// compared, so the two need a record in common, or `old` none at all: otherwise a change
/// of what is asked for, or of how it is written, would get everything past the check.
/// The error says what to do.
fn may_replace(name: &str, old: &str, new: &str) -> Result<(), String> {
    let Some(old_version) = version(old) else {
        return Err(format!(
            "{name}: its first line names no generator version, so nobody can tell whether \
             its puzzles may change. Bring back that line first."
        ));
    };
    let Some(new_version) = version(new) else {
        return Err(format!(
            "{name}: the first line of the new text names no generator version."
        ));
    };
    if old_version < new_version {
        return Ok(());
    }
    if old_version > new_version {
        return Err(format!(
            "{name}: its puzzles are of generator version {old_version}, but the new ones of \
             {new_version}. The version never goes down. Raise GENERATOR_VERSION in src/lib.rs \
             to {old_version} at least, or bring back the file of version {new_version}, then \
             run the command again."
        ));
    }
    let new: BTreeMap<&str, &str> = records(new).collect();
    if records(old).next().is_some() && !records(old).any(|(key, _)| new.contains_key(key)) {
        return Err(format!(
            "{name}: none of its records is in the new text, so nothing says whether the \
             puzzles of generator version {old_version} are still the same. Keep some of them. \
             If they have changed, raise GENERATOR_VERSION in src/lib.rs. Then run the command \
             again."
        ));
    }
    let changed: Vec<String> = records(old)
        .filter(|(key, value)| new.get(key).is_some_and(|new| new != value))
        .map(|(key, _)| format!("`{key}`"))
        .collect();
    if changed.is_empty() {
        return Ok(());
    }
    let mut keys = changed[..changed.len().min(NAMED)].join(", ");
    if changed.len() > NAMED {
        write!(keys, " and {} more", changed.len() - NAMED)
            .expect("writing to a string does not fail");
    }
    Err(format!(
        "{name}: records that changed under generator version {old_version}: {keys}. A seed \
         that is stored somewhere may give another puzzle now. Raise GENERATOR_VERSION in \
         src/lib.rs, then run the command again."
    ))
}

/// Writes the texts to the files of these names, if every file that exists
/// [may be replaced](may_replace). If one may not, or cannot be read, none is written, and
/// the error says so and has a line for each of them. A write that fails leaves the files
/// before it written.
fn replace(directory: &Path, files: &[(&str, &str)]) -> Result<(), String> {
    let mut errors = Vec::new();
    for &(name, new) in files {
        match std::fs::read_to_string(directory.join(name)) {
            Ok(old) => errors.extend(may_replace(name, &old, new).err()),
            Err(error) if error.kind() == ErrorKind::NotFound => {}
            Err(error) => errors.push(format!("{name}: {error}")),
        }
    }
    if !errors.is_empty() {
        return Err(format!("no file was written\n{}", errors.join("\n")));
    }
    for &(name, new) in files {
        std::fs::write(directory.join(name), new).map_err(|error| format!("{name}: {error}"))?;
    }
    Ok(())
}

/// Writes what the code gives to the two pinned files in `directory`, if it
/// [may replace](replace) them.
fn write_pinned(directory: &Path) -> Result<(), String> {
    replace(directory, &[("golden.txt", &GOLDEN), ("auto.txt", &AUTO)])
}

#[test]
fn seeds_give_the_pinned_puzzles_with_the_default_parameters() {
    let pinned = PINNED_AUTO;
    let auto = AUTO.as_str();
    for (found, expected) in auto.lines().zip(pinned.lines()) {
        assert_eq!(found, expected);
    }
    assert_eq!(auto, pinned);
}

#[test]
fn seeds_give_the_pinned_puzzles() {
    let pinned = PINNED_GOLDEN;
    let golden = GOLDEN.as_str();
    for (found, expected) in golden.split("\n\n").zip(pinned.split("\n\n")) {
        assert_eq!(found, expected);
    }
    assert_eq!(golden, pinned);
}

#[test]
fn the_cases_cover_sizes_difficulties_and_terrains() {
    let sizes: BTreeSet<usize> = CASES.iter().map(|case| case.0).collect();
    assert!((4..=10).all(|n| sizes.contains(&n)));
    for difficulty in [Expert, Master] {
        let covers = |n| CASES.iter().any(|case| (case.0, case.2) == (n, difficulty));
        assert!([6, 8, 10].into_iter().all(covers), "{difficulty}");
    }
    for difficulty in Difficulty::ALL {
        for kind in ["auto", "open", "scattered", "rocks"] {
            let covered = |case: &&(usize, u64, Difficulty, Terrain)| {
                case.2 == difficulty && case.3.to_string().starts_with(kind)
            };
            assert!(
                CASES.iter().any(|case| covered(&case)),
                "{difficulty} {kind}"
            );
        }
    }
}

/// A file in the form of `golden.txt`, of generator version 1.
const OLD: &str = "\
# Puzzles of generator version 1. Read by a test.
#
# 4 9 easy open -> no record, but a comment.

4 0 easy auto -> 1 easy z1.4.AAA
  +---+
  | ┌ |

4 1 easy open -> 2 easy z1.4.BBB
  +---+
  | ─ |

4 1 hard open -> 3 hard z1.4.CCC
  +---+
  | └ |
";

/// `text` with `from`, which it has once, replaced by `to`.
fn with(text: &str, from: &str, to: &str) -> String {
    assert_eq!(text.matches(from).count(), 1, "{from}");
    text.replace(from, to)
}

/// A file in the form of `auto.txt` with `number` records, all with the same value.
fn many(number: usize, value: &str) -> String {
    let mut text = String::from("# Puzzles of generator version 1.\n\n");
    for seed in 0..number {
        writeln!(text, "8 {seed} any -> {value}").expect("writing to a string does not fail");
    }
    text
}

#[test]
fn a_file_may_be_replaced_by_itself() {
    assert_eq!(may_replace("a.txt", OLD, OLD), Ok(()));
}

#[test]
fn a_record_may_not_change_under_the_same_version() {
    for (from, to) in [
        ("2 easy z1.4.BBB", "2 easy z1.4.BBC"),
        ("2 easy z1.4.BBB", "4 easy z1.4.BBB"),
        ("2 easy z1.4.BBB", "2 medium z1.4.BBB"),
    ] {
        let new = with(OLD, from, to);
        assert_eq!(
            may_replace("a.txt", OLD, &new).unwrap_err(),
            "a.txt: records that changed under generator version 1: `4 1 easy open`. A seed \
             that is stored somewhere may give another puzzle now. Raise GENERATOR_VERSION in \
             src/lib.rs, then run the command again."
        );
        let raised = with(&new, "generator version 1", "generator version 2");
        assert_eq!(may_replace("a.txt", OLD, &raised), Ok(()));
        // As numbers: 10 comes after 9.
        let nine = with(OLD, "generator version 1", "generator version 9");
        let ten = with(&new, "generator version 1", "generator version 10");
        assert_eq!(may_replace("a.txt", &nine, &ten), Ok(()));
    }
}

#[test]
fn an_error_names_the_first_changed_records_and_counts_the_others() {
    let error = |n| may_replace("a.txt", &many(n, "1 easy A"), &many(n, "1 easy B"));
    let five = "`8 0 any`, `8 1 any`, `8 2 any`, `8 3 any`, `8 4 any`";
    let all = error(5).unwrap_err();
    assert!(all.contains(&format!("version 1: {five}. A seed")), "{all}");
    let some = error(12).unwrap_err();
    assert!(
        some.contains(&format!("version 1: {five} and 7 more. A seed")),
        "{some}"
    );
}

#[test]
fn records_may_be_added_taken_out_and_exchanged_under_the_same_version() {
    let first = "4 0 easy auto -> 1 easy z1.4.AAA\n  +---+\n  | ┌ |\n\n";
    let second = "4 1 easy open -> 2 easy z1.4.BBB\n  +---+\n  | ─ |\n\n";
    let shorter = with(OLD, second, "");
    assert_eq!(may_replace("a.txt", OLD, &shorter), Ok(()));
    assert_eq!(may_replace("a.txt", &shorter, OLD), Ok(()));
    let exchanged = with(
        OLD,
        &format!("{first}{second}"),
        &format!("{second}{first}"),
    );
    assert_eq!(may_replace("a.txt", OLD, &exchanged), Ok(()));
}

#[test]
fn files_without_a_record_in_common_are_not_compared_but_refused() {
    // Every record changed, and every key written in another way.
    let renamed = OLD
        .replace(" open -> ", " free -> ")
        .replace(" auto -> ", " any -> ");
    let other = renamed.replace("z1.4.", "z1.4.X");
    for new in [&renamed, &other] {
        let error = may_replace("a.txt", OLD, new).unwrap_err();
        assert!(
            error.starts_with("a.txt: none of its records is in the new text"),
            "{error}"
        );
        assert!(error.contains("Keep some of them."), "{error}");
        assert!(error.contains("raise GENERATOR_VERSION"), "{error}");
        let raised = with(new, "generator version 1", "generator version 2");
        assert_eq!(may_replace("a.txt", OLD, &raised), Ok(()));
    }
    // One record in common is enough, and a file without records is replaced by anything.
    let one = with(&renamed, "4 1 hard free -> ", "4 1 hard open -> ");
    assert_eq!(may_replace("a.txt", OLD, &one), Ok(()));
    let header = "# Puzzles of generator version 1.\n";
    assert_eq!(may_replace("a.txt", header, &other), Ok(()));
    assert!(may_replace("a.txt", OLD, header).is_err());
}

#[test]
fn the_art_and_the_comments_are_not_compared() {
    let art = with(OLD, "| ─ |", "| │ |");
    assert_eq!(may_replace("a.txt", OLD, &art), Ok(()));
    let comment = with(OLD, "-> no record", "-> still no record");
    assert_eq!(may_replace("a.txt", OLD, &comment), Ok(()));
}

#[test]
fn a_file_without_a_version_or_with_a_higher_one_is_not_replaced() {
    // The version has to be in the first line.
    for old in [
        "",
        "4 0 easy auto -> 1 easy z1.4.AAA\n",
        &with(OLD, "generator version 1", "generator"),
        &with(OLD, "generator version 1", "generator version one"),
        &format!("#\n{OLD}"),
    ] {
        let error = may_replace("a.txt", old, OLD).unwrap_err();
        assert!(
            error.starts_with("a.txt: its first line names no generator version"),
            "{error}"
        );
        assert!(error.ends_with("Bring back that line first."), "{error}");
        assert_eq!(
            may_replace("a.txt", OLD, old).unwrap_err(),
            "a.txt: the first line of the new text names no generator version.",
            "{old}"
        );
    }
    let higher = with(OLD, "generator version 1", "generator version 3");
    assert_eq!(
        may_replace("a.txt", &higher, OLD).unwrap_err(),
        "a.txt: its puzzles are of generator version 3, but the new ones of 1. The version \
         never goes down. Raise GENERATOR_VERSION in src/lib.rs to 3 at least, or bring back \
         the file of version 1, then run the command again."
    );
}

#[test]
fn the_pinned_files_may_be_replaced_by_what_the_code_gives() {
    assert_eq!(may_replace("golden.txt", PINNED_GOLDEN, &GOLDEN), Ok(()));
    assert_eq!(may_replace("auto.txt", PINNED_AUTO, &AUTO), Ok(()));
}

/// The new text is the file itself, so that this holds for a changed generator too.
#[test]
fn one_changed_character_in_any_record_of_the_pinned_files_is_noticed() {
    let auto_records = SIZES.count() * AUTO_SEEDS as usize;
    for (name, pinned, number) in [
        ("golden.txt", PINNED_GOLDEN, CASES.len()),
        ("auto.txt", PINNED_AUTO, auto_records),
    ] {
        let lines: Vec<&str> = pinned
            .lines()
            .filter(|line| line.contains(" -> "))
            .collect();
        assert_eq!(lines.len(), number, "{name}");
        for line in lines {
            let (key, _) = line.split_once(" -> ").expect("the line has an arrow");
            let last = if line.ends_with('A') { "B" } else { "A" };
            let changed = format!("{}{last}\n", &line[..line.len() - 1]);
            let old = with(pinned, &format!("{line}\n"), &changed);
            let error = may_replace(name, &old, pinned).unwrap_err();
            assert!(error.starts_with(&format!("{name}: ")), "{error}");
            assert!(error.contains(&format!(": `{key}`. ")), "{error}");
        }
    }
}

/// An empty directory for the files of one test, which removes it at its end. The name
/// has the id of the process, so that two runs at once do not share it.
#[cfg(not(target_family = "wasm"))]
fn scratch(name: &str) -> std::path::PathBuf {
    let name = format!("{name}-{}", std::process::id());
    let directory = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    match std::fs::remove_dir_all(&directory) {
        Err(error) if error.kind() != ErrorKind::NotFound => panic!("{error}"),
        _ => {}
    }
    std::fs::create_dir_all(&directory).expect("the directory can be made");
    directory
}

/// Not on WebAssembly, where a test can only write to the directory of the crate.
#[cfg(not(target_family = "wasm"))]
#[test]
fn either_all_files_are_written_or_none() {
    let directory = scratch("golden");
    let files = || {
        ["a.txt", "b.txt"].map(|name| {
            std::fs::read_to_string(directory.join(name)).expect("the file has been written")
        })
    };
    let changed = with(OLD, "z1.4.BBB", "z1.4.BBC");
    let raised = with(&changed, "generator version 1", "generator version 2");
    let shorter = with(OLD, "4 0 easy auto -> 1 easy z1.4.AAA\n", "");

    // Files that do not exist are written.
    assert_eq!(
        replace(&directory, &[("a.txt", OLD), ("b.txt", OLD)]),
        Ok(())
    );
    assert_eq!(files(), [OLD, OLD]);
    // One that may not be replaced keeps the other from being written.
    for (a, b, refused) in [
        (&changed, &shorter, &["a.txt"][..]),
        (&shorter, &changed, &["b.txt"]),
        (&changed, &changed, &["a.txt", "b.txt"]),
    ] {
        let error = replace(&directory, &[("a.txt", a), ("b.txt", b)]).unwrap_err();
        let mut lines = error.lines();
        assert_eq!(lines.next(), Some("no file was written"));
        let names: Vec<&str> = lines.map(|line| &line[..5]).collect();
        assert_eq!(names, refused, "{error}");
        assert_eq!(files(), [OLD, OLD]);
    }
    assert_eq!(
        replace(&directory, &[("a.txt", &raised), ("b.txt", &shorter)]),
        Ok(())
    );
    assert_eq!(files(), [raised.as_str(), shorter.as_str()]);
    // A file that is there but cannot be read is not taken for one that is missing.
    let unreadable = [b'#', 0xff, b'\n'];
    std::fs::write(directory.join("b.txt"), unreadable).expect("the file can be written");
    let error = replace(&directory, &[("a.txt", &raised), ("b.txt", &shorter)]).unwrap_err();
    assert!(error.starts_with("no file was written\nb.txt: "), "{error}");
    let left = std::fs::read(directory.join("b.txt")).expect("the file is still there");
    assert_eq!(left, unreadable);
    std::fs::remove_dir_all(&directory).expect("the directory can be removed");
}

/// The command itself, on copies of the two files. They are copies of what the code gives,
/// so that this holds for a changed generator too.
#[cfg(not(target_family = "wasm"))]
#[test]
fn the_command_refuses_changed_puzzles_and_writes_the_others() {
    let directory = scratch("golden-command");
    let put = |name: &str, text: &str| {
        std::fs::write(directory.join(name), text).expect("the file can be written");
    };
    let read = |name: &str| {
        std::fs::read_to_string(directory.join(name)).expect("the file has been written")
    };
    // The last record of each file, with another puzzle.
    let changed = |text: &str| {
        let text = text.trim_end_matches('\n');
        let line = text.rfind(" -> ").expect("the file has a record");
        let end = line + text[line..].find('\n').unwrap_or(text.len() - line);
        format!("{}X{}\n", &text[..end], &text[end..])
    };
    let shorter = |text: &str| {
        let record = text.rfind("\n8 0 ").expect("the file has this record");
        let end = record + 1 + text[record + 1..].find('\n').expect("the line ends");
        format!("{}{}", &text[..record], &text[end..])
    };

    // The file that is not refused lacks a record, so that writing it would show.
    for (golden, auto, refused) in [
        (
            changed(&GOLDEN),
            shorter(&AUTO),
            "golden.txt: records that changed",
        ),
        (
            shorter(&GOLDEN),
            changed(&AUTO),
            "auto.txt: records that changed",
        ),
    ] {
        put("golden.txt", &golden);
        put("auto.txt", &auto);
        let error = write_pinned(&directory).unwrap_err();
        let lines: Vec<&str> = error.lines().collect();
        assert_eq!(lines.len(), 2, "{error}");
        assert_eq!(lines[0], "no file was written");
        assert!(lines[1].starts_with(refused), "{error}");
        assert_eq!([read("golden.txt"), read("auto.txt")], [golden, auto]);
    }
    // Files that lack a record are written again, whole.
    put("golden.txt", &shorter(&GOLDEN));
    put("auto.txt", &shorter(&AUTO));
    assert_ne!(read("golden.txt"), *GOLDEN);
    assert_ne!(read("auto.txt"), *AUTO);
    assert_eq!(write_pinned(&directory), Ok(()));
    assert_eq!(
        [read("golden.txt"), read("auto.txt")],
        [GOLDEN.clone(), AUTO.clone()]
    );
    std::fs::remove_dir_all(&directory).expect("the directory can be removed");
}

/// # Panics
/// If a file [may not be replaced](may_replace); both stay as they were then. Or if one
/// cannot be read or written.
#[test]
#[ignore = "writes tests/data/golden.txt and tests/data/auto.txt"]
fn write_the_pinned_puzzles() {
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data");
    if let Err(errors) = write_pinned(&data) {
        panic!("{errors}");
    }
}
