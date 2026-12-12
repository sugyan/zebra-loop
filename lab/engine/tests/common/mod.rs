//! Shared by the integration tests: boards, brute-force enumeration, clue
//! derivation from solved loops, and a snapshot of everything a state shows.

// Every test binary uses its own part of this module.
#![allow(dead_code)]

use lab_core::{CellId, Clue, Dir, Grid, Loop, PointId, Puzzle, Rng64, SideId};
use lab_engine::{Mark, Rules, State};

/// Cells as `(row, column)` pairs.
pub type Cells = [(usize, usize)];

/// A clue-free board with the given cells blocked.
pub fn board(n: usize, blocked: &Cells) -> Puzzle {
    let mut puzzle = Puzzle::new(n, vec![false; n * n]);
    for &(r, c) in blocked {
        puzzle.blocked[r * n + c] = true;
    }
    puzzle
}

/// The same board with other clues.
pub fn with_clues(base: &Puzzle, clues: Vec<Clue>) -> Puzzle {
    Puzzle {
        n: base.n,
        blocked: base.blocked.clone(),
        clues,
    }
}

/// Every loop of a board, found without the engine: all ways to give every
/// open cell exactly two crossed sides are generated cell by cell, and
/// `Loop::new` keeps those that are one closed loop.
pub fn brute_force_loops(puzzle: &Puzzle) -> Vec<Loop> {
    fn place(
        puzzle: &Puzzle,
        grid: Grid,
        cell: CellId,
        lines: &mut Vec<bool>,
        out: &mut Vec<Loop>,
    ) {
        if cell == grid.n_cells() {
            out.extend(Loop::new(puzzle.n, puzzle.blocked.clone(), lines.clone()));
            return;
        }
        // North and west are decided; east and south make up the rest.
        let used = |d: Dir, lines: &[bool]| grid.cell_side(cell, d).is_some_and(|s| lines[s]);
        let have = usize::from(used(Dir::N, lines)) + usize::from(used(Dir::W, lines));
        let need = if puzzle.is_open(cell) { 2 } else { 0 };
        let free = |d: Dir| {
            grid.cell_side(cell, d)
                .filter(|_| puzzle.is_open(cell))
                .filter(|_| grid.neighbor(cell, d).is_some_and(|nb| puzzle.is_open(nb)))
        };
        for east in [false, true] {
            for south in [false, true] {
                if have + usize::from(east) + usize::from(south) != need {
                    continue;
                }
                let picks = [(east, free(Dir::E)), (south, free(Dir::S))];
                if picks.iter().any(|&(want, side)| want && side.is_none()) {
                    continue;
                }
                for (want, side) in picks {
                    if let (true, Some(side)) = (want, side) {
                        lines[side] = true;
                    }
                }
                place(puzzle, grid, cell + 1, lines, out);
                for (want, side) in picks {
                    if let (true, Some(side)) = (want, side) {
                        lines[side] = false;
                    }
                }
            }
        }
    }
    let grid = puzzle.grid();
    let mut out = Vec::new();
    place(puzzle, grid, 0, &mut vec![false; grid.n_sides()], &mut out);
    out
}

/// The crossed-side vectors of some loops, sorted: a canonical form for
/// comparing sets of loops.
pub fn line_sets(loops: &[Loop]) -> Vec<Vec<bool>> {
    let mut sets: Vec<Vec<bool>> = loops.iter().map(|lp| lp.lines.clone()).collect();
    sets.sort();
    sets
}

// ----- clue derivation -----

/// The sides between two open cells.
pub fn open_sides(lp: &Loop) -> Vec<SideId> {
    let grid = lp.grid();
    (0..grid.n_sides())
        .filter(|&s| {
            let (a, b) = grid.side_cells(s);
            !lp.blocked[a] && !lp.blocked[b]
        })
        .collect()
}

/// A wall on every unused side between open cells.
pub fn wall_clues(lp: &Loop) -> Vec<Clue> {
    open_sides(lp)
        .into_iter()
        .filter(|&side| !lp.lines[side])
        .map(|side| Clue::Wall { side })
        .collect()
}

