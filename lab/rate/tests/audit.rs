//! An audit of the techniques that shares nothing with the other tests.
//!
//! The boards, the clues and the marks are made here, from scratch: blocked
//! cells anywhere (corners and the frame included, down to boards with four
//! or six open cells), clues of every kind at every place a clue can stand
//! (numbers on frame points, one-way sides in both directions and doubled,
//! lakes of any length along the loop, counts with repeated sides), and marks
//! that agree with a solution, taken at random or from where a trace stops.
//!
//! Up to 6x6 every loop of a board is listed, so that all the solutions of a
//! puzzle are known. On larger boards the loops that agree with the marks are
//! listed where they are few enough, and from 13x13 on the puzzles have one
//! solution by the count of the exact solver of the engine.

use lab_core::{CellId, Clue, Dir, Grid, Loop, Puzzle, Rng64, SideId};
use lab_engine::{Mark, Rules, agnostic};
use lab_frontier::{Board, LoopTable, sample_board};
use lab_rate::{
    Cap, EASY, LADDER, Outcome, PRESETS, Step, SubKind, Technique, Tier, all_steps, closure,
    next_step, rating, solvable, solvable_from, trace, trace_from,
};

// ----- boards -----

/// A random set of blocked cells, in one of several styles.
fn random_blocked(n: usize, rng: &mut Rng64) -> Vec<bool> {
    let grid = Grid::new(n);
    let mut blocked = vec![false; n * n];
    match rng.index(8) {
        0 | 1 => {}
        2 | 3 => {
            // An open rectangle, everything else blocked.
            let h = 2 + rng.index(n - 1);
            let w = 2 + rng.index(n - 1);
            let (top, left) = (rng.index(n - h + 1), rng.index(n - w + 1));
            for r in 0..n {
                for c in 0..n {
                    let inside = (top..top + h).contains(&r) && (left..left + w).contains(&c);
                    blocked[grid.cell(r, c)] = !inside;
                }
            }
        }
        4 => {
            // Corners.
            for cell in [0, n - 1, n * (n - 1), n * n - 1] {
                blocked[cell] = rng.chance(1, 2);
            }
        }
        5 => {
            // Cells on the frame.
            for _ in 0..1 + rng.index(n) {
                let along = rng.index(n);
                let cell = match rng.index(4) {
                    0 => grid.cell(0, along),
                    1 => grid.cell(n - 1, along),
                    2 => grid.cell(along, 0),
                    _ => grid.cell(along, n - 1),
                };
                blocked[cell] = true;
            }
        }
        _ => {}
    }
    // A few cells anywhere on top.
    if rng.chance(1, 2) {
        for _ in 0..rng.index(n + 1) {
            blocked[rng.index(n * n)] = true;
        }
    }
    blocked
}

/// Every loop of a board.
fn loops_of(n: usize, blocked: &[bool]) -> Vec<Loop> {
    let table = LoopTable::new(&Board::with_blocked(n, blocked.to_vec()));
    (0..table.count()).map(|index| table.nth(index)).collect()
}

/// A board with at least one loop, and all of its loops.
fn random_board(n: usize, rng: &mut Rng64) -> (Vec<bool>, Vec<Loop>) {
    loop {
        let blocked = random_blocked(n, rng);
        if blocked.iter().all(|&b| b) {
            continue;
        }
        let loops = loops_of(n, &blocked);
        if !loops.is_empty() {
            return (blocked, loops);
        }
    }
}

// ----- clues -----

fn crossed(lp: &Loop, sides: &[SideId]) -> u8 {
    sides.iter().filter(|&&side| lp.lines[side]).count() as u8
}

/// One random clue that `lp` satisfies, of any kind and at any place.
fn random_clue(lp: &Loop, rng: &mut Rng64) -> Clue {
    let grid = lp.grid();
    let n = lp.n;
    loop {
        match rng.index(9) {
            0 | 1 => {
                // A wall, also next to a blocked cell.
                let side = rng.index(grid.n_sides());
                if !lp.lines[side] {
                    return Clue::Wall { side };
                }
            }
            2 => {
                // A number on any grid point, the frame included.
                let point = rng.index(grid.n_points());
                let sides: Vec<SideId> = grid.point_sides(point).into_iter().flatten().collect();
                return Clue::Post {
                    point,
                    n: crossed(lp, &sides),
                };
            }
            3 => {
                let side = rng.index(grid.n_sides());
                let forward = lp.forward()[side].unwrap_or_else(|| rng.chance(1, 2));
                return Clue::OneWay { side, forward };
            }
            4 => {
                let cycle = lp.cycle();
                let at = rng.index(cycle.len());
                let (cell, next) = (cycle[at], cycle[(at + 1) % cycle.len()]);
                let dir = Dir::ALL
                    .into_iter()
                    .find(|&d| grid.neighbor(cell, d) == Some(next))
                    .expect("consecutive cells are neighbours");
                return Clue::Arrow { cell, dir };
            }
            5 => {
                let vertical = rng.chance(1, 2);
                let index = 1 + rng.index(n - 1);
                return Clue::LineCount {
                    vertical,
                    index,
                    n: crossed(lp, &grid.line_sides(vertical, index)),
                };
            }
            6 => {
                // A count over any sides; now and then one of them twice.
                let mut sides: Vec<SideId> = (0..1 + rng.index(6))
                    .map(|_| rng.index(grid.n_sides()))
                    .collect();
                if !rng.chance(1, 8) {
                    sides.sort_unstable();
                    sides.dedup();
                }
                return Clue::Count {
                    n: crossed(lp, &sides),
                    sides,
                };
            }
            _ => {
                // A lake: any stretch of the loop that leaves a cell out.
                let cycle = lp.cycle();
                let len = cycle.len();
                let size = match rng.index(4) {
                    0 => 1 + rng.index(len - 1),
                    _ => 1 + rng.index((len - 1).min(6)),
                };
                let start = rng.index(len);
                let mut cells: Vec<CellId> = (0..size).map(|i| cycle[(start + i) % len]).collect();
                if rng.chance(1, 2) {
                    cells.sort_unstable();
                }
                return Clue::Lake { cells };
            }
        }
    }
}

/// The marks of the board itself, worked out without the engine: sides of
/// blocked cells and walls are crosses, the exit of an arrow is a line.
fn givens(puzzle: &Puzzle) -> Vec<Mark> {
    let grid = puzzle.grid();
    let mut marks = vec![Mark::Unknown; grid.n_sides()];
    for (side, mark) in marks.iter_mut().enumerate() {
        if !puzzle.side_is_open(side) {
            *mark = Mark::Cross;
        }
    }
    for clue in &puzzle.clues {
        match clue {
            Clue::Wall { side } if marks[*side] == Mark::Unknown => marks[*side] = Mark::Cross,
            Clue::Arrow { cell, dir } => match grid.cell_side(*cell, *dir) {
                Some(side) if marks[side] == Mark::Unknown => marks[side] = Mark::Line,
                _ => {}
            },
            _ => {}
        }
    }
    marks
}

fn agrees(lp: &Loop, marks: &[Mark]) -> bool {
    marks
        .iter()
        .zip(&lp.lines)
        .all(|(&mark, &line)| match mark {
            Mark::Unknown => true,
            Mark::Line => line,
            Mark::Cross => !line,
        })
}

fn mark_of(lp: &Loop, side: SideId) -> Mark {
    if lp.lines[side] {
        Mark::Line
    } else {
        Mark::Cross
    }
}

/// Marks of `lp` on a random share of the sides; in some styles only its
/// lines or only its crosses.
fn reveal(lp: &Loop, rng: &mut Rng64) -> Vec<Mark> {
    let share = rng.index(7) as u64;
    let style = rng.index(4);
    (0..lp.lines.len())
        .map(|side| {
            let mark = mark_of(lp, side);
            let wanted = match style {
                0 => mark == Mark::Line,
                1 => mark == Mark::Cross,
                _ => true,
            };
            if wanted && rng.chance(share, 6) {
                mark
            } else {
                Mark::Unknown
            }
        })
        .collect()
}

fn merged(base: &[Mark], extra: &[Mark]) -> Vec<Mark> {
    base.iter()
        .zip(extra)
        .map(|(&a, &b)| if a == Mark::Unknown { b } else { a })
        .collect()
}

fn random_cap(rng: &mut Rng64) -> Cap {
    let mut cap = Cap::NONE;
    let keep = 1 + rng.index(8) as u64;
    for entry in &LADDER {
        if rng.chance(keep, 9) {
            cap = cap.with(entry.technique);
        }
    }
    // Most caps the bulk path takes have the two cell rules.
    if rng.chance(3, 4) {
        cap = cap.with(Technique::FullCell).with(Technique::TwoExits);
    }
    if rng.chance(1, 2) {
        cap = cap.with(Technique::CornerAudit);
    }
    if rng.chance(1, 3) {
        cap = cap
            .with(Technique::EarlyLoop)
            .with(Technique::Count)
            .with(Technique::Junction);
    }
    cap
}

// ----- soundness of single techniques -----

/// Every technique alone at `marks`: what it derives holds in every solution
/// that agrees with the marks, and it reports a contradiction only if none
/// does. Counts the steps per technique in `fired`.
fn check_techniques(puzzle: &Puzzle, marks: &[Mark], solutions: &[&Loop], fired: &mut [usize]) {
    let known = merged(&givens(puzzle), marks);
    let agreeing: Vec<&&Loop> = solutions.iter().filter(|lp| agrees(lp, marks)).collect();
    for entry in &LADDER {
        let technique = entry.technique;
        match all_steps(puzzle, marks, technique) {
            Ok(steps) => {
                fired[technique.index()] += steps.len();
                for step in &steps {
                    check_step(puzzle, marks, &known, step, &agreeing);
                }
            }
            Err(_) => assert!(
                agreeing.is_empty(),
                "{technique} sees a contradiction although a solution agrees\n\
                 puzzle: {}\nmarks: {marks:?}\nsolution: {:?}",
                json(puzzle),
                agreeing[0].lines
            ),
        }
    }
}

