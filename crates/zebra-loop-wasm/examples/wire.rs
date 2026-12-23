//! Prints the golden file of the wire format, `tests/data/wire.json`.
//!
//! ```text
//! cargo run -p zebra-loop-wasm --example wire
//! ```
//!
//! A test compares the file with the same text.

#[path = "../tests/support/mod.rs"]
mod support;

fn main() {
    print!("{}", support::wire());
}
