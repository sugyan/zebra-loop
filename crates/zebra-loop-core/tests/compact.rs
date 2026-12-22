//! The compact form of puzzles.

mod common;

use common::{EXAMPLE_COMPACT, example};
use zebra_loop_core::{CompactError, CompactField, Line, Puzzle};

#[test]
fn the_example_of_the_readme() {
    assert_eq!(example().to_compact(), EXAMPLE_COMPACT);
    assert_eq!(Puzzle::from_compact(EXAMPLE_COMPACT), Ok(example()));
}

#[test]
fn random_puzzles_round_trip() {
    for puzzle in common::random_puzzles() {
        let compact = puzzle.to_compact();
        assert_eq!(Puzzle::from_compact(&compact), Ok(puzzle), "{compact}");
        assert!(
            compact
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b)),
            "{compact}"
        );
    }
}

#[test]
fn malformed_texts_are_refused() {
    use CompactError::*;
    let (black, walls, counts) = (
        CompactField::Black,
        CompactField::Walls,
        CompactField::Counts,
    );
    let base64 = |field, found| Base64 { field, found };
    let length = |field, expected, found| Length {
        field,
        expected,
        found,
    };
    let cases = [
        ("", Version),
        ("z2.4.EAA.CAAI.EAYBAA", Version),
        ("Z1.4.EAA.CAAI.EAYBAA", Version),
        (" z1.4.EAA.CAAI.EAYBAA", Version),
        ("z14.EAA.CAAI.EAYBAA", Version),
        ("z1", Parts(1)),
        ("z1.4.EAA.CAAI", Parts(4)),
        ("z1.4.EAA.CAAI.EAYBAA.", Parts(6)),
        ("z1..EAA.CAAI.EAYBAA", Size),
        ("z1.1...", Size),
        ("z1.17.EAA.CAAI.EAYBAA", Size),
        ("z1.04.EAA.CAAI.EAYBAA", Size),
        ("z1.+4.EAA.CAAI.EAYBAA", Size),
        ("z1.four.EAA.CAAI.EAYBAA", Size),
        ("z1.4.EA+.CAAI.EAYBAA", base64(black, '+')),
        ("z1.4.EAA.CA/I.EAYBAA", base64(walls, '/')),
        ("z1.4.EAA.CAAI.EAYBAA=", base64(counts, '=')),
        ("z1.4.EAA.CAAI.EAYBAé", base64(counts, 'é')),
        ("z1.4.EA.CAAI.EAYBAA", length(black, 3, 2)),
        ("z1.4.EAA.CAAIA.EAYBAA", length(walls, 4, 5)),
        ("z1.4.EAA.CAAI.", length(counts, 6, 0)),
        ("z1.5.EAA.CAAI.EAYBAA", length(black, 6, 3)),
        // 16 bits in 3 characters of 6 bits.
        ("z1.4.EAB.CAAI.EAYBAA", UnusedBits(black)),
        ("z1.4.EAC.CAAI.EAYBAA", UnusedBits(black)),
        // 30 bits in 4 bytes, so in 6 characters.
        ("z1.4.EAA.CAAI.EAYBAB", UnusedBits(counts)),
        ("z1.4.EAA.CAAI.EAYBAg", UnusedBits(counts)),
        // 4 bits in 1 byte.
        ("z1.2.AA.AI.AAA", UnusedBits(walls)),
        ("z1.2.AA.AAA.AAA", length(walls, 2, 3)),
    ];
    for (text, error) in cases {
        assert_eq!(Puzzle::from_compact(text), Err(error), "{text}");
    }
}