fn check_step(puzzle: &Puzzle, marks: &[Mark], known: &[Mark], step: &Step, agreeing: &[&&Loop]) {
    assert!(!step.marks.is_empty(), "{step:?}");
    check_form(puzzle, step);
    if matches!(
        step.technique,
        Technique::TwoWaysIn | Technique::ColourCount
    ) {
        check_region(puzzle, known, step);
    }
    for deduction in &step.marks {
        assert_eq!(
            known[deduction.side],
            Mark::Unknown,
            "{step:?} marks a decided side\npuzzle: {}\nmarks: {marks:?}",
            json(puzzle)
        );
        for solution in agreeing {
            assert_eq!(
                mark_of(solution, deduction.side),
                deduction.mark,
                "{} derives {deduction:?}, which fails in a solution\n\
                 puzzle: {}\nmarks: {marks:?}\nstep: {step:?}\nsolution: {:?}",
                step.technique,
                json(puzzle),
                solution.lines
            );
        }
    }
}

/// The focus of a step of a region technique: the open cells of a region
/// that is neither empty nor the whole board, and all the sides that lead out
/// of it to another open cell and are not crosses. The step marks some of
/// those sides and no other.
fn check_region(puzzle: &Puzzle, known: &[Mark], step: &Step) {
    let grid = puzzle.grid();
    let focus = &step.focus;
    let mut inside = vec![false; grid.n_cells()];
    for &cell in &focus.cells {
        assert!(puzzle.is_open(cell), "{step:?}");
        inside[cell] = true;
    }
    assert!(!focus.cells.is_empty(), "{step:?}");
    assert!(focus.cells.len() < puzzle.n_open(), "{step:?}");
    let ways_out: Vec<SideId> = (0..grid.n_sides())
        .filter(|&side| {
            let (a, b) = grid.side_cells(side);
            inside[a] != inside[b] && known[side] != Mark::Cross
        })
        .collect();
    assert_eq!(focus.sides, ways_out, "{step:?}");
    for deduction in &step.marks {
        assert!(ways_out.contains(&deduction.side), "{step:?}");
    }
    assert!(focus.points.is_empty(), "{step:?}");
}

/// The form of a step: marks on different sides in ascending order, a focus
/// of ascending lists of things the puzzle has, a depth exactly for a
/// what-if, and a sub-kind exactly where the technique has kinds.
fn check_form(puzzle: &Puzzle, step: &Step) {
    let grid = puzzle.grid();
    let ascending = |list: &[usize], limit: usize| {
        list.windows(2).all(|pair| pair[0] < pair[1]) && list.iter().all(|&item| item < limit)
    };
    let sides: Vec<SideId> = step.marks.iter().map(|deduction| deduction.side).collect();
    assert!(ascending(&sides, grid.n_sides()), "{step:?}");
    assert!(
        step.marks.iter().all(|d| d.mark != Mark::Unknown),
        "{step:?}"
    );
    let focus = &step.focus;
    assert!(ascending(&focus.cells, grid.n_cells()), "{step:?}");
    assert!(ascending(&focus.points, grid.n_points()), "{step:?}");
    assert!(ascending(&focus.sides, grid.n_sides()), "{step:?}");
    assert!(ascending(&focus.clues, puzzle.clues.len()), "{step:?}");
    let shown = focus.cells.len() + focus.points.len() + focus.sides.len() + focus.clues.len();
    assert!(shown > 0, "{step:?}");
    match step.technique.what_if_depth() {
        Some(bound) => {
            let depth = step.depth.expect("a what-if has a depth");
            assert!(depth <= bound, "{step:?}");
            // One assumed side, and the mark it turns out to have.
            assert_eq!(focus.sides, sides, "{step:?}");
            assert_eq!(sides.len(), 1, "{step:?}");
        }
        None => assert_eq!(step.depth, None, "{step:?}"),
    }
    let fits = match (step.technique, step.kind) {
        (Technique::Count, Some(kind)) => {
            assert_eq!(focus.clues.len(), 1, "{step:?}");
            matches!(
                (kind, &puzzle.clues[focus.clues[0]]),
                (SubKind::Wall, Clue::Wall { .. })
                    | (SubKind::Post, Clue::Post { .. })
                    | (SubKind::Arrow, Clue::Arrow { .. })
                    | (SubKind::Count, Clue::Count { .. })
                    | (SubKind::LineCount, Clue::LineCount { .. })
                    | (
                        SubKind::LakeOutline | SubKind::LakeInterior,
                        Clue::Lake { .. }
                    )
            )
        }
        (Technique::Flow | Technique::InsideOutside | Technique::CornerAudit, Some(kind)) => {
            matches!(kind, SubKind::Bank | SubKind::OneWay)
        }
        // The clues a region step rests on: the lake itself, and for a band
        // at most the line counts of the two grid lines along it.
        (Technique::ColourCount, Some(SubKind::Lake)) => {
            assert_eq!(focus.clues.len(), 1, "{step:?}");
            matches!(puzzle.clues[focus.clues[0]], Clue::Lake { .. })
        }
        (Technique::ColourCount, Some(SubKind::Band)) => {
            assert!(focus.clues.len() <= 2, "{step:?}");
            let line_count = |&clue: &usize| matches!(puzzle.clues[clue], Clue::LineCount { .. });
            focus.clues.iter().all(line_count)
        }
        (Technique::ColourCount, Some(kind)) => {
            assert!(focus.clues.is_empty(), "{step:?}");
            matches!(kind, SubKind::Rectangle | SubKind::Cut)
        }
        (
            Technique::Count
            | Technique::Flow
            | Technique::InsideOutside
            | Technique::CornerAudit
            | Technique::ColourCount,
            None,
        ) => false,
        (_, kind) => kind.is_none(),
    };
    assert!(fits, "{step:?}");
}

fn json(puzzle: &Puzzle) -> String {
    serde_json::to_string(puzzle).expect("a puzzle serializes")
}

/// A trace and the bulk path from `marks` under one cap: they agree, they
/// solve only what has one solution left, the trace keeps to every solution
/// that agrees with the marks, and the hint is its first step.
fn check_position(puzzle: &Puzzle, marks: &[Mark], solutions: &[&Loop], rng: &mut Rng64) {
    let cap = match rng.index(3) {
        0 => PRESETS[rng.index(PRESETS.len())].cap,
        1 => Cap::through(LADDER[rng.index(LADDER.len())].technique),
        _ => random_cap(rng),
    };
    let context = || format!("{cap:?} on {}\nmarks: {marks:?}", json(puzzle));
    let agreeing: Vec<&&Loop> = solutions.iter().filter(|lp| agrees(lp, marks)).collect();
    let result = trace_from(puzzle, marks, cap);
    assert_eq!(
        solvable_from(puzzle, marks, cap),
        result.solved,
        "solvable_from and trace_from disagree under {}",
        context()
    );
    if result.solved {
        assert_eq!(agreeing.len(), 1, "{}", context());
    }
    if !agreeing.is_empty() {
        assert_ne!(result.outcome, Outcome::Contradiction, "{}", context());
    }
    for solution in &agreeing {
        assert!(agrees(solution, &result.marks), "{}", context());
    }
    match next_step(puzzle, marks, cap) {
        Ok(hint) => assert_eq!(hint.as_ref(), result.steps.first(), "{}", context()),
        Err(_) => assert!(agreeing.is_empty(), "{}", context()),
    }
}

/// A puzzle on a random board: clues that one loop satisfies, in some
/// puzzles with a few of another loop.
fn random_puzzle(n: usize, rng: &mut Rng64) -> (Puzzle, Vec<Loop>, Loop) {
    let (blocked, loops) = random_board(n, rng);
    let first = loops[rng.index(loops.len())].clone();
    let mut puzzle = Puzzle::new(n, blocked);
    let density = [n / 2, n, 2 * n, 4 * n][rng.index(4)];
    for _ in 0..rng.index(density + 1) {
        puzzle.clues.push(random_clue(&first, rng));
    }
    if rng.chance(1, 5) {
        let second = &loops[rng.index(loops.len())];
        for _ in 0..1 + rng.index(3) {
            puzzle.clues.push(random_clue(second, rng));
        }
        rng.shuffle(&mut puzzle.clues);
    }
    (puzzle, loops, first)
}

/// Checks every technique alone on `puzzles` random puzzles of size `n`, at
/// several mark sets each. Returns the steps per technique and the numbers of
/// puzzles without a solution, with one and with several.
fn soundness(seed: u64, n: usize, puzzles: usize) -> (Vec<usize>, [usize; 3]) {
    let mut rng = Rng64::new(seed);
    let mut fired = vec![0; Technique::COUNT];
    let mut kinds = [0usize; 3];
    for _ in 0..puzzles {
        let (puzzle, loops, first) = random_puzzle(n, &mut rng);
        let solutions: Vec<&Loop> = loops
            .iter()
            .filter(|lp| lp.satisfies_all(&puzzle))
            .collect();
        kinds[solutions.len().min(2)] += 1;
        let none = vec![Mark::Unknown; puzzle.grid().n_sides()];
        check_techniques(&puzzle, &none, &solutions, &mut fired);
        for round in 0..5 {
            let source = if solutions.is_empty() || round == 4 {
                &first
            } else {
                solutions[rng.index(solutions.len())]
            };
            let mut marks = reveal(source, &mut rng);
            if round == 3 {
                // Where a trace under some cap stops, from these marks.
                let cap = random_cap(&mut rng);
                marks = trace_from(&puzzle, &marks, cap).marks;
            }
            check_techniques(&puzzle, &marks, &solutions, &mut fired);
            check_position(&puzzle, &marks, &solutions, &mut rng);
        }
    }
    (fired, kinds)
}

