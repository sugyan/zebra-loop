//! `zebra-loop --version`.

mod common;

use common::{Run, run};
use zebra_loop_generator::GENERATOR_VERSION;

#[test]
fn the_versions_of_the_package_and_of_the_generator_are_printed() {
    let package = env!("CARGO_PKG_VERSION");
    let expected = Run {
        stdout: format!("zebra-loop {package} (generator version {GENERATOR_VERSION})\n"),
        stderr: String::new(),
        code: 0,
    };
    for option in ["--version", "-V"] {
        assert_eq!(run(&[option], ""), expected, "{option}");
    }
}
