//! The technique-agnostic tiers: traces follow their definition step by step,
//! and `solvable_within` agrees with them at every bound.

mod common;

use common::*;
use lab_core::{Clue, Dir, Loop, MAX_N, Puzzle, Rng64, SideId};
use lab_engine::agnostic::{Step, Tier, Trace, UNBOUNDED, solvable_within, trace};
use lab_engine::{Mark, Outcome, Rules, State, propagate, propagate_rounds, solve_random};

/// The bases the tiers are checked on: the presets, the preset rules plus the
/// extra ones, and a base in between.
const BASES: [Rules; 5] = [
    Rules::BASIC,
    Rules::FLOW,
    Rules::ALL,
    Rules::ALL.union(Rules::EXTRA),
    Rules::BASIC
        .union(Rules::LABEL_LINE)
        .union(Rules::LABEL_DIAG)
        .union(Rules::BANK),
];

/// The bounds every puzzle is tried with, in increasing order.
const BOUNDS: [Option<u8>; 9] = [
    None,
    Some(0),
    Some(1),
    Some(2),
    Some(3),
    Some(4),
    Some(6),
    Some(40),
    Some(UNBOUNDED),
];

/// The number of rounds a bound allows; `None` when it allows no what-if.
fn rounds_of(bound: Option<u8>) -> Option<u32> {
    bound.map(|d| {
        if d == UNBOUNDED {
            u32::MAX
        } else {
            u32::from(d)
        }
    })
}

/// Whether a side is decided by the board itself.
fn givens(puzzle: &Puzzle) -> Vec<bool> {
    let grid = puzzle.grid();
    let mut given: Vec<bool> = (0..grid.n_sides())
        .map(|side| {
            let (a, b) = grid.side_cells(side);
            puzzle.blocked[a] || puzzle.blocked[b]
        })
        .collect();
    for clue in &puzzle.clues {
        match *clue {
            Clue::Wall { side } => given[side] = true,
            Clue::Arrow { cell, dir } => {
                if let Some(side) = grid.cell_side(cell, dir) {
                    given[side] = true;
                }
            }
            _ => {}
        }
    }
    given
}

/// The step the definition asks for in `state`, found the slow way: every
/// what-if is run to its end, and the shallowest contradiction wins; ties go
/// to the lowest side, then to the `Line` assumption.
fn shallowest(state: &mut State, base: Rules) -> Option<Step> {
    let mut best: Option<Step> = None;
    for side in state.unknown_sides().collect::<Vec<SideId>>() {
        for assumed in [Mark::Line, Mark::Cross] {
            let checkpoint = state.checkpoint();
            state.set(side, assumed);
            let sweep = propagate_rounds(state, base, u32::MAX);
            state.rollback(checkpoint);
            let better = best.is_none_or(|step| sweep.rounds < step.depth);
            if sweep.outcome == Outcome::Contradiction && better {
                best = Some(Step {
                    side,
                    mark: assumed.opposite(),
                    depth: sweep.rounds,
                });
            }
        }
    }
    best
}