#[test]
fn every_technique_is_sound_on_tiny_boards() {
    // 2x2 and 3x3 boards have few loops; all their puzzles are odd cases.
    soundness(201, 2, 300);
    soundness(301, 3, 1500);
}

#[test]
fn every_technique_is_sound_on_4x4_boards() {
    let (fired, kinds) = soundness(401, 4, 1500);
    assert!(kinds.iter().all(|&count| count > 0), "{kinds:?}");
    for entry in &LADDER {
        assert!(
            fired[entry.technique.index()] > 0,
            "{} never fired",
            entry.id
        );
    }
}

#[test]
fn every_technique_is_sound_on_5x5_boards() {
    let (_, kinds) = soundness(501, 5, 700);
    assert!(kinds.iter().all(|&count| count > 0), "{kinds:?}");
}

#[test]
fn every_technique_is_sound_on_6x6_boards() {
    let (fired, kinds) = soundness(601, 6, 500);
    assert!(kinds.iter().all(|&count| count > 0), "{kinds:?}");
    for entry in &LADDER {
        assert!(
            fired[entry.technique.index()] > 0,
            "{} never fired",
            entry.id
        );
    }
}

#[test]
#[ignore = "a larger sample of the same checks; several minutes"]
fn every_technique_is_sound_on_many_boards() {
    for seed in 0..6 {
        soundness(20_000 + seed, 2, 500);
        soundness(30_000 + seed, 3, 4000);
        soundness(40_000 + seed, 4, 4000);
        soundness(50_000 + seed, 5, 2500);
        soundness(60_000 + seed, 6, 2000);
    }
}

// ----- traces against the bulk path -----

/// Removes clues in random order while `keep` holds.
fn thin(puzzle: &mut Puzzle, rng: &mut Rng64, keep: impl Fn(&Puzzle) -> bool) {
    let mut order: Vec<usize> = (0..puzzle.clues.len()).collect();
    rng.shuffle(&mut order);
    let mut alive = vec![true; order.len()];
    let all = std::mem::take(&mut puzzle.clues);
    let pick = |alive: &[bool]| -> Vec<Clue> {
        (0..all.len())
            .filter(|&i| alive[i])
            .map(|i| all[i].clone())
            .collect()
    };
    for index in order {
        alive[index] = false;
        puzzle.clues = pick(&alive);
        if !keep(puzzle) {
            alive[index] = true;
        }
    }
    puzzle.clues = pick(&alive);
}

fn caps_to_check(rng: &mut Rng64, random: usize) -> Vec<Cap> {
    let mut caps: Vec<Cap> = LADDER
        .iter()
        .map(|entry| Cap::through(entry.technique))
        .collect();
    caps.extend(PRESETS.iter().map(|preset| preset.cap));
    caps.extend((0..random).map(|_| random_cap(rng)));
    caps
}

/// `solvable`, `closure`, `trace` and `rating` on one puzzle, for the ladder
/// positions, the presets and `random` random caps. `solutions` are all the
/// solutions of the puzzle.
fn check_consistency(puzzle: &Puzzle, solutions: &[&Loop], rng: &mut Rng64, random: usize) {
    let context = || json(puzzle);
    let mut solved_before = false;
    let mut lowest = None;
    for (index, cap) in caps_to_check(rng, random).into_iter().enumerate() {
        let result = trace(puzzle, cap);
        assert_eq!(result, trace(puzzle, cap), "{cap:?} on {}", context());
        assert_eq!(
            solvable(puzzle, cap),
            result.solved,
            "solvable and trace disagree under {cap:?} on {}",
            context()
        );
        assert_eq!(result.solved, result.outcome == Outcome::Solved);
        if result.solved {
            assert_eq!(solutions.len(), 1, "{cap:?} solves {}", context());
        }
        // The bulk path reaches the marks of the trace, and sees a
        // contradiction exactly where the trace sees one: under every cap,
        // and also where there is no solution and anything may be derived.
        let reached = (result.outcome != Outcome::Contradiction).then_some(&result.marks);
        assert_eq!(
            closure(puzzle, cap).as_ref(),
            reached,
            "closure and trace disagree under {cap:?} on {}",
            context()
        );
        if solutions.is_empty() {
            assert!(!result.solved);
        } else {
            // A puzzle with a solution: no contradiction and only marks that
            // hold in every solution.
            assert_ne!(
                result.outcome,
                Outcome::Contradiction,
                "{cap:?} on {}",
                context()
            );
            for solution in solutions {
                assert!(agrees(solution, &result.marks), "{cap:?} on {}", context());
            }
        }
        for step in &result.steps {
            assert!(cap.contains(step.technique), "{cap:?} on {}", context());
            check_form(puzzle, step);
            // A what-if belongs to the lowest technique of the cap that looks
            // as deep as it is.
            if let Some(depth) = step.depth {
                let owner = cap
                    .techniques()
                    .find(|t| t.what_if_depth().is_some_and(|bound| bound >= depth));
                assert_eq!(owner, Some(step.technique), "{cap:?} on {}", context());
            }
        }
        if index < LADDER.len() {
            assert!(
                result.solved || !solved_before,
                "{cap:?} solves less than the position before it on {}",
                context()
            );
            solved_before = result.solved;
            if result.solved && lowest.is_none() {
                lowest = Some(LADDER[index].technique);
            }
        }
    }
    assert_eq!(rating(puzzle), lowest, "{}", context());
    if let Some(lowest) = lowest {
        // A trace never reaches above the rating. A puzzle that its givens
        // decide has no step at all and the first position as its rating.
        let highest = trace(puzzle, Cap::FULL).highest;
        assert_eq!(
            highest.unwrap_or(LADDER[0].technique),
            lowest,
            "{}",
            context()
        );
    }
    let by_preset: Vec<bool> = PRESETS.iter().map(|p| solvable(puzzle, p.cap)).collect();
    assert!(
        by_preset.windows(2).all(|pair| pair[1] || !pair[0]),
        "{}",
        context()
    );
}

/// From marks that agree with a solution: the bulk path and the trace agree,
/// and more marks never solve less.
fn check_from_marks(puzzle: &Puzzle, solution: &Loop, unique: bool, rng: &mut Rng64) {
    let marks = reveal(solution, rng);
    for cap in caps_to_check(rng, 4) {
        let result = trace_from(puzzle, &marks, cap);
        assert_eq!(
            solvable_from(puzzle, &marks, cap),
            result.solved,
            "solvable_from and trace_from disagree under {cap:?} on {}\nmarks: {marks:?}",
            json(puzzle)
        );
        assert_ne!(result.outcome, Outcome::Contradiction);
        // Without "full-cell" the paths are not kept exact and more marks
        // may derive less; the crate documents that.
        if unique && cap.contains(Technique::FullCell) && solvable(puzzle, cap) {
            assert!(
                result.solved,
                "more marks solve less under {cap:?} on {}\nmarks: {marks:?}",
                json(puzzle)
            );
        }
        // The hint is the first step of such a trace.
        let hint = next_step(puzzle, &marks, cap).expect("the marks agree with a solution");
        assert_eq!(hint.as_ref(), result.steps.first(), "{cap:?}");
    }
}

/// More clues that the solution satisfies never solve less, under the ladder
/// positions and the presets.
fn check_more_clues(puzzle: &Puzzle, solution: &Loop, rng: &mut Rng64) {
    let mut more = puzzle.clone();
    for _ in 0..1 + rng.index(3) {
        let at = rng.index(more.clues.len() + 1);
        more.clues.insert(at, random_clue(solution, rng));
    }
    for cap in caps_to_check(rng, 0) {
        if solvable(puzzle, cap) {
            assert!(
                solvable(&more, cap),
                "more clues solve less under {cap:?}: {} and {}",
                json(puzzle),
                json(&more)
            );
        }
    }
}

/// Puzzles with one solution, thinned in several ways, and a few with more.
fn consistency(seed: u64, n: usize, puzzles: usize) -> [usize; 3] {
    let mut rng = Rng64::new(seed);
    let mut kinds = [0usize; 3];
    for index in 0..puzzles {
        let (blocked, loops) = random_board(n, &mut rng);
        let lp = loops[rng.index(loops.len())].clone();
        let mut puzzle = Puzzle::new(n, blocked);
        let count = |puzzle: &Puzzle| loops.iter().filter(|l| l.satisfies_all(puzzle)).count();
        // Enough clues for a single solution, as a rule.
        for _ in 0..6 * n {
            puzzle.clues.push(random_clue(&lp, &mut rng));
        }
        while count(&puzzle) > 1 {
            puzzle.clues.push(random_clue(&lp, &mut rng));
        }
        match index % 6 {
            0 => {}
            1 => thin(&mut puzzle, &mut rng, |p| count(p) == 1),
            2 => thin(&mut puzzle, &mut rng, |p| solvable(p, Cap::FULL)),
            3 => {
                let cap = PRESETS[rng.index(PRESETS.len())].cap;
                thin(&mut puzzle, &mut rng, |p| solvable(p, cap));
            }
            4 => {
                let cap = Cap::through(LADDER[rng.index(LADDER.len())].technique);
                thin(&mut puzzle, &mut rng, |p| solvable(p, cap));
            }
            _ => {
                // Too few clues, as a rule.
                puzzle.clues.truncate(rng.index(2 * n));
            }
        }
        let solutions: Vec<&Loop> = loops.iter().filter(|l| l.satisfies_all(&puzzle)).collect();
        kinds[solutions.len().min(2)] += 1;
        check_consistency(&puzzle, &solutions, &mut rng, 6);
        check_from_marks(&puzzle, &lp, solutions.len() == 1, &mut rng);
        if solutions.len() == 1 {
            check_more_clues(&puzzle, &lp, &mut rng);
        }
    }
    kinds
}

