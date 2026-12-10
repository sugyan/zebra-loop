//! Exact solution search.

use lab_core::{Loop, Puzzle, Rng64, SideId};

use crate::propagate::propagate;
use crate::rules::Rules;
use crate::state::{Mark, NONE, State};

/// The result of [`solve`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Solutions {
    /// The solutions in the order the search found them.
    pub loops: Vec<Loop>,
    /// Number of search nodes: states that were propagated, the root included.
    pub nodes: u64,
}

/// Finds up to `limit` solutions of `puzzle`.
///
/// Depth-first search over side marks. Every node is propagated with
/// [`Rules::ALL`]; a node with a contradiction is abandoned, a node without
/// `Unknown` sides is a leaf and is accepted exactly when [`Loop::new`] and
/// [`Loop::satisfies_all`] accept it. Otherwise the search branches on the
/// lowest `Unknown` side of the cell with the fewest `Unknown` sides (the
/// lowest such cell), trying `Line` before `Cross`.
///
/// The search is complete and exact for every mix of clues: with a `limit`
/// above the number of solutions it returns every solution once, and it never
/// returns anything else. The order of the solutions is deterministic.
///
/// One kind of board is settled before the search. A loop alternates between
/// the two checkerboard colours, so a board whose open cells are not half of
/// each colour has no solution. Propagation does not see that, and the search
/// would need time exponential in the size of the board to prove it. For such
/// a board the result is empty and `nodes` is 0.
pub fn solve(puzzle: &Puzzle, limit: usize) -> Solutions {
    let mut found = Solutions {
        loops: Vec::new(),
        nodes: 0,
    };
    if limit > 0 {
        let mut state = State::new(puzzle);
        if colours_balance(&state) {
            search(&mut state, limit, &mut found);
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

/// True if `puzzle` has exactly one solution.
pub fn is_unique(puzzle: &Puzzle) -> bool {
    solve(puzzle, 2).loops.len() == 1
}

fn search(state: &mut State, limit: usize, found: &mut Solutions) {
    found.nodes += 1;
    if propagate(state, Rules::ALL).is_err() {
        return;
    }
    let Some(side) = branch_side(state) else {
        found.loops.extend(state.to_loop());
        return;
    };
    for mark in [Mark::Line, Mark::Cross] {
        let checkpoint = state.checkpoint();
        state.set(side, mark);
        search(state, limit, found);
        state.rollback(checkpoint);
        if found.loops.len() >= limit {
            return;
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
/// The search is the one of [`solve`], except that it branches on a random
/// `Unknown` side of a random cell among those with the fewest `Unknown` sides
/// and tries the two marks in random order. It restarts with fresh random
/// choices whenever an attempt exceeds its node budget; the budgets follow the
/// Luby sequence, so an unsatisfiable puzzle is eventually searched to the end.
///
/// The result depends only on the puzzle and on the state of `rng`. It is a
/// way to obtain varied solved boards from clue-free puzzles, not a uniform
/// sampler. Like [`solve`] it gives up at once on a board without colour
/// balance.
pub fn solve_random(puzzle: &Puzzle, rng: &mut Rng64) -> Option<Loop> {
    let mut state = State::new(puzzle);
    if !colours_balance(&state) || propagate(&mut state, Rules::ALL).is_err() {
        return None;
    }
    let root = state.checkpoint();
    let unit = 4 * state.n_open() as u64 + 16;
    for attempt in 1u64.. {
        let mut budget = unit.saturating_mul(luby(attempt));
        match random_search(&mut state, rng, &mut budget) {
            Walk::Found(lp) => return Some(lp),
            Walk::Exhausted => return None,
            Walk::Cut => state.rollback(root),
        }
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
    fn limit_cuts_the_search_short() {
        let puzzle = Puzzle::new(4, vec![false; 16]);
        let all = solve(&puzzle, usize::MAX);
        assert_eq!(all.loops.len(), 6);
        let two = solve(&puzzle, 2);
        assert_eq!(two.loops, all.loops[..2]);
        assert!(two.nodes < all.nodes);
        assert!(!is_unique(&puzzle));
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
