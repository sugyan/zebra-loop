//! Prints the test vectors of the compact form, `tests/data/compact.json`.
//!
//! ```text
//! cargo run -p zebra-loop-core --features serde --example compact_vectors
//! ```
//!
//! A test compares the file with the same text.

#[path = "../tests/common/mod.rs"]
mod common;

fn main() {
    print!("{}", common::vectors::vectors());
}
