//! The serde forms with named fields, as they travel between programs.
//!
//! - [`Puzzle`] and [`Solution`] are written and read through the forms of this module.
//!   Reading goes through the constructor that takes ids, with its checks.
//! - [`Marks`] and [`Line`] derive their writing where they are defined. They are read
//!   through the forms of this module, which take objects only.
//! - `Mark` and `Difficulty` have no fields and derive both where they are defined.
//!
//! The forms are for formats that write a struct with the names of its fields, such as
//! JSON. A format that writes it as a sequence, or has a syntax of its own for structs, can
//! write them but not read them back.

use std::fmt;
use std::marker::PhantomData;

use serde::de::value::MapAccessDeserializer;
use serde::de::{MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};

use crate::board::Marks;
use crate::grid::{CellId, Line, SideId};
use crate::puzzle::{Puzzle, PuzzleError};
use crate::solution::{Solution, SolutionError};

/// A form that is an object with these fields.
pub(crate) trait Form<'de>: Deserialize<'de> {
    /// What an error says was expected where something else stands.
    const EXPECTED: &'static str;
}

/// Reads a form from an object only. What serde derives for a struct would also take
/// an array with the fields by position, and name the struct in its errors.
pub(crate) struct Object<T>(T);

impl<'de, T: Form<'de>> Deserialize<'de> for Object<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Object<T>, D::Error> {
        let visitor = ObjectVisitor(PhantomData);
        deserializer.deserialize_map(visitor).map(Object)
    }
}

struct ObjectVisitor<T>(PhantomData<T>);

impl<'de, T: Form<'de>> Visitor<'de> for ObjectVisitor<T> {
    type Value = T;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(T::EXPECTED)
    }

    fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<T, A::Error> {
        T::deserialize(MapAccessDeserializer::new(map))
    }
}

#[derive(Serialize, Deserialize)]
#[serde(rename = "Puzzle")]
pub(crate) struct PuzzleForm {
    n: usize,
    /// Ascending when written.
    black: Vec<CellId>,
    /// Ascending when written.
    walls: Vec<SideId>,
    /// Of the vertical lines `1..n`.
    vertical: Vec<Option<u8>>,
    /// Of the horizontal lines `1..n`.
    horizontal: Vec<Option<u8>>,
}

impl Form<'_> for PuzzleForm {
    const EXPECTED: &'static str =
        "a puzzle: an object with `n`, `black`, `walls`, `vertical` and `horizontal`";
}

impl From<Puzzle> for PuzzleForm {
    fn from(puzzle: Puzzle) -> PuzzleForm {
        let counts = |vertical| {
            (1..puzzle.n())
                .map(|index| puzzle.count(Line { vertical, index }))
                .collect()
        };
        PuzzleForm {
            n: puzzle.n(),
            black: puzzle.black_cells().collect(),
            walls: puzzle.walls().collect(),
            vertical: counts(true),
            horizontal: counts(false),
        }
    }
}

impl TryFrom<Object<PuzzleForm>> for Puzzle {
    type Error = PuzzleError;

    fn try_from(Object(form): Object<PuzzleForm>) -> Result<Puzzle, PuzzleError> {
        Puzzle::from_ids(
            form.n,
            &form.black,
            &form.walls,
            &form.vertical,
            &form.horizontal,
        )
    }
}

#[derive(Serialize, Deserialize)]
#[serde(rename = "Solution")]
pub(crate) struct SolutionForm {
    n: usize,
    /// The sides that the loop crosses, ascending when written.
    lines: Vec<SideId>,
}

impl Form<'_> for SolutionForm {
    const EXPECTED: &'static str = "a solution: an object with `n` and `lines`";
}

impl From<Solution> for SolutionForm {
    fn from(solution: Solution) -> SolutionForm {
        SolutionForm {
            n: solution.n(),
            lines: solution.lines().collect(),
        }
    }
}

impl TryFrom<Object<SolutionForm>> for Solution {
    type Error = SolutionError;

    fn try_from(Object(form): Object<SolutionForm>) -> Result<Solution, SolutionError> {
        Solution::from_ids(form.n, &form.lines)
    }
}

#[derive(Deserialize)]
pub(crate) struct MarksForm {
    lines: Vec<SideId>,
    crosses: Vec<SideId>,
}

impl Form<'_> for MarksForm {
    const EXPECTED: &'static str = "the marks of a board: an object with `lines` and `crosses`";
}

impl From<Object<MarksForm>> for Marks {
    fn from(Object(MarksForm { lines, crosses }): Object<MarksForm>) -> Marks {
        Marks { lines, crosses }
    }
}

#[derive(Deserialize)]
pub(crate) struct LineForm {
    vertical: bool,
    index: usize,
}

impl Form<'_> for LineForm {
    const EXPECTED: &'static str = "a grid line: an object with `vertical` and `index`";
}

impl From<Object<LineForm>> for Line {
    fn from(Object(LineForm { vertical, index }): Object<LineForm>) -> Line {
        Line { vertical, index }
    }
}