/// The post clue of a point.
pub fn post_clue(lp: &Loop, point: PointId) -> Clue {
    let sides = lp.grid().point_sides(point);
    let n = sides.into_iter().flatten().filter(|&s| lp.lines[s]).count();
    Clue::Post { point, n: n as u8 }
}

/// A post on every interior point.
pub fn post_clues(lp: &Loop) -> Vec<Clue> {
    let grid = lp.grid();
    (0..grid.n_points())
        .filter(|&p| !grid.is_border_point(p))
        .map(|p| post_clue(lp, p))
        .collect()
}

/// A one-way mark on `side`: in the travel direction if the loop uses the
/// side, in a random direction otherwise.
pub fn one_way_clue(lp: &Loop, side: SideId, rng: &mut Rng64) -> Clue {
    let forward = lp.forward()[side].unwrap_or_else(|| rng.chance(1, 2));
    Clue::OneWay { side, forward }
}

/// The arrow clue of a used side: it sits in the cell the loop leaves.
pub fn arrow_clue(lp: &Loop, side: SideId) -> Clue {
    let grid = lp.grid();
    let forward = lp.forward()[side].expect("arrows sit on used sides");
    let (first, second) = grid.side_cells(side);
    let (cell, dir) = match (grid.is_v_side(side), forward) {
        (true, true) => (first, Dir::E),
        (true, false) => (second, Dir::W),
        (false, true) => (first, Dir::S),
        (false, false) => (second, Dir::N),
    };
    Clue::Arrow { cell, dir }
}

/// An arrow on every used side.
pub fn arrow_clues(lp: &Loop) -> Vec<Clue> {
    (0..lp.lines.len())
        .filter(|&side| lp.lines[side])
        .map(|side| arrow_clue(lp, side))
        .collect()
}

/// The count of every full grid line.
pub fn line_count_clues(lp: &Loop) -> Vec<Clue> {
    let grid = lp.grid();
    let mut clues = Vec::new();
    for vertical in [true, false] {
        for index in 1..lp.n {
            let sides = grid.line_sides(vertical, index);
            let n = sides.iter().filter(|&&s| lp.lines[s]).count() as u8;
            clues.push(Clue::LineCount { vertical, index, n });
        }
    }
    clues
}

/// The count over an arbitrary set of up to `max_len` distinct sides.
pub fn count_clue(lp: &Loop, rng: &mut Rng64, max_len: usize) -> Clue {
    let mut sides: Vec<SideId> = (0..lp.lines.len()).collect();
    rng.shuffle(&mut sides);
    sides.truncate(1 + rng.index(max_len));
    let n = sides.iter().filter(|&&s| lp.lines[s]).count() as u8;
    Clue::Count { sides, n }
}

/// A lake cut out of the loop: up to `max_len` consecutive cells of the cycle.
pub fn stretch_lake(lp: &Loop, rng: &mut Rng64, max_len: usize) -> Clue {
    let cycle = lp.cycle();
    let len = 1 + rng.index(max_len.min(cycle.len() - 1));
    let start = rng.index(cycle.len());
    let cells = (0..len).map(|i| cycle[(start + i) % cycle.len()]).collect();
    Clue::Lake { cells }
}

/// Lakes cut out of the loop one after the other, as windows and not as a
/// partition: stretches of 2 to 6 consecutive cells of the cycle with gaps of
/// 0 to 3 cells between them. No two of these lakes share a cell.
pub fn lake_stretches(lp: &Loop, rng: &mut Rng64) -> Vec<Clue> {
    let cycle = lp.cycle();
    let start = rng.index(cycle.len());
    let mut lakes = Vec::new();
    let mut at = rng.index(4);
    loop {
        let len = 2 + rng.index(5);
        // Stop before the round is complete: the lakes stay apart, and none
        // can be the whole loop, which has no way in or out.
        if at + len >= cycle.len() {
            return lakes;
        }
        let cells = (at..at + len)
            .map(|i| cycle[(start + i) % cycle.len()])
            .collect();
        lakes.push(Clue::Lake { cells });
        at += len + rng.index(4);
    }
}

