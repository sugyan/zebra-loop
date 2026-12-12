//! Soundness of every rule set against brute force, the equivalence of
//! incremental and from-scratch propagation, and exactness of rollback and
//! of reset.

mod common;

use common::*;
use lab_core::{Loop, Puzzle, Rng64, SideId};
use lab_engine::{Mark, Outcome, Rules, State, propagate, propagate_rounds};

/// The boards the random puzzles are drawn on, each with all its loops.
fn boards() -> Vec<(Puzzle, Vec<Loop>)> {
    [
        board(4, &[]),
        board(6, &[]),
        board(5, &[(0, 0)]),
        board(6, &[(2, 2), (2, 3)]),
    ]
    .into_iter()
    .map(|base| {
        let all = brute_force_loops(&base);
        assert!(all.len() >= 6);
        (base, all)
    })
    .collect()
}

fn solutions_of(puzzle: &Puzzle, all: &[Loop]) -> Vec<Loop> {
    all.iter()
        .filter(|lp| lp.satisfies_all(puzzle))
        .cloned()
        .collect()
}

/// A random puzzle with at least one solution, and all its solutions.
fn satisfiable(
    base: &Puzzle,
    all: &[Loop],
    rng: &mut Rng64,
    max_clues: usize,
) -> (Puzzle, Vec<Loop>) {
    let source = &all[rng.index(all.len())];
    let count = rng.index(max_clues + 1);
    let puzzle = with_clues(base, random_clues(source, rng, count));
    let solutions = solutions_of(&puzzle, all);
    assert!(!solutions.is_empty());
    (puzzle, solutions)
}

/// A random puzzle with clues from two loops, and all its solutions (often none).
fn mixed(base: &Puzzle, all: &[Loop], rng: &mut Rng64, max_clues: usize) -> (Puzzle, Vec<Loop>) {
    let first = &all[rng.index(all.len())];
    let second = &all[rng.index(all.len())];
    let count = rng.index(max_clues + 1);
    let mut clues = random_clues(first, rng, count);
    let count = 1 + rng.index(4);
    clues.extend(random_clues(second, rng, count));
    rng.shuffle(&mut clues);
    let puzzle = with_clues(base, clues);
    let solutions = solutions_of(&puzzle, all);
    (puzzle, solutions)
}

fn random_unknown(state: &State, rng: &mut Rng64) -> SideId {
    let unknown: Vec<SideId> = state.unknown_sides().collect();
    unknown[rng.index(unknown.len())]
}

fn random_mark(rng: &mut Rng64) -> Mark {
    if rng.chance(1, 2) {
        Mark::Line
    } else {
        Mark::Cross
    }
}

/// The presets, `BASIC` plus each single further rule, a few mixed sets, and
/// some random subsets of all ten rules.
fn rule_sets_and_random(rng: &mut Rng64, random: usize) -> Vec<Rules> {
    let mut sets = rule_sets();
    sets.extend((0..random).map(|_| random_rules(rng)));
    sets
}

/// Asserts that `state` is a fixpoint of `rules`, also when every item is
/// looked at again and not only what the state has noted as changed.
fn assert_fixpoint(state: &mut State, rules: Rules, context: &str) {
    assert_eq!(propagate(state, rules), Ok(false), "{context}");
    // After a run without rules nothing is known about the state any more,
    // so the next run has to look at everything.
    assert_eq!(propagate(state, Rules::NONE), Ok(false), "{context}");
    assert_eq!(
        propagate(state, rules),
        Ok(false),
        "{context}: a rescan finds more"
    );
}

// ----- (c) soundness -----

