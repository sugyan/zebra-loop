//! The solver against brute force: it returns exactly the loops that solve a
//! puzzle.

mod common;

use common::*;
use zebra_loop_core::{MAX_N, Mark, Puzzle, Rng64, Solution};
use zebra_loop_solver::engine::{Contradiction, Rules, State, propagate, propagate_rounds};
use zebra_loop_solver::exact::{
    NotUnique, OutOfNodes, PATIENCE, Solutions, is_unique, solve, solve_within, unique_solution,
    unique_solution_within,
};

/// Asserts that the solver finds exactly the loops of `all` that satisfy the
/// puzzle, each once, and returns how many there are.
fn assert_exact(puzzle: &Puzzle, all: &[Solution], context: &str) -> usize {
    let expected = solutions_of(puzzle, all);
    let nodes = assert_finds(puzzle, &expected, context);
    assert!(nodes >= 1);
    expected.len()
}

/// Asserts that the solver finds exactly the loops of `expected`, each once,
/// and returns the number of nodes it took.
fn assert_finds(puzzle: &Puzzle, expected: &[Solution], context: &str) -> u64 {
    let found = solve(puzzle, usize::MAX);
    assert_eq!(
        line_sets(&found.solutions),
        line_sets(expected),
        "{context}\n{puzzle}"
    );
    assert_eq!(is_unique(puzzle), expected.len() == 1, "{context}");
    let unique = match expected {
        [] => Err(NotUnique::NoSolution),
        [only] => Ok(only.clone()),
        _ => Err(NotUnique::SeveralSolutions),
    };
    assert_eq!(unique_solution(puzzle), unique, "{context}");
    // A limit returns a prefix of the full answer.
    for limit in [1, 2, 3] {
        let some = solve(puzzle, limit);
        let len = limit.min(expected.len());
        assert_eq!(
            some.solutions,
            found.solutions[..len],
            "{context}: limit {limit}"
        );
        assert!(some.nodes <= found.nodes);
    }
    assert_node_limits(puzzle, usize::MAX, &found, context);
    let two = solve(puzzle, 2);
    assert_node_limits(puzzle, 2, &two, context);
    // Two solutions, or the end of the search, settle whether there is one.
    let within = |max_nodes| unique_solution_within(puzzle, max_nodes);
    assert_eq!(within(two.nodes), Ok(unique), "{context}");
    if let Some(fewer) = two.nodes.checked_sub(1) {
        assert!(within(fewer).is_err(), "{context}");
    }
    found.nodes
}

/// Asserts what a search for `limit` solutions gives when it may visit as many
/// nodes as it needs to get `whole`, or fewer.
fn assert_node_limits(puzzle: &Puzzle, limit: usize, whole: &Solutions, context: &str) {
    for enough in [whole.nodes, whole.nodes + 1, u64::MAX] {
        let found = solve_within(puzzle, limit, enough);
        assert_eq!(found.as_ref(), Ok(whole), "{context}: {enough} nodes");
    }
    for fewer in [0, 1, whole.nodes / 2, whole.nodes.saturating_sub(1)] {
        if fewer < whole.nodes {
            let Err(OutOfNodes(found)) = solve_within(puzzle, limit, fewer) else {
                panic!("{context}: {fewer} nodes of {} are not enough", whole.nodes);
            };
            assert_eq!(found.nodes, fewer, "{context}");
            assert!(whole.solutions.starts_with(&found.solutions), "{context}");
        }
    }
}

#[test]
fn open_boards_have_the_known_numbers_of_loops() {
    for (n, count) in [(2, 1), (3, 0), (4, 6), (5, 0), (6, 1072)] {
        let puzzle = board(n, &[]);
        let found = solve(&puzzle, usize::MAX);
        assert_eq!(found.solutions.len(), count, "{n}x{n}");
        for lp in &found.solutions {
            assert!(lp.satisfies(&puzzle));
        }
        assert_eq!(
            line_sets(&found.solutions),
            line_sets(&brute_force_loops(&puzzle)),
            "{n}x{n}"
        );
    }
}

