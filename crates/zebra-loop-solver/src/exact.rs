//! Exact search for the solutions of a puzzle.

use std::fmt;

use zebra_loop_core::{Mark, Puzzle, SideId, Solution};

use crate::engine::{Contradiction, Rules, State, propagate};

/// What a search found: the result of [`solve`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Solutions {
    /// The solutions in the order the search found them.
    pub solutions: Vec<Solution>,
    /// Number of search nodes: states that were propagated, the root included.
    pub nodes: u64,
}

/// Dead ends in a row after which [`solve`] starts to probe.
pub const PATIENCE: u32 = 256;

/// Finds up to `limit` solutions of `puzzle`.
///
/// Depth-first search over side marks. Every node is propagated with
/// [`Rules::ALL`]; a node with a contradiction is abandoned, a node without
/// `Unknown` sides is a leaf and is accepted exactly when
/// [`State::to_solution`] accepts it. Otherwise the search branches on the
/// lowest `Unknown` side of the cell with the fewest `Unknown` sides (the
/// lowest such cell), trying `Line` before `Cross`.
///
/// Propagation looks at one cell, counter or side at a time, so a wrong
/// choice can leave a part of the board without a solution and go unnoticed
/// while the search runs through everything the rest of the board allows. The
/// search therefore counts its *dead ends* (abandoned nodes and rejected
/// leaves) since the last solution, or since the start. While that count is
/// [`PATIENCE`] or more, every node is also *probed*: each `Unknown` side is
/// tried with either mark, and a mark that propagation refutes gives the side
/// the other one, until nothing more comes of it. A probed node costs as much
/// as hundreds of plain ones and is worth it only where the plain search gets
/// nowhere.
///
/// Probing does not see everything either. Where solutions abound, on boards
/// with few clues or none, the search can still spend a very long time below
/// one choice that leaves no solution before it finds the first one.
/// [`solve_within`] puts a limit on that and is the one to call for a puzzle
/// that comes from anywhere.
///
/// The search is complete and exact: with a `limit` above the number of
/// solutions it returns every solution once, and it never returns anything
/// else. The order of the solutions is deterministic, and a smaller `limit`
/// returns the first solutions of a larger one.
///
/// Two kinds of puzzle are settled before the search. Neither has a solution,
/// propagation does not see it, and the search would need time exponential in
/// the size of the board to prove it. For such a puzzle the result is empty
/// and `nodes` is 0.
///
/// - A loop alternates between dark and light cells, so a board whose open
///   cells are not half of each colour has no solution.
/// - A loop joins every open cell to every other one through the sides it
///   crosses. So a board has no solution if, once it has been propagated as
///   given, its open cells fall into groups with nothing but `Cross` sides
///   between them: black cells, walls or a count cut it in two.
///
/// A third kind, a puzzle with an odd line count, does not get here:
/// [`Puzzle::new`] refuses it.
pub fn solve(puzzle: &Puzzle, limit: usize) -> Solutions {
    match solve_within(puzzle, limit, u64::MAX) {
        // No search gets to the end of that many nodes.
        Ok(found) | Err(OutOfNodes(found)) => found,
    }
}

/// Like [`solve`], but the search visits `max_nodes` nodes at most. If it ends
/// within them, the result is that of `solve`, solution for solution and node
/// for node. If it needs another node, it gives up and returns what it has found
/// so far as [`OutOfNodes`]: there may be more solutions, or some where it has
/// none.
///
/// A puzzle that is settled before the search takes no node. The nodes are not
/// all of one cost, a probed one is much dearer than a plain one; the README of
/// the crate has some times.
pub fn solve_within(
    puzzle: &Puzzle,
    limit: usize,
    max_nodes: u64,
) -> Result<Solutions, OutOfNodes> {
    let mut hunt = Hunt {
        limit,
        max_nodes,
        found: Solutions {
            solutions: Vec::new(),
            nodes: 0,
        },
        barren: 0,
        gave_up: false,
    };
    if limit > 0 && colours_balance(puzzle) {
        let mut state = State::new(puzzle);
        if !comes_apart(&mut state) {
            search(&mut state, &mut hunt);
        }
    }
    if hunt.gave_up {
        Err(OutOfNodes(hunt.found))
    } else {
        Ok(hunt.found)
    }
}