/// Replays a trace against the definition and against the solutions of the
/// puzzle.
fn check_trace(
    puzzle: &Puzzle,
    base: Rules,
    bound: Option<u8>,
    found: &Trace,
    solutions: &[Loop],
    context: &str,
) {
    let undecided = givens(puzzle).iter().filter(|&&given| !given).count();
    assert_eq!(found.undecided_before, undecided, "{context}");
    let mut state = State::new(puzzle);
    assert_eq!(state.n_unknown(), undecided, "{context}");
    if propagate(&mut state, base).is_err() {
        assert!(solutions.is_empty(), "{context}");
        assert!(found.contradiction && found.tier == Tier::XX, "{context}");
        assert!(found.steps.is_empty() && found.first_pass == 0, "{context}");
        return;
    }
    assert_eq!(found.first_pass, undecided - state.n_unknown(), "{context}");
    let rounds = rounds_of(bound);
    for (index, step) in found.steps.iter().enumerate() {
        assert!(
            rounds.is_some_and(|rounds| step.depth <= rounds),
            "{context}"
        );
        assert_eq!(
            shallowest(&mut state, base),
            Some(*step),
            "{context}: step {index}"
        );
        for lp in solutions {
            assert_eq!(lp.lines[step.side], step.mark == Mark::Line, "{context}");
        }
        state.set(step.side, step.mark);
        if propagate(&mut state, base).is_err() {
            assert!(solutions.is_empty(), "{context}");
            assert!(found.contradiction && found.tier == Tier::XX, "{context}");
            assert_eq!(index + 1, found.steps.len(), "{context}");
            return;
        }
    }
    if state.is_decided() {
        match state.to_loop() {
            Some(lp) => {
                assert_eq!(solutions, [lp], "{context}");
                let deepest = found.steps.iter().map(|step| step.depth).max();
                assert_eq!(
                    found.tier,
                    deepest.map_or(Tier::P, Tier::of_depth),
                    "{context}"
                );
                assert!(!found.contradiction, "{context}");
            }
            None => {
                assert!(solutions.is_empty(), "{context}");
                assert!(found.contradiction && found.tier == Tier::XX, "{context}");
            }
        }
    } else {
        // Stuck: no what-if within the bound is left.
        assert!(found.tier == Tier::XX && !found.contradiction, "{context}");
        if let Some(rounds) = rounds {
            let next = shallowest(&mut state, base);
            assert!(next.is_none_or(|step| step.depth > rounds), "{context}");
        }
    }
}

/// Checks one puzzle at every bound; returns its tier without a bound.
fn check_puzzle(puzzle: &Puzzle, base: Rules, solutions: &[Loop], context: &str) -> Tier {
    let full = trace(puzzle, base, Some(UNBOUNDED));
    check_trace(puzzle, base, Some(UNBOUNDED), &full, solutions, context);
    if solutions.len() != 1 {
        assert_eq!(full.tier, Tier::XX, "{context}");
    }
    if full.tier == Tier::P {
        assert!(full.steps.is_empty(), "{context}");
        assert_eq!(full.first_pass, full.undecided_before, "{context}");
    }
    let solved = full.tier != Tier::XX;
    let deepest = full.steps.iter().map(|step| step.depth).max();
    for bound in BOUNDS {
        let context = format!("{context}, bound {bound:?}");
        let bounded = trace(puzzle, base, bound);
        // Enough rounds for the deepest step: the bound makes no difference.
        // Too few: the trace stops in front of the first step that is too deep.
        let rounds = rounds_of(bound);
        let fits = |depth: u32| rounds.is_some_and(|rounds| depth <= rounds);
        let kept = full
            .steps
            .iter()
            .take_while(|step| fits(step.depth))
            .count();
        if kept == full.steps.len() {
            assert_eq!(bounded, full, "{context}");
        } else {
            assert_eq!(bounded.steps, full.steps[..kept], "{context}");
            assert_eq!(bounded.tier, Tier::XX, "{context}");
            check_trace(puzzle, base, bound, &bounded, solutions, &context);
        }
        let expected = solved && deepest.is_none_or(fits);
        assert_eq!(bounded.tier != Tier::XX, expected, "{context}");
        assert_eq!(solvable_within(puzzle, base, bound), expected, "{context}");
    }
    // The bound that goes with the tier is the smallest of the standard ones.
    if solved {
        assert!(
            solvable_within(puzzle, base, full.tier.max_depth()),
            "{context}"
        );
        for easier in Tier::ALL.into_iter().filter(|&tier| tier < full.tier) {
            assert!(
                !solvable_within(puzzle, base, easier.max_depth()),
                "{context}"
            );
        }
    }
    full.tier
}

