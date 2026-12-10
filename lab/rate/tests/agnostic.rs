//! The ladder against the engine's technique-agnostic tiers.
//!
//! The engine asks how deep single what-ifs have to look when only its
//! preset rule sets propagate. The what-ifs of the ladder propagate at least
//! those rules, and the caps that allow them contain everything else the
//! ladder has below them. So a puzzle within an agnostic tier is solvable
//! under the cap with the same what-if depth.

mod common;

use common::{Family, thinned};
use lab_core::{Puzzle, Rng64};
use lab_engine::Rules;
use lab_engine::agnostic::{UNBOUNDED, solvable_within};
use lab_rate::{Cap, Technique, Tier, solvable, trace};

/// Puzzles of every family, thinned under each agnostic bound in turn.
fn puzzles(seed: u64, n: usize, count: usize) -> Vec<Puzzle> {
    let bounds = [None, Some(1), Some(2), Some(4), Some(UNBOUNDED)];
    let mut rng = Rng64::new(seed);
    (0..count)
        .map(|index| {
            let lp = common::sample(n, 2 * rng.index(3), &mut rng);
            let family = Family::ALL[index % Family::ALL.len()];
            let bound = bounds[index / Family::ALL.len() % bounds.len()];
            thinned(&lp, family, &mut rng, |p| {
                solvable_within(p, Rules::ALL, bound)
            })
        })
        .collect()
}

/// Returns per agnostic bound how many of the puzzles are within it.
fn check(puzzles: &[Puzzle]) -> [usize; 5] {
    let pairs = [
        (None, Technique::CornerAudit),
        (Some(1), Technique::WhatIf1),
        (Some(2), Technique::WhatIf2),
        (Some(4), Technique::WhatIf4),
        (Some(UNBOUNDED), Technique::WhatIfDeep),
    ];
    let mut within = [0; 5];
    for puzzle in puzzles {
        for (at, (bound, technique)) in pairs.into_iter().enumerate() {
            if solvable_within(puzzle, Rules::ALL, bound) {
                within[at] += 1;
                assert!(
                    solvable(puzzle, technique),
                    "within {bound:?} but not solved through {technique}: {puzzle:?}"
                );
            }
        }
        // The same for the smaller rule sets of the engine.
        if solvable_within(puzzle, Rules::BASIC, None) {
            assert!(solvable(puzzle, Technique::Count), "{puzzle:?}");
        }
        if solvable_within(puzzle, Rules::FLOW, None) {
            assert!(solvable(puzzle, Technique::InsideOutside), "{puzzle:?}");
        }
    }
    within
}

#[test]
fn agnostic_tiers_are_within_the_what_if_caps() {
    let within = check(&puzzles(11, 6, 300));
    // Every bound is met by some puzzles, and not by all.
    assert!(within.iter().all(|&count| count > 0), "{within:?}");
    assert!(within[0] < within[4], "{within:?}");
    let within = check(&puzzles(12, 8, 80));
    assert!(within.iter().all(|&count| count > 0), "{within:?}");
    check(&puzzles(15, 10, 15));
}

#[test]
#[ignore = "a larger sample of the same check"]
fn agnostic_tiers_are_within_the_what_if_caps_on_many_puzzles() {
    check(&puzzles(110, 6, 5000));
    check(&puzzles(120, 8, 1200));
    check(&puzzles(130, 10, 300));
    check(&puzzles(140, 12, 60));
}

/// On the ladder a what-if step belongs to the shallowest technique that
/// looks deep enough.
#[test]
fn what_if_steps_fall_into_their_bands() {
    let mut seen = [0; 4];
    for puzzle in puzzles(13, 6, 150).iter().chain(&puzzles(14, 8, 40)) {
        let result = trace(puzzle, Cap::FULL);
        for step in &result.steps {
            let Some(depth) = step.depth else {
                assert_ne!(step.technique.tier(), Tier::WhatIf);
                continue;
            };
            let (band, at) = match depth {
                0..=1 => (Technique::WhatIf1, 0),
                2 => (Technique::WhatIf2, 1),
                3..=4 => (Technique::WhatIf4, 2),
                _ => (Technique::WhatIfDeep, 3),
            };
            assert_eq!(step.technique, band, "{step:?}");
            seen[at] += 1;
        }
        assert_eq!(
            result.uses_what_if(),
            result.steps.iter().any(|step| step.depth.is_some())
        );
    }
    assert!(seen[0] > 0 && seen[1] > 0, "{seen:?}");
}