/// A search that was given up, see [`solve_within`]. It holds what had been found
/// by then: the first solutions of the puzzle, if any, and the number of nodes,
/// which is the limit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OutOfNodes(pub Solutions);

impl fmt::Display for OutOfNodes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let nodes = self.0.nodes;
        let s = if nodes == 1 { "" } else { "s" };
        write!(f, "the search was given up after {nodes} node{s}, with ")?;
        match self.0.solutions.len() {
            0 => f.write_str("no solution found"),
            1 => f.write_str("one solution found"),
            count => write!(f, "{count} solutions found"),
        }
    }
}

impl std::error::Error for OutOfNodes {}

/// True if `puzzle` has exactly one solution.
///
/// This can take very long for a puzzle with few clues, see [`solve`];
/// [`unique_solution_within`] has a limit.
pub fn is_unique(puzzle: &Puzzle) -> bool {
    unique_solution(puzzle).is_ok()
}

/// The solution of `puzzle`, if it has exactly one.
///
/// This can take very long for a puzzle with few clues, see [`solve`];
/// [`unique_solution_within`] has a limit.
pub fn unique_solution(puzzle: &Puzzle) -> Result<Solution, NotUnique> {
    only_one(solve(puzzle, 2))
}

/// Like [`unique_solution`], but the search visits `max_nodes` nodes at most. If
/// they do not settle the question, the answer is [`OutOfNodes`]: the puzzle may
/// have no solution, one or more. With one solution found it is known to have
/// one at least. Two solutions settle the question.
pub fn unique_solution_within(
    puzzle: &Puzzle,
    max_nodes: u64,
) -> Result<Result<Solution, NotUnique>, OutOfNodes> {
    solve_within(puzzle, 2, max_nodes).map(only_one)
}

/// What a complete search for two solutions says.
fn only_one(found: Solutions) -> Result<Solution, NotUnique> {
    let mut solutions = found.solutions.into_iter();
    match (solutions.next(), solutions.next()) {
        (None, _) => Err(NotUnique::NoSolution),
        (Some(solution), None) => Ok(solution),
        (Some(_), Some(_)) => Err(NotUnique::SeveralSolutions),
    }
}

/// Why a puzzle has no unique solution.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotUnique {
    /// No loop solves the puzzle.
    NoSolution,
    /// More than one loop solves the puzzle.
    SeveralSolutions,
}

impl fmt::Display for NotUnique {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NoSolution => "the puzzle has no solution",
            Self::SeveralSolutions => "the puzzle has more than one solution",
        })
    }
}

impl std::error::Error for NotUnique {}

/// True if the open cells are half dark and half light, which they are on every
/// board with a loop: neighbouring cells have different colours.
fn colours_balance(puzzle: &Puzzle) -> bool {
    let grid = puzzle.grid();
    let dark = (0..grid.n_cells())
        .filter(|&cell| puzzle.is_open(cell) && grid.is_dark(cell))
        .count();
    2 * dark == puzzle.n_open()
}

/// Propagates the state as given and tells whether its open cells then fall
/// into several groups, see [`cells_connect`]. A contradiction is not reported
/// here: the state is rolled back and left to the search.
fn comes_apart(state: &mut State) -> bool {
    let start = state.checkpoint();
    if propagate(state, Rules::ALL).is_err() {
        state.rollback(start);
        return false;
    }
    !cells_connect(state)
}