/// A text with several errors is refused for the first one in this order: the
/// version, the number of parts, the size, then field by field a character, the
/// length and the unused bits, and last the codes of the counts.
#[test]
fn the_first_of_several_errors_is_reported() {
    use CompactError::*;
    let (black, walls, counts) = (
        CompactField::Black,
        CompactField::Walls,
        CompactField::Counts,
    );
    let base64 = |field, found| Base64 { field, found };
    let length = |field, expected, found| Length {
        field,
        expected,
        found,
    };
    let line = Line {
        vertical: true,
        index: 1,
    };
    let cases = [
        ("z2.99.+", Version),
        ("z1.99.+.+", Parts(4)),
        ("z1.99.+.+.+.+", Parts(6)),
        ("z1.99.+.+.+", Size),
        // The first wrong character, in a field that is too short or too long.
        ("z1.4.+/.+.+", base64(black, '+')),
        ("z1.4.EAAAA/+.+.+", base64(black, '/')),
        // Too long, and with bits after the end; the walls have a wrong character.
        ("z1.4.EABB.+.+", length(black, 3, 4)),
        ("z1.4.EAB.+.+", UnusedBits(black)),
        ("z1.4.EAA.CAAI+.+", base64(walls, '+')),
        ("z1.4.EAA.CAA.+", length(walls, 4, 3)),
        ("z1.4.EAA.CAAI.-AYBA", length(counts, 6, 5)),
        ("z1.4.EAA.CAAI.-AYBAB", UnusedBits(counts)),
        ("z1.4.EAA.CAAI.-AYBAA", CountCode { line, code: 31 }),
    ];
    for (text, error) in cases {
        assert_eq!(Puzzle::from_compact(text), Err(error), "{text}");
    }
}

#[test]
fn codes_that_are_no_count_are_refused() {
    let line = Line {
        vertical: true,
        index: 1,
    };
    let first_count = |digit: char| {
        let compact = format!("z1.4.AAA.AAAA.{digit}AAAAA");
        Puzzle::from_compact(&compact).map(|puzzle| puzzle.count(line))
    };
    // The five high bits of the first character are the code of the line: no
    // count, 0, 2 and 4, then what a board of size 4 has no use for.
    for (digit, count) in [('A', None), ('C', Some(0)), ('E', Some(2)), ('G', Some(4))] {
        assert_eq!(first_count(digit), Ok(count));
    }
    for (digit, code) in [('I', 4), ('K', 5), ('-', 31)] {
        assert_eq!(
            first_count(digit),
            Err(CompactError::CountCode { line, code })
        );
    }
}

/// Every puzzle has one compact form: a changed character is refused or gives
/// another puzzle, never the same one.
#[test]
fn no_edit_is_overlooked() {
    let digits = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut read = 0;
    for position in 0..EXAMPLE_COMPACT.len() {
        for digit in digits.chars().chain(['.']) {
            let mut text = EXAMPLE_COMPACT.to_string();
            text.replace_range(position..=position, &digit.to_string());
            if let Ok(puzzle) = Puzzle::from_compact(&text) {
                assert_eq!(puzzle.to_compact(), text);
                read += 1;
            }
        }
    }
    assert!(read > 5 * 64, "{read}");
}

#[test]
fn errors_say_what_is_wrong() {
    let line = Line {
        vertical: false,
        index: 3,
    };
    let cases = [
        (
            CompactError::Version,
            "expected a text that starts with `z1.`",
        ),
        (
            CompactError::Parts(4),
            "expected 5 parts separated by `.`, found 4",
        ),
        (CompactError::Size, "expected a board size from 2 to 16"),
        (
            CompactError::Base64 {
                field: CompactField::Walls,
                found: '/',
            },
            "walls: '/' is not a base64url character",
        ),
        (
            CompactError::Length {
                field: CompactField::Black,
                expected: 3,
                found: 2,
            },
            "black cells: expected 3 characters, found 2",
        ),
        (
            CompactError::UnusedBits(CompactField::Counts),
            "counts: the unused bits at the end are not 0",
        ),
        (
            CompactError::CountCode { line, code: 31 },
            "counts: the code 31 of horizontal line 3 is no count",
        ),
    ];
    for (error, message) in cases {
        assert_eq!(error.to_string(), message);
    }
}
