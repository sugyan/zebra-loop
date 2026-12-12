//! The solver against brute force: it returns exactly the loops that satisfy
//! every clue, for every mix of clue kinds.

mod common;

use common::*;
use lab_core::{Clue, Dir, Loop, MAX_N, Puzzle, Rng64};
use lab_engine::{
    Contradiction, Mark, PATIENCE, Rules, State, is_unique, propagate, propagate_rounds, solve,
    solve_random,
};

/// Asserts that the solver finds exactly the loops of `all` that satisfy the
/// puzzle, each once, and returns how many there are.
fn assert_exact(puzzle: &Puzzle, all: &[Loop], context: &str) -> usize {
    let expected: Vec<Loop> = all
        .iter()
        .filter(|lp| lp.satisfies_all(puzzle))
        .cloned()
        .collect();
    let nodes = assert_finds(puzzle, &expected, context);
    assert!(nodes >= 1);
    expected.len()
}

/// Asserts that the solver finds exactly the loops of `expected`, each once,
/// and returns the number of nodes it took.
fn assert_finds(puzzle: &Puzzle, expected: &[Loop], context: &str) -> u64 {
    let found = solve(puzzle, usize::MAX);
    assert_eq!(
        line_sets(&found.loops),
        line_sets(expected),
        "{context}: {puzzle:?}"
    );
    assert_eq!(is_unique(puzzle), expected.len() == 1, "{context}");
    // A limit returns a prefix of the full answer.
    for limit in [1, 2, 3] {
        let some = solve(puzzle, limit);
        let len = limit.min(expected.len());
        assert_eq!(some.loops, found.loops[..len], "{context}: limit {limit}");
        assert!(some.nodes <= found.nodes);
    }
    found.nodes
}

#[test]
fn open_boards_have_the_known_numbers_of_loops() {
    for (n, count) in [(2, 1), (3, 0), (4, 6), (5, 0), (6, 1072)] {
        let puzzle = board(n, &[]);
        let found = solve(&puzzle, usize::MAX);
        assert_eq!(found.loops.len(), count, "{n}x{n}");
        for lp in &found.loops {
            assert!(lp.validate().is_ok() && lp.satisfies_all(&puzzle));
        }
        assert_eq!(
            line_sets(&found.loops),
            line_sets(&brute_force_loops(&puzzle)),
            "{n}x{n}"
        );
    }
}

#[test]
fn boards_with_blocked_cells_match_brute_force() {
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
    for (n, blocked, count) in boards {
        let puzzle = board(n, blocked);
        let brute = brute_force_loops(&puzzle);
        let found = solve(&puzzle, usize::MAX);
        assert_eq!(
            line_sets(&found.loops),
            line_sets(&brute),
            "{n}x{n} {blocked:?}"
        );
        assert_eq!(found.loops.len(), count, "{n}x{n} {blocked:?}");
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
        let mut puzzle = Puzzle::new(2, vec![true; 4]);
        for &(r, c) in open {
            puzzle.blocked[r * 2 + c] = false;
        }
        assert!(solve(&puzzle, usize::MAX).loops.is_empty(), "{open:?}");
        assert!(brute_force_loops(&puzzle).is_empty());
    }
}