/// True if every open cell can be reached from every other one through sides
/// that are not `Cross`. A loop joins all open cells through the sides it
/// crosses, so a state without this property admits no solution.
fn cells_connect(state: &State) -> bool {
    let grid = state.grid();
    let Some(start) = (0..grid.n_cells()).find(|&cell| state.puzzle().is_open(cell)) else {
        return true;
    };
    let mut seen = vec![false; grid.n_cells()];
    seen[start] = true;
    let mut reached = 1;
    let mut stack = vec![start];
    while let Some(cell) = stack.pop() {
        for side in grid.cell_sides(cell).into_iter().flatten() {
            // A side that is not `Cross` has an open cell on either side.
            if state.mark(side) == Mark::Cross {
                continue;
            }
            let (a, b) = grid.side_cells(side);
            let nbr = if a == cell { b } else { a };
            if !seen[nbr] {
                seen[nbr] = true;
                reached += 1;
                stack.push(nbr);
            }
        }
    }
    reached == state.n_open()
}

/// The bookkeeping of one search.
struct Hunt {
    /// The number of solutions after which it stops.
    limit: usize,
    /// The number of nodes after which it gives up.
    max_nodes: u64,
    found: Solutions,
    /// Dead ends since the last solution, or since the start.
    barren: u32,
    /// Whether it needed a node more than it may visit.
    gave_up: bool,
}

impl Hunt {
    fn is_over(&self) -> bool {
        self.gave_up || self.found.solutions.len() >= self.limit
    }
}

fn search(state: &mut State, hunt: &mut Hunt) {
    if hunt.found.nodes == hunt.max_nodes {
        hunt.gave_up = true;
        return;
    }
    hunt.found.nodes += 1;
    let probing = hunt.barren >= PATIENCE;
    if propagate(state, Rules::ALL).is_err() || (probing && probe(state).is_err()) {
        hunt.barren = hunt.barren.saturating_add(1);
        return;
    }
    let Some(side) = branch_side(state) else {
        match state.to_solution() {
            Some(solution) => {
                hunt.found.solutions.push(solution);
                hunt.barren = 0;
            }
            None => hunt.barren = hunt.barren.saturating_add(1),
        }
        return;
    };
    for mark in [Mark::Line, Mark::Cross] {
        let checkpoint = state.checkpoint();
        state.set(side, mark);
        search(state, hunt);
        state.rollback(checkpoint);
        if hunt.is_over() {
            return;
        }
    }
}

/// Closes a propagated state under single what-ifs: an `Unknown` side takes a
/// mark as soon as propagation refutes the other one. The sides are visited in
/// ascending order, `Line` before `Cross`, over and over until a whole pass
/// changes nothing. The state is then a fixpoint of propagation again.
fn probe(state: &mut State) -> Result<(), Contradiction> {
    loop {
        let mut changed = false;
        for side in 0..state.grid().n_sides() {
            for (mark, other) in [(Mark::Line, Mark::Cross), (Mark::Cross, Mark::Line)] {
                if state.mark(side) != Mark::Unknown {
                    break;
                }
                let checkpoint = state.checkpoint();
                state.set(side, mark);
                let refuted = propagate(state, Rules::ALL).is_err();
                state.rollback(checkpoint);
                if refuted {
                    state.set(side, other);
                    propagate(state, Rules::ALL)?;
                    changed = true;
                }
            }
        }
        if !changed {
            return Ok(());
        }
    }
}

/// The lowest `Unknown` side of the lowest cell among those with the fewest
/// (but at least one) `Unknown` sides; `None` if every side is decided.
///
/// Expects a fixpoint of `CELL`, where no cell has exactly one `Unknown` side.
fn branch_side(state: &State) -> Option<SideId> {
    let grid = state.grid();
    let mut best: Option<(usize, usize)> = None;
    for cell in 0..grid.n_cells() {
        let unknown = state.cell_unknown(cell);
        if unknown > 0 && best.is_none_or(|(least, _)| unknown < least) {
            best = Some((unknown, cell));
            if unknown <= 2 {
                // Nothing lower can follow.
                break;
            }
        }
    }
    let (_, cell) = best?;
    let sides = grid.cell_sides(cell).into_iter().flatten();
    sides
        .filter(|&side| state.mark(side) == Mark::Unknown)
        .min()
}

