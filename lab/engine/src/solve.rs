//! Exact solution search.

use lab_core::{Clue, Loop, Puzzle, Rng64, SideId};

use crate::propagate::propagate;
use crate::rules::Rules;
use crate::state::{Contradiction, Mark, NONE, State};

/// The result of [`solve`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Solutions {
    /// The solutions in the order the search found them.
    pub loops: Vec<Loop>,
    /// Number of search nodes: states that were propagated, the root included.
    pub nodes: u64,
}

/// Dead ends in a row after which [`solve`] starts to probe.
pub const PATIENCE: u32 = 256;

/// Finds up to `limit` solutions of `puzzle`.
///
/// Depth-first search over side marks. Every node is propagated with
/// [`Rules::ALL`]; a node with a contradiction is abandoned, a node without
/// `Unknown` sides is a leaf and is accepted exactly when [`Loop::new`] and
/// [`Loop::satisfies_all`] accept it. Otherwise the search branches on the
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
///
/// The search is complete and exact for every mix of clues: with a `limit`
/// above the number of solutions it returns every solution once, and it never
/// returns anything else. The order of the solutions is deterministic, and a
/// smaller `limit` returns the first solutions of a larger one.
///
/// Three kinds of puzzle are settled before the search. None has a solution,
/// propagation does not see it, and the search would need time exponential in
/// the size of the board to prove it. For such a puzzle the result is empty
/// and `nodes` is 0.
///
/// - A loop alternates between the two checkerboard colours, so a board whose
///   open cells are not half of each colour has no solution.
/// - A loop that crosses a grid line has to come back across it, so it crosses
///   a whole grid line an even number of times: a puzzle with an odd
///   [`Clue::LineCount`] has no solution.
/// - A loop joins every open cell to every other one through the sides it
///   crosses. So a board has no solution if, once it has been propagated as
///   given, its open cells fall into groups with nothing but `Cross` sides
///   between them: blocked cells, walls or other clues cut it in two.
pub fn solve(puzzle: &Puzzle, limit: usize) -> Solutions {
    let mut found = Solutions {
        loops: Vec::new(),
        nodes: 0,
    };
    if limit > 0 {
        let mut state = State::new(puzzle);
        if colours_balance(&state) && line_counts_are_even(puzzle) && !comes_apart(&mut state) {
            let mut hunt = Hunt {
                limit,
                found: &mut found,
                barren: 0,
            };
            search(&mut state, &mut hunt);
        }
    }
    found
}

/// True if the open cells are half of each checkerboard colour, which every
/// board with a loop is: orthogonal neighbours have different colours.
fn colours_balance(state: &State) -> bool {
    let n = state.grid().n();
    let dark = |cell: usize| (cell / n + cell % n) % 2 == 1;
    let open = |want: bool| {
        (0..state.open.len())
            .filter(|&cell| state.open[cell] && dark(cell) == want)
            .count()
    };
    open(true) == open(false)
}

/// True if no line count of `puzzle` is odd. The cells on one side of a grid
/// line are left as often as they are entered, and every such step crosses the
/// line, so a loop crosses a whole grid line an even number of times.
fn line_counts_are_even(puzzle: &Puzzle) -> bool {
    puzzle
        .clues
        .iter()
        .all(|clue| !matches!(clue, Clue::LineCount { n, .. } if n % 2 == 1))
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
    let Some(start) = state.open.iter().position(|&open| open) else {
        return true;
    };
    let mut seen = vec![false; state.open.len()];
    seen[start] = true;
    let mut reached = 1;
    let mut stack = vec![start];
    while let Some(cell) = stack.pop() {
        let sides = state.topo.cell_sides[cell];
        let nbrs = state.topo.cell_nbrs[cell];
        for (side, nbr) in sides.into_iter().zip(nbrs) {
            // A side that is not `Cross` has an open cell on either side.
            if side == NONE || state.marks[usize::from(side)] == Mark::Cross {
                continue;
            }
            let nbr = usize::from(nbr);
            if !seen[nbr] {
                seen[nbr] = true;
                reached += 1;
                stack.push(nbr);
            }
        }
    }
    reached == state.n_open()
}

/// True if `puzzle` has exactly one solution.
pub fn is_unique(puzzle: &Puzzle) -> bool {
    solve(puzzle, 2).loops.len() == 1
}

/// The bookkeeping of one call of [`solve`].
struct Hunt<'a> {
    limit: usize,
    found: &'a mut Solutions,
    /// Dead ends since the last solution, or since the start.
    barren: u32,
}