#[test]
fn solvable_and_trace_agree_on_small_boards() {
    consistency(302, 3, 150);
    let kinds = consistency(402, 4, 300);
    assert!(kinds[1] > 0 && kinds[2] > 0, "{kinds:?}");
    consistency(502, 5, 120);
    let kinds = consistency(602, 6, 100);
    assert!(kinds[1] > 0 && kinds[2] > 0, "{kinds:?}");
}

#[test]
#[ignore = "a larger sample of the same checks; several minutes"]
fn solvable_and_trace_agree_on_many_small_boards() {
    for seed in 0..5 {
        consistency(3_000 + seed, 3, 1500);
        consistency(4_000 + seed, 4, 3000);
        consistency(5_000 + seed, 5, 1200);
        consistency(6_000 + seed, 6, 1000);
    }
}

// ----- odd puzzles -----

/// Blocked cells without any regard for loops, up to a board without open
/// cells.
fn wild_blocked(n: usize, rng: &mut Rng64) -> Vec<bool> {
    let share = rng.index(6) as u64;
    (0..n * n).map(|_| rng.chance(share, 5)).collect()
}

/// A clue that no loop was asked about: any kind at any place with any
/// number. Arrows may point off the board or at a blocked cell, lakes may
/// repeat cells, hold blocked ones, fall apart or be empty, counts may ask
/// for more sides than they have.
fn wild_clue(puzzle: &Puzzle, rng: &mut Rng64) -> Clue {
    let grid = puzzle.grid();
    let n = puzzle.n;
    match rng.index(8) {
        0 => Clue::Wall {
            side: rng.index(grid.n_sides()),
        },
        1 => Clue::Post {
            point: rng.index(grid.n_points()),
            n: rng.index(6) as u8,
        },
        2 => Clue::OneWay {
            side: rng.index(grid.n_sides()),
            forward: rng.chance(1, 2),
        },
        3 => Clue::Arrow {
            cell: rng.index(grid.n_cells()),
            dir: Dir::ALL[rng.index(4)],
        },
        4 => Clue::LineCount {
            vertical: rng.chance(1, 2),
            index: 1 + rng.index(n - 1),
            n: rng.index(n + 2) as u8,
        },
        5 => Clue::Count {
            sides: (0..rng.index(5))
                .map(|_| rng.index(grid.n_sides()))
                .collect(),
            n: rng.index(4) as u8,
        },
        _ => Clue::Lake {
            cells: (0..rng.index(6))
                .map(|_| rng.index(grid.n_cells()))
                .collect(),
        },
    }
}

/// Puzzles on any board, with clues of a loop (where the board has one) and
/// clues of none: the techniques, the traces and the bulk path on them.
/// Returns the numbers of puzzles without a solution, with one and with
/// several.
fn wild(seed: u64, n: usize, puzzles: usize) -> [usize; 3] {
    let mut rng = Rng64::new(seed);
    let mut fired = vec![0; Technique::COUNT];
    let mut kinds = [0usize; 3];
    for _ in 0..puzzles {
        let blocked = if rng.chance(1, 2) {
            wild_blocked(n, &mut rng)
        } else {
            random_blocked(n, &mut rng)
        };
        let loops = loops_of(n, &blocked);
        let mut puzzle = Puzzle::new(n, blocked);
        if !loops.is_empty() {
            let lp = &loops[rng.index(loops.len())];
            for _ in 0..rng.index(2 * n + 1) {
                puzzle.clues.push(random_clue(lp, &mut rng));
            }
        }
        for _ in 0..rng.index(4) {
            let clue = wild_clue(&puzzle, &mut rng);
            puzzle.clues.push(clue);
        }
        rng.shuffle(&mut puzzle.clues);
        let solutions: Vec<&Loop> = loops
            .iter()
            .filter(|lp| lp.satisfies_all(&puzzle))
            .collect();
        kinds[solutions.len().min(2)] += 1;
        let none = vec![Mark::Unknown; puzzle.grid().n_sides()];
        check_techniques(&puzzle, &none, &solutions, &mut fired);
        if !loops.is_empty() {
            let marks = reveal(&loops[rng.index(loops.len())], &mut rng);
            check_techniques(&puzzle, &marks, &solutions, &mut fired);
            for cap in caps_to_check(&mut rng, 2) {
                let result = trace_from(&puzzle, &marks, cap);
                assert_eq!(
                    solvable_from(&puzzle, &marks, cap),
                    result.solved,
                    "solvable_from and trace_from disagree under {cap:?} on {}\nmarks: {marks:?}",
                    json(&puzzle)
                );
                if result.solved {
                    assert_eq!(solutions.iter().filter(|lp| agrees(lp, &marks)).count(), 1);
                }
            }
        }
        check_consistency(&puzzle, &solutions, &mut rng, 4);
    }
    kinds
}

#[test]
fn odd_puzzles_are_handled() {
    for (seed, n, puzzles) in [(211, 2, 300), (311, 3, 500), (411, 4, 300)] {
        let kinds = wild(seed, n, puzzles);
        assert!(kinds[0] > 0 && kinds[1] > 0, "{n}: {kinds:?}");
    }
}

#[test]
#[ignore = "a larger sample of the same checks; a few minutes"]
fn many_odd_puzzles_are_handled() {
    for seed in 0..4 {
        wild(21_000 + seed, 2, 2000);
        wild(31_000 + seed, 3, 4000);
        wild(41_000 + seed, 4, 3000);
        wild(51_000 + seed, 5, 600);
    }
}

// ----- large boards -----

/// A loop on a board of any size with a few blocked cells.
fn sampled_loop(n: usize, rng: &mut Rng64) -> Loop {
    loop {
        // The number of blocked cells has the parity of the board.
        let blocked = n % 2 + 2 * rng.index(n / 2 + 1);
        if let Some(lp) = sample_board(n, blocked, rng) {
            return lp;
        }
    }
}

/// A puzzle of clues that a sampled loop satisfies.
fn sampled_puzzle(n: usize, rng: &mut Rng64) -> (Puzzle, Loop) {
    let lp = sampled_loop(n, rng);
    let mut puzzle = Puzzle::new(n, lp.blocked.clone());
    let density = [n, 2 * n, 4 * n, 8 * n][rng.index(4)];
    for _ in 0..rng.index(density + 1) {
        puzzle.clues.push(random_clue(&lp, rng));
    }
    (puzzle, lp)
}

/// Every solution of `puzzle` that agrees with `marks`, by listing the loops
/// of the board that respect the givens and the marks; `None` if there are
/// more than `limit` such loops.
fn agreeing_solutions(puzzle: &Puzzle, marks: &[Mark], limit: u128) -> Option<Vec<Loop>> {
    let mut board = Board::with_blocked(puzzle.n, puzzle.blocked.clone());
    for (side, (&given, &mark)) in givens(puzzle).iter().zip(marks).enumerate() {
        board.forbidden[side] = given == Mark::Cross || mark == Mark::Cross;
        board.forced[side] = given == Mark::Line || mark == Mark::Line;
    }
    let table = LoopTable::new(&board);
    (table.count() <= limit).then(|| {
        (0..table.count())
            .map(|index| table.nth(index))
            .filter(|lp| lp.satisfies_all(puzzle))
            .collect()
    })
}

/// The marks of a trace after its first `steps` steps, givens left out.
fn marks_after(puzzle: &Puzzle, steps: &[Step]) -> Vec<Mark> {
    let mut marks = vec![Mark::Unknown; puzzle.grid().n_sides()];
    for step in steps {
        for deduction in &step.marks {
            marks[deduction.side] = deduction.mark;
        }
    }
    marks
}

/// Every technique alone on sampled puzzles of size `n`, at marks where few
/// enough loops are left to list them all: part of the solution, where a
/// trace stops, and part of the way along a trace.
fn large_soundness(seed: u64, n: usize, puzzles: usize) -> Vec<usize> {
    let mut rng = Rng64::new(seed);
    let mut fired = vec![0; Technique::COUNT];
    let mut checked = 0;
    for _ in 0..puzzles {
        let (puzzle, lp) = sampled_puzzle(n, &mut rng);
        for round in 0..6 {
            let marks = match round {
                0 | 1 => {
                    let mut marks = reveal(&lp, &mut rng);
                    // Add walls of the solution until the loops can be listed.
                    for (mark, &line) in marks.iter_mut().zip(&lp.lines) {
                        if !line && rng.chance(1, 2) {
                            *mark = Mark::Cross;
                        }
                    }
                    marks
                }
                2 | 3 => {
                    let cap = if round == 2 {
                        random_cap(&mut rng)
                    } else {
                        Cap::through(LADDER[rng.index(LADDER.len())].technique)
                    };
                    trace_from(&puzzle, &reveal(&lp, &mut rng), cap).marks
                }
                _ => {
                    let steps = trace(&puzzle, Cap::FULL).steps;
                    let keep = steps.len() * (2 + rng.index(3)) / 5;
                    marks_after(&puzzle, &steps[..keep])
                }
            };
            let Some(agreeing) = agreeing_solutions(&puzzle, &marks, 20_000) else {
                continue;
            };
            assert!(!agreeing.is_empty(), "the marks are those of a solution");
            let agreeing: Vec<&Loop> = agreeing.iter().collect();
            check_techniques(&puzzle, &marks, &agreeing, &mut fired);
            check_position(&puzzle, &marks, &agreeing, &mut rng);
            checked += 1;
        }
    }
    assert!(
        checked >= puzzles,
        "{checked} mark sets on {puzzles} puzzles"
    );
    fired
}