#[cfg(test)]
mod tests {
    use super::*;
    use zebra_loop_core::{CellId, Grid, Line};

    /// The puzzle without counts that has these black cells and walls.
    fn puzzle(n: usize, black: &[CellId], walls: &[SideId]) -> Puzzle {
        let none = vec![None; n - 1];
        Puzzle::from_ids(n, black, walls, &none, &none).unwrap()
    }

    /// The open board of size `n` with one count.
    fn counted(n: usize, line: Line, count: u8) -> Puzzle {
        let grid = Grid::new(n);
        let counts = grid.lines().map(|l| (l == line).then_some(count)).collect();
        let (black, walls) = (vec![false; n * n], vec![false; grid.n_sides()]);
        Puzzle::new(n, black, walls, counts).unwrap()
    }

    fn horizontal(index: usize) -> Line {
        let vertical = false;
        Line { vertical, index }
    }

    #[test]
    fn two_by_two_has_one_loop() {
        let puzzle = puzzle(2, &[], &[]);
        let found = solve(&puzzle, usize::MAX);
        assert_eq!(found.solutions.len(), 1);
        assert_eq!(found.nodes, 1);
        assert!(is_unique(&puzzle));
        assert_eq!(unique_solution(&puzzle).as_ref(), Ok(&found.solutions[0]));
        assert_eq!(solve(&puzzle, 0).nodes, 0);
    }

    #[test]
    fn not_unique_says_why() {
        let none = puzzle(3, &[], &[]);
        assert_eq!(unique_solution(&none), Err(NotUnique::NoSolution));
        assert!(!is_unique(&none));
        let several = puzzle(4, &[], &[]);
        assert_eq!(unique_solution(&several), Err(NotUnique::SeveralSolutions));
        assert!(!is_unique(&several));
        assert_eq!(
            NotUnique::NoSolution.to_string(),
            "the puzzle has no solution"
        );
        assert_eq!(
            NotUnique::SeveralSolutions.to_string(),
            "the puzzle has more than one solution"
        );
    }

    #[test]
    fn boards_without_colour_balance_are_settled_without_a_search() {
        // 9, 25 and 225 open cells; and 62 open cells that are 32 of one colour
        // and 30 of the other. A search would not get to the end of the larger
        // boards.
        let lopsided = puzzle(8, &[3 * 8 + 3, 5 * 8 + 5], &[]);
        let odd = [3, 5, 15].map(|n| puzzle(n, &[], &[]));
        for puzzle in odd.iter().chain([&lopsided]) {
            let found = solve(puzzle, usize::MAX);
            assert!(found.solutions.is_empty());
            assert_eq!(found.nodes, 0);
            assert!(!is_unique(puzzle));
        }
        // One black cell of each colour keeps the balance, and loops.
        let even = puzzle(8, &[3 * 8 + 3, 5 * 8 + 4], &[]);
        let found = solve(&even, 1);
        assert_eq!(found.solutions.len(), 1);
        assert!(found.nodes >= 1);
    }

    #[test]
    fn a_line_count_keeps_the_loops_that_meet_it() {
        let line = Line {
            vertical: true,
            index: 4,
        };
        let puzzle = counted(8, line, 4);
        let found = solve(&puzzle, 3);
        assert_eq!(found.solutions.len(), 3);
        assert!(found.nodes >= 1);
        for solution in &found.solutions {
            assert!(solution.satisfies(&puzzle));
            assert_eq!(solution.crossings(line), 4);
        }
    }

    /// The open board of size `n` with a wall on every side of the horizontal
    /// grid line `n / 2`, except on the sides at the positions in `gaps`.
    fn wall_line(n: usize, gaps: &[usize]) -> Puzzle {
        let line = Grid::new(n).line_sides(horizontal(n / 2));
        let walls: Vec<SideId> = line
            .enumerate()
            .filter(|(position, _)| !gaps.contains(position))
            .map(|(_, side)| side)
            .collect();
        puzzle(n, &[], &walls)
    }

