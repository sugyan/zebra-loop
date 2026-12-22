//! Prints `crates/zebra-loop-sampler/tests/data/pinned.txt`.

fn main() {
    print!("{}", lab_pins::sampler::file());
}
