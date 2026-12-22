//! Shared by the integration tests: boards, brute-force enumeration, the clues
//! that hold in a solved board, and a snapshot of everything a state shows.

// Every test binary uses its own part of this module.
#![allow(dead_code)]

use zebra_loop_core::{CellId, Dir, Grid, Line, Mark, Puzzle, Rng64, SideId, Solution};
use zebra_loop_solver::engine::{Rules, State};

/// Cells as `(row, column)` pairs.
pub type Cells = [(usize, usize)];

/// One thing that a puzzle says besides its black cells.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Clue {
    Wall(SideId),
    Count(Line, u8),
}

/// The vertical grid line `index`.
pub fn vertical(index: usize) -> Line {
    let vertical = true;
    Line { vertical, index }
}

/// The horizontal grid line `index`.
pub fn horizontal(index: usize) -> Line {
    let vertical = false;
    Line { vertical, index }
}

/// A clue-free board with the given black cells.
pub fn board(n: usize, black: &Cells) -> Puzzle {
    let black: Vec<CellId> = black.iter().map(|&(r, c)| r * n + c).collect();
    let none = vec![None; n - 1];
    Puzzle::from_ids(n, &black, &[], &none, &none).unwrap()
}

/// One flag per cell: whether it is black.
fn black_flags(puzzle: &Puzzle) -> Vec<bool> {
    let cells = 0..puzzle.grid().n_cells();
    cells.map(|cell| puzzle.is_black(cell)).collect()
}

/// The same board with these clues and no others. Of two counts on one grid
/// line the later one stands.
pub fn with_clues(base: &Puzzle, clues: &[Clue]) -> Puzzle {
    let grid = base.grid();
    let mut walls = vec![false; grid.n_sides()];
    let mut counts = vec![None; grid.n_lines()];
    for &clue in clues {
        match clue {
            Clue::Wall(side) => walls[side] = true,
            Clue::Count(line, count) => counts[grid.line_position(line)] = Some(count),
        }
    }
    Puzzle::new(base.n(), black_flags(base), walls, counts).unwrap()
}

/// The clues of a puzzle.
pub fn clues_of(puzzle: &Puzzle) -> Vec<Clue> {
    let walls = puzzle.walls().map(Clue::Wall);
    let counts = puzzle
        .counts()
        .map(|(line, count)| Clue::Count(line, count));
    walls.chain(counts).collect()
}

