//! Inside/outside labels: the three levels of label bookkeeping, the
//! techniques that read marks off the labels, and a snapshot of the label
//! classes for the window techniques.

use lab_core::SideId;
use lab_engine::{Contradiction, Mark, Outcome, Rules, State, propagate_rounds};

use crate::board::{BACKWARD, FORWARD};
use crate::ladder::Technique;
use crate::step::{Deduction, Focus, Step, SubKind};

/// The bookkeeping of "flow" (`LABEL_LINE`, `LABEL_FULL`, the labelling half
/// of `ONEWAY`) with the two rules that read marks off the labels.
pub(crate) const FLOW_RULES: Rules = Rules::LABEL_LINE
    .union(Rules::LABEL_FULL)
    .union(Rules::ONEWAY)
    .union(Rules::BANK);

/// "inside-outside": additionally `LABEL_CROSS`.
pub(crate) const INSIDE_OUTSIDE_RULES: Rules = FLOW_RULES.union(Rules::LABEL_CROSS);

/// "corner-audit": additionally `LABEL_DIAG`. This is all the bookkeeping
/// there is; the window techniques use it too.
pub(crate) const CORNER_AUDIT_RULES: Rules = INSIDE_OUTSIDE_RULES.union(Rules::LABEL_DIAG);

/// The base rule set of the what-ifs. Its bookkeeping is that of
/// [`CORNER_AUDIT_RULES`].
pub(crate) const BASE: Rules = Rules::ALL.union(Rules::JUNCTION);

/// Closes the labels of `state` under the bookkeeping rules of `rules`
/// without setting a mark, and tells whether the mark rules of `rules` have
/// something to derive (`Limit`), nothing (`Fixpoint`), or find the state
/// contradictory.
pub(crate) fn close_labels(state: &mut State, rules: Rules) -> Outcome {
    propagate_rounds(state, rules, 0).outcome
}

/// The steps of a label technique. `state` holds the current marks and has
/// its labels closed under the bookkeeping of the technique (see
/// [`close_labels`]); `dir` are the direction flags of the sides.
///
/// Places: the sides in ascending order. An `Unknown` side whose end points
/// are known to have equal labels becomes `Cross`, different labels `Line`
/// (the engine rule `BANK`); an `Unknown` one-way side that could only be
/// crossed against its direction becomes `Cross` (the crossing half of
/// `ONEWAY`).
pub(crate) fn label_steps(
    state: &State,
    dir: &[u8],
    technique: Technique,
    all: bool,
    out: &mut Vec<Step>,
) -> Result<(), Contradiction> {
    let grid = state.grid();
    for side in state.unknown_sides() {
        let (p, q) = grid.side_points(side);
        let bank = state
            .relation(p, q)
            .map(|differ| if differ { Mark::Line } else { Mark::Cross });
        let barred = dir[side] != 0 && {
            let right = state.label(grid.side_right_point(side));
            let left = state.label(grid.side_left_point(side));
            // A forward crossing has its right end point inside and its left
            // end point outside; a backward crossing the other way round.
            let no_forward = right == Some(false) || left == Some(true);
            let no_backward = left == Some(false) || right == Some(true);
            (dir[side] & FORWARD != 0 && no_forward) || (dir[side] & BACKWARD != 0 && no_backward)
        };
        let (mark, kind) = match (bank, barred) {
            (Some(Mark::Line), true) => return Err(Contradiction),
            (Some(mark), _) => (mark, SubKind::Bank),
            (None, true) => (Mark::Cross, SubKind::OneWay),
            (None, false) => continue,
        };
        let clues = if kind == SubKind::OneWay {
            requirement_clues(state, side)
        } else {
            Vec::new()
        };
        out.push(Step {
            technique,
            kind: Some(kind),
            marks: vec![Deduction { side, mark }],
            focus: Focus {
                points: vec![p, q],
                sides: vec![side],
                clues,
                ..Focus::default()
            },
            depth: None,
        });
        if !all {
            return Ok(());
        }
    }
    Ok(())
}

/// The clues that put a direction requirement on `side`.
fn requirement_clues(state: &State, side: SideId) -> Vec<usize> {
    state
        .requirements()
        .iter()
        .filter(|requirement| requirement.directed.side == side)
        .map(|requirement| requirement.clue)
        .collect()
}

/// "Not looked at yet" in [`Labels::class`].
const UNSET: u16 = u16::MAX;

