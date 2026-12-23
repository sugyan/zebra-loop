//! The generator against a second implementation of the method, written from the
//! documentation: which random draws are made and in which order, what is tried, and
//! which attempt is returned.

mod common;

use common::{generated, params, terrains};
use zebra_loop_core::{Difficulty, Line, Puzzle, Rng64, SideId, Solution, sub_seed};
use zebra_loop_generator::{Generated, Params, Terrain, bottlenecks, generate};
use zebra_loop_sampler::{Field, LoopTable, count_loops, sample_black, sample_solution};
use zebra_loop_solver::logic::trace;

/// Rocks as the documentation of [`Terrain::Rocks`] and [`Terrain::candidate`] has
/// them.
fn rocks(n: usize, k: usize, rng: &mut Rng64) -> Vec<bool> {
    let mut cells: Vec<(i32, i32)> = Vec::new();
    let size = n as i32;
    let anywhere = |rng: &mut Rng64| {
        let cell = rng.below((n * n) as u64) as i32;
        (cell / size, cell % size)
    };
    if k > 0 {
        cells.push(anywhere(rng));
    }
    while cells.len() < k {
        let (r, c) = if rng.below(100) < 15 {
            anywhere(rng)
        } else {
            let (r, c) = cells[rng.below(cells.len() as u64) as usize];
            // North, east, south, west.
            match rng.below(4) {
                0 => (r - 1, c),
                1 => (r, c + 1),
                2 => (r + 1, c),
                _ => (r, c - 1),
            }
        };
        let on_board = (0..size).contains(&r) && (0..size).contains(&c);
        if on_board && !cells.contains(&(r, c)) {
            cells.push((r, c));
        }
    }
    let mut black = vec![false; n * n];
    for (r, c) in cells {
        black[(r * size + c) as usize] = true;
    }
    black
}

fn candidate(terrain: Terrain, n: usize, rng: &mut Rng64) -> Option<Vec<bool>> {
    match terrain {
        Terrain::Auto => panic!("the terrain has been chosen"),
        Terrain::Open => sample_black(n, n % 2, rng),
        Terrain::Scattered(k) => sample_black(n, k, rng),
        Terrain::Rocks(k) => Some(rocks(n, k, rng)),
    }
}

/// Every wall and count, then without those that `cap` can spare.
fn thinned(solution: &Solution, cap: Difficulty, rng: &mut Rng64) -> Puzzle {
    let grid = solution.grid();
    let black: Vec<usize> = (0..grid.n_cells())
        .filter(|&cell| solution.is_black(cell))
        .collect();
    let mut walls: Vec<SideId> = (0..grid.n_sides())
        .filter(|&side| {
            let (a, b) = grid.side_cells(side);
            !solution.has_line(side) && !black.contains(&a) && !black.contains(&b)
        })
        .collect();
    let mut lines: Vec<Line> = grid.lines().collect();
    let puzzle = |walls: &[SideId], lines: &[Line]| {
        let counts = |vertical| -> Vec<Option<u8>> {
            (1..grid.n())
                .map(|index| Line { vertical, index })
                .map(|line| lines.contains(&line).then(|| solution.crossings(line)))
                .collect()
        };
        Puzzle::from_ids(grid.n(), &black, walls, &counts(true), &counts(false)).unwrap()
    };
    let solved = |puzzle: &Puzzle| trace(puzzle).difficulty.is_some_and(|needs| needs <= cap);

    let mut order = walls.clone();
    rng.shuffle(&mut order);
    for wall in order {
        let fewer: Vec<SideId> = walls.iter().copied().filter(|&side| side != wall).collect();
        if solved(&puzzle(&fewer, &lines)) {
            walls = fewer;
        }
    }
    let mut order = lines.clone();
    rng.shuffle(&mut order);
    for line in order {
        let fewer: Vec<Line> = lines.iter().copied().filter(|&l| l != line).collect();
        if solved(&puzzle(&walls, &fewer)) {
            lines = fewer;
        }
    }
    puzzle(&walls, &lines)
}

/// The first of up to 10,000 sets of black cells that leaves a loop. None if there is no
/// such set among them, or if the sampler finds no set at all.
fn board(n: usize, terrain: Terrain, rng: &mut Rng64) -> Option<Field> {
    for _ in 0..10_000 {
        let field = Field::with_black(n, candidate(terrain, n, rng)?);
        if count_loops(&field) > 0 {
            return Some(field);
        }
    }
    None
}