/// Random clue subsets from one loop, and mixes from two loops.
fn random_puzzles(base: &Puzzle, all: &[Loop], seed: u64, rounds: usize, max_clues: usize) {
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
        let puzzle = with_clues(base, clues);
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
fn random_puzzles_on_blocked_boards() {
    let boards: [(u64, usize, &Cells, usize, usize); 4] = [
        (71, 6, &[(2, 2), (2, 3)], 150, 14),
        (72, 6, &[(0, 0), (0, 1)], 150, 20),
        (73, 5, &[(0, 0)], 150, 8),
        // A hole in the middle: its corners can be inside the loop.
        (74, 7, &[(3, 3)], 40, 40),
    ];
    for (seed, n, blocked, rounds, max_clues) in boards {
        let base = board(n, blocked);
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
        match solve_random(puzzle, &mut rng) {
            Some(lp) => assert!(solutions.contains(&lp), "{context}: {puzzle:?}"),
            None => assert!(solutions.is_empty(), "{context}: {puzzle:?}"),
        }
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
    for round in 0..40 {
        let lp = &all[rng.index(all.len())];
        let one_ways = open_sides(lp)
            .into_iter()
            .map(|side| one_way_clue(lp, side, &mut rng))
            .collect();
        let lakes = (0..12).map(|_| stretch_lake(lp, &mut rng, 9)).collect();
        let groups = (0..40)
            .filter_map(|_| group_lake(lp, &mut rng, 6))
            .collect();
        let counts = (0..12).map(|_| count_clue(lp, &mut rng, 10)).collect();
        let kinds: [(&str, Vec<Clue>); 8] = [
            ("walls", wall_clues(lp)),
            ("posts", post_clues(lp)),
            ("one-ways", one_ways),
            ("arrows", arrow_clues(lp)),
            ("line counts", line_count_clues(lp)),
            ("counts", counts),
            ("stretch lakes", lakes),
            ("group lakes", groups),
        ];
        for (kind, clues) in kinds {
            let full = with_clues(&base, clues.clone());
            assert!(lp.satisfies_all(&full), "{kind}");
            let count = assert_exact(&full, &all, &format!("{kind}, round {round}"));
            assert!(count >= 1);
            if matches!(kind, "walls" | "arrows") {
                assert_eq!(count, 1, "the full set of {kind} fixes the loop");
            }
            let half = clues.into_iter().filter(|_| rng.chance(1, 2)).collect();
            assert_exact(&with_clues(&base, half), &all, &format!("half the {kind}"));
        }
    }
}

/// Counts take their side lists literally: a side listed twice counts twice.
#[test]
fn counts_with_repeated_sides() {
    let base = board(4, &[]);
    let all = brute_force_loops(&base);
    let mut rng = Rng64::new(9);
    for round in 0..200 {
        let len = 1 + rng.index(6);
        let sides: Vec<usize> = (0..len).map(|_| rng.index(6)).collect();
        let n = rng.below(5) as u8;
        let puzzle = with_clues(&base, vec![Clue::Count { sides, n }]);
        assert_exact(&puzzle, &all, &format!("round {round}"));
    }
}

/// Clues that contradict each other or the board.
#[test]
fn unsatisfiable_clues() {
    let base = board(4, &[(1, 1), (1, 2)]);
    let all = brute_force_loops(&base);
    let g = base.grid();
    let cases: Vec<Vec<Clue>> = vec![
        // An arrow off the board, into a blocked cell, and across a wall.
        vec![Clue::Arrow {
            cell: 0,
            dir: Dir::N,
        }],
        vec![Clue::Arrow {
            cell: g.cell(0, 1),
            dir: Dir::S,
        }],
        vec![
            Clue::Wall {
                side: g.v_side(3, 0),
            },
            Clue::Arrow {
                cell: g.cell(3, 0),
                dir: Dir::E,
            },
        ],
        // Against the clockwise flow along the top edge.
        vec![Clue::Arrow {
            cell: g.cell(0, 2),
            dir: Dir::W,
        }],
        // Both directions forbidden on a side every loop has to use.
        vec![
            Clue::OneWay {
                side: g.v_side(0, 0),
                forward: true,
            },
            Clue::OneWay {
                side: g.v_side(0, 0),
                forward: false,
            },
        ],
        // A count nobody can meet, and a lake that is not one stretch.
        vec![Clue::Count {
            sides: vec![0, 1],
            n: 3,
        }],
        vec![Clue::Lake {
            cells: vec![g.cell(0, 0), g.cell(3, 3)],
        }],
        vec![Clue::Post {
            point: g.point(1, 1),
            n: 4,
        }],
    ];
    for clues in cases {
        let puzzle = with_clues(&base, clues);
        assert_eq!(
            assert_exact(&puzzle, &all, "unsatisfiable"),
            0,
            "{puzzle:?}"
        );
    }
    // The same clues in a satisfiable direction, as a control.
    let puzzle = with_clues(
        &base,
        vec![
            Clue::Arrow {
                cell: g.cell(0, 1),
                dir: Dir::E,
            },
            Clue::OneWay {
                side: g.v_side(0, 0),
                forward: true,
            },
        ],
    );
    assert_eq!(assert_exact(&puzzle, &all, "control"), 1);
}

/// With every rule switched on, a fully decided state passes propagation
/// exactly when it is a solution. (The solver checks its leaves through
/// `Loop::satisfies_all` regardless.)
#[test]
fn decided_states_pass_all_rules_exactly_when_they_solve() {
    let base = board(4, &[]);
    let all = brute_force_loops(&base);
    let mut rng = Rng64::new(13);
    let mut accepted = 0;
    for _ in 0..300 {
        let source = &all[rng.index(all.len())];
        let count = 1 + rng.index(4);
        let puzzle = with_clues(&base, random_clues(source, &mut rng, count));
        for candidate in &all {
            let mut state = State::new(&puzzle);
            let mut given_clash = false;
            for (side, &line) in candidate.lines.iter().enumerate() {
                let mark = if line { Mark::Line } else { Mark::Cross };
                match state.mark(side) {
                    Mark::Unknown => state.set(side, mark),
                    given => given_clash |= given != mark,
                }
            }
            let passes = !given_clash && propagate(&mut state, Rules::ALL).is_ok();
            assert_eq!(passes, candidate.satisfies_all(&puzzle), "{puzzle:?}");
            assert_eq!(passes, state.to_loop().is_some() && !given_clash);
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
            for mark in [Mark::Line, Mark::Cross] {
                if state.mark(side) != Mark::Unknown {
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
    loops: Vec<Loop>,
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
        match state.to_loop() {
            Some(lp) => {
                seen.loops.push(lp);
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

/// A 12x12 puzzle of walls and one-way sides with one solution, which single
/// what-ifs find at once and on which a search without probing does not come
/// to an end: it was still running after two minutes.
fn a_board_that_needs_probing() -> Puzzle {
    let walls = [85, 104, 156, 220];
    let forward = [
        15, 18, 37, 51, 59, 64, 81, 100, 105, 106, 147, 176, 190, 195, 199, 226, 232, 241, 243,
        246, 256, 259,
    ];
    let backward = [
        12, 20, 29, 31, 56, 67, 95, 111, 140, 152, 171, 174, 193, 194, 198, 202, 206, 219, 250, 257,
    ];
    walls_and_one_ways(12, &walls, &forward, &backward)
}

/// A 10x10 puzzle of walls and one-way sides with 7 solutions. The search
/// runs out of patience three times: before the first solution, before the
/// second and before the fourth.
fn a_board_that_probes_between_solutions() -> Puzzle {
    let walls = [4, 43, 50, 64, 87, 97, 110, 116, 136, 173];
    let forward = [145, 168];
    let backward = [1, 23, 24, 25, 69, 124, 128, 147, 154, 166];
    walls_and_one_ways(10, &walls, &forward, &backward)
}

/// The open board of size `n` with walls and one-way marks on these sides.
fn walls_and_one_ways(n: usize, walls: &[usize], forward: &[usize], backward: &[usize]) -> Puzzle {
    let mut clues: Vec<Clue> = walls.iter().map(|&side| Clue::Wall { side }).collect();
    for (sides, forward) in [(forward, true), (backward, false)] {
        clues.extend(sides.iter().map(|&side| Clue::OneWay { side, forward }));
    }
    with_clues(&board(n, &[]), clues)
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
        puzzles.push(with_clues(&base, clues));
    }
    puzzles.push(a_board_that_needs_probing());
    let (mut branching, mut probing) = (0, 0);
    for puzzle in &puzzles {
        let mut seen = Seen::default();
        reference_search(&mut State::new(puzzle), &mut seen);
        let found = solve(puzzle, usize::MAX);
        assert_eq!(found.loops, seen.loops, "{puzzle:?}");
        assert_eq!(found.nodes, seen.nodes, "{puzzle:?}");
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
    let puzzle = a_board_that_probes_between_solutions();
    let mut seen = Seen::default();
    reference_search(&mut State::new(&puzzle), &mut seen);
    // The leaves of three solutions were probed, and four came after the
    // search had found its feet again.
    let probed: Vec<bool> = seen.found_at.iter().map(|&(_, probing)| probing).collect();
    assert_eq!(probed, [true, true, false, true, false, false, false]);
    let all = solve(&puzzle, usize::MAX);
    assert_eq!(all.loops, seen.loops);
    assert_eq!(all.nodes, seen.nodes);
    assert_eq!(solve(&puzzle, usize::MAX), all);
    let mut distinct = line_sets(&all.loops);
    distinct.dedup();
    assert_eq!(distinct.len(), all.loops.len());
    assert!(all.loops.iter().all(|lp| lp.satisfies_all(&puzzle)));
    assert!(!is_unique(&puzzle));
    for limit in 1..=all.loops.len() + 1 {
        let found = solve(&puzzle, limit);
        let count = limit.min(all.loops.len());
        assert_eq!(found.loops, all.loops[..count], "limit {limit}");
        // The search stops at the leaf of its last solution.
        let nodes = seen
            .found_at
            .get(limit - 1)
            .map_or(seen.nodes, |find| find.0);
        assert_eq!(found.nodes, nodes, "limit {limit}");
    }
}

#[test]
fn a_search_that_gets_nowhere_starts_to_probe() {
    let puzzle = a_board_that_needs_probing();
    let found = solve(&puzzle, 2);
    assert_eq!(found.loops.len(), 1);
    assert!(found.loops[0].satisfies_all(&puzzle));
    assert!(is_unique(&puzzle));
    // More dead ends than the search has patience for, twice (before the
    // solution and after it), and then not many more nodes: the plain search
    // was given up after millions of them.
    assert!(
        found.nodes > 2 * u64::from(PATIENCE),
        "{} nodes",
        found.nodes
    );
    assert!(found.nodes < 10_000, "{} nodes", found.nodes);
}

#[test]
fn the_largest_board() {
    // Every id table of the engine has to hold a 16x16 board. Brute force is
    // out of reach here, so the test works from one known loop.
    let open = board(MAX_N, &[]);
    let mut rng = Rng64::new(16);
    let lp = solve_random(&open, &mut rng).expect("an even board has a loop");
    assert!(lp.validate().is_ok() && lp.satisfies_all(&open));

    // Walls on every unused side, or an arrow on every used one, leave that
    // loop and nothing to search for.
    for clues in [wall_clues(&lp), arrow_clues(&lp)] {
        let found = solve(&with_clues(&open, clues), usize::MAX);
        assert_eq!(found.loops, std::slice::from_ref(&lp));
        assert_eq!(found.nodes, 1);
    }

    // Walls are taken away, ten at a time, until the board has more than a
    // hundred loops. The known loop has to be among the finds of that search,
    // each of which solves the puzzle and turns up once.
    let mut walls = wall_clues(&lp);
    rng.shuffle(&mut walls);
    let (puzzle, found) = loop {
        walls.truncate(walls.len() - 10);
        let puzzle = with_clues(&open, walls.clone());
        let found = solve(&puzzle, 100_000);
        if found.loops.len() > 100 {
            break (puzzle, found);
        }
        assert!(found.loops.contains(&lp));
    };
    assert!(
        found.loops.len() < 100_000,
        "the limit cut the search short"
    );
    assert!(found.nodes > found.loops.len() as u64);
    assert!(found.loops.contains(&lp));
    assert!(found.loops.iter().all(|other| other.satisfies_all(&puzzle)));
    assert!(line_sets(&found.loops).windows(2).all(|w| w[0] != w[1]));

    // Clues of every kind at once: whatever a rule set derives from them
    // holds in the loop they were read from.
    let mut clues = random_clues(&lp, &mut rng, 300);
    clues.extend(post_clues(&lp));
    clues.extend(line_count_clues(&lp));
    let puzzle = with_clues(&open, clues);
    for rules in rule_sets() {
        let mut state = State::new(&puzzle);
        assert_eq!(propagate(&mut state, rules), Ok(true), "{rules}");
        assert_agrees(&state, std::slice::from_ref(&lp), &rules.to_string());
    }
    assert!(solve(&puzzle, 2).loops.contains(&lp));
}