#[test]
fn no_rule_set_contradicts_a_satisfiable_puzzle() {
    let mut rng = Rng64::new(301);
    let mut decided_by_all = 0;
    for (base, all) in boards() {
        let n = base.n;
        for round in 0..60 {
            let (puzzle, solutions) = satisfiable(&base, &all, &mut rng, 5 * n);
            for rules in rule_sets_and_random(&mut rng, 4) {
                let context = format!("{n}x{n} round {round} {rules}");
                let mut state = State::new(&puzzle);
                assert!(
                    propagate(&mut state, rules).is_ok(),
                    "{context}: {puzzle:?}"
                );
                assert_agrees(&state, &solutions, &context);
                assert_fixpoint(&mut state, rules, &context);
                if state.is_decided() {
                    assert_eq!(solutions.len(), 1, "{context}");
                    assert_eq!(state.to_loop().as_ref(), Some(&solutions[0]), "{context}");
                    decided_by_all += usize::from(rules == Rules::ALL);
                }
            }
        }
    }
    assert!(
        decided_by_all > 10,
        "propagation decided {decided_by_all} puzzles"
    );
}

#[test]
fn marks_stay_sound_along_the_way_to_a_solution() {
    let mut rng = Rng64::new(302);
    for (base, all) in boards() {
        let n = base.n;
        for round in 0..25 {
            let (puzzle, solutions) = satisfiable(&base, &all, &mut rng, 3 * n);
            for rules in rule_sets_and_random(&mut rng, 3) {
                let context = format!("{n}x{n} round {round} {rules}");
                let target = &solutions[rng.index(solutions.len())];
                // The solutions that agree with everything assumed so far.
                let mut open = solutions.clone();
                let mut state = State::new(&puzzle);
                loop {
                    assert!(
                        propagate(&mut state, rules).is_ok(),
                        "{context}: {puzzle:?}"
                    );
                    assert_fixpoint(&mut state, rules, &context);
                    assert_agrees(&state, &open, &context);
                    if state.is_decided() {
                        assert_eq!(state.to_loop().as_ref(), Some(target), "{context}");
                        break;
                    }
                    let side = random_unknown(&state, &mut rng);
                    state.set(side, mark_in(target, side));
                    open.retain(|lp| lp.lines[side] == target.lines[side]);
                }
            }
        }
    }
}

#[test]
fn a_contradiction_means_that_no_solution_is_left() {
    let mut rng = Rng64::new(303);
    let (mut refuted, mut reached) = (0, 0);
    for (base, all) in boards() {
        let n = base.n;
        for round in 0..40 {
            let (puzzle, solutions) = if round % 4 == 3 {
                mixed(&base, &all, &mut rng, 3 * n)
            } else {
                satisfiable(&base, &all, &mut rng, 3 * n)
            };
            for rules in rule_sets_and_random(&mut rng, 3) {
                let context = format!("{n}x{n} round {round} {rules}");
                let mut open = solutions.clone();
                let mut state = State::new(&puzzle);
                loop {
                    if propagate(&mut state, rules).is_err() {
                        assert!(open.is_empty(), "{context}: {puzzle:?}");
                        refuted += 1;
                        break;
                    }
                    assert_fixpoint(&mut state, rules, &context);
                    assert_agrees(&state, &open, &context);
                    if state.is_decided() {
                        // The marks describe a solution exactly when one is left.
                        assert_eq!(state.to_loop().is_some(), !open.is_empty(), "{context}");
                        if rules.contains(Rules::ALL) {
                            assert!(!open.is_empty(), "{context}: ALL accepts a non-solution");
                        }
                        reached += 1;
                        break;
                    }
                    let side = random_unknown(&state, &mut rng);
                    let mark = random_mark(&mut rng);
                    state.set(side, mark);
                    open.retain(|lp| mark_in(lp, side) == mark);
                }
            }
        }
    }
    assert!(
        refuted > 100 && reached > 100,
        "refuted {refuted}, reached {reached}"
    );
}

// ----- incremental propagation -----

