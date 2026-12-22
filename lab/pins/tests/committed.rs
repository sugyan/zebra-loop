//! The data files in the repository are what the writers write.
//!
//! A failure means that a writer, or the lab code below it, no longer gives the
//! values the product is held to. The values must never change, so it is the code
//! that has to be put right, not the file.

/// Compares two texts line by line, so that a failure shows one line and not two
/// whole files.
fn assert_same(written: &str, committed: &str) {
    for (i, (written, committed)) in written.lines().zip(committed.lines()).enumerate() {
        assert_eq!(written, committed, "line {}", i + 1);
    }
    assert!(written == committed, "one is longer than the other");
}

#[test]
fn the_data_of_the_sampler() {
    let committed = include_str!("../../../crates/zebra-loop-sampler/tests/data/pinned.txt");
    assert_same(&lab_pins::sampler::file(), committed);
}

#[test]
fn the_data_of_the_logic_solver() {
    let committed = include_str!("../../../crates/zebra-loop-solver/tests/data/logic.txt");
    assert_same(&lab_pins::logic::file(), committed);
}

#[test]
fn the_data_of_the_colour_count() {
    let committed = include_str!("../../../crates/zebra-loop-solver/tests/data/areas.txt");
    assert_same(&lab_pins::areas::file(), committed);
}

const SOLVER: &str = include_str!("../../../crates/zebra-loop-solver/tests/data/lab.txt");

/// All but the last twelve puzzles, which take most of the time.
#[test]
fn the_data_of_the_solver_up_to_the_long_searches() {
    let n_puzzles = SOLVER.lines().filter(|line| !line.starts_with('#')).count();
    let start = lab_pins::solver::start_of_file(n_puzzles);
    let n_lines = start.lines().count();
    assert_eq!(SOLVER.lines().count(), n_lines + 12);
    let committed: String = SOLVER.split_inclusive('\n').take(n_lines).collect();
    assert_same(&start, &committed);
}

#[test]
#[ignore = "half a minute of long searches"]
fn the_data_of_the_solver() {
    assert_same(&lab_pins::solver::file(), SOLVER);
}