/// Random puzzles from the loops of a board: mostly with one solution, some
/// with several, a few without any. Half of the puzzles with one solution are
/// stripped of every clue they can spare, which makes them need deeper
/// what-ifs.
fn sample(base: &Puzzle, all: &[Loop], rng: &mut Rng64, count: usize) -> Vec<(Puzzle, Vec<Loop>)> {
    let solutions_of = |puzzle: &Puzzle| -> Vec<Loop> {
        all.iter()
            .filter(|lp| lp.satisfies_all(puzzle))
            .cloned()
            .collect()
    };
    let mut puzzles = Vec::new();
    while puzzles.len() < count {
        let source = &all[rng.index(all.len())];
        let clues = rng.index(4 * base.n + 1);
        let mut clues = random_clues(source, rng, clues);
        if puzzles.len() % 8 == 7 {
            let other = &all[rng.index(all.len())];
            clues.extend(random_clues(other, rng, 2));
        }
        let mut puzzle = with_clues(base, clues);
        let solutions = solutions_of(&puzzle);
        // Most random puzzles have many solutions; keep only some of those.
        if solutions.len() > 1 && !rng.chance(1, 6) {
            continue;
        }
        if solutions.len() == 1 && rng.chance(1, 2) {
            let mut index = 0;
            while index < puzzle.clues.len() {
                let clue = puzzle.clues.remove(index);
                if solutions_of(&puzzle).len() != 1 {
                    puzzle.clues.insert(index, clue);
                    index += 1;
                }
            }
        }
        puzzles.push((puzzle, solutions));
    }
    puzzles
}

#[test]
fn traces_follow_the_definition_and_solvable_within_agrees() {
    let mut rng = Rng64::new(501);
    let boards = [
        (board(4, &[]), 30),
        (board(6, &[]), 70),
        (board(6, &[(2, 2), (2, 3)]), 40),
        (board(5, &[(0, 0)]), 30),
    ];
    let mut seen = [0usize; 6];
    for (base, count) in boards {
        let all = brute_force_loops(&base);
        for (index, (puzzle, solutions)) in sample(&base, &all, &mut rng, count).iter().enumerate()
        {
            for base_rules in BASES {
                let context = format!("{0}x{0} puzzle {index} {base_rules}: {puzzle:?}", base.n);
                let tier = check_puzzle(puzzle, base_rules, solutions, &context);
                seen[Tier::ALL.iter().position(|&t| t == tier).unwrap()] += 1;
            }
        }
    }
    // The sample has to reach every tier.
    let [p, d1, d2, d4, dinf, xx] = seen;
    assert!(
        p > 100 && d1 > 50 && d2 > 10 && d4 > 4 && dinf > 0 && xx > 50,
        "tiers: {seen:?}"
    );
}

#[test]
fn arbitrary_clues_get_no_tier_they_do_not_deserve() {
    // Clues that hold in no loop and boards without loops: a tier other than
    // `XX` goes with exactly one solution, whatever the base and the bound.
    let mut rng = Rng64::new(27);
    let mut solved = 0;
    for (index, (puzzle, solutions)) in arbitrary_puzzles(&mut rng, 80, 8).iter().enumerate() {
        for base in BASES {
            let context = format!("puzzle {index} {base}: {puzzle:?}");
            let tier = check_puzzle(puzzle, base, solutions, &context);
            solved += usize::from(tier != Tier::XX);
        }
    }
    assert!(solved > 500, "only {solved} traces solved their puzzle");
}

#[test]
fn stronger_bases_never_need_deeper_what_ifs() {
    // The presets are nested, and so are the tiers they give.
    let mut rng = Rng64::new(502);
    let base = board(6, &[]);
    let all = brute_force_loops(&base);
    for (puzzle, solutions) in sample(&base, &all, &mut rng, 60) {
        let tiers = [
            Rules::BASIC,
            Rules::FLOW,
            Rules::ALL,
            Rules::ALL | Rules::EXTRA,
        ]
        .map(|rules| trace(&puzzle, rules, Some(UNBOUNDED)).tier);
        assert!(
            tiers.windows(2).all(|pair| pair[0] >= pair[1]),
            "{tiers:?}: {puzzle:?}"
        );
        if solutions.len() != 1 {
            assert_eq!(tiers, [Tier::XX; 4]);
        }
    }
}

