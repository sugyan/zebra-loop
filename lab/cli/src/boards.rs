//! Which solved boards the commands work on.

use lab_core::{Loop, Rng64, sub_seed};
use lab_frontier::sample_board;
use lab_variants::VariantId;

/// The seed of board number `index` of size `n` with `holes` blocked cells in
/// the series `series` of a master seed.
pub fn board_seed(master: u64, series: u64, n: usize, holes: usize, index: u64) -> u64 {
    let mut seed = sub_seed(master, series);
    for part in [n as u64, holes as u64, index] {
        seed = sub_seed(seed, part);
    }
    seed
}

/// The series of the study, in which every variant works on the same boards.
pub const STUDY_SERIES: u64 = 0;

/// The series of a variant's sample puzzles. Each variant has its own, so that
/// solving one variant's samples does not give away another's.
pub fn sample_series(variant: VariantId) -> u64 {
    1 + VariantId::ALL
        .iter()
        .position(|&v| v == variant)
        .expect("a known variant") as u64
}

/// The seed of board number `index` for one sample of a variant: `entry` is
/// the sample's position in the plan. Every sample draws its own boards, so
/// that two samples of one size do not end up with the same solution.
pub fn sample_board_seed(
    master: u64,
    variant: VariantId,
    entry: usize,
    n: usize,
    holes: usize,
    index: u64,
) -> u64 {
    sub_seed(
        board_seed(master, sample_series(variant), n, holes, index),
        entry as u64,
    )
}

/// A uniformly sampled solved board, or `None` if the size and the number of
/// blocked cells do not go together.
pub fn board(seed: u64, n: usize, holes: usize) -> Option<Loop> {
    sample_board(n, holes, &mut Rng64::new(seed))
}

/// The seed for thinning a board for one variant and tier.
pub fn thin_seed(board_seed: u64, variant: VariantId, tier: usize) -> u64 {
    sub_seed(
        sub_seed(board_seed, 100 + sample_series(variant)),
        tier as u64,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seeds_differ_in_every_part() {
        let base = board_seed(1, 0, 8, 0, 0);
        for other in [
            board_seed(2, 0, 8, 0, 0),
            board_seed(1, 1, 8, 0, 0),
            board_seed(1, 0, 10, 0, 0),
            board_seed(1, 0, 8, 2, 0),
            board_seed(1, 0, 8, 0, 1),
        ] {
            assert_ne!(base, other);
        }
        assert_eq!(base, board_seed(1, 0, 8, 0, 0));
    }

    #[test]
    fn samples_of_one_size_draw_different_boards() {
        let seeds: Vec<u64> = (0..4)
            .map(|entry| sample_board_seed(1, VariantId::Posts, entry, 8, 0, 0))
            .collect();
        for (i, a) in seeds.iter().enumerate() {
            assert!(!seeds[..i].contains(a));
        }
        assert_ne!(seeds[0], sample_board_seed(1, VariantId::Walls, 0, 8, 0, 0));
        assert_eq!(seeds[0], sample_board_seed(1, VariantId::Posts, 0, 8, 0, 0));
    }

    #[test]
    fn sample_series_are_distinct_and_not_the_study_series() {
        let mut seen = vec![STUDY_SERIES];
        for v in VariantId::ALL {
            assert!(!seen.contains(&sample_series(v)));
            seen.push(sample_series(v));
        }
    }

    #[test]
    fn boards_are_reproducible() {
        let seed = board_seed(7, 0, 8, 2, 3);
        let a = board(seed, 8, 2).expect("a board");
        assert_eq!(Some(a.clone()), board(seed, 8, 2));
        assert_eq!(a.blocked.iter().filter(|&&b| b).count(), 2);
        assert!(board(seed, 8, 1).is_none());
    }
}
