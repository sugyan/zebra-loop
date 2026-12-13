//! Steps and traces: what the solver reports.

use lab_core::{CellId, PointId, SideId};
use lab_engine::Mark;
use serde::ser::SerializeStruct;
use serde::{Serialize, Serializer};

use crate::ladder::{LADDER, Technique, Tier};

/// One proved side mark. Serialized as `[side, "line"]` or `[side, "cross"]`,
/// the form of the `marks` of a step in the sample files.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Deduction {
    pub side: SideId,
    /// `Line` or `Cross`.
    pub mark: Mark,
}

fn mark_name(mark: Mark) -> &'static str {
    match mark {
        Mark::Line => "line",
        Mark::Cross => "cross",
        Mark::Unknown => "unknown",
    }
}

impl Serialize for Deduction {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        (self.side, mark_name(self.mark)).serialize(serializer)
    }
}

/// What kind of place a step was applied at, for the techniques that have
/// several kinds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum SubKind {
    /// "count": the number on a grid point.
    Post,
    /// "count": the side an arrow points through.
    Arrow,
    /// "count": the number of a full grid line.
    LineCount,
    /// "count": the outline of a lake, crossed twice.
    LakeOutline,
    /// "count": the sides inside a lake, one fewer than its cells are lines.
    LakeInterior,
    /// "count": a plain count over a list of sides.
    Count,
    /// "count": a wall.
    Wall,
    /// "flow", "inside-outside", "corner-audit": the two end points of the
    /// side are known to lie on the same side of the loop, or on different
    /// sides.
    Bank,
    /// "flow", "inside-outside", "corner-audit": a one-way side that could
    /// only be crossed against its direction.
    OneWay,
    /// "colour-count": a rectangle of cells.
    Rectangle,
    /// "colour-count": a band of full rows or full columns.
    Band,
    /// "colour-count": a lake.
    Lake,
    /// "colour-count": one side of a cut of two or three sides.
    Cut,
}

/// What to highlight when a step is shown: the cell of a cell technique, the
/// clue of "count", the cells and points of a window, the cells of the region
/// of a region technique together with its boundary sides that are not
/// crosses, the assumed side of a what-if. Every list is sorted.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, Serialize)]
pub struct Focus {
    pub cells: Vec<CellId>,
    pub points: Vec<PointId>,
    pub sides: Vec<SideId>,
    /// The clues the step rests on, as indices into `Puzzle::clues`: the clue
    /// of a "count" step, the one-way side that a step finds crossable the
    /// wrong way only, the lake of a "colour-count" on a lake, and the line
    /// counts of a "colour-count" on a band that proves less without them.
    pub clues: Vec<usize>,
}

/// One application of one technique at one place.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize)]
pub struct Step {
    pub technique: Technique,
    /// The kind of place, for techniques that distinguish kinds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<SubKind>,
    /// The marks the step proves: at least one, sorted by side.
    pub marks: Vec<Deduction>,
    pub focus: Focus,
    /// For a what-if: the number of propagation rounds after which the
    /// assumption was contradictory.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub depth: Option<u32>,
}

/// How a trace ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Outcome {
    /// Every side is decided and the marks are a solution of the puzzle.
    Solved,
    /// No technique within the cap yields a step.
    Stuck,
    /// The puzzle (with the marks the trace started from) has no solution.
    Contradiction,
}

/// How often one technique was used in a trace.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
pub struct TechniqueCount {
    pub technique: Technique,
    /// Number of steps.
    pub steps: usize,
    /// Number of marks those steps proved.
    pub marks: usize,
}

/// The result of [`crate::trace`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Trace {
    /// The steps in the order they were applied.
    pub steps: Vec<Step>,
    pub outcome: Outcome,
    /// `outcome == Outcome::Solved`.
    pub solved: bool,
    /// The technique highest on the ladder among the steps.
    pub highest: Option<Technique>,
    /// One entry per technique, in ladder order.
    pub counts: Vec<TechniqueCount>,
    /// The mark of every side at the end, givens included.
    pub marks: Vec<Mark>,
}

impl Trace {
    pub(crate) fn new(steps: Vec<Step>, outcome: Outcome, marks: Vec<Mark>) -> Trace {
        let mut counts: Vec<TechniqueCount> = LADDER
            .iter()
            .map(|entry| TechniqueCount {
                technique: entry.technique,
                steps: 0,
                marks: 0,
            })
            .collect();
        for step in &steps {
            let count = &mut counts[step.technique.position() - 1];
            count.steps += 1;
            count.marks += step.marks.len();
        }
        let highest = counts
            .iter()
            .rev()
            .find(|count| count.steps > 0)
            .map(|count| count.technique);
        Trace {
            steps,
            outcome,
            solved: outcome == Outcome::Solved,
            highest,
            counts,
            marks,
        }
    }

    /// The ladder position of [`Trace::highest`]; 0 for a trace without steps.
    pub fn highest_position(&self) -> usize {
        self.highest.map_or(0, Technique::position)
    }

    /// The number of steps of one technique.
    pub fn steps_of(&self, technique: Technique) -> usize {
        self.counts[technique.position() - 1].steps
    }

    /// The number of steps above the basic tier.
    pub fn non_basic_steps(&self) -> usize {
        self.above_basic().map(|count| count.steps).sum()
    }

    /// The number of different techniques above the basic tier that were used.
    pub fn non_basic_techniques(&self) -> usize {
        self.above_basic().count()
    }

    /// True if some step is a what-if.
    pub fn uses_what_if(&self) -> bool {
        self.counts
            .iter()
            .any(|count| count.steps > 0 && count.technique.tier() == Tier::WhatIf)
    }

    fn above_basic(&self) -> impl Iterator<Item = &TechniqueCount> {
        self.counts
            .iter()
            .filter(|count| count.steps > 0 && count.technique.tier() != Tier::Basic)
    }
}

/// The final marks as two sorted lists of sides.
#[derive(Serialize)]
struct MarkLists {
    lines: Vec<SideId>,
    crosses: Vec<SideId>,
}

impl Serialize for Trace {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let sides_with = |mark: Mark| -> Vec<SideId> {
            (0..self.marks.len())
                .filter(|&side| self.marks[side] == mark)
                .collect()
        };
        let mut out = serializer.serialize_struct("Trace", 6)?;
        out.serialize_field("steps", &self.steps)?;
        out.serialize_field("outcome", &self.outcome)?;
        out.serialize_field("solved", &self.solved)?;
        out.serialize_field("highest", &self.highest)?;
        out.serialize_field("counts", &self.counts)?;
        out.serialize_field(
            "marks",
            &MarkLists {
                lines: sides_with(Mark::Line),
                crosses: sides_with(Mark::Cross),
            },
        )?;
        out.end()
    }
}