#[test]
fn any_sequence_of_rule_sets_ends_where_the_full_set_ends() {
    let mut rng = Rng64::new(304);
    let (mut fixpoints, mut contradictions) = (0, 0);
    for (base, all) in boards() {
        let n = base.n;
        for round in 0..150 {
            let (puzzle, _) = if round % 3 == 2 {
                mixed(&base, &all, &mut rng, 3 * n)
            } else {
                satisfiable(&base, &all, &mut rng, 3 * n)
            };
            // Narrow rule sets followed by the full one derive what the full
            // one derives by itself, provided the full one has CELL.
            let full = random_rules(&mut rng) | Rules::CELL;
            let context = format!("{n}x{n} round {round} {full}: {puzzle:?}");
            let mut fresh = State::new(&puzzle);
            let mut state = State::new(&puzzle);
            // A few assumptions make for longer chains.
            for _ in 0..rng.index(4) {
                let side = random_unknown(&state, &mut rng);
                let mark = random_mark(&mut rng);
                fresh.set(side, mark);
                state.set(side, mark);
            }
            let direct = propagate(&mut fresh, full);
            let mut stepwise = Ok(false);
            for _ in 0..rng.index(5) {
                let part = random_rules(&mut rng) & full;
                // Sometimes stop a run early and let the next one take over.
                let cut = rng.chance(1, 3).then(|| rng.below(3) as u32);
                let outcome = propagate_rounds(&mut state, part, cut.unwrap_or(u32::MAX)).outcome;
                if outcome == Outcome::Contradiction {
                    stepwise = Err(lab_engine::Contradiction);
                    break;
                }
            }
            if stepwise.is_ok() {
                stepwise = propagate(&mut state, full);
            }
            assert_eq!(stepwise.is_err(), direct.is_err(), "{context}");
            if direct.is_ok() {
                assert_eq!(snapshot(&state), snapshot(&fresh), "{context}");
                fixpoints += 1;
            } else {
                contradictions += 1;
            }
        }
    }
    assert!(
        fixpoints > 100 && contradictions > 50,
        "{fixpoints} / {contradictions}"
    );
}

#[test]
fn rounds_one_at_a_time_equal_one_run() {
    let mut rng = Rng64::new(305);
    let mut longest = 0;
    for (base, all) in boards() {
        let n = base.n;
        for round in 0..80 {
            let (puzzle, _) = if round % 3 == 2 {
                mixed(&base, &all, &mut rng, 3 * n)
            } else {
                satisfiable(&base, &all, &mut rng, 3 * n)
            };
            let rules = match rng.below(4) {
                0 => Rules::BASIC,
                1 => Rules::FLOW,
                2 => Rules::ALL,
                _ => random_rules(&mut rng),
            };
            let context = format!("{n}x{n} round {round} {rules}: {puzzle:?}");
            // A few assumptions make for longer chains.
            let mut assumed: Vec<(SideId, Mark)> = Vec::new();
            let mut probe = State::new(&puzzle);
            for _ in 0..rng.index(3) {
                let side = random_unknown(&probe, &mut rng);
                let mark = random_mark(&mut rng);
                probe.set(side, mark);
                assumed.push((side, mark));
            }
            let start = || {
                let mut state = State::new(&puzzle);
                for &(side, mark) in &assumed {
                    state.set(side, mark);
                }
                state
            };
            let mut whole = start();
            let total = propagate_rounds(&mut whole, rules, u32::MAX);
            assert_ne!(total.outcome, Outcome::Limit, "{context}");
            longest = longest.max(total.rounds);

            let mut stepwise = start();
            let step = 1 + rng.below(2) as u32;
            let mut rounds = 0;
            let last = loop {
                let sweep = propagate_rounds(&mut stepwise, rules, step);
                rounds += sweep.rounds;
                if sweep.outcome != Outcome::Limit {
                    break sweep.outcome;
                }
                assert_eq!(sweep.rounds, step, "{context}");
            };
            assert_eq!((rounds, last), (total.rounds, total.outcome), "{context}");
            if last == Outcome::Fixpoint {
                assert_eq!(snapshot(&stepwise), snapshot(&whole), "{context}");
            }

            // Looking at everything again before every round changes nothing:
            // a round misses no rule application.
            let mut rescanned = start();
            let mut rounds = 0;
            let last = loop {
                propagate_rounds(&mut rescanned, Rules::NONE, 0);
                let sweep = propagate_rounds(&mut rescanned, rules, 1);
                rounds += sweep.rounds;
                if sweep.outcome != Outcome::Limit {
                    break sweep.outcome;
                }
            };
            assert_eq!((rounds, last), (total.rounds, total.outcome), "{context}");
            if last == Outcome::Fixpoint {
                assert_eq!(snapshot(&rescanned), snapshot(&whole), "{context}");
            }

            // Every bound below the number of rounds needed reports the limit,
            // every bound from there on the same result.
            for bound in 0..total.rounds + 2 {
                let sweep = propagate_rounds(&mut start(), rules, bound);
                let expected = if bound < total.rounds {
                    (bound, Outcome::Limit)
                } else {
                    (total.rounds, total.outcome)
                };
                assert_eq!(
                    (sweep.rounds, sweep.outcome),
                    expected,
                    "{context}: bound {bound}"
                );
            }
        }
    }
    assert!(longest >= 6, "the longest run took {longest} rounds");
}

