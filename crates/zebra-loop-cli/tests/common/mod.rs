//! Runs the built binary.

#![allow(dead_code)]

use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

/// What one run of the binary printed, and its exit code.
#[derive(Debug, PartialEq, Eq)]
pub struct Run {
    pub stdout: String,
    pub stderr: String,
    pub code: i32,
}

impl Run {
    /// The standard output of a run without an error.
    pub fn ok(self) -> String {
        assert_eq!(self.code, 0, "{self:?}");
        assert!(!self.stderr.contains("error"), "{self:?}");
        self.stdout
    }

    /// Asserts that the run printed nothing but this error.
    pub fn fails(self, code: i32, message: &str) {
        let expected = Run {
            stdout: String::new(),
            stderr: format!("error: {message}\n"),
            code,
        };
        assert_eq!(self, expected);
    }

    /// Asserts that clap refused the arguments with this error.
    pub fn fails_as_usage(self, message: &str) {
        assert_eq!((self.code, &self.stdout[..]), (2, ""), "{self:?}");
        let first = self.stderr.lines().next().unwrap();
        assert_eq!(first, format!("error: {message}"));
    }
}

/// The binary with these arguments, in the directory `tests/data`.
pub fn command(args: &[&str]) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_zebra-loop"));
    command
        .args(args)
        .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    command
}

/// Runs the binary with `input` as its standard input.
pub fn run(args: &[&str], input: impl AsRef<[u8]>) -> Run {
    let mut child = command(args).spawn().unwrap();
    // A run that is over before it reads closes the pipe.
    let _ = child.stdin.take().unwrap().write_all(input.as_ref());
    let output = child.wait_with_output().unwrap();
    Run {
        stdout: String::from_utf8(output.stdout).unwrap(),
        stderr: String::from_utf8(output.stderr).unwrap(),
        code: output.status.code().expect("the run was not killed"),
    }
}
