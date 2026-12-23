//! Reading a puzzle.

use std::io::{self, Read};
use std::path::Path;

use serde_json::Value;
use zebra_loop_core::Puzzle;

use crate::error::{CliError, ParseError};

/// The glyphs of a loop in the art of a solution.
const LOOP_GLYPHS: [char; 6] = ['─', '│', '┌', '┐', '└', '┘'];

const BYTE_ORDER_MARK: char = '\u{feff}';

/// Reads a puzzle from `file`, or from standard input.
pub fn read_puzzle(file: Option<&Path>) -> Result<Puzzle, CliError> {
    let text = match file {
        Some(path) => std::fs::read_to_string(path),
        None => {
            let mut text = String::new();
            io::stdin().read_to_string(&mut text).map(|_| text)
        }
    };
    let text = text.map_err(|error| CliError::Read(file.map(Path::to_path_buf), error))?;
    Ok(parse_puzzle(&text)?)
}

/// Reads whatever `generate` prints. The first character that is not white space
/// tells the forms apart: `z` starts the compact form, `{` JSON, and everything
/// else is taken for art. A byte order mark before it, as some editors write one, is
/// skipped.
///
/// The solution that `generate --solution` prints after the puzzle is skipped, but
/// nothing else is: another text after a puzzle is an error.
fn parse_puzzle(text: &str) -> Result<Puzzle, ParseError> {
    let text = text.strip_prefix(BYTE_ORDER_MARK).unwrap_or(text);
    if text.trim_start().starts_with('{') {
        return parse_json(text).map_err(ParseError::Json);
    }
    parse_text(text).or_else(|error| parse_solved(text).ok_or(error))
}

/// Reads art or the compact form.
fn parse_text(text: &str) -> Result<Puzzle, ParseError> {
    let compact = text.trim();
    if compact.starts_with('z') {
        Puzzle::from_compact(compact).map_err(ParseError::Compact)
    } else {
        text.parse().map_err(ParseError::Art)
    }
}

/// Reads a puzzle that is followed by a blank line and its own art, with whatever
/// pieces of a loop in the open cells.
fn parse_solved(text: &str) -> Option<Puzzle> {
    let is_blank = |line: &&str| line.trim().is_empty();
    let mut lines = text.lines().skip_while(is_blank);
    let first: Vec<&str> = lines.by_ref().take_while(|line| !is_blank(line)).collect();
    let second: Vec<&str> = lines.collect();
    let puzzle = parse_text(&first.join("\n")).ok()?;
    let undrawn = second.join("\n").replace(LOOP_GLYPHS, ".");
    (undrawn.parse() == Ok(puzzle.clone())).then_some(puzzle)
}

/// Reads the serde form of a puzzle, or an object that has one as its `puzzle`.
fn parse_json(text: &str) -> serde_json::Result<Puzzle> {
    let mut value: Value = serde_json::from_str(text)?;
    let puzzle = value.get_mut("puzzle").map(Value::take);
    serde_json::from_value(puzzle.unwrap_or(value))
}

#[cfg(test)]
mod tests {
    use super::*;

    const COMPACT: &str = "z1.4.EAA.CAAI.EAYBAA";
    const ART: &str = "      2       4
  +---+---+---+---+
  | .   .   .   # |
  +   +   +   +   +
  | .   . | .   . |
2 +   +   +   +   +
  | .   .   .   . |
  +---+   +   +   +
  | .   .   .   . |
  +---+---+---+---+";
    const SECOND: &str = "      2       4
  +---+---+---+---+
  | ┌   ┐   ┌   # |
  +   +   +   +   +
  | .   │ | .   . |
2 +   +   +   +   +
  | .   .   ─   . |
  +---+   +   +   +
  | └   .   .   ┘ |
  +---+---+---+---+";

    fn puzzle() -> Puzzle {
        ART.parse().unwrap()
    }

    fn error(text: &str) -> String {
        parse_puzzle(text).unwrap_err().to_string()
    }

    #[test]
    fn the_start_of_a_text_tells_its_form() {
        let puzzle = puzzle();
        assert_eq!(puzzle.to_compact(), COMPACT);
        let json = serde_json::to_string(&puzzle).unwrap();
        let wrapped = format!("{{\"puzzle\": {json}, \"exact\": true}}");
        for text in [ART, COMPACT, &json, &wrapped] {
            for text in [text.to_string(), format!("\n \r\n{text}\r\n\n  \n")] {
                assert_eq!(parse_puzzle(&text).unwrap(), puzzle, "{text}");
            }
        }
    }

    #[test]
    fn one_byte_order_mark_is_skipped() {
        let puzzle = puzzle();
        let json = serde_json::to_string(&puzzle).unwrap();
        for text in [ART, COMPACT, &json, &format!("{ART}\n\n{SECOND}\n")] {
            let marked = format!("{BYTE_ORDER_MARK}{text}");
            assert_eq!(parse_puzzle(&marked).unwrap(), puzzle, "{text}");
            let twice = format!("{BYTE_ORDER_MARK}{marked}");
            assert!(parse_puzzle(&twice).is_err(), "{text}");
        }
        assert_eq!(error("\u{feff}\n"), "the text is blank");
    }

    #[test]
    fn the_solution_after_a_puzzle_is_skipped() {
        for first in [ART, COMPACT] {
            let text = format!("\n{first}\n\n{SECOND}\n");
            for text in [text.clone(), text.replace('\n', "\r\n")] {
                assert_eq!(parse_puzzle(&text).unwrap(), puzzle(), "{text}");
            }
        }
    }

    #[test]
    fn nothing_else_may_follow_a_puzzle() {
        let after_art = "line 12, column 1: expected nothing after the frame";
        let other = SECOND.replace(" | .   . |", "   .   . |");
        for second in ["1", COMPACT, &other, &format!("{SECOND}\n\n{SECOND}")] {
            assert_eq!(error(&format!("{ART}\n\n{second}")), after_art, "{second}");
            let after_compact = parse_puzzle(&format!("{COMPACT}\n\n{second}"));
            assert!(
                matches!(after_compact, Err(ParseError::Compact(_))),
                "{second}"
            );
        }
        // Without the blank line it is not what `generate` prints.
        assert!(parse_puzzle(&format!("{ART}\n{SECOND}")).is_err());
        assert!(parse_puzzle(SECOND).is_err());
    }

    #[test]
    fn errors_are_those_of_the_form() {
        for (text, message) in [
            ("", "the text is blank"),
            (" \r\n\n", "the text is blank"),
            ("z2.4.EAA", "expected a text that starts with `z1.`"),
            (
                "hello",
                "line 1, column 1: expected the frame `+---+...---+`",
            ),
            (
                &ART.replace("# |", "o |"),
                "line 3, column 17: expected a cell `.` or `#`",
            ),
            ("{\"puzzle\": {}}", "missing field `n`"),
            ("{}", "missing field `n`"),
            (
                "{\"puzzle\": [2,[],[],[null],[null]]}",
                "invalid type: sequence, expected a puzzle: \
                 an object with `n`, `black`, `walls`, `vertical` and `horizontal`",
            ),
            ("{", "EOF while parsing an object at line 1 column 1"),
        ] {
            assert_eq!(error(text), message, "{text}");
        }
    }
}
