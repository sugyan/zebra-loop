//! The art form: boards drawn with characters, and read back.
//!
//! A row of cells and a row of grid line take turns. Each cell is four columns
//! wide, and the frame starts after a margin that holds the counts of the
//! horizontal grid lines:
//!
//! ```text
//!       2       4
//!   +---+---+---+---+
//!   | .   .   .   # |
//!   +   +   +   +   +
//!   | .   . | .   . |
//! 2 +   +   +   +   +
//! ```

use std::fmt;
use std::str::FromStr;

use crate::grid::{CellId, Dir, Grid, Line, MAX_N};
use crate::puzzle::{Puzzle, PuzzleError, check_count};
use crate::solution::{Solution, SolutionError};

const OPEN: char = '.';
const BLACK: char = '#';

/// The glyph of an open cell of a solution, with the directions of its two
/// lines.
const LOOP_GLYPHS: [(char, [Dir; 2]); 6] = [
    ('─', [Dir::E, Dir::W]),
    ('│', [Dir::N, Dir::S]),
    ('┌', [Dir::E, Dir::S]),
    ('┐', [Dir::S, Dir::W]),
    ('└', [Dir::N, Dir::E]),
    ('┘', [Dir::N, Dir::W]),
];

/// Columns before the frame: the widest count that the size allows, and a space.
fn margin(n: usize) -> usize {
    if n < 10 { 2 } else { 3 }
}

// ----- writing -----

impl fmt::Display for Puzzle {
    /// The art form, without a newline at the end.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let glyph = |cell| if self.is_black(cell) { BLACK } else { OPEN };
        write_art(f, self.grid(), glyph, Some(self))
    }
}

impl fmt::Display for Solution {
    /// The loop drawn in a board without walls and counts, without a newline at
    /// the end.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_art(f, self.grid(), |cell| loop_glyph(self, cell), None)
    }
}

impl Solution {
    /// The art of `puzzle` with the loop drawn in its cells. The loop need not
    /// solve the puzzle: where it does not, the art shows how.
    ///
    /// # Panics
    /// If `puzzle` has another size or other black cells.
    pub fn over<'a>(&'a self, puzzle: &'a Puzzle) -> impl fmt::Display + 'a {
        assert!(
            self.is_on_board_of(puzzle),
            "the solution is not one of the puzzle's board"
        );
        Over {
            solution: self,
            puzzle,
        }
    }
}

struct Over<'a> {
    solution: &'a Solution,
    puzzle: &'a Puzzle,
}

impl fmt::Display for Over<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let glyph = |cell| loop_glyph(self.solution, cell);
        write_art(f, self.puzzle.grid(), glyph, Some(self.puzzle))
    }
}

fn loop_glyph(solution: &Solution, cell: CellId) -> char {
    let has_line = |d| {
        let side = solution.grid().cell_side(cell, d);
        side.is_some_and(|side| solution.has_line(side))
    };
    LOOP_GLYPHS
        .into_iter()
        .find(|(_, dirs)| dirs.iter().all(|&d| has_line(d)))
        .map_or(BLACK, |(glyph, _)| glyph)
}

/// Draws a board with the given glyph in each cell, and the walls and counts of
/// `clues`.
fn write_art(
    f: &mut fmt::Formatter<'_>,
    grid: Grid,
    glyph: impl Fn(CellId) -> char,
    clues: Option<&Puzzle>,
) -> fmt::Result {
    let n = grid.n();
    let margin = margin(n);
    let count = |line| clues.and_then(|puzzle| puzzle.count(line));
    let has_wall = |side| clues.is_some_and(|puzzle| puzzle.has_wall(side));

    let mut top = String::new();
    for index in 1..n {
        let vertical = true;
        if let Some(count) = count(Line { vertical, index }) {
            // The last digit stands above the `+` of the line.
            let width = margin + 4 * index + 1 - top.len();
            top += &format!("{count:>width$}");
        }
    }
    if !top.is_empty() {
        writeln!(f, "{top}")?;
    }

    let frame = format!("{:margin$}+{}", "", "---+".repeat(n));
    writeln!(f, "{frame}")?;
    for r in 0..n {
        if r > 0 {
            let line = Line {
                vertical: false,
                index: r,
            };
            let count = count(line).map_or(String::new(), |count| count.to_string());
            write!(f, "{count:>width$} +", width = margin - 1)?;
            for c in 0..n {
                let wall = has_wall(grid.h_side(r - 1, c));
                write!(f, "{}+", if wall { "---" } else { "   " })?;
            }
            writeln!(f)?;
        }
        write!(f, "{:margin$}|", "")?;
        for c in 0..n {
            let wall = c + 1 == n || has_wall(grid.v_side(r, c));
            let glyph = glyph(grid.cell(r, c));
            write!(f, " {glyph} {}", if wall { '|' } else { ' ' })?;
        }
        writeln!(f)?;
    }
    write!(f, "{frame}")
}