/// A random connected group of up to `max_len` open cells, if it happens to
/// be a lake of the loop.
pub fn group_lake(lp: &Loop, rng: &mut Rng64, max_len: usize) -> Option<Clue> {
    let grid = lp.grid();
    let open: Vec<CellId> = (0..grid.n_cells()).filter(|&c| !lp.blocked[c]).collect();
    let mut cells = vec![open[rng.index(open.len())]];
    let target = 2 + rng.index(max_len - 1);
    while cells.len() < target {
        let from = cells[rng.index(cells.len())];
        let dir = Dir::ALL[rng.index(4)];
        match grid.neighbor(from, dir) {
            Some(next) if !lp.blocked[next] && !cells.contains(&next) => cells.push(next),
            // Give up on cramped spots instead of looping for ever.
            _ if rng.chance(1, 8) => break,
            _ => {}
        }
    }
    let clue = Clue::Lake { cells };
    lp.satisfies(&clue).then_some(clue)
}

/// One random clue of a random kind that `lp` satisfies.
pub fn random_clue(lp: &Loop, rng: &mut Rng64) -> Clue {
    let grid = lp.grid();
    let sides = open_sides(lp);
    loop {
        let side = sides[rng.index(sides.len())];
        let clue = match rng.below(9) {
            0 if !lp.lines[side] => Clue::Wall { side },
            1 => {
                let (pr, pc) = (1 + rng.index(lp.n - 1), 1 + rng.index(lp.n - 1));
                post_clue(lp, grid.point(pr, pc))
            }
            2 | 3 => one_way_clue(lp, side, rng),
            4 if lp.lines[side] => arrow_clue(lp, side),
            5 => {
                let all = line_count_clues(lp);
                all[rng.index(all.len())].clone()
            }
            6 => count_clue(lp, rng, 8),
            7 => stretch_lake(lp, rng, 7),
            8 => match group_lake(lp, rng, 6) {
                Some(clue) => clue,
                None => continue,
            },
            _ => continue,
        };
        assert!(lp.satisfies(&clue), "derived clue {clue:?} does not hold");
        return clue;
    }
}

/// `count` random clues that `lp` satisfies.
pub fn random_clues(lp: &Loop, rng: &mut Rng64, count: usize) -> Vec<Clue> {
    (0..count).map(|_| random_clue(lp, rng)).collect()
}

/// A clue of a random kind that need not hold in any loop: any side, point,
/// cell or grid line with any number, counts that repeat sides, lakes that
/// repeat cells, jump across the board or take in blocked cells.
pub fn arbitrary_clue(grid: Grid, rng: &mut Rng64) -> Clue {
    let n = grid.n();
    match rng.below(10) {
        0 => Clue::Wall {
            side: rng.index(grid.n_sides()),
        },
        1 => Clue::Post {
            point: rng.index(grid.n_points()),
            n: rng.below(5) as u8,
        },
        2 | 3 => Clue::OneWay {
            side: rng.index(grid.n_sides()),
            forward: rng.chance(1, 2),
        },
        4 | 5 => Clue::Arrow {
            cell: rng.index(grid.n_cells()),
            dir: Dir::ALL[rng.index(4)],
        },
        6 => {
            let len = rng.index(5);
            Clue::Count {
                sides: (0..len).map(|_| rng.index(grid.n_sides())).collect(),
                n: rng.below(4) as u8,
            }
        }
        7 => Clue::LineCount {
            vertical: rng.chance(1, 2),
            index: 1 + rng.index(n - 1),
            n: rng.below(n as u64 + 1) as u8,
        },
        _ => {
            let len = 1 + rng.index(grid.n_cells().min(6));
            let mut cells = vec![rng.index(grid.n_cells())];
            while cells.len() < len {
                let from = cells[rng.index(cells.len())];
                match grid.neighbor(from, Dir::ALL[rng.index(4)]) {
                    Some(next) if rng.chance(9, 10) => {
                        if !cells.contains(&next) || rng.chance(1, 10) {
                            cells.push(next);
                        }
                    }
                    _ => cells.push(rng.index(grid.n_cells())),
                }
            }
            Clue::Lake { cells }
        }
    }
}

