//! The techniques that only count: "full-cell", "two-exits", "early-loop",
//! "count" and "junction".
//!
//! Each function scans the places of its technique in canonical order and
//! pushes one step per place that yields marks; with `all` unset it stops at
//! the first. They mirror the engine rules `CELL` (in its two halves), `LOOP`,
//! `EXACT` and `JUNCTION`, one place at a time, so that a step can say which
//! cell or clue it comes from.

use lab_core::{CellId, Clue, Dir, SideId};
use lab_engine::{Contradiction, Mark, State};

use crate::board::{path_cells, sorted, unknown_sides_of};
use crate::ladder::Technique;
use crate::step::{Deduction, Focus, Step, SubKind};

/// Places: the open cells in ascending order. A cell with two `Line` sides
/// and `Unknown` sides left: those become `Cross`.
pub(crate) fn full_cell(
    state: &State,
    all: bool,
    out: &mut Vec<Step>,
) -> Result<(), Contradiction> {
    cell_rule(state, Technique::FullCell, all, out)
}

/// Places: the open cells in ascending order. A cell whose `Line` and
/// `Unknown` sides number exactly two: its `Unknown` sides become `Line`.
pub(crate) fn two_exits(
    state: &State,
    all: bool,
    out: &mut Vec<Step>,
) -> Result<(), Contradiction> {
    cell_rule(state, Technique::TwoExits, all, out)
}

fn cell_rule(
    state: &State,
    technique: Technique,
    all: bool,
    out: &mut Vec<Step>,
) -> Result<(), Contradiction> {
    let puzzle = state.puzzle();
    for cell in 0..state.grid().n_cells() {
        if !puzzle.is_open(cell) {
            continue;
        }
        let (lines, unknown) = (state.cell_lines(cell), state.cell_unknown(cell));
        let mark = if technique == Technique::FullCell {
            if lines > 2 {
                return Err(Contradiction);
            }
            (lines == 2).then_some(Mark::Cross)
        } else {
            if lines + unknown < 2 {
                return Err(Contradiction);
            }
            (lines + unknown == 2).then_some(Mark::Line)
        };
        if let (Some(mark), true) = (mark, unknown > 0) {
            out.push(Step {
                technique,
                kind: None,
                marks: unknown_sides_of(state, cell, mark),
                focus: Focus {
                    cells: vec![cell],
                    ..Focus::default()
                },
                depth: None,
            });
            if !all {
                return Ok(());
            }
        }
    }
    Ok(())
}

/// Places: the sides in ascending order. An `Unknown` side that would join
/// the two ends of one path becomes `Cross`, unless the path already covers
/// every open cell. The focus shows the path. A loop that is closed already
/// and misses an open cell is a contradiction.
pub(crate) fn early_loop(
    state: &State,
    all: bool,
    out: &mut Vec<Step>,
) -> Result<(), Contradiction> {
    if closed_too_early(state) {
        return Err(Contradiction);
    }
    let grid = state.grid();
    let n_open = state.n_open();
    for side in state.unknown_sides() {
        let (u, v) = grid.side_cells(side);
        // The two ends of a path of two or more cells have one `Line` each.
        let closes = state.cell_lines(u) == 1
            && matches!(state.path_end(u), Some((end, len)) if end == v && len < n_open);
        if closes {
            out.push(Step {
                technique: Technique::EarlyLoop,
                kind: None,
                marks: vec![Deduction {
                    side,
                    mark: Mark::Cross,
                }],
                focus: Focus {
                    cells: sorted(path_cells(state, u)),
                    sides: vec![side],
                    ..Focus::default()
                },
                depth: None,
            });
            if !all {
                return Ok(());
            }
        }
    }
    Ok(())
}

/// True if the `Line` sides close a loop that misses an open cell, which no
/// solution has. The engine rules `LOOP` and `JUNCTION` report such a state as
/// contradictory, and like them this stands back while some cell has more
/// than two `Line` sides.
fn closed_too_early(state: &State) -> bool {
    let puzzle = state.puzzle();
    let n_open = state.n_open();
    // Twice the number of cells on paths that have two ends: the end of a
    // path of `len` cells counts `len`, a cell without a `Line` side 2.
    let mut on_paths = 0;
    let mut full = None;
    for cell in 0..state.grid().n_cells() {
        if !puzzle.is_open(cell) {
            continue;
        }
        match (state.cell_lines(cell), state.path_end(cell)) {
            (2, _) => full = Some(cell),
            (0, Some(_)) => on_paths += 2,
            (_, Some((_, len))) => on_paths += len,
            (_, None) => return false,
        }
    }
    match full {
        // No path has an end: one loop through every cell, or several loops.
        Some(cell) if on_paths == 0 => path_cells(state, cell).len() < n_open,
        // The cells that are on no such path are on closed loops.
        _ => on_paths < 2 * n_open,
    }
}