/// Every loop of a board, found without the engine: all ways to give every
/// open cell exactly two crossed sides are generated cell by cell, and
/// `Solution::new` keeps those that are one closed loop.
pub fn brute_force_loops(puzzle: &Puzzle) -> Vec<Solution> {
    fn place(
        puzzle: &Puzzle,
        grid: Grid,
        cell: CellId,
        lines: &mut Vec<bool>,
        out: &mut Vec<Solution>,
    ) {
        if cell == grid.n_cells() {
            let black = black_flags(puzzle);
            out.extend(Solution::new(puzzle.n(), black, lines.clone()));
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

/// The crossed sides of some loops, sorted: a canonical form for comparing sets
/// of loops.
pub fn line_sets(loops: &[Solution]) -> Vec<Vec<SideId>> {
    let mut sets: Vec<Vec<SideId>> = loops.iter().map(|lp| lp.lines().collect()).collect();
    sets.sort();
    sets
}

/// The loops that solve a puzzle.
pub fn solutions_of(puzzle: &Puzzle, all: &[Solution]) -> Vec<Solution> {
    let solves = |lp: &&Solution| lp.satisfies(puzzle);
    all.iter().filter(solves).cloned().collect()
}

// ----- the clues of a solved board -----

/// A wall on every side between open cells that the loop does not cross.
pub fn wall_clues(lp: &Solution) -> Vec<Clue> {
    let grid = lp.grid();
    (0..grid.n_sides())
        .filter(|&side| {
            let (a, b) = grid.side_cells(side);
            !lp.is_black(a) && !lp.is_black(b) && !lp.has_line(side)
        })
        .map(Clue::Wall)
        .collect()
}

/// The count of every grid line.
pub fn count_clues(lp: &Solution) -> Vec<Clue> {
    let lines = lp.grid().lines();
    lines
        .map(|line| Clue::Count(line, lp.crossings(line)))
        .collect()
}

/// `count` random clues that hold in `lp`, two walls for each line count on
/// average. A clue can turn up more than once.
pub fn random_clues(lp: &Solution, rng: &mut Rng64, count: usize) -> Vec<Clue> {
    let (walls, counts) = (wall_clues(lp), count_clues(lp));
    (0..count)
        .map(|_| {
            let kind = if !walls.is_empty() && rng.chance(2, 3) {
                &walls
            } else {
                &counts
            };
            kind[rng.index(kind.len())]
        })
        .collect()
}

/// A clue that need not hold in any loop: a wall anywhere, beside a black cell
/// too, or any count that a grid line can have.
pub fn arbitrary_clue(grid: Grid, rng: &mut Rng64) -> Clue {
    let n = grid.n();
    if rng.chance(1, 2) {
        return Clue::Wall(rng.index(grid.n_sides()));
    }
    let line = Line {
        vertical: rng.chance(1, 2),
        index: 1 + rng.index(n - 1),
    };
    Clue::Count(line, 2 * rng.below(n as u64 / 2 + 1) as u8)
}

/// A board of size `n` with up to `n + 1` random black cells. Many such boards
/// have no loop.
pub fn random_board(n: usize, rng: &mut Rng64) -> Puzzle {
    let black: Vec<(usize, usize)> = (0..rng.index(n + 2))
        .map(|_| (rng.index(n), rng.index(n)))
        .collect();
    let mut distinct = black.clone();
    distinct.sort();
    distinct.dedup();
    board(n, &distinct)
}

/// Puzzles that nobody would set, each with all its solutions: `per_board`
/// puzzles on each of `boards` random boards of sizes 2 to 5, most of which
/// have loops. The clues are read off one loop of the board, if it has any,
/// and half of the puzzles get one to four arbitrary clues on top.
pub fn arbitrary_puzzles(
    rng: &mut Rng64,
    boards: usize,
    per_board: usize,
) -> Vec<(Puzzle, Vec<Solution>)> {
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
            let puzzle = with_clues(&base, &clues);
            let solutions = solutions_of(&puzzle, &all);
            puzzles.push((puzzle, solutions));
        }
    }
    puzzles
}

/// The presets, each containing the one before, and the rules outside them on
/// top.
pub const PRESETS: [Rules; 4] = [
    Rules::BASIC,
    Rules::FLOW,
    Rules::ALL,
    Rules::ALL.union(Rules::EXTRA),
];

/// A random rule set: any subset of the nine rules.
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
/// A counter: grid line, sides, count, `Line` and `Unknown` tallies.
type CounterView = (Line, Vec<SideId>, usize, usize, usize);

/// Everything the public queries of a state return.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Snapshot {
    marks: Vec<Mark>,
    unknown: Vec<SideId>,
    n_unknown: usize,
    decided: bool,
    solution: Option<Solution>,
    cells: Vec<CellView>,
    counters: Vec<CounterView>,
    labels: Vec<Option<bool>>,
    relations: Vec<Option<bool>>,
}

/// Asks a state for everything it shows.
pub fn snapshot(state: &State) -> Snapshot {
    let grid = state.grid();
    let points = grid.n_points();
    Snapshot {
        marks: (0..grid.n_sides()).map(|s| state.mark(s)).collect(),
        unknown: state.unknown_sides().collect(),
        n_unknown: state.n_unknown(),
        decided: state.is_decided(),
        solution: state.to_solution(),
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
            .map(|c| (c.line, c.sides.to_vec(), c.count, c.lines, c.unknown))
            .collect(),
        labels: (0..points).map(|p| state.label(p)).collect(),
        relations: (0..points)
            .flat_map(|p| (p + 1..points).map(move |q| (p, q)))
            .map(|(p, q)| state.relation(p, q))
            .collect(),
    }
}

/// The mark a side has in a solved board.
pub fn mark_in(lp: &Solution, side: SideId) -> Mark {
    if lp.has_line(side) {
        Mark::Line
    } else {
        Mark::Cross
    }
}

/// Asserts that every decided side of `state` has the mark it has in `lp`.
pub fn assert_marks_agree(state: &State, lp: &Solution, context: &str) {
    for side in 0..state.grid().n_sides() {
        let mark = state.mark(side);
        assert!(
            mark == Mark::Unknown || mark == mark_in(lp, side),
            "{context}: side {side} is {mark:?}"
        );
    }
}

/// Asserts that every mark, label and label relation of `state` holds in
/// every one of `solutions`.
pub fn assert_agrees(state: &State, solutions: &[Solution], context: &str) {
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
                Mark::Line => assert!(lp.has_line(side), "{context}: side {side} is not Line"),
                Mark::Cross => assert!(!lp.has_line(side), "{context}: side {side} is not Cross"),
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
