//! The serde forms of the types that this crate does not own, and of those whose
//! form is not their structure.

use serde::{Serialize, Serializer};
use zebra_loop_core::{Line, Mark, SideId};

use super::ladder::Technique;
use super::step::Boundary;

/// A technique is its id.
impl Serialize for Technique {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.id())
    }
}

/// A boundary is the number of its crossings, or `"frame"`.
impl Serialize for Boundary {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Boundary::Frame => serializer.serialize_str("frame"),
            Boundary::Crossed(times) => times.serialize(serializer),
        }
    }
}

/// `"line"` or `"cross"`.
#[derive(Serialize)]
#[serde(remote = "Mark", rename_all = "kebab-case")]
enum MarkForm {
    Unknown,
    Line,
    Cross,
}

/// A mark by itself.
pub(super) fn mark<S: Serializer>(mark: &Mark, serializer: S) -> Result<S::Ok, S::Error> {
    MarkForm::serialize(mark, serializer)
}

/// `[side, mark]`.
#[derive(Serialize)]
struct SideMark<'a>(SideId, #[serde(with = "MarkForm")] &'a Mark);

/// The marks of a step: `[[side, mark], ...]`.
pub(super) fn marks<S: Serializer>(
    marks: &[(SideId, Mark)],
    serializer: S,
) -> Result<S::Ok, S::Error> {
    serializer.collect_seq(marks.iter().map(|(side, mark)| SideMark(*side, mark)))
}

/// `{ "vertical": bool, "index": number }`.
#[derive(Serialize)]
#[serde(remote = "Line")]
struct LineForm {
    vertical: bool,
    index: usize,
}

/// The grid line of a reason.
pub(super) fn line<S: Serializer>(line: &Line, serializer: S) -> Result<S::Ok, S::Error> {
    LineForm::serialize(line, serializer)
}