/// A snapshot of the label classes of a state, one entry per point.
#[derive(Clone, Debug, Default)]
pub(crate) struct Labels {
    /// 0 for a point with a known label (the class of the frame); otherwise
    /// the lowest point of its class, which is never 0.
    pub class: Vec<u16>,
    /// For a point with a known label: whether it is inside. Otherwise
    /// whether its label differs from that of the lowest point of its class.
    pub inside: Vec<bool>,
    stack: Vec<u16>,
}

impl Labels {
    /// Reads the classes of `state`.
    ///
    /// Only the relations of grid neighbours are asked for: every relation
    /// the bookkeeping records joins two end points of a side, two opposite
    /// corners of a cell, or a point and the frame, so a class of points
    /// without a known label is connected through sides and cell diagonals.
    pub fn read(&mut self, state: &State) {
        let n = state.grid().n();
        let width = n + 1;
        let n_points = width * width;
        self.class.clear();
        self.class.resize(n_points, UNSET);
        self.inside.clear();
        self.inside.resize(n_points, false);
        for point in 0..n_points {
            if let Some(inside) = state.label(point) {
                self.class[point] = 0;
                self.inside[point] = inside;
            }
        }
        // The eight neighbours of an interior point are all on the board.
        let w = width as isize;
        let around = [-w - 1, -w, -w + 1, -1, 1, w - 1, w, w + 1];
        for pr in 1..n {
            for pc in 1..n {
                let first = pr * width + pc;
                if self.class[first] != UNSET {
                    continue;
                }
                self.class[first] = first as u16;
                self.stack.push(first as u16);
                while let Some(from) = self.stack.pop() {
                    let from = usize::from(from);
                    for step in around {
                        let to = (from as isize + step) as usize;
                        if self.class[to] != UNSET {
                            continue;
                        }
                        if let Some(differ) = state.relation(from, to) {
                            self.class[to] = first as u16;
                            self.inside[to] = self.inside[from] != differ;
                            self.stack.push(to as u16);
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lab_core::{Clue, Grid, Puzzle, Rng64};
    use lab_engine::propagate;

    /// The snapshot describes exactly the relations of the state.
    #[test]
    fn snapshot_matches_the_relations() {
        let mut rng = Rng64::new(5);
        let mut labels = Labels::default();
        for round in 0..200 {
            let n = 3 + rng.index(5);
            let grid = Grid::new(n);
            let mut puzzle = Puzzle::new(n, vec![false; n * n]);
            for _ in 0..rng.index(4) {
                puzzle.blocked[rng.index(n * n)] = true;
            }
            for _ in 0..rng.index(6) {
                puzzle.clues.push(Clue::OneWay {
                    side: rng.index(grid.n_sides()),
                    forward: rng.chance(1, 2),
                });
            }
            let mut state = State::new(&puzzle);
            for _ in 0..rng.index(2 * grid.n_sides()) {
                let side = rng.index(grid.n_sides());
                if state.mark(side) == Mark::Unknown {
                    let line = rng.chance(1, 3);
                    state.set(side, if line { Mark::Line } else { Mark::Cross });
                }
            }
            let rules = [FLOW_RULES, INSIDE_OUTSIDE_RULES, CORNER_AUDIT_RULES, BASE][round % 4];
            // A contradictory state keeps the relations found so far.
            let _ = close_labels(&mut state, rules);
            labels.read(&state);
            for p in 0..grid.n_points() {
                let label = (labels.class[p] == 0).then_some(labels.inside[p]);
                assert_eq!(state.label(p), label, "round {round}, point {p}");
                for q in 0..p {
                    let relation = (labels.class[p] == labels.class[q])
                        .then_some(labels.inside[p] != labels.inside[q]);
                    assert_eq!(state.relation(p, q), relation, "round {round}: {p}, {q}");
                }
            }
        }
    }

    /// Closing the labels sets no mark, and `Fixpoint` means that the mark
    /// rules have nothing to say.
    #[test]
    fn closing_labels_sets_no_mark() {
        let grid = Grid::new(4);
        let mut puzzle = Puzzle::new(4, vec![false; 16]);
        puzzle.clues.push(Clue::Wall {
            side: grid.v_side(1, 1),
        });
        let mut state = State::new(&puzzle);
        let unknown = state.n_unknown();
        // The wall joins two points to the frame through nothing: no mark.
        assert_eq!(
            close_labels(&mut state, INSIDE_OUTSIDE_RULES),
            Outcome::Fixpoint
        );
        assert_eq!(close_labels(&mut state, BASE), Outcome::Limit);
        assert_eq!(state.n_unknown(), unknown);
        assert_eq!(propagate(&mut state, BASE), Ok(true));
        assert_eq!(close_labels(&mut state, BASE), Outcome::Fixpoint);
    }
}
