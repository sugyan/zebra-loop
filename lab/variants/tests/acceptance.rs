//! Acceptance tests: drafts, monotone options, reduction and chains for every
//! variant, on boards sampled with the frontier method.

use lab_core::{CellId, Clue, Dir, Grid, Loop, Puzzle, Rng64, sub_seed};
use lab_engine::agnostic::solvable_within;
use lab_engine::{Rules, is_unique};
use lab_frontier::{Board, LoopTable, sample_board};
use lab_variants::{
    Cap, Draft, LakeOptions, OneWayOrder, OneWayProfile, Options, PostBias, Slot,
    TUTORIAL_CROSSINGS, Tier, VariantId, anchored_points, cap_unique, chain, clue_stats, cut_lakes,
    draft, reduce, show_crossings, stroke_count, thin_to,
};

/// Every variant with every setting of its knobs.
fn configs() -> Vec<(VariantId, Options, &'static str)> {
    let base = Options::default();
    let mut out = vec![
        (VariantId::Walls, base.clone(), "walls"),
        (VariantId::Fords, base.clone(), "fords"),
        (VariantId::Lakes, base.clone(), "lakes"),
    ];
    for (bias, name) in [
        (PostBias::None, "posts"),
        (PostBias::KeepThrees, "posts keep-threes"),
        (PostBias::DropThrees, "posts drop-threes"),
    ] {
        let opts = Options {
            post_bias: bias,
            ..base.clone()
        };
        out.push((VariantId::Posts, opts, name));
    }
    for (profile, order, dead, name) in [
        (
            OneWayProfile::Standard,
            OneWayOrder::UnusedFirst,
            100,
            "oneway",
        ),
        (
            OneWayProfile::Standard,
            OneWayOrder::Random,
            50,
            "oneway random half",
        ),
        (
            OneWayProfile::Standard,
            OneWayOrder::UsedFirst,
            0,
            "oneway used-first none",
        ),
        (
            OneWayProfile::Tutorial,
            OneWayOrder::UnusedFirst,
            100,
            "oneway tutorial",
        ),
        (
            OneWayProfile::Tutorial,
            OneWayOrder::Random,
            30,
            "oneway tutorial random",
        ),
    ] {
        let opts = Options {
            oneway_profile: profile,
            oneway_order: order,
            dead_percent: dead,
            ..base.clone()
        };
        out.push((VariantId::OneWay, opts, name));
    }
    out
}

/// Solved boards: `count` of each size and number of blocked cells.
fn boards(sizes: &[(usize, usize)], count: u64) -> Vec<Loop> {
    let mut out = Vec::new();
    for &(n, k) in sizes {
        for i in 0..count {
            let seed = sub_seed(sub_seed(sub_seed(0xB0A2D5, n as u64), k as u64), i);
            out.push(sample_board(n, k, &mut Rng64::new(seed)).expect("a board"));
        }
    }
    out
}

fn draft_of(variant: VariantId, lp: &Loop, opts: &Options, seed: u64) -> (Draft, Vec<usize>) {
    draft(variant, lp, opts, &mut Rng64::new(seed))
}

/// The clues of a slot, strongest first.
fn clues_of(slot: &Slot) -> Vec<Clue> {
    slot.options.iter().filter_map(|o| o.clue.clone()).collect()
}

/// The side a wall, a one-way mark or an arrow sits on.
fn clue_side(grid: Grid, clue: &Clue) -> usize {
    match clue {
        Clue::Wall { side } | Clue::OneWay { side, .. } => *side,
        Clue::Arrow { cell, dir } => grid.cell_side(*cell, *dir).expect("an arrow across a side"),
        other => panic!("no side: {other:?}"),
    }
}

/// Whether both cells of a side are open.
fn is_open_side(lp: &Loop, side: usize) -> bool {
    let (a, b) = lp.grid().side_cells(side);
    !lp.blocked[a] && !lp.blocked[b]
}

/// Per point: true if it lies on the frame or is joined to it through corners
/// of blocked cells. Such a point is outside every loop, which is what
/// [`anchored_points`] stands for; this is the definition as a search from
/// the frame, point by point.
fn joined_to_the_frame(lp: &Loop) -> Vec<bool> {
    let grid = lp.grid();
    let mut joined: Vec<bool> = (0..grid.n_points())
        .map(|p| grid.is_border_point(p))
        .collect();
    let mut stack: Vec<usize> = (0..grid.n_points()).filter(|&p| joined[p]).collect();
    while let Some(point) = stack.pop() {
        for cell in grid.point_cells(point).into_iter().flatten() {
            if lp.blocked[cell] {
                for corner in grid.cell_points(cell) {
                    if !joined[corner] {
                        joined[corner] = true;
                        stack.push(corner);
                    }
                }
            }
        }
    }
    joined
}

/// Whether a puzzle is solved within the tier of that index: the table of
/// [`Tier`] written out, and the engine.
fn within(tier: usize, variant: VariantId, puzzle: &Puzzle) -> bool {
    let easy = if variant == VariantId::OneWay {
        Rules::FLOW
    } else {
        Rules::BASIC
    };
    match tier {
        0 => solvable_within(puzzle, easy, None),
        1 => solvable_within(puzzle, Rules::ALL, Some(1)),
        2 => solvable_within(puzzle, Rules::ALL, Some(2)),
        3 => solvable_within(puzzle, Rules::ALL, Some(4)),
        4 => is_unique(puzzle),
        _ => panic!("no tier {tier}"),
    }
}

/// The first slot of the draft that `ok` lets weaken, if there is one.
fn weakenable(d: &mut Draft, ok: &mut dyn FnMut(&Puzzle) -> bool) -> Option<usize> {
    for slot in 0..d.slots.len() {
        let current = d.choice[slot];
        let level = d.slots[slot].options[current].level;
        for candidate in 0..d.slots[slot].options.len() {
            if d.slots[slot].options[candidate].level > level {
                d.choice[slot] = candidate;
                let accepted = ok(&d.puzzle());
                d.choice[slot] = current;
                if accepted {
                    return Some(slot);
                }
            }
        }
    }
    None
}

#[test]
fn full_drafts_are_trivial_puzzles() {
    for lp in boards(&[(6, 0), (6, 2), (8, 0), (8, 2)], 3) {
        for (variant, opts, name) in configs() {
            let (d, order) = draft_of(variant, &lp, &opts, 11);
            let puzzle = d.puzzle();
            assert!(lp.satisfies_all(&puzzle), "{name}: the loop breaks a clue");
            assert!(is_unique(&puzzle), "{name}: not unique");
            assert!(
                solvable_within(&puzzle, Rules::BASIC, None),
                "{name}: not solved by basic propagation"
            );
            // The order names every slot once.
            let mut seen = order.clone();
            seen.sort_unstable();
            assert_eq!(
                seen,
                (0..d.slots.len()).collect::<Vec<_>>(),
                "{name}: order"
            );
        }
    }
}