/// All attempts up to the one that ends the call, and what the call returns. `None` if
/// the first of them finds no board with a loop.
fn expected(n: usize, seed: u64, target: Option<Difficulty>, params: &Params) -> Option<Generated> {
    let mut all: Vec<Generated> = Vec::new();
    let mut made = 0;
    for attempt in 0..params.max_attempts {
        made += 1;
        let mut rng = Rng64::new(sub_seed(seed, attempt.into()));
        let terrain = match params.terrain {
            Terrain::Auto => {
                let tickets: Vec<Terrain> = Terrain::auto(n)
                    .iter()
                    .flat_map(|&(terrain, weight)| vec![terrain; weight as usize])
                    .collect();
                tickets[rng.below(tickets.len() as u64) as usize]
            }
            terrain => terrain,
        };
        let Some(field) = board(n, terrain, &mut rng) else {
            break;
        };
        let solution = LoopTable::new(&field).sample(&mut rng).unwrap();
        let puzzle = thinned(&solution, target.unwrap_or(Difficulty::Master), &mut rng);
        let trace = trace(&puzzle);
        let difficulty = trace.difficulty.unwrap();
        let hardest = trace.steps.iter().map(|step| step.technique.difficulty());
        let own = hardest.filter(|&d| d == difficulty).count();
        let exact = target.is_none_or(|target| target == difficulty);
        let banded = params.band.clone().is_none_or(|b| b.contains(&own));
        let found = Generated {
            puzzle,
            solution,
            difficulty,
            exact,
            attempts: attempt + 1,
        };
        if exact && banded {
            return Some(found);
        }
        all.push(found);
    }
    let highest = all.iter().map(|found| found.difficulty).max();
    let first = all
        .into_iter()
        .find(|found| Some(found.difficulty) == highest);
    first.map(|first| Generated {
        attempts: made,
        ..first
    })
}

#[test]
fn every_call_does_what_the_method_says() {
    let targets: Vec<Option<Difficulty>> = Difficulty::ALL
        .into_iter()
        .map(Some)
        .chain([None])
        .collect();
    let (mut later, mut missed, mut missed_late) = (0, 0, 0);
    for n in 4..=8 {
        for terrain in terrains(n) {
            for &target in &targets {
                for seed in 0..6 {
                    let params = params(terrain, 4);
                    let found = generated(n, seed, target, &params);
                    let expected = expected(n, seed, target, &params);
                    let context = format!("{n} {seed} {target:?} {terrain}");
                    assert_eq!(Some(&found), expected.as_ref(), "{context}");
                    later += usize::from(found.exact && found.attempts > 1);
                    missed += usize::from(!found.exact);
                    missed_late += usize::from(!found.exact && found.difficulty > Difficulty::Easy);
                }
            }
        }
    }
    assert!(
        later > 30 && missed > 50 && missed_late > 0,
        "{later} {missed} {missed_late}"
    );
}

#[test]
fn every_call_does_what_the_method_says_on_larger_boards() {
    for n in [10, 12] {
        for terrain in terrains(n) {
            for difficulty in [Difficulty::Medium, Difficulty::Expert, Difficulty::Master] {
                let target = Some(difficulty);
                let params = params(terrain, 3);
                assert_eq!(
                    Some(generated(n, 5, target, &params)),
                    expected(n, 5, target, &params),
                    "{n} {difficulty} {terrain}"
                );
            }
        }
    }
}

/// On crowded boards it takes hundreds of sets of black cells to find one with a loop.
#[test]
fn a_crowded_board_takes_many_sets_of_black_cells() {
    let terrain = Terrain::Rocks(28);
    let params = params(terrain, 1);
    let mut most = 0;
    for seed in 0..12 {
        let found = generated(12, seed, None, &params);
        assert_eq!(Some(found), expected(12, seed, None, &params), "{seed}");
        let mut rng = Rng64::new(sub_seed(seed, 0));
        let fields = std::iter::repeat_with(|| candidate(terrain, 12, &mut rng).unwrap());
        let mut loops = fields.map(|black| count_loops(&Field::with_black(12, black)));
        most = most.max(1 + loops.position(|loops| loops > 0).unwrap());
    }
    assert!(most > 1000, "{most}");
}

/// An attempt that finds no board with a loop is the last one of its call.
#[test]
fn every_call_on_crowded_boards_does_what_the_method_says() {
    let target = Some(Difficulty::Hard);
    let params = params(Terrain::Scattered(20), 100);
    let (mut failed, mut ended) = (0, 0);
    for seed in 0..20 {
        let found = generate(6, seed, target, &params).ok();
        assert_eq!(found, expected(6, seed, target, &params), "{seed}");
        failed += usize::from(found.is_none());
        ended += usize::from(found.is_some_and(|found| !found.exact && found.attempts < 100));
    }
    assert!(failed > 2 && ended > 2, "{failed} {ended}");
}

#[test]
fn a_band_rejects_puzzles_outside_it() {
    let (mut moved, mut missed) = (0, 0);
    for seed in 0..40 {
        let free = params(Terrain::Auto, 3);
        let banded = Params {
            band: Some(2..=3),
            ..free.clone()
        };
        let target = Some(Difficulty::Hard);
        let found = generated(8, seed, target, &banded);
        let expected = expected(8, seed, target, &banded);
        assert_eq!(Some(&found), expected.as_ref(), "{seed}");
        moved += usize::from(found.puzzle != generated(8, seed, target, &free).puzzle);
        missed +=
            usize::from(found.exact && !(2..=3).contains(&bottlenecks(&found.puzzle).unwrap()));
    }
    assert!(moved > 5 && missed > 5, "{moved} {missed}");
}

/// A terrain of scattered cells is that of the sampler, so its solved boards are
/// uniform in the same way.
#[test]
fn scattered_boards_are_those_of_the_sampler() {
    for (n, k) in [(5, 3), (6, 4), (8, 8), (9, 7)] {
        for seed in 0..10 {
            let found = generated(n, seed, None, &params(Terrain::Scattered(k), 1));
            let mut rng = Rng64::new(sub_seed(seed, 0));
            assert_eq!(sample_solution(n, k, &mut rng), Some(found.solution));
        }
    }
}