#[test]
fn first_pass_does_not_count_the_givens() {
    // A 4x4 board with one row of two blocked cells, a wall and an arrow.
    let g = lab_core::Grid::new(4);
    let mut puzzle = board(4, &[(1, 1), (1, 2)]);
    puzzle.clues = vec![
        Clue::Wall {
            side: g.h_side(2, 0),
        },
        Clue::Arrow {
            cell: g.cell(0, 1),
            dir: Dir::E,
        },
        // A second arrow on the same side and a wall on a side of a blocked
        // cell add no given.
        Clue::Arrow {
            cell: g.cell(0, 1),
            dir: Dir::E,
        },
        Clue::Wall {
            side: g.v_side(1, 0),
        },
    ];
    // 24 sides; 7 touch a blocked cell, one is a wall, one carries the arrow.
    let state = State::new(&puzzle);
    assert_eq!(state.n_unknown(), 24 - 7 - 2);
    for base in BASES {
        let found = trace(&puzzle, base, None);
        assert_eq!(found.undecided_before, 15, "{base}");
        // The wall leaves the board without a loop.
        assert!(found.contradiction && found.tier == Tier::XX, "{base}");
    }
    // Without the wall the board has its one loop, and propagation finds it.
    puzzle.clues.remove(0);
    for base in BASES {
        let found = trace(&puzzle, base, None);
        assert_eq!((found.tier, found.steps.len()), (Tier::P, 0), "{base}");
        assert_eq!(
            (found.first_pass, found.undecided_before),
            (16, 16),
            "{base}"
        );
        assert!(solvable_within(&puzzle, base, None));
    }
}

#[test]
fn puzzles_without_a_unique_solution_are_never_solvable() {
    // Six loops, none that propagation can see, and none that it cannot see:
    // an odd number of cells is beyond what-ifs, so the 5x5 board is merely
    // stuck, while the 3x3 board is refuted outright.
    let (many, small, odd) = (board(4, &[]), board(3, &[]), board(5, &[]));
    for base in BASES {
        for bound in BOUNDS {
            for puzzle in [&many, &small, &odd] {
                assert!(!solvable_within(puzzle, base, bound), "{base} {bound:?}");
                assert_eq!(
                    trace(puzzle, base, bound).tier,
                    Tier::XX,
                    "{base} {bound:?}"
                );
            }
            assert!(!trace(&many, base, bound).contradiction, "{base} {bound:?}");
            assert!(trace(&small, base, bound).contradiction, "{base} {bound:?}");
            assert!(!trace(&odd, base, bound).contradiction, "{base} {bound:?}");
        }
    }
}

#[test]
fn a_decided_board_still_has_to_be_a_solution() {
    // Walls on every unused side leave one loop, and BASIC draws it without
    // looking at directions. A one-way mark against the direction of travel
    // therefore goes unnoticed until the finished loop is checked.
    let base = board(6, &[]);
    let all = brute_force_loops(&base);
    let mut rng = Rng64::new(503);
    for _ in 0..20 {
        let lp = &all[rng.index(all.len())];
        let used: Vec<SideId> = (0..lp.lines.len()).filter(|&side| lp.lines[side]).collect();
        let side = used[rng.index(used.len())];
        let forward = lp.forward()[side].expect("a used side has a direction");
        let mut puzzle = with_clues(&base, wall_clues(lp));
        puzzle.clues.push(Clue::OneWay { side, forward });
        assert!(solvable_within(&puzzle, Rules::BASIC, None));
        assert_eq!(trace(&puzzle, Rules::BASIC, None).tier, Tier::P);

        puzzle.clues.pop();
        puzzle.clues.push(Clue::OneWay {
            side,
            forward: !forward,
        });
        for bound in BOUNDS {
            assert!(!solvable_within(&puzzle, Rules::BASIC, bound), "{bound:?}");
            let found = trace(&puzzle, Rules::BASIC, bound);
            assert!(found.tier == Tier::XX && found.contradiction, "{bound:?}");
            assert_eq!(found.first_pass, found.undecided_before);
            // With ONEWAY in the base the contradiction shows in propagation.
            let found = trace(&puzzle, Rules::FLOW, bound);
            assert!(found.tier == Tier::XX && found.contradiction, "{bound:?}");
            assert!(!solvable_within(&puzzle, Rules::FLOW, bound), "{bound:?}");
        }
    }
}

