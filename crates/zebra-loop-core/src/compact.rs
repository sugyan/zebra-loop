//! The compact form: a puzzle on one line, safe in a URL.
//!
//! `z1.<n>.<black>.<walls>.<counts>`; the README of the crate describes the
//! fields. Every puzzle has exactly one compact form, and nothing else is read.

use std::fmt;

use crate::grid::{Grid, Line, MAX_N};
use crate::puzzle::Puzzle;

/// The version of the form, its first part.
const VERSION: &str = "z1";

/// Bits per grid line in the last field.
const COUNT_BITS: usize = 5;

/// The digits of base64url.
const BASE64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

impl Puzzle {
    /// The puzzle on one line, made of letters, digits, `-`, `_` and `.`.
    pub fn to_compact(&self) -> String {
        let grid = self.grid();
        let black: Vec<bool> = (0..grid.n_cells())
            .map(|cell| self.is_black(cell))
            .collect();
        let walls: Vec<bool> = (0..grid.n_sides())
            .map(|side| self.has_wall(side))
            .collect();
        let counts: Vec<bool> = grid
            .lines()
            .flat_map(|line| {
                let code = self.count(line).map_or(0, |count| count / 2 + 1);
                (0..COUNT_BITS).rev().map(move |bit| code >> bit & 1 == 1)
            })
            .collect();
        format!(
            "{VERSION}.{}.{}.{}.{}",
            grid.n(),
            encode(&black),
            encode(&walls),
            encode(&counts)
        )
    }

    /// Reads what [`Puzzle::to_compact`] writes.
    pub fn from_compact(compact: &str) -> Result<Puzzle, CompactError> {
        let mut parts = compact.split('.');
        if parts.next() != Some(VERSION) {
            return Err(CompactError::Version);
        }
        let found = 1 + parts.clone().count();
        let parts = std::array::from_fn(|_| parts.next());
        let ([Some(n), Some(black), Some(walls), Some(counts)], 5) = (parts, found) else {
            return Err(CompactError::Parts(found));
        };
        let n = (2..=MAX_N)
            .find(|size| size.to_string() == n)
            .ok_or(CompactError::Size)?;
        let grid = Grid::new(n);
        let black = decode(CompactField::Black, black, grid.n_cells())?;
        let walls = decode(CompactField::Walls, walls, grid.n_sides())?;
        let counts = decode(CompactField::Counts, counts, grid.n_lines() * COUNT_BITS)?;
        let counts = grid
            .lines()
            .zip(counts.chunks(COUNT_BITS))
            .map(|(line, bits)| {
                let code = bits.iter().fold(0, |code, &bit| code << 1 | u8::from(bit));
                match code {
                    0 => Ok(None),
                    _ if usize::from(code) <= n / 2 + 1 => Ok(Some((code - 1) * 2)),
                    _ => Err(CompactError::CountCode { line, code }),
                }
            })
            .collect::<Result<_, _>>()?;
        Ok(Puzzle::new(n, black, walls, counts).expect("lengths and counts have been checked"))
    }
}

/// Characters that a field of `bits` bits takes: base64 of whole bytes.
fn encoded_len(bits: usize) -> usize {
    (bits.div_ceil(8) * 8).div_ceil(6)
}

/// Unpadded base64url of the bytes that `bits` fill, the first bit being the
/// highest of the first byte; the bits left over at the end are 0.
fn encode(bits: &[bool]) -> String {
    (0..encoded_len(bits.len()))
        .map(|digit| {
            let value = (0..6).fold(0, |value, k| {
                let bit = bits.get(6 * digit + k).copied().unwrap_or(false);
                value << 1 | usize::from(bit)
            });
            char::from(BASE64[value])
        })
        .collect()
}

/// The value of a digit of base64url.
fn digit_value(c: char) -> Option<usize> {
    BASE64.iter().position(|&digit| char::from(digit) == c)
}

/// The `len` bits of a field. Nothing is stored before the length of the text is
/// known to be right, so a long text from outside takes no memory.
fn decode(field: CompactField, text: &str, len: usize) -> Result<Vec<bool>, CompactError> {
    if let Some(found) = text.chars().find(|&c| digit_value(c).is_none()) {
        return Err(CompactError::Base64 { field, found });
    }
    let (expected, found) = (encoded_len(len), text.len());
    if found != expected {
        return Err(CompactError::Length {
            field,
            expected,
            found,
        });
    }
    let mut bits: Vec<bool> = text
        .chars()
        .filter_map(digit_value)
        .flat_map(|value| (0..6).rev().map(move |bit| value >> bit & 1 == 1))
        .collect();
    if bits.drain(len..).any(|bit| bit) {
        return Err(CompactError::UnusedBits(field));
    }
    Ok(bits)
}

/// One of the three fields of the compact form.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompactField {
    /// One bit per cell.
    Black,
    /// One bit per side.
    Walls,
    /// Five bits per grid line.
    Counts,
}

impl fmt::Display for CompactField {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Black => "black cells",
            Self::Walls => "walls",
            Self::Counts => "counts",
        })
    }
}

/// Why a text is not the compact form of a puzzle.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CompactError {
    /// The text does not start with the known version `z1.`.
    Version,
    /// The text does not have five parts between its dots.
    Parts(usize),
    /// The second part is not a board size in `2..=MAX_N`, in plain decimal.
    Size,
    /// A field has a character that is no digit of base64url.
    Base64 { field: CompactField, found: char },
    /// A field does not have the number of characters that the size asks for.
    Length {
        field: CompactField,
        expected: usize,
        found: usize,
    },
    /// A bit after the end of a field's data is set.
    UnusedBits(CompactField),
    /// Five bits stand for a count that is larger than the board size.
    CountCode { line: Line, code: u8 },
}

impl fmt::Display for CompactError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Version => write!(f, "expected a text that starts with `{VERSION}.`"),
            Self::Parts(found) => write!(f, "expected 5 parts separated by `.`, found {found}"),
            Self::Size => write!(f, "expected a board size from 2 to {MAX_N}"),
            Self::Base64 { field, found } => {
                write!(f, "{field}: {found:?} is not a base64url character")
            }
            Self::Length {
                field,
                expected,
                found,
            } => write!(f, "{field}: expected {expected} characters, found {found}"),
            Self::UnusedBits(field) => write!(f, "{field}: the unused bits at the end are not 0"),
            Self::CountCode { line, code } => {
                write!(f, "counts: the code {code} of {line} is no count")
            }
        }
    }
}

impl std::error::Error for CompactError {}