#[test]
fn boards_with_black_cells_match_brute_force() {
    let boards: [(usize, &Cells, usize); 13] = [
        (3, &[(1, 1)], 1),
        (4, &[(1, 1), (1, 2)], 1),
        (4, &[(0, 0), (0, 1)], 2),
        (4, &[(0, 0), (3, 3)], 0),
        (5, &[(2, 2)], 10),
        (5, &[(0, 0)], 20),
        (5, &[(0, 2)], 14),
        (5, &[(0, 0), (4, 4), (2, 1)], 2),
        (6, &[(2, 2), (2, 3)], 52),
        (6, &[(0, 0), (0, 1)], 348),
        (6, &[(1, 1), (4, 4), (1, 4), (4, 1)], 34),
        (6, &[(0, 0), (5, 5)], 0),
        (7, &[(3, 3)], 10464),
    ];
    for (n, black, count) in boards {
        let puzzle = board(n, black);
        let brute = brute_force_loops(&puzzle);
        let found = solve(&puzzle, usize::MAX);
        assert_eq!(
            line_sets(&found.solutions),
            line_sets(&brute),
            "{n}x{n} {black:?}"
        );
        assert_eq!(found.solutions.len(), count, "{n}x{n} {black:?}");
    }
}

#[test]
fn boards_without_room_for_a_loop() {
    // No open cell, a single open cell, a domino, and an L of three cells.
    for open in [
        &[][..],
        &[(0, 0)],
        &[(0, 0), (0, 1)],
        &[(0, 0), (0, 1), (1, 0)],
    ] {
        let all = [(0, 0), (0, 1), (1, 0), (1, 1)];
        let black: Vec<_> = all.into_iter().filter(|rc| !open.contains(rc)).collect();
        let puzzle = board(2, &black);
        assert!(solve(&puzzle, usize::MAX).solutions.is_empty(), "{open:?}");
        assert!(brute_force_loops(&puzzle).is_empty());
    }
}

/// Random clue subsets from one loop, and mixes from two loops.
fn random_puzzles(base: &Puzzle, all: &[Solution], seed: u64, rounds: usize, max_clues: usize) {
    let mut rng = Rng64::new(seed);
    let (mut unique, mut none, mut many) = (0, 0, 0);
    for round in 0..rounds {
        let first = &all[rng.index(all.len())];
        let count = rng.index(max_clues + 1);
        let mut clues = random_clues(first, &mut rng, count);
        let mixed = round % 3 == 2;
        if mixed {
            let second = &all[rng.index(all.len())];
            let count = 1 + rng.index(4);
            clues.extend(random_clues(second, &mut rng, count));
            rng.shuffle(&mut clues);
        }
        let puzzle = with_clues(base, &clues);
        let count = assert_exact(&puzzle, all, &format!("seed {seed} round {round}"));
        assert!(mixed || count >= 1, "the source loop is a solution");
        match count {
            0 => none += 1,
            1 => unique += 1,
            _ => many += 1,
        }
    }
    // The sample has to exercise all three outcomes.
    assert!(unique > 0 && many > 0, "unique {unique}, many {many}");
    assert!(none > 0, "no unsatisfiable puzzle in the sample");
}

#[test]
fn random_puzzles_on_4x4() {
    let base = board(4, &[]);
    let all = brute_force_loops(&base);
    assert_eq!(all.len(), 6);
    random_puzzles(&base, &all, 41, 400, 6);
}

#[test]
fn random_puzzles_on_6x6() {
    let base = board(6, &[]);
    let all = brute_force_loops(&base);
    assert_eq!(all.len(), 1072);
    random_puzzles(&base, &all, 61, 300, 30);
    // Dense clue sets, which are mostly unique.
    random_puzzles(&base, &all, 62, 100, 60);
}

#[test]
fn random_puzzles_on_black_boards() {
    let boards: [(u64, usize, &Cells, usize, usize); 4] = [
        (71, 6, &[(2, 2), (2, 3)], 150, 14),
        (72, 6, &[(0, 0), (0, 1)], 150, 20),
        (73, 5, &[(0, 0)], 150, 8),
        // A hole in the middle: its corners can be inside the loop.
        (74, 7, &[(3, 3)], 40, 40),
    ];
    for (seed, n, black, rounds, max_clues) in boards {
        let base = board(n, black);
        let all = brute_force_loops(&base);
        random_puzzles(&base, &all, seed, rounds, max_clues);
    }
}