/// Every loop of a few boards with no more open cells than a lake may have:
/// the 2x2 board, the ring around a blocked centre, the 3x3 board without a
/// corner, the 4x4 board, and the 4x4 board without its two upper corners.
fn tiny_boards() -> Vec<Loop> {
    let blocked = |n: usize, cells: &[usize]| {
        let mut flags = vec![false; n * n];
        for &c in cells {
            flags[c] = true;
        }
        Board::with_blocked(n, flags)
    };
    let boards = [
        Board::open(2),
        blocked(3, &[4]),
        blocked(3, &[0]),
        Board::open(4),
        blocked(4, &[0, 3]),
    ];
    let mut out = Vec::new();
    for board in &boards {
        let table = LoopTable::new(board);
        assert!(table.count() > 0, "a tiny board without a loop");
        out.extend((0..table.count()).map(|i| table.nth(i)));
    }
    out
}

#[test]
fn drafts_of_tiny_boards_are_sound() {
    let large_lakes = Options {
        lakes: LakeOptions {
            min_cells: 1,
            max_cells: usize::MAX,
            max_gap: 0,
            min_strokes: 1,
        },
        ..Options::default()
    };
    let mut all = configs();
    all.push((VariantId::Lakes, large_lakes, "lakes of any size"));
    for lp in tiny_boards() {
        for (variant, opts, name) in &all {
            for seed in 0..8 {
                let (mut d, order) = draft_of(*variant, &lp, opts, seed);
                for slot in &d.slots {
                    for clue in slot.options.iter().filter_map(|o| o.clue.as_ref()) {
                        assert!(lp.satisfies(clue), "{name}: {clue:?} on\n{}", lp.to_ascii());
                    }
                }
                let full = d.puzzle();
                assert!(is_unique(&full), "{name}: not unique");
                assert!(
                    solvable_within(&full, Rules::BASIC, None),
                    "{name}: not solved by basic propagation"
                );
                // The caps accept the full draft, so thinning has a start.
                let mut caps = tier_caps(*variant);
                let stages = chain(&mut d, &order, &mut caps);
                for stage in &stages {
                    assert!(lp.satisfies_all(&stage.puzzle), "{name}");
                    assert!(is_unique(&stage.puzzle), "{name}: a stage is not unique");
                }
            }
        }
    }
}

/// The slots a full draft of the walls, posts or line-count variant must have,
/// each as its clues from strong to weak, counted off the board.
fn census(variant: VariantId, lp: &Loop) -> Vec<Vec<Clue>> {
    let grid = lp.grid();
    let n = lp.n;
    let crossed = |among: &dyn Fn(usize) -> bool| {
        let sides = (0..grid.n_sides()).filter(|&side| lp.lines[side] && among(side));
        sides.count() as u8
    };
    let mut slots: Vec<Vec<Clue>> = (0..grid.n_sides())
        .filter(|&side| is_open_side(lp, side) && !lp.lines[side])
        .map(|side| vec![Clue::Wall { side }])
        .collect();
    match variant {
        VariantId::Walls => {}
        VariantId::Posts => {
            // A number on every point in the middle of four open cells.
            for pr in 1..n {
                for pc in 1..n {
                    let around = [(pr - 1, pc - 1), (pr - 1, pc), (pr, pc - 1), (pr, pc)];
                    if around.iter().any(|&(r, c)| lp.blocked[grid.cell(r, c)]) {
                        continue;
                    }
                    let point = grid.point(pr, pc);
                    let n = crossed(&|side| {
                        let (p, q) = grid.side_points(side);
                        p == point || q == point
                    });
                    slots.push(vec![Clue::Post { point, n }]);
                }
            }
        }
        VariantId::Fords => {
            // A count for every grid line between two columns or two rows.
            for vertical in [true, false] {
                for index in 1..n {
                    let n = crossed(&|side| {
                        let (v, r, c) = grid.side_rc(side);
                        v == vertical && (if v { c } else { r }) + 1 == index
                    });
                    slots.push(vec![Clue::LineCount { vertical, index, n }]);
                }
            }
        }
        VariantId::OneWay | VariantId::Lakes => panic!("no census for {variant}"),
    }
    slots
}

/// Slots as sorted texts, to compare two lists of them whatever their order.
fn sorted(slots: &[Vec<Clue>]) -> Vec<String> {
    let mut texts: Vec<String> = slots.iter().map(|clues| format!("{clues:?}")).collect();
    texts.sort();
    texts
}

/// What a one-way draft offers on its sides, counted over several boards.
#[derive(Default)]
struct OneWayCount {
    /// Uncrossed sides without a fixed direction, and how many of them offer
    /// a one-way mark.
    free: usize,
    marked: usize,
    /// Marks on uncrossed sides by the direction that is tried first.
    forward_first: usize,
    backward_first: usize,
}