// ----- (d) rollback -----

/// One random change of the state: an assumption or a label relation,
/// followed (usually) by propagation. False if the state became contradictory.
fn disturb(state: &mut State, rng: &mut Rng64) -> bool {
    if state.is_decided() {
        return true;
    }
    if rng.chance(1, 5) {
        let points = state.grid().n_points();
        let (p, q) = (rng.index(points), rng.index(points));
        // A refused relation leaves the state as it is.
        let _ = state.relate(p, q, rng.chance(1, 2));
    } else {
        let side = random_unknown(state, rng);
        state.set(side, random_mark(rng));
    }
    match rng.below(6) {
        0 => true,
        1 => {
            propagate_rounds(state, random_rules(rng), rng.below(3) as u32).outcome
                != Outcome::Contradiction
        }
        2 => propagate(state, Rules::BASIC).is_ok(),
        3 => propagate(state, Rules::ALL | Rules::EXTRA).is_ok(),
        _ => propagate(state, random_rules(rng)).is_ok(),
    }
}

/// Takes a checkpoint, changes the state at random (with nested excursions),
/// rolls back, and checks that nothing observable is left of the trip and that
/// the state goes on exactly like a copy that never made it.
fn excursion(state: &mut State, rng: &mut Rng64, depth: usize, context: &str) {
    let before = snapshot(state);
    let mut twin = state.clone();
    let checkpoint = state.checkpoint();
    for _ in 0..1 + rng.index(4) {
        if !disturb(state, rng) {
            // After a contradiction only a rollback is allowed.
            break;
        }
        if depth > 0 && rng.chance(1, 2) {
            excursion(state, rng, depth - 1, context);
        }
    }
    state.rollback(checkpoint);
    assert_eq!(snapshot(state), before, "{context}");
    let rules = random_rules(rng);
    let (here, there) = (propagate(state, rules), propagate(&mut twin, rules));
    assert_eq!(here, there, "{context}: {rules}");
    if here.is_ok() {
        assert_eq!(snapshot(state), snapshot(&twin), "{context}: {rules}");
    }
    // That propagation was part of the caller's trip, and may have failed.
    if here.is_err() {
        state.rollback(checkpoint);
        assert_eq!(snapshot(state), before, "{context}");
    }
}