#[test]
fn ties_go_to_the_lowest_side_and_to_the_line_assumption() {
    // Three counters that each want exactly one of two sides, over the three
    // pairs of three sides: no way out, but propagation alone does not see
    // it. Whatever is assumed about one of the sides, one round later the
    // counter of the other two is broken. Side 1 is the lowest side the
    // corners leave undecided, so the first step refutes "side 1 is Line".
    let g = lab_core::Grid::new(6);
    let sides = [1, g.v_side(3, 2), g.h_side(2, 4)];
    let pair = |a: usize, b: usize| Clue::Count {
        sides: vec![sides[a], sides[b]],
        n: 1,
    };
    let puzzle = with_clues(&board(6, &[]), vec![pair(1, 2), pair(0, 2), pair(0, 1)]);
    for base in BASES {
        let mut state = State::new(&puzzle);
        assert!(propagate(&mut state, base).is_ok(), "{base}");
        assert_eq!(state.unknown_sides().next(), Some(1), "{base}");
        for bound in [Some(1), Some(4), Some(UNBOUNDED)] {
            let found = trace(&puzzle, base, bound);
            let step = Step {
                side: 1,
                mark: Mark::Cross,
                depth: 1,
            };
            assert_eq!(found.steps, [step], "{base} {bound:?}");
            assert!(
                found.tier == Tier::XX && found.contradiction,
                "{base} {bound:?}"
            );
            assert!(!solvable_within(&puzzle, base, bound));
        }
        // No what-if, no discovery.
        let found = trace(&puzzle, base, None);
        assert!(found.steps.is_empty() && !found.contradiction, "{base}");
    }
}

#[test]
fn the_largest_board() {
    let open = board(MAX_N, &[]);
    let mut rng = Rng64::new(1616);
    let lp = solve_random(&open, &mut rng).expect("an even board has a loop");

    // Every wall in place: propagation draws the loop, one side per cell.
    let mut puzzle = with_clues(&open, wall_clues(&lp));
    for base in BASES {
        let found = trace(&puzzle, base, None);
        assert_eq!((found.tier, found.steps.len()), (Tier::P, 0), "{base}");
        let sides = MAX_N * MAX_N;
        assert_eq!((found.first_pass, found.undecided_before), (sides, sides));
    }

    // Every wall the puzzle can spare is taken away while what-ifs of depth 2
    // still do. The traces follow the definition here as well.
    rng.shuffle(&mut puzzle.clues);
    for _ in 0..puzzle.clues.len() {
        let wall = puzzle.clues.remove(0);
        if !solvable_within(&puzzle, Rules::ALL, Some(2)) {
            puzzle.clues.push(wall);
        }
    }
    let solutions = std::slice::from_ref(&lp);
    let tiers = BASES.map(|base| check_puzzle(&puzzle, base, solutions, &base.to_string()));
    let [basic, flow, all, all_extra, _] = tiers;
    assert!(all > Tier::P && all <= Tier::D2, "{tiers:?}");
    assert!(
        basic >= flow && flow >= all && all >= all_extra,
        "{tiers:?}"
    );
}