// ----- reading -----

impl FromStr for Puzzle {
    type Err = ArtError;

    /// Reads what `Display` writes. White space of any kind at the end of a line
    /// and blank lines before and after the art do not matter; everything else
    /// does.
    fn from_str(art: &str) -> Result<Puzzle, ArtError> {
        let art = read_art(art, Contents::Puzzle)?;
        let black = art.glyphs.iter().map(|&glyph| glyph == BLACK).collect();
        Ok(Puzzle::new(art.grid.n(), black, art.walls, art.counts)
            .expect("lengths and counts have been checked"))
    }
}

impl FromStr for Solution {
    type Err = ArtError;

    /// Reads what `Display` writes: a loop without the walls and counts of a
    /// puzzle. White space of any kind at the end of a line and blank lines
    /// before and after the art do not matter; everything else does.
    fn from_str(art: &str) -> Result<Solution, ArtError> {
        let art = read_art(art, Contents::Solution)?;
        let grid = art.grid;
        let mut lines = vec![false; grid.n_sides()];
        for (cell, &glyph) in art.glyphs.iter().enumerate() {
            let dirs = LOOP_GLYPHS
                .into_iter()
                .find_map(|(g, dirs)| (g == glyph).then_some(dirs));
            for d in dirs.into_iter().flatten() {
                let (r, c) = grid.cell_rc(cell);
                let side = grid.cell_side(cell, d).ok_or(ArtError::Unexpected {
                    line: art.first_line + 1 + 2 * r,
                    column: margin(grid.n()) + 4 * c + 3,
                    expected: Expected::LineOnBoard,
                })?;
                lines[side] = true;
            }
        }
        let black = art.glyphs.iter().map(|&glyph| glyph == BLACK).collect();
        Solution::new(grid.n(), black, lines).map_err(|error| ArtError::Solution {
            line: art.first_line,
            error,
        })
    }
}

/// Why a text is not the art of a puzzle or of a solution. Every error but
/// [`ArtError::Empty`] names a line, and [`ArtError::Unexpected`] a column too;
/// both are counted from 1 in the text as it was given, columns in characters.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ArtError {
    /// The text is blank.
    Empty,
    /// Something else stands where `expected` should.
    Unexpected {
        line: usize,
        column: usize,
        expected: Expected,
    },
    /// The frame has an unsupported number of cells.
    Size { line: usize, n: usize },
    /// A count on this line is one that no loop can have.
    Count { line: usize, error: PuzzleError },
    /// The cells do not make a loop; `line` is that of the top of the frame.
    Solution { line: usize, error: SolutionError },
}

/// What the art should have had at a place; see [`ArtError::Unexpected`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Expected {
    /// The top or the bottom of the frame: `+---+---+`.
    Frame,
    /// A row of cells: `| .   . |`.
    CellRow,
    /// A row of a horizontal grid line: `+   +---+`.
    LineRow,
    /// A count that ends where its grid line is, or spaces.
    Count,
    /// A cell of a puzzle: `.` or `#`.
    Cell,
    /// A cell of a solution: a piece of the loop or `#`.
    LoopCell,
    /// A piece of the loop that does not lead off the board.
    LineOnBoard,
    /// A wall `|` or a space.
    VerticalSide,
    /// A wall `---` or three spaces.
    HorizontalSide,
    /// A space.
    Space,
    /// The corner `+`.
    Corner,
    /// The `|` of the frame.
    FrameSide,
    /// Nothing more on the line.
    EndOfLine,
    /// Nothing more after the frame.
    EndOfArt,
}

impl fmt::Display for Expected {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Frame => "the frame `+---+...---+`",
            Self::CellRow => "a row of cells `| ... |`",
            Self::LineRow => "a row of a grid line `+   +...   +`",
            Self::Count => "spaces or a count that ends at its grid line",
            Self::Cell => "a cell `.` or `#`",
            Self::LoopCell => "a cell `─`, `│`, `┌`, `┐`, `└`, `┘` or `#`",
            Self::LineOnBoard => "a piece of the loop that stays on the board",
            Self::VerticalSide => "a wall `|` or a space",
            Self::HorizontalSide => "a wall `---` or three spaces",
            Self::Space => "a space",
            Self::Corner => "`+`",
            Self::FrameSide => "`|`",
            Self::EndOfLine => "the end of the line",
            Self::EndOfArt => "nothing after the frame",
        })
    }
}