#[test]
fn every_technique_is_sound_on_large_boards() {
    let mut fired = [0; Technique::COUNT];
    for (seed, n, puzzles) in [(701, 7, 40), (801, 8, 40), (1001, 10, 12)] {
        for (total, count) in fired.iter_mut().zip(large_soundness(seed, n, puzzles)) {
            *total += count;
        }
    }
    for entry in &LADDER {
        assert!(
            fired[entry.technique.index()] > 0,
            "{} never fired",
            entry.id
        );
    }
}

#[test]
#[ignore = "a larger sample of the same checks; several minutes"]
fn every_technique_is_sound_on_many_large_boards() {
    for seed in 0..3 {
        large_soundness(70_000 + seed, 7, 400);
        large_soundness(80_000 + seed, 8, 400);
        large_soundness(90_000 + seed, 9, 200);
        large_soundness(100_000 + seed, 10, 150);
        large_soundness(120_000 + seed, 12, 40);
    }
}

/// Up to three solutions of a puzzle, from the exact solver of the engine.
fn some_solutions(puzzle: &Puzzle) -> Vec<Loop> {
    lab_engine::solve(puzzle, 3).loops
}

/// Sampled puzzles of size `n`, thinned in several ways: traces against the
/// bulk path, and the ladder against the tiers of the engine.
fn large_consistency(seed: u64, n: usize, puzzles: usize) {
    let mut rng = Rng64::new(seed);
    for index in 0..puzzles {
        let lp = sampled_loop(n, &mut rng);
        let mut puzzle = Puzzle::new(n, lp.blocked.clone());
        for _ in 0..8 * n {
            puzzle.clues.push(random_clue(&lp, &mut rng));
        }
        match index % 6 {
            0 => {}
            1 => thin(&mut puzzle, &mut rng, |p| solvable(p, Cap::FULL)),
            2 => {
                let cap = PRESETS[rng.index(PRESETS.len())].cap;
                thin(&mut puzzle, &mut rng, |p| solvable(p, cap));
            }
            3 => {
                let cap = Cap::through(LADDER[rng.index(LADDER.len())].technique);
                thin(&mut puzzle, &mut rng, |p| solvable(p, cap));
            }
            4 => {
                let depth = [None, Some(1), Some(2), Some(4)][rng.index(4)];
                thin(&mut puzzle, &mut rng, |p| {
                    agnostic::solvable_within(p, Rules::ALL, depth)
                });
            }
            _ => puzzle.clues.truncate(rng.index(4 * n)),
        }
        let solutions = some_solutions(&puzzle);
        assert!(!solutions.is_empty(), "{}", json(&puzzle));
        let solutions: Vec<&Loop> = solutions.iter().collect();
        check_consistency(&puzzle, &solutions, &mut rng, 3);
        check_from_marks(&puzzle, &lp, solutions.len() == 1, &mut rng);
        if solutions.len() == 1 {
            check_more_clues(&puzzle, &lp, &mut rng);
        }
        check_tiers(&puzzle);
    }
}

/// What the engine solves within a what-if depth, the ladder solves under
/// the cap of that depth.
fn check_tiers(puzzle: &Puzzle) {
    let pairs = [
        (None, Technique::CornerAudit),
        (Some(1), Technique::WhatIf1),
        (Some(2), Technique::WhatIf2),
        (Some(4), Technique::WhatIf4),
        (Some(agnostic::UNBOUNDED), Technique::WhatIfDeep),
    ];
    for (depth, technique) in pairs {
        if agnostic::solvable_within(puzzle, Rules::ALL, depth) {
            assert!(
                solvable(puzzle, technique),
                "the engine solves it within {depth:?}, {technique} does not: {}",
                json(puzzle)
            );
        }
    }
}

#[test]
fn solvable_and_trace_agree_on_large_boards() {
    large_consistency(702, 7, 18);
    large_consistency(802, 8, 12);
    large_consistency(1002, 10, 6);
}

#[test]
#[ignore = "a larger sample of the same checks; several minutes"]
fn solvable_and_trace_agree_on_many_large_boards() {
    for seed in 0..3 {
        large_consistency(7_000 + seed, 7, 240);
        large_consistency(8_000 + seed, 8, 180);
        large_consistency(9_000 + seed, 9, 90);
        large_consistency(10_000 + seed, 10, 60);
        large_consistency(12_000 + seed, 12, 18);
    }
}

#[test]
fn the_ladder_solves_what_the_engine_tiers_solve() {
    let mut rng = Rng64::new(909);
    for n in [3, 4, 5, 6] {
        for index in 0..60 {
            let (blocked, loops) = random_board(n, &mut rng);
            let lp = &loops[rng.index(loops.len())];
            let mut puzzle = Puzzle::new(n, blocked);
            for _ in 0..6 * n {
                puzzle.clues.push(random_clue(lp, &mut rng));
            }
            let depth = [None, Some(1), Some(2), Some(4), Some(agnostic::UNBOUNDED)][index % 5];
            thin(&mut puzzle, &mut rng, |p| {
                agnostic::solvable_within(p, Rules::ALL, depth)
            });
            check_tiers(&puzzle);
        }
    }
}

// ----- the largest boards -----

/// Clues that `lp` satisfies, enough of them for exactly one solution by the
/// count of the exact solver of the engine.
fn unique_puzzle(lp: &Loop, rng: &mut Rng64) -> Puzzle {
    let mut puzzle = Puzzle::new(lp.n, lp.blocked.clone());
    loop {
        for _ in 0..4 * lp.n {
            puzzle.clues.push(random_clue(lp, rng));
        }
        if lab_engine::solve(&puzzle, 2).loops.len() == 1 {
            return puzzle;
        }
    }
}

/// Boards too large to list their loops, up to the largest size a grid can
/// have: on puzzles with one solution every technique alone keeps to it, at
/// random marks and where traces stop, and the traces agree with the bulk
/// path. Sampling a board of this size takes long, the longer the fewer
/// cells are blocked, so each of the `boards` has `n` blocked cells and
/// carries several puzzles. Returns the steps per technique.
fn largest_boards(seed: u64, n: usize, boards: usize, puzzles: usize) -> Vec<usize> {
    let mut rng = Rng64::new(seed);
    let mut fired = vec![0; Technique::COUNT];
    for _ in 0..boards {
        let lp = loop {
            if let Some(lp) = sample_board(n, n, &mut rng) {
                break lp;
            }
        };
        for index in 0..puzzles {
            let mut puzzle = unique_puzzle(&lp, &mut rng);
            if index % 2 == 1 {
                thin(&mut puzzle, &mut rng, |p| solvable(p, Cap::FULL));
            }
            let solutions = [&lp];
            let none = vec![Mark::Unknown; puzzle.grid().n_sides()];
            check_techniques(&puzzle, &none, &solutions, &mut fired);
            for round in 0..4 {
                let mut marks = reveal(&lp, &mut rng);
                if round % 2 == 1 {
                    marks = trace_from(&puzzle, &marks, random_cap(&mut rng)).marks;
                }
                check_techniques(&puzzle, &marks, &solutions, &mut fired);
                check_position(&puzzle, &marks, &solutions, &mut rng);
            }
            check_consistency(&puzzle, &solutions, &mut rng, 2);
        }
    }
    fired
}

#[test]
fn every_technique_is_sound_on_the_largest_boards() {
    let mut fired = largest_boards(1301, 13, 2, 4);
    for (total, count) in fired.iter_mut().zip(largest_boards(1601, 16, 1, 6)) {
        *total += count;
    }
    let silent = fired.iter().filter(|&&count| count == 0).count();
    assert!(silent <= 2, "{fired:?}");
}

#[test]
#[ignore = "a larger sample of the same checks; several minutes"]
fn every_technique_is_sound_on_many_of_the_largest_boards() {
    for (seed, n) in [(13_000, 13), (14_000, 14), (15_000, 15), (16_000, 16)] {
        largest_boards(seed, n, 6, 10);
    }
}

// ----- the bulk path keeps nothing between calls -----

/// The answers of the bulk path do not depend on what the thread was asked
/// before: a run over puzzles of mixed sizes gives what a fresh thread gives
/// for each of them.
#[test]
fn the_bulk_path_does_not_remember_earlier_puzzles() {
    let mut rng = Rng64::new(1717);
    let mut jobs: Vec<(Puzzle, Vec<Mark>, Cap)> = Vec::new();
    for index in 0..150 {
        let n = [2, 3, 4, 5, 6, 8, 4, 7, 3, 10][index % 10];
        let (puzzle, lp) = if n <= 5 {
            let (puzzle, _, first) = random_puzzle(n, &mut rng);
            (puzzle, first)
        } else {
            sampled_puzzle(n, &mut rng)
        };
        let marks = reveal(&lp, &mut rng);
        let cap = match rng.index(3) {
            0 => PRESETS[rng.index(PRESETS.len())].cap,
            1 => Cap::through(LADDER[rng.index(LADDER.len())].technique),
            _ => random_cap(&mut rng),
        };
        jobs.push((puzzle, marks, cap));
    }
    type Answer = (bool, bool, Option<Vec<Mark>>, Option<Technique>);
    fn answer(puzzle: &Puzzle, marks: &[Mark], cap: Cap) -> Answer {
        (
            solvable(puzzle, cap),
            solvable_from(puzzle, marks, cap),
            closure(puzzle, cap),
            // The whole ladder is slow on large boards with few clues.
            (puzzle.n <= 7).then(|| rating(puzzle)).flatten(),
        )
    }
    let reused: Vec<Answer> = jobs
        .iter()
        .map(|(puzzle, marks, cap)| answer(puzzle, marks, *cap))
        .collect();
    for ((puzzle, marks, cap), reused) in jobs.into_iter().zip(reused) {
        let context = format!("{cap:?} on {}", json(&puzzle));
        let fresh = std::thread::spawn(move || answer(&puzzle, &marks, cap))
            .join()
            .expect("the bulk path does not panic");
        assert_eq!(fresh, reused, "{context}");
    }
}

