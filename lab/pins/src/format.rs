//! The text forms that the data files share.

use lab_core::{Clue, Puzzle};

/// The compact form of a puzzle, as the README of `zebra-loop-core` describes it.
/// Written out here because the lab does not use the code of the product.
pub(crate) fn compact(puzzle: &Puzzle) -> String {
    let n = puzzle.n;
    let mut walls = vec![false; puzzle.grid().n_sides()];
    let mut codes = vec![0; 2 * (n - 1)];
    for clue in &puzzle.clues {
        match *clue {
            Clue::Wall { side } => walls[side] = true,
            Clue::LineCount {
                vertical,
                index,
                n: count,
            } => {
                let first = if vertical { 0 } else { n - 1 };
                codes[first + index - 1] = count / 2 + 1;
            }
            _ => unreachable!("only walls and line counts are put into a puzzle"),
        }
    }
    let counts: Vec<bool> = codes
        .iter()
        .flat_map(|code| [16, 8, 4, 2, 1].map(|bit| code & bit != 0))
        .collect();
    let [black, walls, counts] = [&puzzle.blocked, &walls, &counts].map(|bits| base64url(bits));
    format!("z1.{n}.{black}.{walls}.{counts}")
}

/// Bits in hexadecimal digits, the highest bit first, filled up with zeros.
pub(crate) fn hex(bits: &[bool]) -> String {
    digits(bits, 4, b"0123456789abcdef")
}

/// Bits as bytes, filled up with zeros, in base64url without padding.
fn base64url(bits: &[bool]) -> String {
    let mut bits = bits.to_vec();
    bits.resize(bits.len().next_multiple_of(8), false);
    digits(
        &bits,
        6,
        b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_",
    )
}

/// One digit of `alphabet` for every `width` bits, the highest bit first; the last
/// digit is filled up with zeros.
fn digits(bits: &[bool], width: usize, alphabet: &[u8]) -> String {
    bits.chunks(width)
        .map(|chunk| {
            let value = chunk
                .iter()
                .fold(0, |value, &bit| 2 * value + usize::from(bit));
            char::from(alphabet[value << (width - chunk.len())])
        })
        .collect()
}