#[test]
fn what_a_state_has_noted_equals_a_rescan() {
    // A state notes what changed for the rules of its last run. A run with a
    // part of those rules relies on the notes, and must derive exactly what it
    // derives when it looks at everything.
    let mut rng = Rng64::new(308);
    let (mut agreed, mut refuted) = (0, 0);
    for (base, all) in boards() {
        let n = base.n;
        let grid = base.grid();
        for round in 0..200 {
            let (puzzle, _) = if round % 3 == 2 {
                mixed(&base, &all, &mut rng, 3 * n)
            } else {
                satisfiable(&base, &all, &mut rng, 3 * n)
            };
            let mut state = State::new(&puzzle);
            for _ in 0..1 + rng.index(4) {
                let checkpoint = state.checkpoint();
                let wide = match rng.below(4) {
                    0 => Rules::ALL,
                    1 => Rules::ALL | Rules::EXTRA,
                    _ => random_rules(&mut rng) | random_rules(&mut rng),
                };
                // Sometimes the wide run is cut short and leaves work behind.
                let cut = rng.chance(1, 4).then(|| rng.below(3) as u32);
                let sweep = propagate_rounds(&mut state, wide, cut.unwrap_or(u32::MAX));
                if sweep.outcome == Outcome::Contradiction {
                    state.rollback(checkpoint);
                    continue;
                }
                // A burst of marks around one cell, and now and then a relation.
                let cell = rng.index(grid.n_cells());
                for side in grid.cell_sides(cell).into_iter().flatten() {
                    if state.mark(side) == Mark::Unknown && rng.chance(2, 3) {
                        state.set(side, random_mark(&mut rng));
                    }
                }
                if rng.chance(1, 4) {
                    let (p, q) = (rng.index(grid.n_points()), rng.index(grid.n_points()));
                    let _ = state.relate(p, q, rng.chance(1, 2));
                }
                let narrow = match rng.below(4) {
                    0 => wide & Rules::FLOW,
                    1 => wide & Rules::BASIC,
                    _ => wide & random_rules(&mut rng),
                };
                let context = format!("{n}x{n} round {round} {wide} then {narrow}: {puzzle:?}");
                let mut rescanned = state.clone();
                // A run without rules makes the copy forget its notes.
                propagate_rounds(&mut rescanned, Rules::NONE, 0);
                let (here, there) = (
                    propagate(&mut state, narrow),
                    propagate(&mut rescanned, narrow),
                );
                assert_eq!(here, there, "{context}");
                if here.is_ok() {
                    assert_eq!(snapshot(&state), snapshot(&rescanned), "{context}");
                    agreed += 1;
                } else {
                    state.rollback(checkpoint);
                    refuted += 1;
                }
            }
        }
    }
    assert!(agreed > 500 && refuted > 100, "{agreed} / {refuted}");
}

#[test]
fn arbitrary_clues_mislead_no_rule_set() {
    // Clues that hold in no loop and boards without loops: what a rule set
    // derives holds in every solution there is, and it reports a
    // contradiction only where there is none.
    let mut rng = Rng64::new(309);
    let (mut agreed, mut refuted) = (0, 0);
    for (index, (puzzle, solutions)) in arbitrary_puzzles(&mut rng, 120, 10).iter().enumerate() {
        let mut sets = vec![
            Rules::BASIC,
            Rules::FLOW,
            Rules::ALL,
            Rules::ALL | Rules::EXTRA,
        ];
        sets.extend((0..4).map(|_| random_rules(&mut rng)));
        for rules in sets {
            let context = format!("puzzle {index} {rules}: {puzzle:?}");
            let mut state = State::new(puzzle);
            match propagate(&mut state, rules) {
                Ok(_) => {
                    assert_agrees(&state, solutions, &context);
                    agreed += 1;
                }
                Err(_) => {
                    assert!(solutions.is_empty(), "{context}");
                    refuted += 1;
                }
            }
        }
    }
    assert!(agreed > 2000 && refuted > 2000, "{agreed} / {refuted}");
}