// ----- defects the audit found -----

/// A loop that is closed before every cell is on it leaves no solution. The
/// techniques that follow the paths have to say so in a trace, as the rules
/// of the engine do on the bulk path.
#[test]
fn a_loop_closed_too_early_is_a_contradiction() {
    // No line crosses the grid line under the second row, so the two top
    // rows can only hold a loop of their own, and forced moves close it.
    let n = 6;
    let mut puzzle = Puzzle::new(n, vec![false; n * n]);
    puzzle.clues.push(Clue::LineCount {
        vertical: false,
        index: 2,
        n: 0,
    });
    let solutions = loops_of(n, &puzzle.blocked)
        .iter()
        .filter(|lp| lp.satisfies_all(&puzzle))
        .count();
    assert_eq!(solutions, 0);
    let caps = [
        Cap::through(Technique::Count),
        Cap::through(Technique::Junction),
        Cap::through(Technique::InsideOutside),
        Cap::through(Technique::TwoExits)
            .with(Technique::Count)
            .with(Technique::Junction),
        EASY.cap,
    ];
    for cap in caps {
        assert_eq!(
            trace(&puzzle, cap).outcome,
            Outcome::Contradiction,
            "{cap:?}"
        );
        assert_eq!(closure(&puzzle, cap), None, "{cap:?}");
        assert!(!solvable(&puzzle, cap), "{cap:?}");
    }

    // Marks a player might set: a loop round a 2x2 block of a larger board.
    let open = Puzzle::new(4, vec![false; 16]);
    let grid = open.grid();
    let mut marks = vec![Mark::Unknown; grid.n_sides()];
    let ring = [
        grid.v_side(0, 0),
        grid.v_side(1, 0),
        grid.h_side(0, 0),
        grid.h_side(0, 1),
    ];
    for side in ring {
        marks[side] = Mark::Line;
    }
    for technique in [Technique::EarlyLoop, Technique::Junction] {
        assert!(all_steps(&open, &marks, technique).is_err(), "{technique}");
    }
    // The same ring is the whole solution of a board with four open cells.
    let mut blocked = vec![true; 16];
    for cell in [0, 1, 4, 5] {
        blocked[cell] = false;
    }
    let small = Puzzle::new(4, blocked);
    for technique in [Technique::EarlyLoop, Technique::Junction] {
        assert_eq!(all_steps(&small, &marks, technique), Ok(Vec::new()));
    }
    // And a loop through every cell with undecided sides left is none.
    let whole = loops_of(4, &open.blocked).remove(0);
    let lines: Vec<Mark> = (0..grid.n_sides())
        .map(|side| {
            if whole.lines[side] {
                Mark::Line
            } else {
                Mark::Unknown
            }
        })
        .collect();
    for technique in [Technique::EarlyLoop, Technique::Junction] {
        assert_eq!(all_steps(&open, &lines, technique), Ok(Vec::new()));
    }
}

/// A puzzle whose givens decide every side has a trace without a step, so no
/// highest technique, and the first position of the ladder as its rating.
#[test]
fn a_puzzle_decided_by_its_givens_has_the_first_rating() {
    // The four arrows of the only loop of a 2x2 board, read clockwise.
    let mut puzzle = Puzzle::new(2, vec![false; 4]);
    for (cell, dir) in [(0, Dir::E), (1, Dir::S), (3, Dir::W), (2, Dir::N)] {
        puzzle.clues.push(Clue::Arrow { cell, dir });
    }
    assert_eq!(givens(&puzzle), [Mark::Line; 4]);
    let result = trace(&puzzle, Cap::FULL);
    assert!(result.solved && result.steps.is_empty());
    assert_eq!(result.highest, None);
    assert_eq!(rating(&puzzle), Some(LADDER[0].technique));
    assert!(solvable(&puzzle, Cap::NONE));
}

/// The bookkeeping of a trace for "corner-audit" also notices what
/// contradicts a technique that the cap leaves out, here a number that no
/// loop can meet under a cap without "count". `closure` promises the end of
/// the trace, so it has to report the same.
#[test]
fn the_bulk_path_sees_the_contradictions_of_a_trace_under_any_cap() {
    let mut puzzle = Puzzle::new(4, vec![false; 16]);
    // A point on the frame has a single side.
    let point = puzzle.grid().point(2, 4);
    puzzle.clues.push(Clue::Post { point, n: 3 });
    assert!(
        loops_of(4, &puzzle.blocked)
            .iter()
            .all(|lp| !lp.satisfies_all(&puzzle))
    );
    let cells = Cap::through(Technique::TwoExits);
    for cap in [
        cells.with(Technique::CornerAudit),
        cells.with(Technique::CornerAudit).with(Technique::Count),
        cells.with(Technique::BlockPatterns),
        Cap::through(Technique::CornerAudit),
    ] {
        assert_eq!(
            trace(&puzzle, cap).outcome,
            Outcome::Contradiction,
            "{cap:?}"
        );
        assert_eq!(closure(&puzzle, cap), None, "{cap:?}");
        assert!(!solvable(&puzzle, cap), "{cap:?}");
    }
    // No technique of these caps looks at the number, in a trace or in bulk.
    for cap in [cells, cells.with(Technique::InsideOutside)] {
        let result = trace(&puzzle, cap);
        assert_eq!(result.outcome, Outcome::Stuck, "{cap:?}");
        assert_eq!(closure(&puzzle, cap), Some(result.marks), "{cap:?}");
    }
}

/// A part of the board that only two sides join to the rest is entered by
/// one of them and left by the other. Under a cap with "colour-count" and
/// without "two-ways-in" a trace learns that from the colours of the part, as
/// the answer of its equations, and ends in a contradiction where they have
/// none. `closure` has to end there too; the bulk path, which draws the two
/// lines without a look at the colours, is not for such a cap.
#[test]
fn closure_ends_where_the_colours_behind_a_cut_of_two_sides_are_wrong() {
    // A wall with one step parts a 10x10 board: on its left the columns 0-3
    // of the rows 0-3 and the columns 0-5 of the rows below, as many dark as
    // light cells. Both parts are wide, so the cell rules find little in
    // them.
    let n = 10;
    let grid = Grid::new(n);
    let wall: Vec<SideId> = (0..4)
        .map(|r| grid.v_side(r, 3))
        .chain([grid.h_side(3, 4), grid.h_side(3, 5)])
        .chain((4..n).map(|r| grid.v_side(r, 5)))
        .collect();
    let is_left = |cell: CellId| {
        let (r, c) = grid.cell_rc(cell);
        c < if r < 4 { 4 } else { 6 }
    };
    let surplus: i32 = (0..n * n)
        .filter(|&cell| is_left(cell))
        .map(|cell| if grid.is_dark(cell) { 1 } else { -1 })
        .sum();
    assert_eq!(surplus, 0);
    let opens_on_dark = |door: SideId| {
        let (a, b) = grid.side_cells(door);
        grid.is_dark(if is_left(a) { a } else { b })
    };
    let with_doors = |doors: [SideId; 2]| {
        let mut puzzle = Puzzle::new(n, vec![false; n * n]);
        for &side in &wall {
            if !doors.contains(&side) {
                puzzle.clues.push(Clue::Wall { side });
            }
        }
        puzzle
    };
    // The clues are walls, so the solutions are the loops of the board that
    // keep to them.
    let none = vec![Mark::Unknown; grid.n_sides()];
    let has_solution = |puzzle: &Puzzle| agreeing_solutions(puzzle, &none, 0).is_none();
    let cells = Cap::through(Technique::TwoExits);
    let without = [
        cells.with(Technique::ColourCount),
        Cap::through(Technique::BlockPatterns).with(Technique::ColourCount),
        Cap::through(Technique::BlockPatterns)
            .with(Technique::ColourCount)
            .with(Technique::WidePatterns),
    ];

    // Two doors that open on dark cells of the left part ask for one more
    // dark than light cell in it: no loop passes both.
    let doors = [grid.v_side(3, 3), grid.v_side(7, 5)];
    assert!(doors.iter().all(|&door| opens_on_dark(door)));
    let puzzle = with_doors(doors);
    assert!(!has_solution(&puzzle));
    for cap in without {
        assert_eq!(
            trace(&puzzle, cap).outcome,
            Outcome::Contradiction,
            "{cap:?}"
        );
        assert_eq!(closure(&puzzle, cap), None, "{cap:?}");
        assert!(!solvable(&puzzle, cap), "{cap:?}");
    }

    // A dark and a light cell at the doors fit the part: the lines are drawn.
    let doors = [grid.v_side(3, 3), grid.v_side(8, 5)];
    assert!(opens_on_dark(doors[0]) && !opens_on_dark(doors[1]));
    let puzzle = with_doors(doors);
    assert!(has_solution(&puzzle));
    for cap in without {
        let result = trace(&puzzle, cap);
        assert_ne!(result.outcome, Outcome::Contradiction, "{cap:?}");
        for door in doors {
            assert_eq!(result.marks[door], Mark::Line, "{cap:?}");
        }
        assert_eq!(closure(&puzzle, cap), Some(result.marks), "{cap:?}");
    }

    // Wherever the two doors are, closure ends as the trace does; so it does
    // under the caps with "two-ways-in", which draws the lines without a look
    // at the colours, in a trace and in bulk.
    let with = [
        cells.with(Technique::TwoWaysIn),
        Cap::through(Technique::ColourCount),
    ];
    let mut refused = 0;
    for (at, &first) in wall.iter().enumerate() {
        for &second in &wall[at + 1..] {
            let puzzle = with_doors([first, second]);
            for cap in without.into_iter().chain(with) {
                let result = trace(&puzzle, cap);
                let stopped = result.outcome == Outcome::Contradiction;
                refused += usize::from(stopped);
                let end = (!stopped).then_some(result.marks);
                assert_eq!(closure(&puzzle, cap), end, "{cap:?} {first} {second}");
                assert_eq!(solvable(&puzzle, cap), result.solved, "{cap:?}");
            }
        }
    }
    assert!(refused > 0);
}

