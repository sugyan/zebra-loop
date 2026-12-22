//! Puzzles of fixed seeds, pinned in `tests/data/golden.txt`.

mod common;

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::Path;

use common::{generated, params};
use zebra_loop_core::Difficulty::{self, Easy, Expert, Hard, Master, Medium};
use zebra_loop_generator::{GENERATOR_VERSION, Terrain};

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
# GENERATOR_VERSION stays the same. So if this file has to change, that constant has
# to go up. Then write the file again:
#
# cargo test -p zebra-loop-generator --test golden -- --ignored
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

#[test]
fn seeds_give_the_pinned_puzzles() {
    let pinned = include_str!("data/golden.txt");
    let golden = golden();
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

#[test]
#[ignore = "writes tests/data/golden.txt"]
fn write_the_pinned_puzzles() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/golden.txt");
    std::fs::write(path, golden()).expect("the file can be written");
}
