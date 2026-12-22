//! The serde forms of the types whose form is not their structure.

use serde::{Serialize, Serializer};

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