#[test]
fn arbitrary_clues_on_arbitrary_boards() {
    // Clues that hold in no loop, boards of one colour too many or in
    // several pieces: whatever the puzzle, the solver finds its solutions,
    // and where it settles a puzzle before the search there is none.
    let mut rng = Rng64::new(81);
    let (mut none, mut one, mut many, mut settled) = (0, 0, 0, 0);
    for (index, (puzzle, solutions)) in arbitrary_puzzles(&mut rng, 150, 12).iter().enumerate() {
        let context = format!("puzzle {index}");
        let nodes = assert_finds(puzzle, solutions, &context);
        match solutions.len() {
            0 => none += 1,
            1 => one += 1,
            _ => many += 1,
        }
        settled += usize::from(nodes == 0);
    }
    assert!(
        none > 500 && one > 300 && many > 60 && settled > 300,
        "{none} / {one} / {many}, {settled} settled before the search"
    );
}

/// One kind of clue at a time, in bulk: the full clue set of a loop and
/// random halves of it.
#[test]
fn every_clue_kind_alone() {
    let base = board(6, &[]);
    let all = brute_force_loops(&base);
    let mut rng = Rng64::new(5);
    for round in 0..100 {
        let lp = &all[rng.index(all.len())];
        for (kind, clues) in [("walls", wall_clues(lp)), ("counts", count_clues(lp))] {
            let full = with_clues(&base, &clues);
            assert!(lp.satisfies(&full), "{kind}");
            let count = assert_exact(&full, &all, &format!("{kind}, round {round}"));
            assert!(count >= 1);
            if kind == "walls" {
                assert_eq!(count, 1, "all the walls fix the loop");
            }
            let half: Vec<Clue> = clues.into_iter().filter(|_| rng.chance(1, 2)).collect();
            assert_exact(&with_clues(&base, &half), &all, &format!("half the {kind}"));
        }
    }
}

/// Clues that contradict each other or the board.
#[test]
fn unsatisfiable_clues() {
    // The black cells leave one loop.
    let base = board(4, &[(1, 1), (1, 2)]);
    let all = brute_force_loops(&base);
    let g = base.grid();
    let cases: [&[Clue]; 5] = [
        // A side that the corner cell needs.
        &[Clue::Wall(g.v_side(0, 0))],
        // More than the grid line has places for, because of the black cells or
        // because of a wall.
        &[Clue::Count(horizontal(1), 4)],
        &[Clue::Count(vertical(2), 4), Clue::Wall(g.v_side(3, 1))],
        // Nothing across the middle, which cuts the board in two.
        &[Clue::Count(horizontal(2), 0)],
        // Places enough, but the loop crosses this grid line four times.
        &[Clue::Count(horizontal(3), 2)],
    ];
    for clues in cases {
        let puzzle = with_clues(&base, clues);
        assert!(solutions_of(&puzzle, &all).is_empty(), "\n{puzzle}");
        assert_finds(&puzzle, &[], &format!("{clues:?}"));
    }
    // Counts that the loop meets, as a control.
    let puzzle = with_clues(&base, &count_clues(&all[0]));
    assert_eq!(assert_exact(&puzzle, &all, "control"), 1);
}

/// With every rule switched on, a fully decided state passes propagation
/// exactly when it is a solution. (The solver checks its leaves through
/// `State::to_solution` regardless.)
#[test]
fn decided_states_pass_all_rules_exactly_when_they_solve() {
    let base = board(4, &[]);
    let all = brute_force_loops(&base);
    let mut rng = Rng64::new(13);
    let mut accepted = 0;
    for _ in 0..300 {
        let source = &all[rng.index(all.len())];
        let count = 1 + rng.index(4);
        let puzzle = with_clues(&base, &random_clues(source, &mut rng, count));
        for candidate in &all {
            let mut state = State::new(&puzzle);
            let mut given_clash = false;
            for side in 0..puzzle.grid().n_sides() {
                let mark = mark_in(candidate, side);
                match state.mark(side) {
                    Mark::Unknown => state.set(side, mark),
                    given => given_clash |= given != mark,
                }
            }
            let passes = !given_clash && propagate(&mut state, Rules::ALL).is_ok();
            assert_eq!(passes, candidate.satisfies(&puzzle), "\n{puzzle}");
            assert_eq!(passes, state.to_solution().is_some() && !given_clash);
            accepted += usize::from(passes);
        }
    }
    assert!(accepted > 300);
}