/// Checks the slots of a one-way draft side by side: an arrow on every
/// crossed side in the tutorial profile, the mark of the loop's direction on
/// every crossed side whose direction is not fixed, and on an uncrossed side a
/// wall, a mark in a random direction (tutorial) or a wall that may weaken to
/// a mark of either direction.
fn check_one_way_slots(lp: &Loop, opts: &Options, d: &Draft, count: &mut OneWayCount) {
    let grid = lp.grid();
    let outside = joined_to_the_frame(lp);
    let tutorial = opts.oneway_profile == OneWayProfile::Tutorial;
    let mut by_side: Vec<Vec<usize>> = vec![Vec::new(); grid.n_sides()];
    for (number, slot) in d.slots.iter().enumerate() {
        by_side[clue_side(grid, &clues_of(slot)[0])].push(number);
    }
    for (side, numbers) in by_side.iter().enumerate() {
        let on = || format!("side {side} of\n{}", lp.to_ascii());
        let got: Vec<Vec<Clue>> = numbers.iter().map(|&i| clues_of(&d.slots[i])).collect();
        if !is_open_side(lp, side) {
            assert!(got.is_empty(), "{}", on());
            continue;
        }
        let (p, q) = grid.side_points(side);
        let fixed = outside[p] || outside[q];
        let wall = Clue::Wall { side };
        let [forward, backward] = [true, false].map(|forward| Clue::OneWay { side, forward });
        if lp.lines[side] {
            // Of the two arrows across the side and of the two marks on it,
            // the loop follows one each.
            let (first, second) = grid.side_cells(side);
            let ahead = if grid.is_v_side(side) { Dir::E } else { Dir::S };
            let arrows = [(first, ahead), (second, ahead.opposite())];
            let mut arrows = arrows.map(|(cell, dir)| Clue::Arrow { cell, dir }).to_vec();
            arrows.retain(|arrow| lp.satisfies(arrow));
            let mut marks = vec![forward, backward];
            marks.retain(|mark| lp.satisfies(mark));
            assert_eq!((arrows.len(), marks.len()), (1, 1), "{}", on());
            let mut expected = Vec::new();
            if tutorial {
                expected.push(arrows);
            }
            if !fixed {
                expected.push(marks);
            }
            assert_eq!(got, expected, "{}", on());
            continue;
        }
        assert_eq!(got.len(), 1, "{}", on());
        let got = &got[0];
        let either = [forward.clone(), backward.clone()];
        if fixed {
            assert_eq!(*got, [wall], "{}", on());
            continue;
        }
        let first_mark = if tutorial {
            assert!(got.len() == 1 && either.contains(&got[0]), "{}", on());
            &got[0]
        } else {
            count.free += 1;
            if *got == [wall.clone()] {
                continue;
            }
            // A wall, then the two marks as alternatives of one level.
            let levels: Vec<u8> = d.slots[numbers[0]]
                .options
                .iter()
                .map(|o| o.level)
                .collect();
            assert_eq!(levels, [0, 1, 1, 2], "{}", on());
            assert!(
                *got == [wall.clone(), forward.clone(), backward.clone()]
                    || *got == [wall, backward, forward.clone()],
                "{}",
                on()
            );
            count.marked += 1;
            &got[1]
        };
        count.forward_first += usize::from(*first_mark == forward);
        count.backward_first += usize::from(*first_mark != forward);
    }
}

#[test]
fn a_full_draft_offers_every_clue_of_its_variant() {
    let sampled = boards(&[(6, 0), (6, 2), (8, 0), (8, 2)], 3);
    let (mut lake_cells, mut open_cells) = (0, 0);
    for (variant, opts, name) in configs() {
        let mut count = OneWayCount::default();
        for lp in sampled.iter().chain(&tiny_boards()) {
            let (d, _) = draft_of(variant, lp, &opts, 13);
            assert_eq!(d.choice, vec![0; d.slots.len()], "{name}");
            let slots: Vec<Vec<Clue>> = d.slots.iter().map(clues_of).collect();
            let on = || format!("{name} on\n{}", lp.to_ascii());
            match variant {
                VariantId::Walls | VariantId::Posts | VariantId::Fords => {
                    assert_eq!(sorted(&slots), sorted(&census(variant, lp)), "{}", on());
                }
                VariantId::Lakes => {
                    // The walls, and lakes as cut_lakes makes them.
                    let is_lake = |clues: &Vec<Clue>| matches!(clues[..], [Clue::Lake { .. }]);
                    let (lakes, walls): (Vec<_>, Vec<_>) = slots.into_iter().partition(is_lake);
                    let all_walls = census(VariantId::Walls, lp);
                    assert_eq!(sorted(&walls), sorted(&all_walls), "{}", on());
                    if lp.n >= 6 {
                        assert!(!lakes.is_empty(), "{}", on());
                        open_cells += lp.n_open();
                        for lake in &lakes {
                            let [Clue::Lake { cells }] = &lake[..] else {
                                unreachable!()
                            };
                            lake_cells += cells.len();
                        }
                    }
                }
                VariantId::OneWay => check_one_way_slots(lp, &opts, &d, &mut count),
            }
        }
        if variant == VariantId::OneWay {
            // Uncrossed sides offer a mark as often as the options say, and
            // either direction comes first about as often as the other.
            let tutorial = opts.oneway_profile == OneWayProfile::Tutorial;
            if !tutorial {
                let percent = count.marked * 100 / count.free;
                let expected = usize::from(opts.dead_percent);
                assert!(percent.abs_diff(expected) <= 10, "{name}: {percent}%");
                assert!(expected != 100 || count.marked == count.free, "{name}");
            }
            if tutorial || opts.dead_percent > 0 {
                let (forward, backward) = (count.forward_first, count.backward_first);
                assert!(
                    forward * 2 > backward && backward * 2 > forward,
                    "{name}: {forward} forward, {backward} backward"
                );
            }
        }
    }
    // As a draft's lakes are meant to: most of the cells of the boards.
    assert!(
        lake_cells * 2 > open_cells,
        "{lake_cells} of {open_cells} cells"
    );
}

/// What a slot is as far as the removal order goes.
fn kind(variant: VariantId, lp: &Loop, slot: &Slot) -> String {
    match slot.options[0].clue.as_ref().expect("a clue") {
        Clue::Arrow { .. } => "arrow".into(),
        clue if variant == VariantId::OneWay => {
            let crossed = lp.lines[clue_side(lp.grid(), clue)];
            if crossed { "crossed" } else { "uncrossed" }.into()
        }
        Clue::Wall { .. } => "wall".into(),
        Clue::Post { n, .. } => format!("post {n}"),
        Clue::LineCount { .. } => "count".into(),
        Clue::Lake { .. } => "lake".into(),
        other => panic!("unexpected clue {other:?}"),
    }
}

/// The groups in which the options have the slots tried for removal, the
/// first group first, each as the kinds it holds.
fn removal_groups(variant: VariantId, opts: &Options) -> Vec<Vec<&'static str>> {
    let extremes = vec!["post 0", "post 3", "post 4"];
    match variant {
        VariantId::Walls => vec![vec!["wall"]],
        VariantId::Posts => match opts.post_bias {
            PostBias::None => vec![
                vec!["wall"],
                vec!["post 0", "post 1", "post 2", "post 3", "post 4"],
            ],
            PostBias::KeepThrees => vec![vec!["wall"], vec!["post 2"], vec!["post 1"], extremes],
            PostBias::DropThrees => vec![vec!["wall"], extremes, vec!["post 2"], vec!["post 1"]],
        },
        VariantId::Fords => vec![vec!["wall"], vec!["count"]],
        VariantId::Lakes => vec![vec!["wall"], vec!["lake"]],
        VariantId::OneWay => match (opts.oneway_profile, opts.oneway_order) {
            (OneWayProfile::Tutorial, _) => vec![vec!["arrow"], vec!["uncrossed", "crossed"]],
            (_, OneWayOrder::Random) => vec![vec!["uncrossed", "crossed"]],
            (_, OneWayOrder::UnusedFirst) => vec![vec!["uncrossed"], vec!["crossed"]],
            (_, OneWayOrder::UsedFirst) => vec![vec!["crossed"], vec!["uncrossed"]],
        },
    }
}