/// A board of size `n` with up to `n + 1` cells blocked at random. Many such
/// boards have no loop.
pub fn random_board(n: usize, rng: &mut Rng64) -> Puzzle {
    let mut puzzle = Puzzle::new(n, vec![false; n * n]);
    for _ in 0..rng.index(n + 2) {
        puzzle.blocked[rng.index(n * n)] = true;
    }
    puzzle
}

/// Puzzles that nobody would set, each with all its solutions: `per_board`
/// puzzles on each of `boards` random boards of sizes 2 to 5, most of which
/// have loops. The clues are read off one loop of the board, if it has any,
/// and half of the puzzles get one to four arbitrary clues on top.
pub fn arbitrary_puzzles(
    rng: &mut Rng64,
    boards: usize,
    per_board: usize,
) -> Vec<(Puzzle, Vec<Loop>)> {
    let mut puzzles = Vec::new();
    for _ in 0..boards {
        let n = 2 + rng.index(4);
        let (base, all) = loop {
            let base = random_board(n, rng);
            let all = brute_force_loops(&base);
            if !all.is_empty() || rng.chance(1, 8) {
                break (base, all);
            }
        };
        for _ in 0..per_board {
            let mut clues = Vec::new();
            if !all.is_empty() {
                let source = &all[rng.index(all.len())];
                let count = rng.index(3 * n + 1);
                clues = random_clues(source, rng, count);
            }
            let arbitrary = match rng.below(8) {
                0..=3 => 0,
                4..=6 => 1,
                _ => 1 + rng.index(4),
            };
            for _ in 0..arbitrary {
                clues.push(arbitrary_clue(base.grid(), rng));
            }
            rng.shuffle(&mut clues);
            let puzzle = with_clues(&base, clues);
            let solutions = all
                .iter()
                .filter(|lp| lp.satisfies_all(&puzzle))
                .cloned()
                .collect();
            puzzles.push((puzzle, solutions));
        }
    }
    puzzles
}

/// The kinds of clue in [`clue_pools`], in its order.
pub const CLUE_KINDS: [&str; 6] = [
    "walls",
    "posts",
    "one-way marks",
    "arrows",
    "line counts",
    "lakes",
];

/// Every clue of each kind that can be read off a solved board: a wall on
/// every unused side, a post on every interior point, a one-way mark on every
/// side between open cells, an arrow on every used side, the count of every
/// grid line, and lakes cut out of the loop ([`lake_stretches`]).
pub fn clue_pools(lp: &Loop, rng: &mut Rng64) -> [Vec<Clue>; 6] {
    let one_ways = open_sides(lp)
        .into_iter()
        .map(|side| one_way_clue(lp, side, rng))
        .collect();
    let pools = [
        wall_clues(lp),
        post_clues(lp),
        one_ways,
        arrow_clues(lp),
        line_count_clues(lp),
        lake_stretches(lp, rng),
    ];
    for (kind, pool) in CLUE_KINDS.iter().zip(&pools) {
        for clue in pool {
            assert!(lp.satisfies(clue), "derived {kind}: {clue:?} does not hold");
        }
    }
    pools
}

/// A random rule set: any subset of the ten rules.
pub fn random_rules(rng: &mut Rng64) -> Rules {
    Rules::from_bits(rng.below(1 << Rules::NAMED.len()) as u16)
}

/// The presets, `BASIC` plus each single further rule, and a few mixed sets.
pub fn rule_sets() -> Vec<Rules> {
    let mut sets = vec![Rules::BASIC, Rules::FLOW, Rules::ALL];
    for (rule, _) in Rules::NAMED {
        if !Rules::BASIC.contains(rule) {
            sets.push(Rules::BASIC | rule);
        }
    }
    sets.push(Rules::ALL | Rules::EXTRA);
    sets.push(Rules::BASIC | Rules::LABEL_LINE | Rules::LABEL_CROSS | Rules::BANK);
    sets.push(Rules::BASIC | Rules::LABEL_LINE | Rules::LABEL_DIAG | Rules::BANK);
    sets
}

// ----- observing a state -----