impl fmt::Display for ArtError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => write!(f, "the text is blank"),
            Self::Unexpected {
                line,
                column,
                expected,
            } => write!(f, "line {line}, column {column}: expected {expected}"),
            Self::Size { line, n } => write!(
                f,
                "line {line}: expected a frame of 2 to {MAX_N} cells, found {n}"
            ),
            Self::Count { line, error } => write!(f, "line {line}: {error}"),
            Self::Solution { line, error } => write!(f, "line {line}: {error}"),
        }
    }
}

impl std::error::Error for ArtError {}

/// Which art is read.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Contents {
    /// Cells `.` and `#`, walls and counts.
    Puzzle,
    /// Loop glyphs and `#`; no walls, no counts.
    Solution,
}

/// The parts of an art.
struct Art {
    grid: Grid,
    /// The line number of the top of the frame.
    first_line: usize,
    /// Per cell.
    glyphs: Vec<char>,
    /// Per side.
    walls: Vec<bool>,
    /// Per grid line.
    counts: Vec<Option<u8>>,
}

fn read_art(text: &str, contents: Contents) -> Result<Art, ArtError> {
    let mut rows = Rows::new(text)?;

    // Counts of vertical lines stand in a line of their own above the frame, and
    // where they belong is known only once the frame has told the size.
    let top_counts = if rows.at_top_counts() && contents == Contents::Puzzle {
        Some(rows.next(Expected::Frame)?)
    } else {
        None
    };
    let frame = rows.next(Expected::Frame)?;
    let first_line = frame.line;
    let n = frame.read_size()?;
    let grid = Grid::new(n);
    let margin = margin(n);

    let mut art = Art {
        grid,
        first_line,
        glyphs: Vec::with_capacity(grid.n_cells()),
        walls: vec![false; grid.n_sides()],
        counts: Vec::with_capacity(grid.n_lines()),
    };
    match top_counts {
        Some(mut row) => {
            for index in 1..n {
                let vertical = true;
                let width = if index == 1 { margin + 5 } else { 4 };
                let count = row.count(width, n, Line { vertical, index })?;
                art.counts.push(count);
            }
            row.end()?;
        }
        None => art.counts.resize(n - 1, None),
    }
    for r in 0..n {
        if r > 0 {
            let mut row = rows.next(Expected::LineRow)?;
            art.counts.push(match contents {
                Contents::Puzzle => {
                    let vertical = false;
                    row.count(margin - 1, n, Line { vertical, index: r })?
                }
                Contents::Solution => {
                    row.spaces(margin - 1)?;
                    None
                }
            });
            row.spaces(1)?;
            row.take('+', Expected::Corner)?;
            for c in 0..n {
                art.walls[grid.h_side(r - 1, c)] =
                    row.side("---", Expected::HorizontalSide, contents)?;
                row.take('+', Expected::Corner)?;
            }
            row.end()?;
        }
        let mut row = rows.next(Expected::CellRow)?;
        row.spaces(margin)?;
        row.take('|', Expected::FrameSide)?;
        for c in 0..n {
            row.spaces(1)?;
            art.glyphs.push(row.glyph(contents)?);
            row.spaces(1)?;
            if c + 1 == n {
                row.take('|', Expected::FrameSide)?;
            } else {
                art.walls[grid.v_side(r, c)] = row.side("|", Expected::VerticalSide, contents)?;
            }
        }
        row.end()?;
    }
    rows.next(Expected::Frame)?.read_frame(n)?;
    rows.end()?;
    Ok(art)
}

/// The lines of a text, without the blank ones before and after the art.
struct Rows<'a> {
    lines: Vec<&'a str>,
    /// Index into `lines` of the next line to read.
    next: usize,
}

impl<'a> Rows<'a> {
    fn new(text: &'a str) -> Result<Rows<'a>, ArtError> {
        let mut lines: Vec<&str> = text.lines().map(str::trim_end).collect();
        while lines.last().is_some_and(|line| line.is_empty()) {
            lines.pop();
        }
        let next = lines
            .iter()
            .position(|line| !line.is_empty())
            .ok_or(ArtError::Empty)?;
        Ok(Rows { lines, next })
    }

    /// Whether the next line has only digits and spaces, as counts have.
    fn at_top_counts(&self) -> bool {
        self.lines[self.next]
            .chars()
            .all(|c| c == ' ' || c.is_ascii_digit())
    }

    fn next(&mut self, expected: Expected) -> Result<Row, ArtError> {
        let line = self.next + 1;
        match self.lines.get(self.next) {
            Some(text) if !text.is_empty() => {
                self.next += 1;
                let chars = text.chars().collect();
                Ok(Row {
                    line,
                    chars,
                    next: 0,
                })
            }
            _ => Err(ArtError::Unexpected {
                line,
                column: 1,
                expected,
            }),
        }
    }

    fn end(&self) -> Result<(), ArtError> {
        let rest = &self.lines[self.next..];
        match rest.iter().position(|line| !line.is_empty()) {
            None => Ok(()),
            Some(skipped) => Err(ArtError::Unexpected {
                line: self.next + skipped + 1,
                column: 1,
                expected: Expected::EndOfArt,
            }),
        }
    }
}

/// One line of an art, read from left to right.
struct Row {
    /// Line number, from 1.
    line: usize,
    chars: Vec<char>,
    /// Index into `chars` of the next character to read.
    next: usize,
}

impl Row {
    fn unexpected(&self, expected: Expected) -> ArtError {
        ArtError::Unexpected {
            line: self.line,
            column: self.next + 1,
            expected,
        }
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.next).copied()
    }

