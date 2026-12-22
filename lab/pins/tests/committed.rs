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