/// No loop crosses the three doors of a wall, and under the cell rules with
/// "colour-count" nothing says so. The colours of a lake cross two sides of
/// its middle cell and the cell rules then draw the last two doors, so that
/// "colour-count" finds the cut of the three doors decided when it comes back
/// to it, and a decided cut is not examined. The trace stops without a
/// verdict, and `closure` has to return its marks. The bulk path would look
/// at the cut between the crosses of the lake and the cell rules, at marks
/// that no trace passes, and refuse them; it is not for a cap that has
/// "colour-count" without "two-ways-in".
#[test]
fn closure_follows_the_trace_past_a_cut_it_no_longer_examines() {
    // The part left of the wall: two columns of the first row, four of the
    // rows 1-4 and six of the rows below.
    let n = 10;
    let grid = Grid::new(n);
    let is_left = |cell: CellId| {
        let (r, c) = grid.cell_rc(cell);
        c < match r {
            0 => 2,
            1..=4 => 4,
            _ => 6,
        }
    };
    let doors = [grid.h_side(0, 2), grid.v_side(3, 3), grid.v_side(4, 3)];
    let mut puzzle = Puzzle::new(n, vec![false; n * n]);
    for side in 0..grid.n_sides() {
        let (a, b) = grid.side_cells(side);
        if is_left(a) != is_left(b) && !doors.contains(&side) {
            puzzle.clues.push(Clue::Wall { side });
        }
    }
    assert_eq!(puzzle.clues.len(), 11);
    // A dark, a light and a dark cell in a row, through the second door.
    let lake = [grid.cell(3, 3), grid.cell(3, 4), grid.cell(3, 5)];
    assert!(grid.is_dark(lake[0]) && !grid.is_dark(lake[1]) && grid.is_dark(lake[2]));
    puzzle.clues.push(Clue::Lake {
        cells: lake.to_vec(),
    });

    let cells = Cap::through(Technique::TwoExits);
    let cap = cells.with(Technique::ColourCount);
    let result = trace(&puzzle, cap);
    assert_eq!(result.outcome, Outcome::Stuck);
    for door in doors {
        assert_eq!(result.marks[door], Mark::Line);
    }
    // Three lines through the wall: no loop agrees with these marks, so the
    // puzzle has no solution.
    let loops = agreeing_solutions(&puzzle, &result.marks, 0).map(|loops| loops.len());
    assert_eq!(loops, Some(0));
    assert_eq!(closure(&puzzle, cap), Some(result.marks));
    assert!(!solvable(&puzzle, cap));

    // The same under other caps, with and without "two-ways-in".
    let local = Cap::through(Technique::BlockPatterns);
    let mut stuck = 0;
    for cap in [
        cells.with(Technique::Count).with(Technique::ColourCount),
        local.with(Technique::ColourCount),
        cells.with(Technique::TwoWaysIn),
        cells
            .with(Technique::TwoWaysIn)
            .with(Technique::ColourCount),
        local
            .with(Technique::TwoWaysIn)
            .with(Technique::ColourCount),
        Cap::FULL,
    ] {
        let result = trace(&puzzle, cap);
        let stopped = result.outcome == Outcome::Contradiction;
        stuck += usize::from(result.outcome == Outcome::Stuck);
        assert_eq!(solvable(&puzzle, cap), result.solved, "{cap:?}");
        let end = (!stopped).then_some(result.marks);
        assert_eq!(closure(&puzzle, cap), end, "{cap:?}");
    }
    assert!(stuck > 0);
}

/// A loop alternates between dark and light cells all the way round, so a
/// board with more open cells of one colour has none. "colour-count" says so
/// before it looks at a region: on such a board the two sides of a cut do
/// not agree about the colours, and a trace and the bulk path, which meet
/// the cuts in a different order, would not always end alike.
#[test]
fn colour_count_refuses_a_board_with_more_cells_of_one_colour() {
    let cells = Cap::through(Technique::TwoExits);
    let coloured = [
        cells.with(Technique::ColourCount),
        Cap::through(Technique::BlockPatterns).with(Technique::ColourCount),
        Cap::through(Technique::ColourCount),
        Cap::FULL,
    ];
    let refused = |puzzle: &Puzzle| {
        for cap in coloured {
            assert_eq!(
                trace(puzzle, cap).outcome,
                Outcome::Contradiction,
                "{cap:?}"
            );
            assert_eq!(closure(puzzle, cap), None, "{cap:?}");
            assert!(!solvable(puzzle, cap), "{cap:?}");
        }
        assert_eq!(rating(puzzle), None);
    };

    // An open 7x7 board has 25 dark and 24 light cells. The other techniques
    // draw its four corners and stop.
    let n = 7;
    let puzzle = Puzzle::new(n, vec![false; n * n]);
    let none = vec![Mark::Unknown; puzzle.grid().n_sides()];
    let loops = agreeing_solutions(&puzzle, &none, 0).map(|loops| loops.len());
    assert_eq!(loops, Some(0));
    assert!(all_steps(&puzzle, &none, Technique::ColourCount).is_err());
    refused(&puzzle);
    let cap = Cap::through(Technique::TwoWaysIn);
    let result = trace(&puzzle, cap);
    assert_eq!(result.outcome, Outcome::Stuck);
    assert_eq!(closure(&puzzle, cap), Some(result.marks));

    // An 11x11 board, parted by a wall with two doors into 60 and 61 cells:
    // here a trace found the colours wrong at a cut of three sides with a
    // door among them, where the bulk path, having drawn the door first,
    // examined another cut in its stead and found nothing.
    let n = 11;
    let grid = Grid::new(n);
    let is_inside = |cell: CellId| {
        let (r, c) = grid.cell_rc(cell);
        r >= 4 && c >= 4 || r >= 1 && c >= 7
    };
    assert_eq!((0..n * n).filter(|&cell| is_inside(cell)).count(), 61);
    let doors = [grid.h_side(0, 10), grid.v_side(8, 3)];
    let mut puzzle = Puzzle::new(n, vec![false; n * n]);
    for side in 0..grid.n_sides() {
        let (a, b) = grid.side_cells(side);
        if is_inside(a) != is_inside(b) && !doors.contains(&side) {
            puzzle.clues.push(Clue::Wall { side });
        }
    }
    refused(&puzzle);
}

// ----- display strings -----

/// The colours of a region fix a difference, not two numbers: the two middle
/// cells of the top row of an open 4x4 board, one light and one dark, are
/// left through one line each by some loops and through two each by others.
/// The explanation of "colour-count" must not promise more.
#[test]
fn colour_count_is_explained_as_a_difference() {
    let n = 4;
    let grid = Grid::new(n);
    let (light, dark) = (grid.cell(0, 1), grid.cell(0, 2));
    assert!(!grid.is_dark(light) && grid.is_dark(dark));
    let out_of_light = [grid.v_side(0, 0), grid.h_side(0, 1)];
    let out_of_dark = [grid.v_side(0, 2), grid.h_side(0, 2)];
    let mut seen = Vec::new();
    for lp in loops_of(n, &vec![false; n * n]) {
        let leaving = (crossed(&lp, &out_of_dark), crossed(&lp, &out_of_light));
        assert_eq!(leaving.0, leaving.1, "as many dark as light cells");
        if !seen.contains(&leaving) {
            seen.push(leaving);
        }
    }
    seen.sort_unstable();
    assert_eq!(seen, [(1, 1), (2, 2)]);
    let text = Technique::ColourCount.explanation();
    assert!(text.en.contains("how many more lines"), "{}", text.en);
    assert!(text.ja.contains("何本多いか"), "{}", text.ja);
}

/// "flow" also puts a cross on a one-way side that could only be crossed
/// against its direction, with nothing known about one of its end points;
/// its explanation has to cover that.
#[test]
fn flow_is_explained_with_its_ledges() {
    let n = 4;
    let grid = Grid::new(n);
    // Crossed westwards, this side would have a frame point on the inside.
    let side = grid.v_side(0, 1);
    assert!(grid.is_border_point(grid.side_left_point(side)));
    assert!(!grid.is_border_point(grid.side_right_point(side)));
    let mut puzzle = Puzzle::new(n, vec![false; n * n]);
    puzzle.clues.push(Clue::OneWay {
        side,
        forward: false,
    });
    for lp in loops_of(n, &puzzle.blocked) {
        assert_ne!(lp.forward()[side], Some(false));
    }
    let none = vec![Mark::Unknown; grid.n_sides()];
    let steps = all_steps(&puzzle, &none, Technique::Flow).expect("the puzzle has solutions");
    let step = steps
        .iter()
        .find(|step| step.marks.iter().any(|deduction| deduction.side == side))
        .expect("flow decides the one-way side");
    assert_eq!(step.kind, Some(SubKind::OneWay));
    assert_eq!(step.marks.len(), 1);
    assert_eq!(step.marks[0].mark, Mark::Cross);
    let text = Technique::Flow.explanation();
    assert!(
        text.en
            .contains("ledge that could only be crossed the wrong way")
    );
    assert!(
        text.ja.contains("逆向きにしか通れない段差も×"),
        "{}",
        text.ja
    );
}