    fn take(&mut self, wanted: char, expected: Expected) -> Result<(), ArtError> {
        if self.peek() == Some(wanted) {
            self.next += 1;
            Ok(())
        } else {
            Err(self.unexpected(expected))
        }
    }

    fn spaces(&mut self, len: usize) -> Result<(), ArtError> {
        (0..len).try_for_each(|_| self.take(' ', Expected::Space))
    }

    /// Reads what stands between two cells: `wall`, or as many spaces. Returns
    /// whether it is a wall, which only a puzzle can have.
    fn side(
        &mut self,
        wall: &str,
        expected: Expected,
        contents: Contents,
    ) -> Result<bool, ArtError> {
        if contents == Contents::Solution {
            self.spaces(wall.len())?;
            return Ok(false);
        }
        let is_wall = self.peek() != Some(' ');
        for c in wall.chars() {
            self.take(if is_wall { c } else { ' ' }, expected)?;
        }
        Ok(is_wall)
    }

    fn glyph(&mut self, contents: Contents) -> Result<char, ArtError> {
        let is_open = |c| match contents {
            Contents::Puzzle => c == OPEN,
            Contents::Solution => LOOP_GLYPHS.iter().any(|&(glyph, _)| glyph == c),
        };
        match self.peek() {
            Some(c) if c == BLACK || is_open(c) => {
                self.next += 1;
                Ok(c)
            }
            _ => Err(self.unexpected(match contents {
                Contents::Puzzle => Expected::Cell,
                Contents::Solution => Expected::LoopCell,
            })),
        }
    }

    /// Reads a field of `width` columns that is blank or has the count of `line`
    /// at its right end. The end of the row counts as spaces.
    fn count(&mut self, width: usize, n: usize, line: Line) -> Result<Option<u8>, ArtError> {
        let end = self.next + width;
        while self.next < end && matches!(self.peek(), None | Some(' ')) {
            self.next += 1;
        }
        if self.next == end {
            return Ok(None);
        }
        let digits: String = self.chars[self.next..]
            .iter()
            .take(end - self.next)
            .collect();
        let written_as_a_count = self.next + digits.len() == end
            && digits.bytes().all(|b| b.is_ascii_digit())
            && (digits == "0" || !digits.starts_with('0'));
        let count = digits
            .parse()
            .ok()
            .filter(|_| written_as_a_count)
            .ok_or_else(|| self.unexpected(Expected::Count))?;
        self.next = end;
        check_count(n, line, count).map_err(|error| ArtError::Count {
            line: self.line,
            error,
        })?;
        Ok(Some(count))
    }

    fn end(&self) -> Result<(), ArtError> {
        if self.next < self.chars.len() {
            return Err(self.unexpected(Expected::EndOfLine));
        }
        Ok(())
    }

    /// Reads the top of the frame, and from it the size of the board.
    fn read_size(mut self) -> Result<usize, ArtError> {
        let start = self.chars.iter().take_while(|&&c| c == ' ').count();
        let n = self.chars[start..].iter().filter(|&&c| c == '+').count();
        let n = n.saturating_sub(1);
        if n == 0 {
            self.next = start;
            return Err(self.unexpected(Expected::Frame));
        }
        let line = self.line;
        if !(2..=MAX_N).contains(&n) {
            return Err(ArtError::Size { line, n });
        }
        self.read_frame(n)?;
        Ok(n)
    }

    /// Reads the top or the bottom of the frame of a board of size `n`.
    fn read_frame(mut self, n: usize) -> Result<(), ArtError> {
        self.spaces(margin(n))?;
        for c in "+".chars().chain("---+".repeat(n).chars()) {
            self.take(c, Expected::Frame)?;
        }
        self.end()
    }
}