fn search(state: &mut State, hunt: &mut Hunt<'_>) {
    hunt.found.nodes += 1;
    let probing = hunt.barren >= PATIENCE;
    if propagate(state, Rules::ALL).is_err() || (probing && probe(state).is_err()) {
        hunt.barren = hunt.barren.saturating_add(1);
        return;
    }
    let Some(side) = branch_side(state) else {
        match state.to_loop() {
            Some(lp) => {
                hunt.found.loops.push(lp);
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
        if hunt.found.loops.len() >= hunt.limit {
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
        for side in 0..state.n_sides() {
            for mark in [Mark::Line, Mark::Cross] {
                if state.marks[side] != Mark::Unknown {
                    break;
                }
                let checkpoint = state.checkpoint();
                state.set(side, mark);
                let refuted = propagate(state, Rules::ALL).is_err();
                state.rollback(checkpoint);
                if refuted {
                    state.set(side, mark.opposite());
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
    let mut best: Option<(u8, usize)> = None;
    for cell in 0..state.open.len() {
        let unknown = state.cell_unknown[cell];
        if unknown > 0 && best.is_none_or(|(least, _)| unknown < least) {
            best = Some((unknown, cell));
            if unknown <= 2 {
                // Nothing lower can follow.
                break;
            }
        }
    }
    let (_, cell) = best?;
    unknown_sides_of(state, cell).min()
}

fn unknown_sides_of(state: &State, cell: usize) -> impl Iterator<Item = SideId> + '_ {
    state.topo.cell_sides[cell]
        .into_iter()
        .filter(|&side| side != NONE && state.marks[usize::from(side)] == Mark::Unknown)
        .map(usize::from)
}

/// Finds one solution of `puzzle` with a randomised search, or `None` if the
/// puzzle has no solution.
///
/// The search propagates every node as [`solve`] does and never probes. It
/// branches on a random `Unknown` side of a random cell among those with the
/// fewest `Unknown` sides and tries the two marks in random order. It restarts
/// with fresh random choices whenever an attempt exceeds its node budget; the
/// budgets follow the Luby sequence.
///
/// Random choices are a poor way to find out that there is no solution: they
/// take thousands of times as many nodes as the fixed order of [`solve`], or
/// more. So the search of [`solve`] takes turns with the random attempts. A
/// turn has a budget of propagations (a random attempt makes one per node)
/// that doubles from turn to turn, and it waits until the random attempts
/// have made as many. If a turn gets through the whole puzzle without a
/// solution, the answer is `None`. If it comes upon a solution, there is no
/// further turn; that solution is not returned, so the result is always one
/// of a random attempt. A turn may well run out of budget on a puzzle that
/// has solutions; the random attempts go on and find one.
///
/// The result depends only on the puzzle and on the state of `rng`. It is a
/// way to obtain varied solved boards from clue-free puzzles, not a uniform
/// sampler. Like [`solve`] it gives up at once on a board without colour
/// balance, on a puzzle with an odd line count and on a board whose open cells
/// fall into several groups.
pub fn solve_random(puzzle: &Puzzle, rng: &mut Rng64) -> Option<Loop> {
    let mut state = State::new(puzzle);
    if !colours_balance(&state)
        || !line_counts_are_even(puzzle)
        || propagate(&mut state, Rules::ALL).is_err()
        || !cells_connect(&state)
    {
        return None;
    }
    let root = state.checkpoint();
    let unit = 4 * state.n_open() as u64 + 16;
    // The nodes the random attempts were allowed so far, and the budget of the
    // next turn of the search of `solve`; `None` once that search has come
    // upon a solution.
    let mut spent = 0u64;
    let mut turn = Some(unit);
    for attempt in 1u64.. {
        if let Some(nodes) = turn.filter(|&nodes| spent >= nodes) {
            let mut budget = nodes;
            turn = match ordered_search(&mut state, &mut 0, &mut budget) {
                Walk::Found(_) => None,
                Walk::Exhausted => return None,
                Walk::Cut => Some(nodes.saturating_mul(2)),
            };
            state.rollback(root);
        }
        let allowed = unit.saturating_mul(luby(attempt));
        let mut budget = allowed;
        match random_search(&mut state, rng, &mut budget) {
            Walk::Found(lp) => return Some(lp),
            Walk::Exhausted => return None,
            Walk::Cut => state.rollback(root),
        }
        spent = spent.saturating_add(allowed);
    }
    unreachable!("the attempt counter does not run out")
}

/// The Luby sequence 1, 1, 2, 1, 1, 2, 4, 1, 1, 2, 1, 1, 2, 4, 8, ... for
/// `i >= 1`.
fn luby(mut i: u64) -> u64 {
    loop {
        // The sequence up to index 2^k - 1 ends in 2^(k-1) and is followed by
        // a copy of itself.
        let k = 64 - i.leading_zeros();
        if i == (1u64 << k) - 1 {
            return 1 << (k - 1);
        }
        i -= (1u64 << (k - 1)) - 1;
    }
}

enum Walk {
    Found(Loop),
    /// The subtree has no solution.
    Exhausted,
    /// The node budget ran out.
    Cut,
}

/// The search of [`solve`] for a first solution, probing included, with a
/// budget of propagations: a node costs one, and a probe one for either mark
/// of every `Unknown` side, which is what a probe that derives nothing takes.
/// `barren` counts the dead ends so far.
fn ordered_search(state: &mut State, barren: &mut u32, budget: &mut u64) -> Walk {
    if *budget == 0 {
        return Walk::Cut;
    }
    *budget -= 1;
    let mut alive = propagate(state, Rules::ALL).is_ok();
    if alive && *barren >= PATIENCE {
        *budget = budget.saturating_sub(2 * state.n_unknown() as u64);
        alive = probe(state).is_ok();
    }
    if !alive {
        *barren = barren.saturating_add(1);
        return Walk::Exhausted;
    }
    let Some(side) = branch_side(state) else {
        return match state.to_loop() {
            Some(lp) => Walk::Found(lp),
            None => {
                *barren = barren.saturating_add(1);
                Walk::Exhausted
            }
        };
    };
    for mark in [Mark::Line, Mark::Cross] {
        let checkpoint = state.checkpoint();
        state.set(side, mark);
        let walk = ordered_search(state, barren, budget);
        if !matches!(walk, Walk::Exhausted) {
            return walk;
        }
        state.rollback(checkpoint);
    }
    Walk::Exhausted
}

fn random_search(state: &mut State, rng: &mut Rng64, budget: &mut u64) -> Walk {
    if *budget == 0 {
        return Walk::Cut;
    }
    *budget -= 1;
    if propagate(state, Rules::ALL).is_err() {
        return Walk::Exhausted;
    }
    let Some(side) = random_branch_side(state, rng) else {
        return match state.to_loop() {
            Some(lp) => Walk::Found(lp),
            None => Walk::Exhausted,
        };
    };
    let first = if rng.chance(1, 2) {
        Mark::Line
    } else {
        Mark::Cross
    };
    for mark in [first, first.opposite()] {
        let checkpoint = state.checkpoint();
        state.set(side, mark);
        let walk = random_search(state, rng, budget);
        if !matches!(walk, Walk::Exhausted) {
            return walk;
        }
        state.rollback(checkpoint);
    }
    Walk::Exhausted
}

/// A uniformly random `Unknown` side of a uniformly random cell among those
/// with the fewest (but at least one) `Unknown` sides.
fn random_branch_side(state: &State, rng: &mut Rng64) -> Option<SideId> {
    let mut least = u8::MAX;
    let mut ties = 0;
    let mut pick = 0;
    for cell in 0..state.open.len() {
        let unknown = state.cell_unknown[cell];
        if unknown == 0 || unknown > least {
            continue;
        }
        if unknown < least {
            least = unknown;
            ties = 0;
        }
        // Reservoir sampling over the cells that tie for the minimum.
        ties += 1;
        if rng.index(ties) == 0 {
            pick = cell;
        }
    }
    if ties == 0 {
        return None;
    }
    unknown_sides_of(state, pick).nth(rng.index(usize::from(least)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use lab_core::Grid;

    #[test]
    fn luby_sequence() {
        let head: Vec<u64> = (1..=15).map(luby).collect();
        assert_eq!(head, [1, 1, 2, 1, 1, 2, 4, 1, 1, 2, 1, 1, 2, 4, 8]);
        assert_eq!(luby(31), 16);
        assert_eq!(luby(32), 1);
    }

    #[test]
    fn two_by_two_has_one_loop() {
        let puzzle = Puzzle::new(2, vec![false; 4]);
        let found = solve(&puzzle, usize::MAX);
        assert_eq!(found.loops.len(), 1);
        assert_eq!(found.nodes, 1);
        assert!(is_unique(&puzzle));
        assert_eq!(solve(&puzzle, 0).nodes, 0);
    }

    #[test]
    fn odd_boards_have_no_loop() {
        for n in [3, 5] {
            let puzzle = Puzzle::new(n, vec![false; n * n]);
            assert!(solve(&puzzle, usize::MAX).loops.is_empty());
            assert!(!is_unique(&puzzle));
            assert_eq!(solve_random(&puzzle, &mut Rng64::new(1)), None);
        }
    }

    #[test]
    fn boards_without_colour_balance_are_settled_without_a_search() {
        // 225 open cells; and 62 open cells that are 32 of one colour and 30
        // of the other. A search would not get to the end of either board.
        let odd = Puzzle::new(15, vec![false; 225]);
        let mut lopsided = Puzzle::new(8, vec![false; 64]);
        for cell in [3 * 8 + 3, 5 * 8 + 5] {
            lopsided.blocked[cell] = true;
        }
        for puzzle in [&odd, &lopsided] {
            let found = solve(puzzle, usize::MAX);
            assert!(found.loops.is_empty());
            assert_eq!(found.nodes, 0);
            assert!(!is_unique(puzzle));
            assert_eq!(solve_random(puzzle, &mut Rng64::new(1)), None);
        }
        // One blocked cell of each colour keeps the balance, and loops.
        let mut even = Puzzle::new(8, vec![false; 64]);
        for cell in [3 * 8 + 3, 5 * 8 + 4] {
            even.blocked[cell] = true;
        }
        let found = solve(&even, 1);
        assert_eq!(found.loops.len(), 1);
        assert!(found.nodes >= 1);
        let lp = solve_random(&even, &mut Rng64::new(1)).expect("the board has loops");
        assert!(lp.satisfies_all(&even));
    }

    #[test]
    fn odd_line_counts_are_settled_without_a_search() {
        // On the 6x6 board a search would take hundreds of nodes to find that
        // no loop crosses the middle line three times; on the larger boards it
        // would not get to the end.
        for n in [6, 10, 16] {
            for vertical in [true, false] {
                for odd in [1, 3, 5] {
                    let mut puzzle = Puzzle::new(n, vec![false; n * n]);
                    puzzle.clues.push(Clue::LineCount {
                        vertical,
                        index: n / 2,
                        n: odd,
                    });
                    let found = solve(&puzzle, usize::MAX);
                    assert!(found.loops.is_empty());
                    assert_eq!(found.nodes, 0);
                    assert!(!is_unique(&puzzle));
                    assert_eq!(solve_random(&puzzle, &mut Rng64::new(1)), None);
                }
            }
        }
        // An even count keeps its loops, next to any other clue.
        let mut even = Puzzle::new(8, vec![false; 64]);
        even.clues.push(Clue::LineCount {
            vertical: true,
            index: 4,
            n: 4,
        });
        let found = solve(&even, 3);
        assert_eq!(found.loops.len(), 3);
        assert!(found.nodes >= 1);
        let line = even.grid().line_sides(true, 4);
        for lp in &found.loops {
            assert!(lp.satisfies_all(&even));
            assert_eq!(line.iter().filter(|&&side| lp.lines[side]).count(), 4);
        }
        let lp = solve_random(&even, &mut Rng64::new(1)).expect("the puzzle has loops");
        assert!(lp.satisfies_all(&even));
        // One odd count among even ones is enough.
        even.clues.push(Clue::LineCount {
            vertical: false,
            index: 2,
            n: 7,
        });
        assert_eq!(solve(&even, usize::MAX).nodes, 0);
        assert_eq!(solve_random(&even, &mut Rng64::new(1)), None);
    }

    /// The open board of size `n` with a wall on every side of the horizontal
    /// grid line `n / 2`, except on the sides at the positions in `gaps`.
    fn wall_line(n: usize, gaps: &[usize]) -> Puzzle {
        let mut puzzle = Puzzle::new(n, vec![false; n * n]);
        let line = Grid::new(n).line_sides(false, n / 2);
        for (position, side) in line.into_iter().enumerate() {
            if !gaps.contains(&position) {
                puzzle.clues.push(Clue::Wall { side });
            }
        }
        puzzle
    }

    #[test]
    fn boards_cut_in_two_are_settled_without_a_search() {
        // Two rooms of 8 by 16 cells, or of 8 and 7 rows. Each room has loops
        // of its own, far too many for a search to go through, and none of
        // them is a loop of the board.
        let n = 16;
        let mut blocked_row = Puzzle::new(n, vec![false; n * n]);
        blocked_row.blocked[8 * n..9 * n].fill(true);
        let walls = wall_line(n, &[]);
        let mut count = Puzzle::new(n, vec![false; n * n]);
        count.clues.push(Clue::LineCount {
            vertical: false,
            index: n / 2,
            n: 0,
        });
        // A loop that goes through a single gap cannot come back.
        let one_gap = wall_line(n, &[5]);
        // A room of 3 by 4 cells in the last corner the search would look at.
        let mut pocket = Puzzle::new(n, vec![false; n * n]);
        let grid = pocket.grid();
        let inside = |cell: usize| cell / n >= n - 3 && cell % n >= n - 4;
        for side in 0..grid.n_sides() {
            let (a, b) = grid.side_cells(side);
            if inside(a) != inside(b) {
                pocket.clues.push(Clue::Wall { side });
            }
        }
        // A board small enough for a search: it would take hundreds of nodes.
        let mut small = Puzzle::new(8, vec![false; 64]);
        small.blocked[4 * 8..5 * 8].fill(true);
        for puzzle in [&small, &blocked_row, &walls, &count, &one_gap, &pocket] {
            let found = solve(puzzle, usize::MAX);
            assert!(found.loops.is_empty());
            assert_eq!(found.nodes, 0);
            assert!(!is_unique(puzzle));
            assert_eq!(solve_random(puzzle, &mut Rng64::new(1)), None);
        }
    }

    #[test]
    fn rooms_with_two_ways_between_them_keep_their_loops() {
        // Two gaps next to each other: a loop goes through one and comes back
        // through the other.
        let puzzle = wall_line(8, &[3, 4]);
        let found = solve(&puzzle, 3);
        assert_eq!(found.loops.len(), 3);
        assert!(found.nodes >= 1);
        let line = puzzle.grid().line_sides(false, 4);
        for lp in &found.loops {
            assert!(lp.satisfies_all(&puzzle));
            assert!(lp.lines[line[3]] && lp.lines[line[4]]);
        }
        let lp = solve_random(&puzzle, &mut Rng64::new(1)).expect("the board has loops");
        assert!(lp.satisfies_all(&puzzle));
        // A state in which a contradiction hides the cut is left to the
        // search: the root is a node, as on any board with a contradiction.
        let mut clash = wall_line(8, &[]);
        clash.clues.push(Clue::Count {
            sides: vec![],
            n: 1,
        });
        let found = solve(&clash, usize::MAX);
        assert!(found.loops.is_empty());
        assert_eq!(found.nodes, 1);
        assert_eq!(solve_random(&clash, &mut Rng64::new(1)), None);
    }

    #[test]
    fn limit_cuts_the_search_short() {
        let puzzle = Puzzle::new(4, vec![false; 16]);
        let all = solve(&puzzle, usize::MAX);
        assert_eq!(all.loops.len(), 6);
        let two = solve(&puzzle, 2);
        assert_eq!(two.loops, all.loops[..2]);
        assert!(two.nodes < all.nodes);
        assert!(!is_unique(&puzzle));
    }

    /// The open board of size `n` with these cells blocked.
    fn board_without(n: usize, cells: &[usize]) -> Puzzle {
        let mut puzzle = Puzzle::new(n, vec![false; n * n]);
        for &cell in cells {
            puzzle.blocked[cell] = true;
        }
        puzzle
    }

    /// Two 14x14 boards without a loop that are not settled before the
    /// search. The search of `solve` gets through the first in 17 nodes and
    /// through the second in 633, thanks to probing: without it, it was still
    /// busy after 20 seconds.
    fn boards_without_loops() -> [Puzzle; 2] {
        [
            board_without(14, &[29, 35, 37, 48, 49, 51, 83, 167]),
            board_without(14, &[17, 78, 124, 129, 132, 143, 147, 150, 155, 188]),
        ]
    }

    /// A 12x12 board with 240 090 031 960 loops on which the search of
    /// `solve` goes wrong within its first seven choices and does not find
    /// that out: it was still without a solution after nine minutes.
    fn a_board_that_misleads_the_fixed_order() -> Puzzle {
        board_without(12, &[13, 18, 40, 41, 54, 79, 116, 137])
    }

    /// The random attempts on their own: the loop they find, and how many
    /// attempts it took.
    fn attempts_alone(puzzle: &Puzzle, rng: &mut Rng64) -> (Loop, u64) {
        let mut state = State::new(puzzle);
        propagate(&mut state, Rules::ALL).expect("the puzzle has solutions");
        let root = state.checkpoint();
        let unit = 4 * state.n_open() as u64 + 16;
        for attempt in 1u64.. {
            let mut budget = unit * luby(attempt);
            if let Walk::Found(lp) = random_search(&mut state, rng, &mut budget) {
                return (lp, attempt);
            }
            state.rollback(root);
        }
        unreachable!("the attempt counter does not run out")
    }

    #[test]
    fn random_search_notices_a_board_without_loops() {
        // Random choices alone were given up after 20 seconds on either
        // board, with any seed that was tried.
        let [quick, probed] = boards_without_loops();
        for puzzle in [&quick, &probed] {
            let found = solve(puzzle, usize::MAX);
            assert!(found.loops.is_empty());
            assert!(found.nodes > 1);
            for seed in 0..5 {
                assert_eq!(solve_random(puzzle, &mut Rng64::new(seed)), None);
            }
        }
        assert!(solve(&probed, usize::MAX).nodes > u64::from(PATIENCE));
    }

    #[test]
    fn the_turns_of_the_fixed_order_leave_the_random_attempts_alone() {
        // On the last board the turns run out of budget every time.
        let misleading = a_board_that_misleads_the_fixed_order();
        let mut state = State::new(&misleading);
        let walk = ordered_search(&mut state, &mut 0, &mut 50_000);
        assert!(matches!(walk, Walk::Cut));
        let boards = [
            Puzzle::new(6, vec![false; 36]),
            wall_line(8, &[3, 4]),
            Puzzle::new(16, vec![false; 256]),
            misleading,
        ];
        let mut with_turns = 0;
        for puzzle in &boards {
            for seed in 0..10 {
                let (mut rng, mut twin) = (Rng64::new(seed), Rng64::new(seed));
                let lp = solve_random(puzzle, &mut rng).expect("the board has loops");
                assert!(lp.satisfies_all(puzzle));
                let (alone, attempts) = attempts_alone(puzzle, &mut twin);
                assert_eq!(lp, alone);
                assert_eq!(rng.next_u64(), twin.next_u64());
                // A turn comes before every attempt but the first.
                with_turns += usize::from(attempts > 1);
            }
        }
        assert!(with_turns >= 5, "only {with_turns} searches had a turn");
    }

    #[test]
    fn a_turn_of_the_fixed_order_is_the_search_of_solve() {
        // With all the budget it can use, a turn ends where `solve` finds its
        // first solution, or where `solve` ends without one. The line count
        // makes the search probe before its first solution.
        let mut counted = Puzzle::new(8, vec![false; 64]);
        counted.clues.push(Clue::LineCount {
            vertical: true,
            index: 4,
            n: 2,
        });
        let [quick, probed] = boards_without_loops();
        let puzzles = [
            Puzzle::new(4, vec![false; 16]),
            Puzzle::new(6, vec![false; 36]),
            wall_line(8, &[3, 4]),
            counted,
            quick,
            probed,
        ];
        let mut probing = 0;
        for puzzle in &puzzles {
            let expected = solve(puzzle, 1);
            probing += usize::from(expected.nodes > u64::from(PATIENCE));
            let mut state = State::new(puzzle);
            let mut budget = u64::MAX;
            match ordered_search(&mut state, &mut 0, &mut budget) {
                Walk::Found(lp) => assert_eq!(expected.loops, [lp]),
                Walk::Exhausted => assert!(expected.loops.is_empty()),
                Walk::Cut => panic!("the budget does not run out"),
            }
        }
        assert_eq!(probing, 2);
    }

    #[test]
    fn random_search_is_seeded() {
        let puzzle = Puzzle::new(6, vec![false; 36]);
        let a = solve_random(&puzzle, &mut Rng64::new(7)).unwrap();
        let b = solve_random(&puzzle, &mut Rng64::new(7)).unwrap();
        assert_eq!(a, b);
        assert!(a.satisfies_all(&puzzle));
        let distinct: std::collections::BTreeSet<Vec<bool>> = (0..20)
            .map(|seed| solve_random(&puzzle, &mut Rng64::new(seed)).unwrap().lines)
            .collect();
        assert!(distinct.len() > 5, "only {} distinct loops", distinct.len());
    }
}