/// "inside-outside" reads the same marks off its labels as "flow", the cross
/// on a one-way side included. Here the upper end point of the side is known
/// to be outside only through the wall that joins it to the frame, so "flow"
/// has no step for the side and "inside-outside" has one, which points at the
/// two end points of the side and at its clue.
#[test]
fn inside_outside_bars_a_ledge_that_flow_cannot_judge() {
    let n = 4;
    let grid = Grid::new(n);
    let wall = grid.v_side(0, 1);
    // Crossed westwards, this side would have the lower end of the wall on
    // the inside.
    let side = grid.v_side(1, 1);
    assert!(grid.is_border_point(grid.side_left_point(wall)));
    assert_eq!(grid.side_right_point(wall), grid.side_left_point(side));
    assert!(!grid.is_border_point(grid.side_right_point(side)));
    let mut puzzle = Puzzle::new(n, vec![false; n * n]);
    puzzle.clues.push(Clue::Wall { side: wall });
    puzzle.clues.push(Clue::OneWay {
        side,
        forward: false,
    });
    // A loop of the open board can cross the side westwards; none of those
    // that keep off the wall does, and one of them leaves the side alone.
    let loops = loops_of(n, &puzzle.blocked);
    assert!(loops.iter().any(|lp| lp.forward()[side] == Some(false)));
    let kept: Vec<&Loop> = loops.iter().filter(|lp| !lp.lines[wall]).collect();
    assert!(kept.iter().any(|lp| !lp.lines[side]));
    for lp in kept {
        assert_ne!(lp.forward()[side], Some(false));
    }
    let none = vec![Mark::Unknown; grid.n_sides()];
    let decides = |technique: Technique| -> Option<Step> {
        all_steps(&puzzle, &none, technique)
            .expect("the puzzle has solutions")
            .into_iter()
            .find(|step| step.marks.iter().any(|deduction| deduction.side == side))
    };
    assert_eq!(decides(Technique::Flow), None);
    let step = decides(Technique::InsideOutside).expect("inside-outside decides the one-way side");
    assert_eq!(step.kind, Some(SubKind::OneWay));
    assert_eq!(step.marks.len(), 1);
    assert_eq!(step.marks[0].mark, Mark::Cross);
    let (upper, lower) = (grid.side_left_point(side), grid.side_right_point(side));
    assert!(upper < lower);
    assert_eq!(step.focus.points, [upper, lower]);
    assert_eq!(step.focus.sides, [side]);
    assert_eq!(step.focus.clues, [1]);
    assert!(step.focus.cells.is_empty());
}

/// A way out of a cell is closed by the frame, by a wall and by a black cell
/// as it is by a cross: on a board without a single × "two-exits" takes a
/// step at a corner cell, and at the cell beside it once a cross, a wall or a
/// black cell closes its way down. Its explanation has to name all four.
#[test]
fn two_exits_is_explained_with_what_blocks_a_way() {
    let n = 4;
    let grid = Grid::new(n);
    let none = vec![Mark::Unknown; grid.n_sides()];
    // The lines of the step at `cell`, if there is one.
    let lines_at = |puzzle: &Puzzle, marks: &[Mark], cell: CellId| -> Option<Vec<SideId>> {
        let steps =
            all_steps(puzzle, marks, Technique::TwoExits).expect("the puzzle has solutions");
        let step = steps.into_iter().find(|step| step.focus.cells == [cell])?;
        assert!(step.marks.iter().all(|proved| proved.mark == Mark::Line));
        Some(step.marks.iter().map(|proved| proved.side).collect())
    };
    let open = Puzzle::new(n, vec![false; n * n]);
    // The frame alone, at a corner cell.
    let corner = Some(vec![grid.v_side(0, 0), grid.h_side(0, 0)]);
    assert_eq!(lines_at(&open, &none, grid.cell(0, 0)), corner);
    // Beside the corner the frame closes one way and leaves three.
    let cell = grid.cell(0, 1);
    let (down, below) = (grid.h_side(0, 1), grid.cell(1, 1));
    let across = Some(vec![grid.v_side(0, 0), grid.v_side(0, 1)]);
    assert_eq!(lines_at(&open, &none, cell), None);
    let mut crossed = none.clone();
    crossed[down] = Mark::Cross;
    assert_eq!(lines_at(&open, &crossed, cell), across);
    let mut walled = open.clone();
    walled.clues.push(Clue::Wall { side: down });
    assert_eq!(lines_at(&walled, &none, cell), across);
    let mut blocked = vec![false; n * n];
    blocked[below] = true;
    blocked[grid.cell(1, 2)] = true;
    assert!(!loops_of(n, &blocked).is_empty());
    assert_eq!(lines_at(&Puzzle::new(n, blocked), &none, cell), across);
    let text = Technique::TwoExits.explanation();
    for word in ["the frame", "a wall", "a black cell", "a cross"] {
        assert!(text.en.contains(word), "{}", text.en);
    }
    for word in ["外枠", "壁", "黒マス", "×"] {
        assert!(text.ja.contains(word), "{}", text.ja);
    }
}

/// "junction" looks at the ways through one cell and drops two kinds: a way
/// into a cell that already has two lines, and a way that closes a loop
/// before every cell has been visited. It does not ask what a way leaves to
/// the neighbours: every loop passes from a corner cell to the cell beside
/// it, and the technique has no step at that cell. Its explanation gives the
/// two reasons and no other.
#[test]
fn junction_is_explained_with_the_ways_it_rules_out() {
    let n = 4;
    let grid = Grid::new(n);
    let puzzle = Puzzle::new(n, vec![false; n * n]);
    // The marks of the step at `cell` with `lines` on the board.
    let marks_at = |lines: &[SideId], cell: CellId| -> Vec<(SideId, Mark)> {
        let mut marks = vec![Mark::Unknown; grid.n_sides()];
        for &side in lines {
            marks[side] = Mark::Line;
        }
        let steps = all_steps(&puzzle, &marks, Technique::Junction).expect("some loop agrees");
        let step = steps.into_iter().find(|step| step.focus.cells == [cell]);
        let proved = step.map(|step| step.marks).unwrap_or_default();
        proved
            .iter()
            .map(|proved| (proved.side, proved.mark))
            .collect()
    };
    // The second cell of the top row has its two lines: no way through the
    // cell below it goes up.
    let full = [grid.v_side(0, 0), grid.v_side(0, 1)];
    assert_eq!(
        marks_at(&full, grid.cell(1, 1)),
        [(grid.h_side(0, 1), Mark::Cross)]
    );
    // A line of three cells ends on the left of that cell and below it: the
    // way through it that joins the two ends closes a loop of four cells,
    // and both other ways go on to the right.
    let bent = [grid.h_side(0, 0), grid.v_side(1, 0)];
    assert_eq!(
        marks_at(&bent, grid.cell(0, 1)),
        [(grid.v_side(0, 1), Mark::Line)]
    );
    // With nothing drawn, no way through that cell is ruled out on its own.
    let corner = grid.v_side(0, 0);
    assert!(
        loops_of(n, &puzzle.blocked)
            .iter()
            .all(|lp| lp.lines[corner])
    );
    assert!(marks_at(&[], grid.cell(0, 1)).is_empty());
    let text = Technique::Junction.explanation();
    for reason in [
        "enters a cell that already has two lines",
        "close a loop before every cell has been visited",
    ] {
        assert!(text.en.contains(reason), "{}", text.en);
    }
    for reason in [
        "すでに線が2本あるマスへ入る",
        "すべてのマスを通る前に輪が閉じてしまう",
    ] {
        assert!(text.ja.contains(reason), "{}", text.ja);
    }
}

/// Ids, serialized names and the words of the Japanese strings: one word per
/// thing, as the sample page uses them.
#[test]
fn display_strings_keep_to_the_vocabulary() {
    let mut japanese = Vec::new();
    for entry in &LADDER {
        let serialized = serde_json::to_value(entry.technique).expect("a technique serializes");
        assert_eq!(serialized, entry.id);
        assert_eq!(Technique::from_id(entry.id), Some(entry.technique));
        assert_eq!(entry.technique.to_string(), entry.id);
        japanese.push(entry.name.ja);
        japanese.push(entry.explanation.ja);
    }
    for tier in Tier::ALL {
        let serialized = serde_json::to_value(tier).expect("a tier serializes");
        assert_eq!(serialized, tier.id());
        japanese.push(tier.name().ja);
    }
    japanese.extend(PRESETS.iter().map(|preset| preset.name.ja));
    // A line is 線, a cross ×, a cell マス, a grid point 交点, the loop 輪, a
    // one-way side 段差 and a clue 手がかり; other words for them would
    // confuse the player. ヒント is the hint button of the sample page, which
    // shows these very strings, and so it never stands for a clue.
    let avoided = [
        "セル",
        "ループ",
        "格子点",
        "頂点",
        "バツ",
        "ばつ",
        "一方通行",
        "インサイド",
        "アウトサイド",
        "ヒント",
    ];
    for text in japanese {
        for word in avoided {
            assert!(!text.contains(word), "{text} uses {word}");
        }
    }
    // "count" is the technique that speaks of a clue.
    let count = Technique::Count.explanation();
    assert!(count.en.contains("a clue"), "{}", count.en);
    assert!(count.ja.contains("手がかり"), "{}", count.ja);
}
