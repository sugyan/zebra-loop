//! Uniform sampling of loops, of blocked cells and of solved boards.

use std::collections::BTreeMap;

use lab_core::{CellId, Dir, Grid, Loop, Rng64, sub_seed};
use lab_frontier::{Board, LoopTable, count_loops, sample_blocked, sample_board};

/// Pearson's statistic of `observed` against equal expected counts. With `k`
/// classes and uniform draws it has mean `k - 1` and variance `2 (k - 1)`.
fn chi_square(observed: &[u64]) -> f64 {
    let total: u64 = observed.iter().sum();
    let expected = total as f64 / observed.len() as f64;
    observed
        .iter()
        .map(|&seen| (seen as f64 - expected).powi(2) / expected)
        .sum()
}

/// The properties `sample_blocked` promises, checked from scratch.
fn is_plausible(n: usize, blocked: &[bool]) -> bool {
    let grid = Grid::new(n);
    let open: Vec<CellId> = (0..grid.n_cells()).filter(|&c| !blocked[c]).collect();
    let open_neighbors = |cell: CellId| -> Vec<CellId> {
        Dir::ALL
            .into_iter()
            .filter_map(|d| grid.neighbor(cell, d))
            .filter(|&other| !blocked[other])
            .collect()
    };
    let dark = open.iter().filter(|&&c| grid.is_dark(c)).count();
    if open.is_empty() || 2 * dark != open.len() {
        return false;
    }
    if open.iter().any(|&c| open_neighbors(c).len() < 2) {
        return false;
    }
    // Spread the smallest cell id over each connected group until nothing changes.
    let mut label: Vec<CellId> = (0..grid.n_cells()).collect();
    loop {
        let mut changed = false;
        for &cell in &open {
            for other in open_neighbors(cell) {
                if label[other] < label[cell] {
                    label[cell] = label[other];
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }
    open.iter().all(|&c| label[c] == label[open[0]])
}

/// All sets of `k` blocked cells on an `n`×`n` board that are plausible, sorted.
fn plausible_sets(n: usize, k: usize) -> Vec<Vec<bool>> {
    fn extend(n: usize, k: usize, from: usize, blocked: &mut Vec<bool>, out: &mut Vec<Vec<bool>>) {
        if k == 0 {
            if is_plausible(n, blocked) {
                out.push(blocked.clone());
            }
            return;
        }
        for cell in from..n * n {
            blocked[cell] = true;
            extend(n, k - 1, cell + 1, blocked, out);
            blocked[cell] = false;
        }
    }
    let mut out = Vec::new();
    extend(n, k, 0, &mut vec![false; n * n], &mut out);
    out.sort();
    out
}

#[test]
fn loops_of_the_open_6x6_board_are_equally_likely() {
    let table = LoopTable::new(&Board::open(6));
    let count = 1072;
    let rank_of: BTreeMap<Vec<bool>, usize> = (0..count)
        .map(|index| (table.nth(index as u128).lines, index))
        .collect();
    assert_eq!(rank_of.len(), count);

    let mut rng = Rng64::new(6);
    let mut hits = vec![0u64; count];
    for _ in 0..count * 100 {
        let lp = table.sample(&mut rng).expect("the board has loops");
        let rank = rank_of[&lp.lines];
        assert_eq!(table.rank(&lp), Some(rank as u128));
        hits[rank] += 1;
    }
    // 1071 degrees of freedom: mean 1071, standard deviation about 46.
    let chi = chi_square(&hits);
    assert!((850.0..1300.0).contains(&chi), "chi-square {chi}");
    // Every loop is expected 100 times, with a standard deviation of 10.
    let (min, max) = (hits.iter().min().unwrap(), hits.iter().max().unwrap());
    assert!(*min >= 50 && *max <= 160, "between {min} and {max} hits");
}

#[test]
fn loops_of_a_board_with_few_loops_are_equally_likely() {
    let mut blocked = vec![false; 25];
    blocked[12] = true;
    let table = LoopTable::new(&Board::with_blocked(5, blocked));
    assert_eq!(table.count(), 10);
    let mut rng = Rng64::new(55);
    let mut hits = vec![0u64; 10];
    for _ in 0..20_000 {
        let lp = table.sample(&mut rng).unwrap();
        hits[table.rank(&lp).unwrap() as usize] += 1;
    }
    // 9 degrees of freedom.
    let chi = chi_square(&hits);
    assert!(chi < 35.0, "chi-square {chi}: {hits:?}");
}

#[test]
fn the_same_seed_gives_the_same_loops() {
    let table = LoopTable::new(&Board::open(6));
    let draw = |seed: u64| -> Vec<Loop> {
        let mut rng = Rng64::new(seed);
        (0..50).map(|_| table.sample(&mut rng).unwrap()).collect()
    };
    assert_eq!(draw(42), draw(42));
    assert_ne!(draw(42), draw(43));

    // A draw is one uniform index.
    let (mut a, mut b) = (Rng64::new(9), Rng64::new(9));
    for _ in 0..20 {
        let index = b.below_u128(table.count());
        assert_eq!(table.sample(&mut a), Some(table.nth(index)));
    }

    // Pinned: a change here breaks every stored seed.
    let golden = "
        ┌──┐┌┐
        └┐┌┘││
        ┌┘└─┘│
        └─┐┌┐│
        ┌─┘│││
        └──┘└┘";
    let first = table.sample(&mut Rng64::new(2024)).unwrap();
    assert_eq!(first, Loop::from_ascii(golden).unwrap());
}

#[test]
#[ignore = "builds a table of about 250 MB"]
fn loops_of_a_board_with_more_than_2_pow_64_loops() {
    let table = LoopTable::new(&Board::open(14));
    assert_eq!(table.count(), 56_126_499_620_491_437_281_263_608);
    assert!(table.count() > u128::from(u64::MAX));
    let mut rng = Rng64::new(14);
    let mut ranks = Vec::new();
    for _ in 0..50 {
        let lp = table.sample(&mut rng).unwrap();
        assert_eq!(lp.validate(), Ok(()));
        let rank = table.rank(&lp).unwrap();
        assert_eq!(table.nth(rank), lp);
        ranks.push(rank);
    }
    // The draws spread over the whole range of indices.
    assert!(ranks.iter().any(|&rank| rank > table.count() / 2));
    assert!(ranks.iter().any(|&rank| rank < table.count() / 2));
    for index in [0, table.count() - 1] {
        assert_eq!(table.rank(&table.nth(index)), Some(index));
    }
}

/// Ten open columns of a 16×16 board have more than 2^64 loops in a small table,
/// so indices and draws that need both halves of a `u128` are checked on every run.
#[test]
fn loops_of_a_narrow_board_with_more_than_2_pow_64_loops() {
    let grid = Grid::new(16);
    let blocked = (0..grid.n_cells())
        .map(|cell| grid.cell_rc(cell).1 >= 10)
        .collect();
    let board = Board::with_blocked(16, blocked);
    // The number of Hamiltonian cycles of the 16×10 grid graph.
    let count = 168_435_972_906_750_526_954;
    let wide = u128::from(u64::MAX);
    assert!(count > 9 * wide);
    assert_eq!(count_loops(&board), count);
    let table = LoopTable::new(&board);
    assert_eq!(table.count(), count);

    // The draws spread evenly over the whole range of indices, most of which
    // lies above 2^64.
    let mut rng = Rng64::new(16);
    let mut tenths = [0u32; 10];
    for _ in 0..400 {
        let lp = table.sample(&mut rng).unwrap();
        assert_eq!(lp.validate(), Ok(()));
        let rank = table.rank(&lp).unwrap();
        assert!(rank < count);
        assert_eq!(table.nth(rank), lp);
        tenths[(rank / count.div_ceil(10)) as usize] += 1;
    }
    // Every tenth is expected 40 times, with a standard deviation of 6.
    assert!(
        tenths.iter().all(|hits| (16..=64).contains(hits)),
        "{tenths:?}"
    );

    // Both ends of the order and the indices around 2^64.
    let indices = [0, 1, wide - 1, wide, wide + 1, wide + 2, count - 1];
    let loops: Vec<Loop> = indices.iter().map(|&index| table.nth(index)).collect();
    for (lp, &index) in loops.iter().zip(&indices) {
        assert_eq!(lp.validate(), Ok(()));
        assert_eq!(table.rank(lp), Some(index));
    }
    for pair in loops.windows(2) {
        assert!(pair[0].lines < pair[1].lines);
    }
}

#[test]
fn blocked_cells_are_plausible() {
    for n in 2..=10 {
        for k in 0..=n + 4 {
            for seed in 0..25 {
                let mut rng = Rng64::new(sub_seed((100 * n + k) as u64, seed));
                let blocked = sample_blocked(n, k, &mut rng);
                if k % 2 != n % 2 || k + 4 > n * n {
                    assert_eq!(blocked, None, "n {n}, k {k}");
                    continue;
                }
                let blocked = blocked.unwrap_or_else(|| panic!("no blocked set for n {n}, k {k}"));
                assert_eq!(blocked.len(), n * n);
                assert_eq!(blocked.iter().filter(|&&b| b).count(), k);
                assert!(is_plausible(n, &blocked), "n {n}, k {k}: {blocked:?}");
            }
        }
    }
}

#[test]
fn blocked_cells_follow_the_parity_of_the_board() {
    let mut rng = Rng64::new(3);
    let untouched = rng.clone().next_u64();
    for (n, k) in [
        (4, 1),
        (4, 3),
        (6, 5),
        (5, 0),
        (5, 2),
        (7, 4),
        (2, 2),
        (3, 7),
        (4, 14),
        (4, 17),
    ] {
        assert_eq!(sample_blocked(n, k, &mut rng), None, "n {n}, k {k}");
        assert_eq!(sample_board(n, k, &mut rng), None, "n {n}, k {k}");
    }
    // Impossible requests are refused without drawing random numbers.
    assert_eq!(rng.next_u64(), untouched);

    assert_eq!(sample_blocked(2, 0, &mut rng), Some(vec![false; 4]));
    assert_eq!(sample_blocked(8, 0, &mut rng), Some(vec![false; 64]));
}

/// A request for more blocked cells than the board has cells is refused like any
/// other that leaves fewer than four cells open, however large the number is.
#[test]
fn more_blocked_cells_than_cells_are_refused() {
    let mut rng = Rng64::new(4);
    let untouched = rng.clone().next_u64();
    for n in [2, 3, 4, 5, 16] {
        let cells = n * n;
        // Of each pair of neighbouring numbers, one has the parity of the board.
        for k in [
            cells - 3,
            cells - 2,
            cells,
            cells + 1,
            usize::MAX - 5,
            usize::MAX - 4,
            usize::MAX - 3,
            usize::MAX - 2,
            usize::MAX - 1,
            usize::MAX,
        ] {
            assert_eq!(sample_blocked(n, k, &mut rng), None, "n {n}, k {k}");
            assert_eq!(sample_board(n, k, &mut rng), None, "n {n}, k {k}");
        }
    }
    assert_eq!(rng.next_u64(), untouched);
}

#[test]
fn every_plausible_blocked_set_is_equally_likely() {
    for (n, k, seed) in [(3, 1, 1), (4, 2, 2), (5, 3, 3)] {
        let sets = plausible_sets(n, k);
        assert!(sets.len() >= 5, "n {n}, k {k}: {} sets", sets.len());
        let mut hits = vec![0u64; sets.len()];
        let mut rng = Rng64::new(seed);
        for _ in 0..200 * sets.len() {
            let blocked = sample_blocked(n, k, &mut rng).unwrap();
            let at = sets.binary_search(&blocked).expect("a plausible set");
            hits[at] += 1;
        }
        // Mean `sets.len() - 1`; the bound is more than six standard deviations up.
        let dof = (sets.len() - 1) as f64;
        let chi = chi_square(&hits);
        assert!(
            chi < dof + 6.0 * (2.0 * dof).sqrt() + 10.0,
            "n {n}, k {k}: {chi}"
        );
        assert!(hits.iter().all(|&h| h >= 100), "n {n}, k {k}: {hits:?}");
    }
}

#[test]
fn solved_boards_are_valid_loops() {
    let cases = [
        (2, 0),
        (3, 1),
        (4, 0),
        (4, 2),
        (5, 1),
        (5, 3),
        (6, 0),
        (6, 2),
        (6, 4),
        (7, 1),
        (7, 5),
        (8, 0),
        (8, 2),
        (8, 6),
        (9, 3),
        (10, 2),
    ];
    for (n, k) in cases {
        for seed in 0..8 {
            let mut rng = Rng64::new(sub_seed((100 * n + k) as u64, seed));
            let lp = sample_board(n, k, &mut rng)
                .unwrap_or_else(|| panic!("no solved board for n {n}, k {k}"));
            assert_eq!(lp.n, n);
            assert_eq!(lp.validate(), Ok(()));
            assert_eq!(lp.blocked.iter().filter(|&&b| b).count(), k);
            assert!(is_plausible(n, &lp.blocked));
        }
    }
}

#[test]
fn solved_boards_repeat_with_the_seed() {
    let draw = |seed: u64| -> Vec<Loop> {
        let mut rng = Rng64::new(seed);
        (0..5)
            .map(|_| sample_board(8, 2, &mut rng).unwrap())
            .collect()
    };
    assert_eq!(draw(1), draw(1));
    assert_ne!(draw(1), draw(2));

    // Pinned: a change here breaks every stored seed.
    let golden = "
        ┌────┐┌┐
        │┌─┐┌┘││
        │└┐│└─┘│
        │┌┘│┌─┐│
        │└┐││#││
        └┐││└┐││
        ┌┘││#│││
        └─┘└─┘└┘";
    let lp = sample_board(8, 2, &mut Rng64::new(7)).unwrap();
    assert_eq!(lp, Loop::from_ascii(golden).unwrap());
}

/// Without blocked cells nothing random goes into the blocked set, so a solved
/// board is one draw from the table of the open board.
#[test]
fn solved_boards_without_blocked_cells_are_draws_from_the_open_table() {
    for n in [2, 4, 6, 8] {
        let table = LoopTable::new(&Board::open(n));
        for seed in 0..10 {
            let (mut direct, mut kept) = (Rng64::new(seed), Rng64::new(seed));
            let lp = sample_board(n, 0, &mut direct).expect("an even open board has loops");
            assert_eq!(Some(lp), table.sample(&mut kept), "n {n}, seed {seed}");
            // Both ways have used the generator equally.
            assert_eq!(direct.next_u64(), kept.next_u64());
        }
    }
}

/// Blocked sets that pass the plausibility test but have no loop are redrawn, and
/// the other sets stay equally likely.
#[test]
fn solved_boards_never_use_a_blocked_set_without_loops() {
    let (n, k) = (5, 3);
    let sets = plausible_sets(n, k);
    let loops: Vec<u128> = sets
        .iter()
        .map(|blocked| count_loops(&Board::with_blocked(n, blocked.clone())))
        .collect();
    let n_solvable = loops.iter().filter(|&&count| count > 0).count();
    assert!(n_solvable >= 5 && n_solvable < sets.len(), "{loops:?}");

    let mut hits = vec![0u64; sets.len()];
    let mut rng = Rng64::new(8);
    for _ in 0..200 * n_solvable {
        let lp = sample_board(n, k, &mut rng).unwrap();
        let at = sets.binary_search(&lp.blocked).expect("a plausible set");
        hits[at] += 1;
    }
    let (solvable, unsolvable): (Vec<_>, Vec<_>) =
        hits.iter().zip(&loops).partition(|&(_, &count)| count > 0);
    assert!(unsolvable.iter().all(|&(&h, _)| h == 0));
    let solvable: Vec<u64> = solvable.into_iter().map(|(&h, _)| h).collect();
    let dof = (solvable.len() - 1) as f64;
    let chi = chi_square(&solvable);
    assert!(chi < dof + 6.0 * (2.0 * dof).sqrt() + 10.0, "{chi}");
}