    #[test]
    fn boards_cut_in_two_are_settled_without_a_search() {
        // Two rooms of 8 by 16 cells, or of 8 and 7 rows. Each room has loops
        // of its own, far too many for a search to go through, and none of
        // them is a loop of the board.
        let n = 16;
        let row: Vec<CellId> = (8 * n..9 * n).collect();
        let black_row = puzzle(n, &row, &[]);
        let walls = wall_line(n, &[]);
        let count = counted(n, horizontal(n / 2), 0);
        // A loop that goes through a single gap cannot come back.
        let one_gap = wall_line(n, &[5]);
        // A room of 3 by 4 cells in the last corner the search would look at.
        let grid = Grid::new(n);
        let inside = |cell: usize| cell / n >= n - 3 && cell % n >= n - 4;
        let around: Vec<SideId> = (0..grid.n_sides())
            .filter(|&side| {
                let (a, b) = grid.side_cells(side);
                inside(a) != inside(b)
            })
            .collect();
        let pocket = puzzle(n, &[], &around);
        // A board small enough for a search: it would take hundreds of nodes.
        let row: Vec<CellId> = (4 * 8..5 * 8).collect();
        let small = puzzle(8, &row, &[]);
        for puzzle in [&small, &black_row, &walls, &count, &one_gap, &pocket] {
            let found = solve(puzzle, usize::MAX);
            assert!(found.solutions.is_empty());
            assert_eq!(found.nodes, 0);
            assert_eq!(unique_solution(puzzle), Err(NotUnique::NoSolution));
        }
    }

    #[test]
    fn rooms_with_two_ways_between_them_keep_their_loops() {
        // Two gaps next to each other: a loop goes through one and comes back
        // through the other.
        let puzzle = wall_line(8, &[3, 4]);
        let found = solve(&puzzle, 3);
        assert_eq!(found.solutions.len(), 3);
        assert!(found.nodes >= 1);
        let line: Vec<SideId> = puzzle.grid().line_sides(horizontal(4)).collect();
        for solution in &found.solutions {
            assert!(solution.satisfies(&puzzle));
            assert!(solution.has_line(line[3]) && solution.has_line(line[4]));
        }
    }

    #[test]
    fn a_contradiction_that_hides_a_cut_is_left_to_the_search() {
        // A line of walls, and a count that the grid line cannot meet: the root
        // is a node, as on any board with a contradiction.
        let line = horizontal(4);
        let walls: Vec<SideId> = Grid::new(8).line_sides(line).collect();
        let mut horizontal = [None; 7];
        horizontal[line.index - 1] = Some(2);
        let clash = Puzzle::from_ids(8, &[], &walls, &[None; 7], &horizontal).unwrap();
        let found = solve(&clash, usize::MAX);
        assert!(found.solutions.is_empty());
        assert_eq!(found.nodes, 1);
    }

    #[test]
    fn limit_cuts_the_search_short() {
        let puzzle = puzzle(4, &[], &[]);
        let all = solve(&puzzle, usize::MAX);
        assert_eq!(all.solutions.len(), 6);
        let two = solve(&puzzle, 2);
        assert_eq!(two.solutions, all.solutions[..2]);
        assert!(two.nodes < all.nodes);
        assert!(!is_unique(&puzzle));
    }

    #[test]
    fn probing_gets_to_the_end_of_boards_without_loops() {
        // Two 14x14 boards without a loop that are not settled before the
        // search. It gets through the first in a few nodes and through the
        // second thanks to probing: without it, it was still busy after 20
        // seconds.
        let quick = puzzle(14, &[29, 35, 37, 48, 49, 51, 83, 167], &[]);
        let probed = puzzle(14, &[17, 78, 124, 129, 132, 143, 147, 150, 155, 188], &[]);
        for (puzzle, nodes) in [(&quick, 17), (&probed, 633)] {
            let found = solve(puzzle, usize::MAX);
            assert!(found.solutions.is_empty());
            assert_eq!(found.nodes, nodes);
        }
    }
}
