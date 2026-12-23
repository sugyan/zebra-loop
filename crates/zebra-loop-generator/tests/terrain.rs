//! Black cells.

mod common;

use zebra_loop_core::{Dir, Grid, Rng64};
use zebra_loop_generator::{SIZES, Terrain, TerrainError};

/// The number of groups of black cells that touch along a side.
fn groups(n: usize, black: &[bool]) -> usize {
    let grid = Grid::new(n);
    let mut seen = vec![false; black.len()];
    let mut groups = 0;
    for start in (0..black.len()).filter(|&cell| black[cell]) {
        if std::mem::replace(&mut seen[start], true) {
            continue;
        }
        groups += 1;
        let mut stack = vec![start];
        while let Some(cell) = stack.pop() {
            for other in Dir::ALL.into_iter().filter_map(|d| grid.neighbor(cell, d)) {
                if black[other] && !std::mem::replace(&mut seen[other], true) {
                    stack.push(other);
                }
            }
        }
    }
    groups
}

#[test]
fn boards_have_the_black_cells_asked_for_and_a_loop() {
    for n in SIZES {
        for terrain in common::terrains(n) {
            for seed in 0..10 {
                let mut rng = Rng64::new(seed);
                let chosen = terrain.choose(n, &mut rng.clone());
                let table = terrain.draw(n, &mut rng).unwrap();
                let solution = table.sample(&mut rng).expect("there is a loop");
                let black = n * n - solution.n_open();
                match chosen {
                    Terrain::Auto => panic!("nothing was chosen"),
                    Terrain::Open => assert_eq!(black, n % 2),
                    Terrain::Scattered(k) | Terrain::Rocks(k) => assert_eq!(black, k),
                }
            }
        }
    }
}

#[test]
fn rocks_hang_together_and_scattered_cells_do_not() {
    let mut rng = Rng64::new(1);
    let mut mean = |terrain: Terrain| {
        let boards = 300;
        let groups: usize = (0..boards)
            .map(|_| groups(10, &terrain.candidate(10, &mut rng).unwrap()))
            .sum();
        groups as f64 / f64::from(boards)
    };
    let (rocks, scattered) = (mean(Terrain::Rocks(12)), mean(Terrain::Scattered(12)));
    // 11 further cells, 15 in 100 of which are drawn from the whole board. Off the
    // board and on black cells they are drawn again, which favours new rocks.
    assert!((2.0..4.0).contains(&rocks), "{rocks}");
    assert!(scattered > 7.0, "{scattered}");
}

/// The lists decide which puzzle a seed gives, so they are written down here once more.
/// Who changes one of them has to raise `GENERATOR_VERSION`.
#[test]
fn the_automatic_terrain_chooses_from_these_lists() {
    let lists = [
        "3 open, 1 scattered-2",
        "2 open, 1 scattered-3, 1 rocks-5",
        "2 open, 2 scattered-2, 1 scattered-4, 1 rocks-4",
        "2 open, 2 scattered-3, 1 scattered-5, 1 rocks-3, 1 rocks-5",
        "2 open, 2 scattered-2, 1 scattered-4, 2 rocks-4, 1 rocks-6",
        "1 open, 2 scattered-3, 1 scattered-7, 2 rocks-5, 1 rocks-9",
        "1 open, 2 scattered-4, 1 scattered-8, 1 scattered-12, 2 rocks-6, 1 rocks-12",
        "1 open, 2 scattered-5, 1 scattered-9, 1 scattered-13, 2 rocks-7, 1 rocks-13",
        "1 open, 2 scattered-6, 1 scattered-12, 1 scattered-16, 2 rocks-8, 1 rocks-16",
    ];
    assert_eq!(lists.len(), SIZES.count());
    for (n, expected) in SIZES.zip(lists) {
        let entry = |&(terrain, weight): &(Terrain, u64)| format!("{weight} {terrain}");
        let list: Vec<String> = Terrain::auto(n).iter().map(entry).collect();
        assert_eq!(list.join(", "), expected, "{n}");
    }
}

#[test]
fn the_automatic_terrain_follows_its_weights() {
    for n in SIZES {
        let list = Terrain::auto(n);
        let total: u64 = list.iter().map(|&(_, weight)| weight).sum();
        let draws = 2000 * total;
        let mut rng = Rng64::new(n as u64);
        let mut drawn = vec![0; list.len()];
        for _ in 0..draws {
            let terrain = Terrain::Auto.choose(n, &mut rng);
            drawn[list.iter().position(|&(t, _)| t == terrain).unwrap()] += 1;
        }
        for (&(terrain, weight), &drawn) in list.iter().zip(&drawn) {
            let expected = 2000 * weight;
            assert!(
                expected.abs_diff(drawn) < 250,
                "{n} {terrain}: {drawn} for {expected}"
            );
        }
    }
}

#[test]
fn only_the_automatic_terrain_takes_a_draw() {
    let start = Rng64::new(3);
    for (terrain, draws) in [
        (Terrain::Auto, 1),
        (Terrain::Open, 0),
        (Terrain::Scattered(4), 0),
        (Terrain::Rocks(4), 0),
    ] {
        let mut rng = start.clone();
        let chosen = terrain.choose(8, &mut rng);
        let mut expected = start.clone();
        for _ in 0..draws {
            expected.next_u64();
        }
        assert_eq!(rng.next_u64(), expected.next_u64());
        assert!(terrain == Terrain::Auto || chosen == terrain);
    }
}

#[test]
fn names() {
    let names = [
        Terrain::Auto,
        Terrain::Open,
        Terrain::Scattered(4),
        Terrain::Rocks(12),
    ]
    .map(|terrain| terrain.to_string());
    assert_eq!(names, ["auto", "open", "scattered-4", "rocks-12"]);
    assert_eq!(format!("{:<6}|", Terrain::Open), "open  |");
}

#[test]
fn a_name_is_read_as_it_is_printed() {
    let numbers = [0, 1, 4, 10, 144, usize::MAX];
    let counted = numbers.map(|k| [Terrain::Scattered(k), Terrain::Rocks(k)]);
    let all = [Terrain::Auto, Terrain::Open]
        .into_iter()
        .chain(counted.into_iter().flatten());
    for terrain in all {
        assert_eq!(terrain.to_string().parse(), Ok(terrain));
    }
    let wrong = [
        "",
        "-",
        "Auto",
        " auto",
        "auto-",
        "auto-4",
        "open-1",
        "open ",
        "scattered",
        "scattered-",
        "scattered4",
        "scattered-x",
        "scattered--4",
        "scattered-+4",
        "scattered-04",
        "scattered-4 ",
        "scattered-4.0",
        "scattered-4-4",
        "scattered-18446744073709551616",
        "rocks",
        "rocks- 6",
        "rock-6",
        "6",
    ];
    for text in wrong {
        assert_eq!(text.parse::<Terrain>(), Err(TerrainError), "{text:?}");
    }
    assert_eq!(
        TerrainError.to_string(),
        "expected a terrain: `auto`, `open`, `scattered-K` or `rocks-K` with a number K, \
         written without a sign and without leading zeros"
    );
}