/// The tallies of a cell and its path end.
type CellView = (usize, usize, Option<(CellId, usize)>);
/// A counter: clue, sides, `n`, `Line` and `Unknown` tallies.
type CounterView = (usize, Vec<SideId>, usize, usize, usize);

/// Everything the public queries of a state return.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Snapshot {
    marks: Vec<Mark>,
    unknown: Vec<SideId>,
    n_unknown: usize,
    decided: bool,
    solution: Option<Loop>,
    cells: Vec<CellView>,
    counters: Vec<CounterView>,
    requirements: Vec<(usize, SideId, bool, bool)>,
    labels: Vec<Option<bool>>,
    relations: Vec<Option<bool>>,
}

pub fn snapshot(state: &State) -> Snapshot {
    let grid = state.grid();
    let points = grid.n_points();
    Snapshot {
        marks: (0..grid.n_sides()).map(|s| state.mark(s)).collect(),
        unknown: state.unknown_sides().collect(),
        n_unknown: state.n_unknown(),
        decided: state.is_decided(),
        solution: state.to_loop(),
        cells: (0..grid.n_cells())
            .map(|c| {
                (
                    state.cell_lines(c),
                    state.cell_unknown(c),
                    state.path_end(c),
                )
            })
            .collect(),
        counters: state
            .counters()
            .map(|c| (c.clue, c.sides.to_vec(), c.n, c.lines, c.unknown))
            .collect(),
        requirements: state
            .requirements()
            .iter()
            .map(|r| {
                (
                    r.clue,
                    r.directed.side,
                    r.directed.forward,
                    r.directed.must_cross,
                )
            })
            .collect(),
        labels: (0..points).map(|p| state.label(p)).collect(),
        relations: (0..points)
            .flat_map(|p| (p + 1..points).map(move |q| (p, q)))
            .map(|(p, q)| state.relation(p, q))
            .collect(),
    }
}

/// The mark a side has in a solved board.
pub fn mark_in(lp: &Loop, side: SideId) -> Mark {
    if lp.lines[side] {
        Mark::Line
    } else {
        Mark::Cross
    }
}

/// Asserts that every decided side of `state` has the mark it has in `lp`.
pub fn assert_marks_agree(state: &State, lp: &Loop, context: &str) {
    for side in 0..lp.lines.len() {
        let mark = state.mark(side);
        assert!(
            mark == Mark::Unknown || mark == mark_in(lp, side),
            "{context}: side {side} is {mark:?}"
        );
    }
}

/// Asserts that every mark, label and label relation of `state` holds in
/// every one of `solutions`.
pub fn assert_agrees(state: &State, solutions: &[Loop], context: &str) {
    let grid = state.grid();
    let points = grid.n_points();
    // The classes of related points, each point with its relation to the
    // lowest point of its class. The relations within a class must add up, so
    // that checking those to the lowest point against a solution checks all.
    let mut lowest = vec![0; points];
    let mut differs = vec![false; points];
    for p in 0..points {
        lowest[p] = (0..p)
            .find(|&q| state.relation(q, p).is_some())
            .unwrap_or(p);
        differs[p] = state.relation(lowest[p], p).expect("related to its class");
        // Point 0 is on the frame, which is outside.
        let label = (lowest[p] == 0).then_some(differs[p]);
        assert_eq!(state.label(p), label, "{context}: label of point {p}");
        for q in 0..p {
            let relation = (lowest[q] == lowest[p]).then_some(differs[q] != differs[p]);
            assert_eq!(state.relation(q, p), relation, "{context}: points {q}, {p}");
            assert_eq!(state.relation(p, q), relation, "{context}: points {p}, {q}");
        }
    }
    for lp in solutions {
        for side in 0..grid.n_sides() {
            match state.mark(side) {
                Mark::Unknown => {}
                Mark::Line => assert!(lp.lines[side], "{context}: side {side} is not Line"),
                Mark::Cross => assert!(!lp.lines[side], "{context}: side {side} is not Cross"),
            }
        }
        let inside = lp.inside();
        for p in 0..points {
            assert_eq!(
                inside[p] != inside[lowest[p]],
                differs[p],
                "{context}: points {}, {p}",
                lowest[p]
            );
        }
    }
}