#[test]
fn the_removal_order_follows_the_options() {
    let sampled = boards(&[(8, 0), (8, 2)], 3);
    for (variant, opts, name) in configs() {
        let groups = removal_groups(variant, &opts);
        let group_of = |kind: &String| {
            let holds = |group: &Vec<&str>| group.contains(&kind.as_str());
            groups
                .iter()
                .position(holds)
                .expect("a kind of the variant")
        };
        // Pairs of kinds: on some board a slot of the first is tried before a
        // slot of the second.
        let mut before: Vec<(String, String)> = Vec::new();
        for lp in &sampled {
            let (d, order) = draft_of(variant, lp, &opts, 29);
            let kinds: Vec<String> = order
                .iter()
                .map(|&slot| kind(variant, lp, &d.slots[slot]))
                .collect();
            let numbers: Vec<usize> = kinds.iter().map(group_of).collect();
            assert!(numbers.is_sorted(), "{name}: {kinds:?}");
            let mut distinct = kinds.clone();
            distinct.sort();
            distinct.dedup();
            for first in &distinct {
                for second in &distinct {
                    let earliest = kinds.iter().position(|kind| kind == first);
                    let latest = kinds.iter().rposition(|kind| kind == second);
                    let pair = (first.clone(), second.clone());
                    if first != second && earliest < latest && !before.contains(&pair) {
                        before.push(pair);
                    }
                }
            }
        }
        // The slots of one group are tried in one random order, whatever
        // their kinds: of two kinds of a group, each comes before the other
        // on some board. Kinds that no board has together are in no pair.
        let found =
            |first: &str, second: &str| before.iter().any(|(a, b)| a == first && b == second);
        for group in &groups {
            for first in group {
                for second in group {
                    if found(first, second) || found(second, first) {
                        assert!(
                            found(first, second),
                            "{name}: no {first} is tried before a {second}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn the_solved_loop_satisfies_every_option() {
    for lp in boards(&[(6, 0), (6, 2), (8, 0), (8, 2), (10, 0)], 2) {
        for (variant, opts, name) in configs() {
            let (d, _) = draft_of(variant, &lp, &opts, 5);
            for (i, slot) in d.slots.iter().enumerate() {
                let last = slot.options.last().expect("options");
                assert!(
                    last.clue.is_none(),
                    "{name}: slot {i} does not end with no clue"
                );
                assert!(
                    slot.options[..slot.options.len() - 1]
                        .iter()
                        .all(|o| o.level < last.level && o.clue.is_some()),
                    "{name}: slot {i} levels"
                );
                for option in &slot.options {
                    if let Some(clue) = &option.clue {
                        assert!(lp.satisfies(clue), "{name}: slot {i} option {clue:?}");
                    }
                }
            }
        }
    }
}

#[test]
fn options_weaken_with_their_level() {
    // Every loop of the open 6x6 board.
    let table = LoopTable::new(&Board::open(6));
    let all: Vec<Loop> = (0..table.count()).map(|i| table.nth(i)).collect();
    assert_eq!(all.len(), 1072);
    for seed in [3u64, 4] {
        let lp = table.sample(&mut Rng64::new(seed)).expect("a loop");
        for (variant, opts, name) in configs() {
            let (d, _) = draft_of(variant, &lp, &opts, seed);
            for (i, slot) in d.slots.iter().enumerate() {
                let holds: Vec<Vec<bool>> = slot
                    .options
                    .iter()
                    .map(|o| match &o.clue {
                        Some(clue) => all.iter().map(|l| l.satisfies(clue)).collect(),
                        None => vec![true; all.len()],
                    })
                    .collect();
                for (a, strong) in slot.options.iter().enumerate() {
                    for (b, weak) in slot.options.iter().enumerate() {
                        if strong.level < weak.level {
                            assert!(
                                holds[a].iter().zip(&holds[b]).all(|(&s, &w)| !s || w),
                                "{name}: slot {i}: {:?} does not imply {:?}",
                                strong.clue,
                                weak.clue
                            );
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn reduction_under_the_unique_cap_is_minimal() {
    for lp in boards(&[(6, 0), (6, 2)], 2) {
        for (variant, opts, name) in configs() {
            let (mut d, order) = draft_of(variant, &lp, &opts, 21);
            let before = d.n_clues();
            let mut cap = cap_unique();
            reduce(&mut d, &order, cap.as_mut());
            let puzzle = d.puzzle();
            assert!(lp.satisfies_all(&puzzle), "{name}");
            assert!(is_unique(&puzzle), "{name}: reduced puzzle is not unique");
            assert!(d.n_clues() < before, "{name}: nothing was removed");
            let slot = weakenable(&mut d, &mut is_unique);
            assert_eq!(slot, None, "{name}: a slot could still be weakened");
        }
    }
}

fn tier_caps<'a>(variant: VariantId) -> Vec<Cap<'a>> {
    Tier::ALL.into_iter().map(|t| t.cap(variant)).collect()
}

#[test]
fn chain_stages_are_nested_exact_and_minimal() {
    // Per stage: the chains in which it gave a puzzle of its own.
    let mut exact = [0; Tier::ALL.len()];
    for lp in boards(&[(6, 0), (6, 2), (8, 0), (8, 2)], 3) {
        for (variant, opts, name) in configs() {
            let (mut d, order) = draft_of(variant, &lp, &opts, 33);
            let slots = d.slots.clone();
            let mut caps = tier_caps(variant);
            let stages = chain(&mut d, &order, &mut caps);
            assert_eq!(stages.len(), Tier::ALL.len());
            assert_eq!(d.choice, stages.last().expect("stages").choice);
            let mut previous: Option<&Vec<usize>> = None;
            for (i, stage) in stages.iter().enumerate() {
                let tier = Tier::ALL[i].id();
                assert!(lp.satisfies_all(&stage.puzzle), "{name} {tier}");
                assert!(is_unique(&stage.puzzle), "{name} {tier}: not unique");
                assert!(
                    within(i, variant, &stage.puzzle),
                    "{name} {tier}: not solved within its tier"
                );
                if let Some(prev) = previous {
                    let mut weakened = 0;
                    for (slot, (&a, &b)) in prev.iter().zip(&stage.choice).enumerate() {
                        let (la, lb) = (slots[slot].options[a].level, slots[slot].options[b].level);
                        assert!(a == b || la < lb, "{name} {tier}: slot {slot} got stronger");
                        weakened += usize::from(a != b);
                    }
                    assert_eq!(weakened, stage.weakened, "{name} {tier}");
                    let still_previous = within(i - 1, variant, &stage.puzzle);
                    assert_eq!(stage.exact, !still_previous, "{name} {tier}: exact");
                } else {
                    assert!(stage.exact);
                }
                // The stage went as far as its tier allows: no slot can be
                // weakened any further.
                d.choice.clone_from(&stage.choice);
                assert_eq!(d.puzzle(), stage.puzzle, "{name} {tier}");
                let slot = weakenable(&mut d, &mut |puzzle| within(i, variant, puzzle));
                assert_eq!(slot, None, "{name} {tier}: a slot could still be weakened");
                exact[i] += usize::from(stage.exact);
                previous = Some(&stage.choice);
            }
        }
    }
    // Every stage but the last has found something to weaken on some board;
    // after the expert stage hardly anything is left for the last one.
    assert!(exact[..4].iter().all(|&count| count > 0), "{exact:?}");
}

#[test]
fn the_same_seed_gives_the_same_puzzles() {
    let lp = &boards(&[(8, 2)], 1)[0];
    for (variant, opts, name) in configs() {
        let run = |seed: u64| -> (Vec<usize>, Vec<Puzzle>) {
            let (mut d, order) = draft_of(variant, lp, &opts, seed);
            let mut caps = tier_caps(variant);
            let stages = chain(&mut d, &order, &mut caps);
            (order, stages.into_iter().map(|s| s.puzzle).collect())
        };
        assert_eq!(run(7), run(7), "{name}");
        if variant != VariantId::Fords || lp.n > 2 {
            assert_ne!(run(7).0, run(8).0, "{name}: the seed has no effect");
        }
    }
}

#[test]
fn one_way_marks_stay_off_sides_with_a_fixed_direction() {
    for lp in boards(&[(6, 2), (8, 0), (8, 2)], 3) {
        let grid = lp.grid();
        let anchored = joined_to_the_frame(&lp);
        for (variant, opts, name) in configs() {
            if variant != VariantId::OneWay {
                continue;
            }
            let (d, _) = draft_of(variant, &lp, &opts, 9);
            let mut dead = 0;
            for slot in &d.slots {
                for option in &slot.options {
                    match &option.clue {
                        Some(Clue::OneWay { side, .. }) => {
                            let (p, q) = grid.side_points(*side);
                            assert!(!anchored[p] && !anchored[q], "{name}: side {side}");
                            dead += usize::from(!lp.lines[*side]);
                        }
                        Some(Clue::Arrow { .. }) => {
                            assert_eq!(opts.oneway_profile, OneWayProfile::Tutorial, "{name}");
                        }
                        Some(Clue::Wall { side }) => assert!(!lp.lines[*side], "{name}"),
                        Some(other) => panic!("{name}: unexpected clue {other:?}"),
                        None => {}
                    }
                }
            }
            if opts.dead_percent == 0 {
                assert_eq!(dead, 0, "{name}");
            }
            if opts.dead_percent == 100 {
                assert!(dead > 0, "{name}");
            }
        }
    }
}

#[test]
fn anchored_points_are_the_points_joined_to_the_frame() {
    // Whether an anchored point lies off the frame and off every blocked cell
    // that touches the frame: it is anchored through a second blocked cell.
    let spreads = |lp: &Loop, anchored: &[bool]| {
        let grid = lp.grid();
        let on_the_frame = |cell: CellId| {
            let corners = grid.cell_points(cell);
            lp.blocked[cell] && corners.iter().any(|&p| grid.is_border_point(p))
        };
        (0..grid.n_points()).any(|p| {
            let cells = grid.point_cells(p);
            let near = cells.into_iter().flatten().any(on_the_frame);
            anchored[p] && !grid.is_border_point(p) && !near
        })
    };
    // Every 4x4 board that has a loop, with all of its loops.
    let grid = Grid::new(4);
    let (mut with_loops, mut loops, mut spreading) = (0, 0, 0);
    let (mut fixed, mut both_ways) = (0, 0);
    for mask in 0u32..1 << 16 {
        let blocked: Vec<bool> = (0..16).map(|cell| mask & (1 << cell) != 0).collect();
        // A loop visits as many dark cells as light ones.
        let open = |dark: bool| {
            let cells = (0..16).filter(|&c| !blocked[c] && grid.is_dark(c) == dark);
            cells.count()
        };
        if open(true) != open(false) || open(true) < 2 {
            continue;
        }
        let table = LoopTable::new(&Board::with_blocked(4, blocked));
        let all: Vec<Loop> = (0..table.count()).map(|i| table.nth(i)).collect();
        let Some(lp) = all.first() else {
            continue;
        };
        with_loops += 1;
        loops += all.len();
        let anchored = anchored_points(lp);
        assert_eq!(anchored, joined_to_the_frame(lp), "\n{}", lp.to_ascii());
        spreading += usize::from(spreads(lp, &anchored));
        // An anchored point is inside no loop.
        for lp in &all {
            let inside = lp.inside();
            assert!(
                (0..grid.n_points()).all(|p| !(anchored[p] && inside[p])),
                "\n{}",
                lp.to_ascii()
            );
        }
        // A side that ends at an anchored point is crossed in one direction
        // only, whatever the loop; other sides may be crossed in both.
        for side in 0..grid.n_sides() {
            let directions = |forward: bool| {
                let crossed = all.iter().filter(|lp| lp.forward()[side] == Some(forward));
                crossed.count()
            };
            let (p, q) = grid.side_points(side);
            if anchored[p] || anchored[q] {
                assert!(
                    directions(true) == 0 || directions(false) == 0,
                    "side {side} of\n{}",
                    lp.to_ascii()
                );
                fixed += usize::from(directions(true) + directions(false) > 0);
            } else {
                both_ways += usize::from(directions(true) > 0 && directions(false) > 0);
            }
        }
    }
    assert_eq!((with_loops, loops), (196, 213));
    assert!(spreading > 0 && fixed > 0 && both_ways > 0);
    // Boards with many blocked cells, on which the anchoring has more to do.
    let mut spreading = 0;
    for lp in boards(&[(6, 4), (7, 5), (8, 6), (9, 9)], 6) {
        let anchored = anchored_points(&lp);
        assert_eq!(anchored, joined_to_the_frame(&lp), "\n{}", lp.to_ascii());
        let inside = lp.inside();
        assert!((0..lp.grid().n_points()).all(|p| !(anchored[p] && inside[p])));
        spreading += usize::from(spreads(&lp, &anchored));
    }
    assert!(spreading > 0);
}

#[test]
fn clue_statistics_add_up() {
    for lp in boards(&[(8, 0), (8, 2)], 2) {
        for (variant, opts, name) in configs() {
            let (mut d, order) = draft_of(variant, &lp, &opts, 1);
            let mut cap = Tier::Hard.cap(variant);
            reduce(&mut d, &order, cap.as_mut());
            let puzzle = d.puzzle();
            let stats = clue_stats(&puzzle, &lp);
            assert_eq!(stats.total, puzzle.clues.len(), "{name}");
            assert_eq!(
                stats.walls
                    + stats.n_posts()
                    + stats.n_one_way()
                    + stats.arrows
                    + stats.line_counts
                    + stats.lakes
                    + stats.counts,
                stats.total,
                "{name}"
            );
        }
    }
}

#[test]
fn lakes_are_stretches_with_several_strokes() {
    let opts = LakeOptions::default();
    let mut covered = 0;
    let mut open = 0;
    for lp in boards(&[(6, 0), (8, 0), (8, 2), (10, 0)], 5) {
        let grid = lp.grid();
        let lakes = cut_lakes(&lp, &opts, &mut Rng64::new(77));
        let mut taken = vec![false; grid.n_cells()];
        for cells in &lakes {
            assert!((opts.min_cells..=opts.max_cells).contains(&cells.len()));
            assert!(cells.windows(2).all(|w| w[0] < w[1]), "cells are sorted");
            assert!(stroke_count(grid, cells, opts.min_strokes) >= opts.min_strokes);
            assert!(lp.satisfies(&Clue::Lake {
                cells: cells.clone()
            }));
            for &c in cells {
                assert!(
                    !taken[c] && !lp.blocked[c],
                    "lakes overlap or cover a blocked cell"
                );
                taken[c] = true;
            }
        }
        covered += taken.iter().filter(|&&t| t).count();
        open += lp.n_open();
    }
    // Lakes are meant to cover most of a board.
    assert!(
        covered * 2 > open,
        "lakes cover only {covered} of {open} cells"
    );
}

#[test]
fn single_cells_as_lakes_spell_the_loop_clockwise_from_a_random_cell() {
    let one_by_one = LakeOptions {
        min_cells: 1,
        max_cells: 1,
        max_gap: 0,
        min_strokes: 1,
    };
    for lp in boards(&[(6, 0), (6, 2), (8, 2)], 2) {
        let grid = lp.grid();
        let mut first_cells = Vec::new();
        for seed in 0..20 {
            let lakes = cut_lakes(&lp, &one_by_one, &mut Rng64::new(seed));
            assert!(lakes.iter().all(|lake| lake.len() == 1), "{lakes:?}");
            let walk: Vec<CellId> = lakes.iter().map(|lake| lake[0]).collect();
            // The walk goes once around the loop.
            let mut cells = walk.clone();
            cells.sort_unstable();
            cells.dedup();
            assert_eq!((walk.len(), cells.len()), (lp.n_open(), lp.n_open()));
            let step = |i: usize| (walk[i], walk[(i + 1) % walk.len()]);
            assert!((0..walk.len()).all(|i| {
                let (from, to) = step(i);
                grid.side_between(from, to)
                    .is_some_and(|side| lp.lines[side])
            }));
            // Twice the area the walk goes around, counted positive for a
            // clockwise walk (rows grow downward).
            let area: i64 = (0..walk.len())
                .map(|i| {
                    let (from, to) = step(i);
                    let ((r0, c0), (r1, c1)) = (grid.cell_rc(from), grid.cell_rc(to));
                    (c0 * r1) as i64 - (c1 * r0) as i64
                })
                .sum();
            assert!(area > 0, "counterclockwise: {walk:?}");
            first_cells.push(walk[0]);
        }
        first_cells.sort_unstable();
        first_cells.dedup();
        assert!(first_cells.len() >= 8, "starts: {first_cells:?}");
    }
}

#[test]
fn lakes_take_every_size_and_every_gap_the_options_allow() {
    // With one walk asked for every stretch passes, so that only the sizes
    // and the gaps are left to chance.
    let opts = LakeOptions {
        min_cells: 3,
        max_cells: 6,
        max_gap: 2,
        min_strokes: 1,
    };
    let mut sizes = [0; 7];
    let mut gaps = [0; 3];
    for lp in boards(&[(8, 0), (8, 2)], 2) {
        let cycle = lp.cycle();
        let m = cycle.len();
        let mut place = vec![usize::MAX; lp.grid().n_cells()];
        for (i, &cell) in cycle.iter().enumerate() {
            place[cell] = i;
        }
        // Where on the loop a lake begins: at its one cell that does not
        // follow another cell of the lake.
        let begin = |lake: &Vec<CellId>| {
            let follows = |&at: &usize| lake.contains(&cycle[(at + m - 1) % m]);
            let places = lake.iter().map(|&cell| place[cell]);
            let firsts: Vec<usize> = places.filter(|at| !follows(at)).collect();
            assert_eq!(firsts.len(), 1, "not one stretch: {lake:?}");
            firsts[0]
        };
        for seed in 0..25 {
            let lakes = cut_lakes(&lp, &opts, &mut Rng64::new(seed));
            let start = begin(&lakes[0]);
            // The cells from the start of the first lake to the end of the
            // last one so far.
            let mut done = 0;
            for (i, lake) in lakes.iter().enumerate() {
                assert!((opts.min_cells..=opts.max_cells).contains(&lake.len()));
                let offset = (begin(lake) + m - start) % m;
                assert!(offset >= done, "lakes overlap or go backward");
                assert!(offset + lake.len() <= m, "a lake beyond the start");
                if i > 0 {
                    assert!(offset - done <= opts.max_gap, "gap of {}", offset - done);
                    gaps[offset - done] += 1;
                }
                sizes[lake.len()] += 1;
                done = offset + lake.len();
            }
            // The cut goes on while a lake still fits behind the last gap.
            assert!(
                m - done < opts.min_cells + opts.max_gap,
                "{} left",
                m - done
            );
        }
    }
    assert!(sizes[3..].iter().all(|&count| count > 0), "sizes {sizes:?}");
    assert!(gaps.iter().all(|&count| count > 0), "gaps {gaps:?}");
}

/// Hamiltonian paths of the induced grid graph by trying every order of the
/// cells; a path and its reverse counted once.
fn strokes_by_permutation(grid: Grid, cells: &[CellId]) -> u32 {
    fn walk(grid: Grid, cells: &[CellId], used: &mut Vec<bool>, last: CellId, left: usize) -> u32 {
        if left == 0 {
            return 1;
        }
        let mut total = 0;
        for i in 0..cells.len() {
            if !used[i] && grid.side_between(last, cells[i]).is_some() {
                used[i] = true;
                total += walk(grid, cells, used, cells[i], left - 1);
                used[i] = false;
            }
        }
        total
    }
    let k = cells.len();
    if k <= 1 {
        return k as u32;
    }
    let mut directed = 0;
    for start in 0..k {
        let mut used = vec![false; k];
        used[start] = true;
        directed += walk(grid, cells, &mut used, cells[start], k - 1);
    }
    directed / 2
}

#[test]
fn stroke_count_matches_brute_force() {
    let grid = Grid::new(4);
    let boxes: [Vec<CellId>; 2] = [
        (0..3)
            .flat_map(|r| (0..3).map(move |c| (r, c)))
            .map(|(r, c)| grid.cell(r, c))
            .collect(),
        (0..2)
            .flat_map(|r| (0..4).map(move |c| (r, c)))
            .map(|(r, c)| grid.cell(r + 1, c))
            .collect(),
    ];
    let mut checked = 0;
    let mut with_several = 0;
    for cells_of_box in &boxes {
        for mask in 0u32..(1 << cells_of_box.len()) {
            if mask.count_ones() > 6 {
                continue;
            }
            let cells: Vec<CellId> = (0..cells_of_box.len())
                .filter(|&i| mask & (1 << i) != 0)
                .map(|i| cells_of_box[i])
                .collect();
            let expected = strokes_by_permutation(grid, &cells);
            assert_eq!(
                stroke_count(grid, &cells, u32::MAX / 2),
                expected,
                "{cells:?}"
            );
            for cap in [1, 2, 3] {
                assert_eq!(
                    stroke_count(grid, &cells, cap),
                    expected.min(cap),
                    "{cells:?}"
                );
            }
            checked += 1;
            with_several += u32::from(expected >= 2);
        }
    }
    // 713 groups of at most six cells in the two boxes, 49 of them with a choice.
    assert_eq!((checked, with_several), (713, 49));
}

/// One attempt of [`thin_to`] as its documentation has it: the puzzle and its
/// real tier.
fn attempt(
    variant: VariantId,
    lp: &Loop,
    opts: &Options,
    target: usize,
    seed: u64,
    number: u32,
) -> (Puzzle, usize) {
    let mut rng = Rng64::new(sub_seed(seed, u64::from(number)));
    let (mut d, order) = draft(variant, lp, opts, &mut rng);
    reduce(&mut d, &order, Tier::ALL[target].cap(variant).as_mut());
    let mut puzzle = d.puzzle();
    if variant == VariantId::OneWay && opts.oneway_profile == OneWayProfile::Tutorial {
        show_crossings(&mut puzzle, lp, TUTORIAL_CROSSINGS, &mut rng);
    }
    let tier = (0..=target).find(|&tier| within(tier, variant, &puzzle));
    (puzzle, tier.expect("solved within the target"))
}

#[test]
fn thin_to_makes_the_attempts_it_documents() {
    let max_attempts = 3;
    // Cases in which a retry gave the target, in which the attempts differ in
    // tier, and in which the best of them is not the last.
    let (mut retried, mut uneven, mut early_best) = (0, 0, 0);
    let mut exact = [0; Tier::ALL.len()];
    for (b, lp) in boards(&[(6, 0), (8, 0), (8, 2)], 3).iter().enumerate() {
        for (variant, opts, name) in configs() {
            for (target, exact) in exact.iter_mut().enumerate() {
                let mut caps = tier_caps(variant);
                let seed = 100 + b as u64;
                let made = thin_to(variant, lp, &opts, &mut caps, target, seed, max_attempts);
                assert!(lp.satisfies_all(&made.puzzle), "{name}");
                assert!(is_unique(&made.puzzle), "{name}");
                // The real tier is the first one within which the puzzle is
                // solved.
                for tier in 0..Tier::ALL.len() {
                    let solved = within(tier, variant, &made.puzzle);
                    assert_eq!(solved, tier >= made.tier, "{name}: tier {tier}");
                }
                assert_eq!(made.exact, made.tier == target, "{name}");
                // Attempt by attempt: the first one of the target's tier ends
                // the search, otherwise the first of the highest tier wins.
                let mut attempts = Vec::new();
                for number in 0..max_attempts {
                    attempts.push(attempt(variant, lp, &opts, target, seed, number));
                    if attempts[attempts.len() - 1].1 == target {
                        break;
                    }
                }
                let highest = attempts.iter().map(|a| a.1).max().expect("an attempt");
                let best = attempts.iter().position(|a| a.1 == highest);
                let (puzzle, tier) = &attempts[best.expect("the highest tier")];
                assert_eq!(made.puzzle, *puzzle, "{name}: target {target}");
                assert_eq!(made.tier, *tier, "{name}: target {target}");
                assert_eq!(made.attempts as usize, attempts.len(), "{name}");
                *exact += usize::from(made.exact);
                retried += usize::from(made.exact && made.attempts > 1);
                uneven += usize::from(attempts.iter().any(|a| a.1 != highest));
                early_best += usize::from(attempts[attempts.len() - 1].1 != highest);
            }
        }
    }
    assert!(exact.iter().all(|&count| count > 0), "{exact:?}");
    assert!(retried > 0 && uneven > 0 && early_best > 0);
}

#[test]
fn the_tier_of_a_tutorial_puzzle_is_measured_with_its_crossings() {
    let opts = Options {
        oneway_profile: OneWayProfile::Tutorial,
        ..Options::default()
    };
    let (variant, hard) = (VariantId::OneWay, 2);
    // Look for a puzzle that is hard as thinned and easier with the crossed
    // one-way sides that are put on show.
    let sampled = boards(&[(6, 0)], 4);
    let found = sampled.iter().find_map(|lp| {
        (0..40).find_map(|seed| {
            let (puzzle, tier) = attempt(variant, lp, &opts, hard, seed, 0);
            let mut thinned = puzzle.clone();
            thinned
                .clues
                .truncate(puzzle.clues.len() - TUTORIAL_CROSSINGS);
            let lowered = tier < hard && !within(hard - 1, variant, &thinned);
            lowered.then_some((lp, seed, puzzle, tier))
        })
    });
    let (lp, seed, puzzle, tier) = found.expect("crossings that make a puzzle easier");
    let made = thin_to(variant, lp, &opts, &mut tier_caps(variant), hard, seed, 1);
    assert_eq!(made.puzzle, puzzle);
    assert_eq!((made.tier, made.exact, made.attempts), (tier, false, 1));
}

/// Checks [`show_crossings`] on one puzzle of the one-way variant for several
/// counts, and returns the number of crossed sides that are free for a mark:
/// no clue on them yet and no fixed direction.
fn check_shown_crossings(lp: &Loop, before: &Puzzle) -> usize {
    let grid = lp.grid();
    let outside = joined_to_the_frame(lp);
    let taken: Vec<usize> = before.clues.iter().map(|c| clue_side(grid, c)).collect();
    let free: Vec<usize> = (0..grid.n_sides())
        .filter(|&side| {
            let (p, q) = grid.side_points(side);
            lp.lines[side] && !outside[p] && !outside[q] && !taken.contains(&side)
        })
        .collect();
    for count in [0, 1, 3, 1000] {
        let mut puzzle = before.clone();
        let added = show_crossings(&mut puzzle, lp, count, &mut Rng64::new(3));
        // Every free crossed side is taken before the function gives up.
        assert_eq!(added, count.min(free.len()));
        assert_eq!(puzzle.clues.len(), before.clues.len() + added);
        assert_eq!(puzzle.clues[..before.clues.len()], before.clues[..]);
        assert!(lp.satisfies_all(&puzzle));
        // The new marks are on free sides, one each, in the order of the
        // sides.
        let marked: Vec<usize> = puzzle.clues[before.clues.len()..]
            .iter()
            .map(|clue| match clue {
                Clue::OneWay { side, .. } => *side,
                other => panic!("not a one-way mark: {other:?}"),
            })
            .collect();
        assert!(marked.iter().all(|side| free.contains(side)), "{marked:?}");
        assert!(marked.windows(2).all(|w| w[0] < w[1]), "{marked:?}");
        let mut again = before.clone();
        show_crossings(&mut again, lp, count, &mut Rng64::new(3));
        assert_eq!(puzzle, again, "not deterministic");
    }
    // A single mark goes to a side drawn at random.
    if free.len() >= 6 {
        let mut drawn: Vec<usize> = (0..40)
            .map(|seed| {
                let mut puzzle = before.clone();
                show_crossings(&mut puzzle, lp, 1, &mut Rng64::new(seed));
                clue_side(grid, puzzle.clues.last().expect("a mark"))
            })
            .collect();
        drawn.sort_unstable();
        drawn.dedup();
        assert!(drawn.len() >= 4, "{drawn:?} of {free:?}");
    }
    free.len()
}

#[test]
fn shown_crossings_are_true_and_sit_on_free_sides() {
    let tutorial = Options {
        oneway_profile: OneWayProfile::Tutorial,
        ..Options::default()
    };
    // Crossed sides that an arrow, and nothing but the arrow, keeps a mark off.
    let mut kept_off_by_an_arrow = 0;
    for lp in boards(&[(6, 0), (6, 2), (8, 2)], 3) {
        let grid = lp.grid();
        let variant = VariantId::OneWay;
        // Walls and one-way marks: a thinned puzzle of the standard profile.
        let (mut d, order) = draft_of(variant, &lp, &Options::default(), 17);
        reduce(&mut d, &order, Tier::Medium.cap(variant).as_mut());
        assert!(check_shown_crossings(&lp, &d.puzzle()) > 0);
        // Arrows as well: a thinned puzzle of the tutorial profile.
        let (mut d, order) = draft_of(variant, &lp, &tutorial, 17);
        reduce(&mut d, &order, Tier::Easy.cap(variant).as_mut());
        let thinned = d.puzzle();
        check_shown_crossings(&lp, &thinned);
        // An arrow on every other crossed side and no other clue.
        let (full, _) = draft_of(variant, &lp, &tutorial, 17);
        let mut arrows = full.puzzle();
        arrows
            .clues
            .retain(|clue| matches!(clue, Clue::Arrow { .. }));
        assert_eq!(arrows.clues.len(), lp.n_open());
        let mut every_other = arrows.clone();
        every_other.clues = arrows.clues.iter().step_by(2).cloned().collect();
        let free = check_shown_crossings(&lp, &every_other);
        // With an arrow on every crossed side no side is free.
        assert_eq!(check_shown_crossings(&lp, &arrows), 0);
        let mut bare = arrows.clone();
        bare.clues.clear();
        let without_arrows = check_shown_crossings(&lp, &bare);
        assert!(free > 0 && free < without_arrows);
        kept_off_by_an_arrow += without_arrows - free;
        // In the thinned tutorial puzzle, too, arrows sit on sides that would
        // otherwise be free.
        let outside = joined_to_the_frame(&lp);
        let on_free_sides = thinned.clues.iter().filter(|clue| {
            let (p, q) = grid.side_points(clue_side(grid, clue));
            matches!(clue, Clue::Arrow { .. }) && !outside[p] && !outside[q]
        });
        kept_off_by_an_arrow += on_free_sides.count();
    }
    assert!(kept_off_by_an_arrow > 0);
}

#[test]
fn the_one_way_tutorial_has_one_way_sides_of_both_kinds() {
    let opts = Options {
        oneway_profile: OneWayProfile::Tutorial,
        ..Options::default()
    };
    let (mut arrows, mut walls, mut live, mut dead) = (0, 0, 0, 0);
    for (b, lp) in boards(&[(6, 0), (6, 2), (8, 0)], 4).iter().enumerate() {
        let grid = lp.grid();
        let mut caps = tier_caps(VariantId::OneWay);
        let made = thin_to(VariantId::OneWay, lp, &opts, &mut caps, 0, b as u64, 1);
        assert!(made.exact, "the easy tier is always exact");
        assert!(lp.satisfies_all(&made.puzzle));
        assert!(is_unique(&made.puzzle));
        // No side carries two clues.
        let mut sides: Vec<usize> = made
            .puzzle
            .clues
            .iter()
            .map(|c| clue_side(grid, c))
            .collect();
        sides.sort_unstable();
        assert!(
            sides.windows(2).all(|w| w[0] != w[1]),
            "a side with two clues"
        );
        let stats = clue_stats(&made.puzzle, lp);
        assert!(stats.one_way_live >= TUTORIAL_CROSSINGS, "{stats:?}");
        arrows += stats.arrows;
        walls += stats.walls;
        live += stats.one_way_live;
        dead += stats.one_way_dead;
    }
    // One-way sides are most of the clues, crossed and uncrossed ones; arrows
    // and walls fill the gaps. A single board may lack any of the kinds but the
    // crossed sides put on show.
    assert!(arrows > 0 && walls > 0 && dead > live);
    assert!(
        live + dead > arrows + walls,
        "{live} + {dead} one-way sides, {arrows} arrows, {walls} walls"
    );
}