/// Probing as documented, written against the public state API: every
/// `Unknown` side in ascending order, `Line` before `Cross`; a mark that
/// propagation refutes gives the side the other one; again until a pass
/// changes nothing.
fn reference_probe(state: &mut State) -> Result<(), Contradiction> {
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

/// Asserts that the preset rules derive nothing from `state`, not even when
/// they look at everything again.
fn assert_fixpoint(state: &State) {
    let mut rescanned = state.clone();
    // A run without rules makes the copy forget what the state has noted.
    propagate_rounds(&mut rescanned, Rules::NONE, 0);
    assert_eq!(propagate(&mut rescanned, Rules::ALL), Ok(false));
}

/// What the reference search has seen so far.
#[derive(Default)]
struct Seen {
    solutions: Vec<Solution>,
    nodes: u64,
    /// Nodes that were probed.
    probed: u64,
    /// Dead ends since the last solution.
    barren: u32,
    /// Per solution: the nodes up to its leaf, and whether that leaf was
    /// probed.
    found_at: Vec<(u64, bool)>,
}

/// The search as documented, written against the public state API: propagate
/// with every preset rule, and probe as well after `PATIENCE` dead ends in a
/// row; branch on the lowest `Unknown` side of the lowest cell with the fewest
/// `Unknown` sides, `Line` first.
fn reference_search(state: &mut State, seen: &mut Seen) {
    seen.nodes += 1;
    let probing = seen.barren >= PATIENCE;
    seen.probed += u64::from(probing);
    if propagate(state, Rules::ALL).is_err() || (probing && reference_probe(state).is_err()) {
        seen.barren += 1;
        return;
    }
    if probing {
        // What the search branches on is a fixpoint again.
        assert_fixpoint(state);
    }
    let grid = state.grid();
    let cell = (0..grid.n_cells())
        .filter(|&cell| state.cell_unknown(cell) > 0)
        .min_by_key(|&cell| (state.cell_unknown(cell), cell));
    let Some(cell) = cell else {
        match state.to_solution() {
            Some(lp) => {
                seen.solutions.push(lp);
                seen.found_at.push((seen.nodes, probing));
                seen.barren = 0;
            }
            None => seen.barren += 1,
        }
        return;
    };
    let side = grid
        .cell_sides(cell)
        .into_iter()
        .flatten()
        .filter(|&side| state.mark(side) == Mark::Unknown)
        .min()
        .expect("the cell has an Unknown side");
    for mark in [Mark::Line, Mark::Cross] {
        let checkpoint = state.checkpoint();
        state.set(side, mark);
        reference_search(state, seen);
        state.rollback(checkpoint);
    }
}

/// A 12x12 puzzle with one solution on which the search runs out of patience
/// before the solution and again after it. It takes 1087 nodes; without
/// probing it would take 366 819.
fn a_board_that_needs_probing() -> Puzzle {
    let compact = "z1.12.AAAAAgAAAAACAAAAAAAAAAAA.\
        AAAAgAAAAYAQQYEAAAAEEAAEIAhAAACAAAAAIIAEEQAA.AAABjAAxAAAAACgAAYA";
    Puzzle::from_compact(compact).unwrap()
}

/// Two puzzles with several solutions between which the search runs out of
/// patience, and per solution whether the search was probing when it found it.
/// On the 10x10 board that happens before the first solution and before the
/// seventh, on the 12x12 board before every one but the third.
fn boards_that_probe_between_solutions() -> [(Puzzle, Vec<bool>); 2] {
    [
        (
            "z1.10.AAAAAAAAAAAAAAAAAA.\
             UAAAAAAgAAAAgIAAAAAAAAAAAAAIACA.IQQxkIMBQAKIxCEA",
            "P.....P..",
        ),
        (
            "z1.12.AEAAAAAAAAAAgAAAAkAAAAAA.\
             AAAAAIAAAgABAAEgAgQIgAAQIAAUAAAQEAIEEAAAEIAA.AUgBkKUhAAGQxBgGAZg",
            "PP.P",
        ),
    ]
    .map(|(compact, probed)| {
        let puzzle = Puzzle::from_compact(compact).unwrap();
        (puzzle, probed.chars().map(|c| c == 'P').collect())
    })
}

#[test]
fn the_search_visits_nodes_in_the_documented_order() {
    let mut rng = Rng64::new(17);
    let mut puzzles = vec![board(4, &[]), board(6, &[]), board(5, &[(0, 2)])];
    let base = board(6, &[]);
    let all = brute_force_loops(&base);
    for round in 0..60 {
        let first = &all[rng.index(all.len())];
        let count = rng.index(16);
        let mut clues = random_clues(first, &mut rng, count);
        if round % 4 == 3 {
            let second = &all[rng.index(all.len())];
            clues.extend(random_clues(second, &mut rng, 2));
        }
        puzzles.push(with_clues(&base, &clues));
    }
    puzzles.push(a_board_that_needs_probing());
    let (mut branching, mut probing) = (0, 0);
    for puzzle in &puzzles {
        let mut seen = Seen::default();
        reference_search(&mut State::new(puzzle), &mut seen);
        let found = solve(puzzle, usize::MAX);
        assert_eq!(found.solutions, seen.solutions, "\n{puzzle}");
        assert_eq!(found.nodes, seen.nodes, "\n{puzzle}");
        branching += usize::from(seen.nodes > 1);
        probing += usize::from(seen.probed > 0);
    }
    assert!(branching > 20, "only {branching} puzzles needed a search");
    assert!(probing > 0, "no puzzle was probed");
    // The node counts of the open boards are pinned: a change means that the
    // preset rules no longer derive what they did.
    assert_eq!(solve(&puzzles[0], usize::MAX).nodes, 11);
    assert_eq!(solve(&puzzles[1], usize::MAX).nodes, 2143);
}

#[test]
fn a_smaller_limit_returns_the_first_solutions_of_a_probing_search() {
    for (puzzle, expected) in boards_that_probe_between_solutions() {
        let mut seen = Seen::default();
        reference_search(&mut State::new(&puzzle), &mut seen);
        let probed: Vec<bool> = seen.found_at.iter().map(|&(_, probing)| probing).collect();
        assert_eq!(probed, expected);
        let all = solve(&puzzle, usize::MAX);
        assert_eq!(all.solutions, seen.solutions);
        assert_eq!(all.nodes, seen.nodes);
        assert_eq!(solve(&puzzle, usize::MAX), all);
        let mut distinct = line_sets(&all.solutions);
        distinct.dedup();
        assert_eq!(distinct.len(), all.solutions.len());
        assert!(all.solutions.iter().all(|lp| lp.satisfies(&puzzle)));
        assert!(!is_unique(&puzzle));
        for limit in 1..=all.solutions.len() + 1 {
            let found = solve(&puzzle, limit);
            let count = limit.min(all.solutions.len());
            assert_eq!(found.solutions, all.solutions[..count], "limit {limit}");
            // The search stops at the leaf of its last solution.
            let nodes = seen
                .found_at
                .get(limit - 1)
                .map_or(seen.nodes, |find| find.0);
            assert_eq!(found.nodes, nodes, "limit {limit}");
            assert_node_limits(&puzzle, limit, &found, &format!("limit {limit}"));
        }
        // A search that is given up has the solutions up to its last node.
        for &(nodes, _) in &seen.found_at {
            for max_nodes in [nodes - 1, nodes, nodes + 1] {
                let count = seen.found_at.iter().filter(|f| f.0 <= max_nodes).count();
                let found = match solve_within(&puzzle, usize::MAX, max_nodes) {
                    Ok(found) | Err(OutOfNodes(found)) => found,
                };
                assert_eq!(found.solutions, all.solutions[..count], "{max_nodes} nodes");
            }
        }
    }
}

/// Two boards on which the search finds nothing for a very long time, though they
/// have billions of solutions: the open 10x10 board whose middle line is crossed
/// twice, and a 12x12 board with eight black cells.
fn boards_that_take_too_long() -> [Puzzle; 2] {
    let counted = with_clues(&board(10, &[]), &[Clue::Count(vertical(5), 2)]);
    let none = [None; 11];
    let black = [13, 18, 40, 41, 54, 79, 116, 137];
    let misleading = Puzzle::from_ids(12, &black, &[], &none, &none).unwrap();
    [counted, misleading]
}

#[test]
fn a_limit_ends_the_searches_that_take_too_long() {
    for puzzle in boards_that_take_too_long() {
        // Before and after the search begins to probe.
        for max_nodes in [0, 1, 100, 1000] {
            let nothing = OutOfNodes(Solutions {
                solutions: Vec::new(),
                nodes: max_nodes,
            });
            let unique = unique_solution_within(&puzzle, max_nodes);
            assert_eq!(unique, Err(nothing), "\n{puzzle}");
        }
    }
}

#[test]
fn a_search_that_is_given_up_says_what_it_found() {
    // The open 4x4 board has six solutions.
    let puzzle = board(4, &[]);
    let first = solve(&puzzle, 1);
    let error = |max_nodes| unique_solution_within(&puzzle, max_nodes).unwrap_err();
    assert_eq!(error(first.nodes), OutOfNodes(first.clone()));
    assert_eq!(
        error(first.nodes).to_string(),
        format!(
            "the search was given up after {} nodes, with one solution found",
            first.nodes
        )
    );
    assert_eq!(
        error(1).to_string(),
        "the search was given up after 1 node, with no solution found"
    );
    let all = solve(&puzzle, usize::MAX);
    let Err(part) = solve_within(&puzzle, usize::MAX, all.nodes - 1) else {
        panic!("one node is missing");
    };
    assert_eq!(
        part.to_string(),
        "the search was given up after 10 nodes, with 5 solutions found"
    );
}

#[test]
fn puzzles_that_are_settled_before_the_search_need_no_node() {
    // One black cell too many of a colour, and a board cut in two.
    let halves = with_clues(&board(8, &[]), &[Clue::Count(vertical(4), 0)]);
    for puzzle in [board(4, &[(0, 0)]), halves] {
        let unique = unique_solution_within(&puzzle, 0);
        assert_eq!(unique, Ok(Err(NotUnique::NoSolution)), "\n{puzzle}");
    }
    // Nor does a search for no solution.
    assert!(solve_within(&board(4, &[]), 0, 0).is_ok());
}

#[test]
fn a_search_that_gets_nowhere_starts_to_probe() {
    let puzzle = a_board_that_needs_probing();
    let found = solve(&puzzle, 2);
    assert_eq!(found.solutions.len(), 1);
    assert!(found.solutions[0].satisfies(&puzzle));
    assert!(is_unique(&puzzle));
    // More dead ends than the search has patience for, twice, and then not many
    // more nodes.
    assert_eq!(found.nodes, 1087);
    assert!(found.nodes > 2 * u64::from(PATIENCE));
}

#[test]
fn the_largest_board() {
    // Every id table of the engine has to hold a 16x16 board. Brute force is
    // out of reach here, so the test works from one known loop.
    let open = board(MAX_N, &[]);
    let lp: Solution = include_str!("data/loop16.txt").parse().unwrap();
    assert!(lp.satisfies(&open));

    // Walls on every side that is not crossed leave that loop and nothing to
    // search for.
    let mut walls = wall_clues(&lp);
    let found = solve(&with_clues(&open, &walls), usize::MAX);
    assert_eq!(found.solutions, std::slice::from_ref(&lp));
    assert_eq!(found.nodes, 1);

    // Walls are taken away, ten at a time, until the board has more than a
    // hundred loops. The known loop has to be among the finds of that search,
    // each of which solves the puzzle and turns up once.
    let mut rng = Rng64::new(16);
    rng.shuffle(&mut walls);
    let (puzzle, found) = loop {
        walls.truncate(walls.len() - 10);
        let puzzle = with_clues(&open, &walls);
        let found = solve(&puzzle, 100_000);
        if found.solutions.len() > 100 {
            break (puzzle, found);
        }
        assert!(found.solutions.contains(&lp));
    };
    assert!(
        found.solutions.len() < 100_000,
        "the limit cut the search short"
    );
    assert!(found.nodes > found.solutions.len() as u64);
    assert!(found.solutions.contains(&lp));
    assert!(found.solutions.iter().all(|other| other.satisfies(&puzzle)));
    assert!(line_sets(&found.solutions).windows(2).all(|w| w[0] != w[1]));

    // With every count and those walls: whatever a rule set derives from them
    // holds in the loop they were read from.
    walls.extend(count_clues(&lp));
    let puzzle = with_clues(&open, &walls);
    for rules in rule_sets() {
        let mut state = State::new(&puzzle);
        assert_eq!(propagate(&mut state, rules), Ok(true), "{rules}");
        assert_agrees(&state, std::slice::from_ref(&lp), &rules.to_string());
    }
    assert!(solve(&puzzle, 2).solutions.contains(&lp));
}