/// Places: the counters of the state in their order (clue order, the outline
/// of a lake before its interior). A counter that has reached its number: its
/// `Unknown` sides become `Cross`; one that needs all of them: `Line`.
pub(crate) fn count(state: &State, all: bool, out: &mut Vec<Step>) -> Result<(), Contradiction> {
    let clues = &state.puzzle().clues;
    let mut previous_clue = usize::MAX;
    for counter in state.counters() {
        let second = counter.clue == previous_clue;
        previous_clue = counter.clue;
        if counter.lines > counter.n || counter.lines + counter.unknown < counter.n {
            return Err(Contradiction);
        }
        if counter.unknown == 0 {
            continue;
        }
        let mark = if counter.lines == counter.n {
            Mark::Cross
        } else if counter.lines + counter.unknown == counter.n {
            Mark::Line
        } else {
            continue;
        };
        let clue = &clues[counter.clue];
        let kind = match clue {
            Clue::Wall { .. } => SubKind::Wall,
            Clue::Post { .. } => SubKind::Post,
            Clue::Arrow { .. } => SubKind::Arrow,
            Clue::Count { .. } => SubKind::Count,
            Clue::LineCount { .. } => SubKind::LineCount,
            Clue::Lake { .. } if second => SubKind::LakeInterior,
            Clue::Lake { .. } => SubKind::LakeOutline,
            Clue::OneWay { .. } => unreachable!("a one-way side has no counter"),
        };
        let unknown: Vec<SideId> = counter
            .sides
            .iter()
            .copied()
            .filter(|&side| state.mark(side) == Mark::Unknown)
            .collect();
        let mut focus = Focus {
            clues: vec![counter.clue],
            ..Focus::default()
        };
        match clue {
            Clue::Post { point, .. } => focus.points = vec![*point],
            Clue::Lake { cells } => focus.cells = sorted(cells.clone()),
            _ => focus.sides = sorted(counter.sides.to_vec()),
        }
        out.push(Step {
            technique: Technique::Count,
            kind: Some(kind),
            marks: sorted(unknown)
                .into_iter()
                .map(|side| Deduction { side, mark })
                .collect(),
            focus,
            depth: None,
        });
        if !all {
            return Ok(());
        }
    }
    Ok(())
}

/// Places: the open cells in ascending order. A cell with fewer than two
/// `Line` sides is completed by one or two of its `Unknown` sides; sides in
/// every viable completion become `Line`, `Unknown` sides in none `Cross`
/// (see the engine rule `JUNCTION`). Like that rule, it reports a loop that
/// is closed already and misses an open cell as a contradiction.
pub(crate) fn junction(state: &State, all: bool, out: &mut Vec<Step>) -> Result<(), Contradiction> {
    if closed_too_early(state) {
        return Err(Contradiction);
    }
    let puzzle = state.puzzle();
    for cell in 0..state.grid().n_cells() {
        if !puzzle.is_open(cell) || state.cell_lines(cell) >= 2 {
            continue;
        }
        // Like the engine rule, stand back while some cell has more than two
        // `Line` sides: the paths are not followed then.
        let Some(path) = state.path_end(cell) else {
            return Ok(());
        };
        let marks = junction_at(state, cell, path)?;
        if !marks.is_empty() {
            out.push(Step {
                technique: Technique::Junction,
                kind: None,
                marks,
                focus: Focus {
                    cells: vec![cell],
                    ..Focus::default()
                },
                depth: None,
            });
            if !all {
                return Ok(());
            }
        }
    }
    Ok(())
}

/// The marks `JUNCTION` derives at one cell with fewer than two `Line` sides;
/// `path` is the cell's path end.
fn junction_at(
    state: &State,
    cell: CellId,
    path: (CellId, usize),
) -> Result<Vec<Deduction>, Contradiction> {
    let grid = state.grid();
    let n_open = state.n_open();
    let mut marks = Vec::new();
    // The Unknown sides that lead into a cell with room for another Line.
    let mut live: Vec<(SideId, CellId)> = Vec::with_capacity(4);
    for d in Dir::ALL {
        let (Some(side), Some(nbr)) = (grid.cell_side(cell, d), grid.neighbor(cell, d)) else {
            continue;
        };
        if state.mark(side) != Mark::Unknown {
            continue;
        }
        if state.cell_lines(nbr) >= 2 {
            marks.push(Deduction {
                side,
                mark: Mark::Cross,
            });
        } else {
            live.push((side, nbr));
        }
    }
    // Per live side: is it part of every / of some viable completion?
    let mut in_all = [true; 4];
    let mut in_some = [false; 4];
    let mut viable = false;
    if state.cell_lines(cell) == 1 {
        let (far, len) = path;
        let closes_early = len < n_open;
        for (i, &(_, nbr)) in live.iter().enumerate() {
            if nbr == far && closes_early {
                continue;
            }
            viable = true;
            in_some[i] = true;
            for (j, all) in in_all.iter_mut().enumerate() {
                *all &= j == i;
            }
        }
    } else {
        for (i, &(_, x)) in live.iter().enumerate() {
            for (j, &(_, y)) in live.iter().enumerate().skip(i + 1) {
                // Two ends of one path: taking both sides closes a loop of
                // the path plus this cell.
                let closes_early = state.cell_lines(x) == 1
                    && matches!(state.path_end(x), Some((end, len)) if end == y && len + 1 < n_open);
                if closes_early {
                    continue;
                }
                viable = true;
                in_some[i] = true;
                in_some[j] = true;
                for (k, all) in in_all.iter_mut().enumerate() {
                    *all &= k == i || k == j;
                }
            }
        }
    }
    if !viable {
        return Err(Contradiction);
    }
    for (i, &(side, _)) in live.iter().enumerate() {
        if in_all[i] {
            marks.push(Deduction {
                side,
                mark: Mark::Line,
            });
        } else if !in_some[i] {
            marks.push(Deduction {
                side,
                mark: Mark::Cross,
            });
        }
    }
    marks.sort_unstable_by_key(|deduction| deduction.side);
    Ok(marks)
}