#[test]
fn a_reset_state_is_a_new_state_whatever_happened_to_it() {
    // One state goes from puzzle to puzzle, as the working state of the tiers
    // does, and is left in a mess every time: with marks and relations that
    // were never propagated, with contradictions, and in the middle of
    // what-ifs.
    let mut rng = Rng64::new(310);
    let mut state = State::new(&board(2, &[]));
    for round in 0..400 {
        let n = 2 + rng.index(7);
        let base = random_board(n, &mut rng);
        let grid = base.grid();
        let count = rng.index(8);
        let clues = (0..count).map(|_| arbitrary_clue(grid, &mut rng)).collect();
        let puzzle = with_clues(&base, clues);
        state.reset(&puzzle);
        let fresh = State::new(&puzzle);
        assert_eq!(format!("{state:?}"), format!("{fresh:?}"), "round {round}");
        assert_eq!(snapshot(&state), snapshot(&fresh), "round {round}");
        let mut checkpoints = Vec::new();
        for _ in 0..rng.index(12) {
            match rng.below(6) {
                0 => checkpoints.push(state.checkpoint()),
                1 => {
                    if let Some(checkpoint) = checkpoints.pop() {
                        state.rollback(checkpoint);
                    }
                }
                2 => {
                    let (p, q) = (rng.index(grid.n_points()), rng.index(grid.n_points()));
                    let _ = state.relate(p, q, rng.chance(1, 2));
                }
                3 => {
                    let rounds = rng.below(4) as u32;
                    propagate_rounds(&mut state, random_rules(&mut rng), rounds);
                }
                4 => {
                    let _ = propagate(&mut state, random_rules(&mut rng));
                }
                _ => {
                    if state.n_unknown() > 0 {
                        let side = random_unknown(&state, &mut rng);
                        state.set(side, random_mark(&mut rng));
                    }
                }
            }
        }
    }
}

#[test]
fn rollback_restores_every_observable() {
    let mut rng = Rng64::new(306);
    for (base, all) in boards() {
        let n = base.n;
        for round in 0..120 {
            let (puzzle, _) = if round % 3 == 2 {
                mixed(&base, &all, &mut rng, 3 * n)
            } else {
                satisfiable(&base, &all, &mut rng, 3 * n)
            };
            let context = format!("{n}x{n} round {round}: {puzzle:?}");
            let mut state = State::new(&puzzle);
            let pristine = snapshot(&state);
            let start = state.checkpoint();
            // From the initial state, and from positions further in.
            for _ in 0..4 {
                excursion(&mut state, &mut rng, 2, &context);
                let checkpoint = state.checkpoint();
                if !disturb(&mut state, &mut rng) {
                    state.rollback(checkpoint);
                }
            }
            // All the way back: only the givens are left.
            state.rollback(start);
            assert_eq!(snapshot(&state), pristine, "{context}");
            assert_eq!(
                snapshot(&state),
                snapshot(&State::new(&puzzle)),
                "{context}"
            );
        }
    }
}

#[test]
fn a_what_if_leaves_no_trace() {
    // The pattern of the tier search: from a fixpoint, assume, propagate for
    // a few rounds, roll back; the fixpoint must still be a fixpoint.
    let mut rng = Rng64::new(307);
    for (base, all) in boards() {
        let n = base.n;
        for round in 0..40 {
            let (puzzle, solutions) = satisfiable(&base, &all, &mut rng, 3 * n);
            for rules in [
                Rules::BASIC,
                Rules::FLOW,
                Rules::ALL,
                Rules::ALL | Rules::EXTRA,
            ] {
                let context = format!("{n}x{n} round {round} {rules}");
                let mut state = State::new(&puzzle);
                propagate(&mut state, rules).unwrap();
                let fixpoint = snapshot(&state);
                for side in state.unknown_sides().collect::<Vec<_>>() {
                    for mark in [Mark::Line, Mark::Cross] {
                        let checkpoint = state.checkpoint();
                        state.set(side, mark);
                        let sweep = propagate_rounds(&mut state, rules, rng.below(6) as u32);
                        if sweep.outcome == Outcome::Contradiction {
                            // Refuted: no solution has that mark.
                            assert!(
                                solutions.iter().all(|lp| mark_in(lp, side) != mark),
                                "{context}: side {side} {mark:?}"
                            );
                        }
                        state.rollback(checkpoint);
                        assert_eq!(propagate(&mut state, rules), Ok(false), "{context}");
                    }
                }
                assert_eq!(snapshot(&state), fixpoint, "{context}");
            }
        }
    }
}
