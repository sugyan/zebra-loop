//! Every propagation rule on its own, on small hand-built states: what it
//! derives, what it leaves alone, and what it reports as a contradiction.

mod common;

use common::*;
use zebra_loop_core::{Board, Dir, Grid, Mark, PointId, Puzzle, SideId};
use zebra_loop_solver::engine::{
    Contradiction, Outcome, Rules, State, propagate, propagate_rounds,
};

use Mark::{Cross, Line};

/// The side of cell `(r, c)` in direction `dir`.
fn side(g: Grid, r: usize, c: usize, dir: Dir) -> SideId {
    g.cell_side(g.cell(r, c), dir).expect("no such side")
}

/// The corners NW, NE, SE, SW of cell `(r, c)`.
fn corners(g: Grid, r: usize, c: usize) -> [PointId; 4] {
    g.cell_points(g.cell(r, c))
}

/// Every decided side with its mark, in side order.
fn decided(state: &State) -> Vec<(SideId, Mark)> {
    (0..state.grid().n_sides())
        .map(|s| (s, state.mark(s)))
        .filter(|&(_, mark)| mark != Mark::Unknown)
        .collect()
}

fn sorted(mut marks: Vec<(SideId, Mark)>) -> Vec<(SideId, Mark)> {
    marks.sort_by_key(|&(side, _)| side);
    marks
}

/// The two sides of each corner cell.
fn corner_sides(g: Grid) -> Vec<SideId> {
    let m = g.n() - 1;
    vec![
        side(g, 0, 0, Dir::E),
        side(g, 0, 0, Dir::S),
        side(g, 0, m, Dir::W),
        side(g, 0, m, Dir::S),
        side(g, m, 0, Dir::E),
        side(g, m, 0, Dir::N),
        side(g, m, m, Dir::W),
        side(g, m, m, Dir::N),
    ]
}

/// A state of an open board with some sides set by hand.
fn hand_built(n: usize, clues: &[Clue], marks: &[(SideId, Mark)]) -> State {
    let mut state = State::new(&with_clues(&board(n, &[]), clues));
    for &(side, mark) in marks {
        state.set(side, mark);
    }
    state
}

/// Asserts that no point label is known beyond the frame.
fn assert_no_labels(state: &State) {
    let g = state.grid();
    for p in 0..g.n_points() {
        assert_eq!(state.label(p).is_some(), g.is_border_point(p), "point {p}");
    }
}

// ----- CELL -----

#[test]
fn cell_completes_cells_with_two_usable_sides() {
    let g = Grid::new(4);
    let mut state = hand_built(4, &[], &[]);
    assert_eq!(propagate(&mut state, Rules::CELL), Ok(true));
    let expect = corner_sides(g).into_iter().map(|s| (s, Line)).collect();
    assert_eq!(decided(&state), sorted(expect));
    assert_eq!(propagate(&mut state, Rules::CELL), Ok(false));
    assert_no_labels(&state);

    // Two sides ruled out by hand: the other two are the cell's exits.
    let g = Grid::new(6);
    let marks = [
        (side(g, 2, 2, Dir::N), Cross),
        (side(g, 2, 2, Dir::E), Cross),
    ];
    let mut state = hand_built(6, &[], &marks);
    propagate(&mut state, Rules::CELL).unwrap();
    assert_eq!(state.mark(side(g, 2, 2, Dir::S)), Line);
    assert_eq!(state.mark(side(g, 2, 2, Dir::W)), Line);
}

#[test]
fn cell_closes_cells_with_two_lines() {
    let g = Grid::new(6);
    let marks = [(side(g, 2, 2, Dir::N), Line), (side(g, 2, 2, Dir::E), Line)];
    let mut state = hand_built(6, &[], &marks);
    propagate(&mut state, Rules::CELL).unwrap();
    assert_eq!(state.mark(side(g, 2, 2, Dir::S)), Cross);
    assert_eq!(state.mark(side(g, 2, 2, Dir::W)), Cross);
    // Besides the eight corner lines nothing else follows.
    assert_eq!(decided(&state).len(), 2 + 2 + 8);
}

#[test]
fn cell_contradictions() {
    let g = Grid::new(6);
    let three_lines = [Dir::N, Dir::E, Dir::S].map(|d| (side(g, 2, 2, d), Line));
    let mut state = hand_built(6, &[], &three_lines);
    assert_eq!(propagate(&mut state, Rules::CELL), Err(Contradiction));
    assert_eq!(propagate(&mut state, Rules::LOOP | Rules::EXACT), Ok(false));

    let three_crosses = [Dir::N, Dir::E, Dir::S].map(|d| (side(g, 2, 2, d), Cross));
    let mut state = hand_built(6, &[], &three_crosses);
    assert_eq!(propagate(&mut state, Rules::CELL), Err(Contradiction));

    // A corner cell next to a black cell has one side left.
    let mut state = State::new(&board(4, &[(0, 1)]));
    assert_eq!(propagate(&mut state, Rules::CELL), Err(Contradiction));
}

// ----- LOOP -----

/// The path (0,0) - (0,1) - (1,1) - (1,0) and the side that would close it.
fn hook(g: Grid) -> ([(SideId, Mark); 3], SideId) {
    let path = [
        (side(g, 0, 0, Dir::E), Line),
        (side(g, 0, 1, Dir::S), Line),
        (side(g, 1, 1, Dir::W), Line),
    ];
    (path, side(g, 0, 0, Dir::S))
}

#[test]
fn loop_crosses_the_side_that_would_close_a_path() {
    let g = Grid::new(4);
    let (path, closing) = hook(g);
    let mut state = hand_built(4, &[], &path);
    assert_eq!(state.path_end(g.cell(0, 0)), Some((g.cell(1, 0), 4)));
    assert_eq!(propagate(&mut state, Rules::LOOP), Ok(true));
    let mut expect = path.to_vec();
    expect.push((closing, Cross));
    assert_eq!(decided(&state), sorted(expect));
    assert_no_labels(&state);
}

#[test]
fn loop_follows_a_path_as_it_grows() {
    // Two rows of three cells side by side. Joining them at one end leaves
    // the two cells at the other end as the ends of one path, although none
    // of their own sides has changed.
    let g = Grid::new(6);
    let rows = [
        (side(g, 0, 0, Dir::E), Line),
        (side(g, 0, 1, Dir::E), Line),
        (side(g, 1, 0, Dir::E), Line),
        (side(g, 1, 1, Dir::E), Line),
    ];
    let mut state = hand_built(6, &[], &rows);
    assert_eq!(propagate(&mut state, Rules::LOOP), Ok(false));
    state.set(side(g, 0, 2, Dir::S), Line);
    assert_eq!(state.path_end(g.cell(0, 0)), Some((g.cell(1, 0), 6)));
    assert_eq!(propagate(&mut state, Rules::LOOP), Ok(true));
    assert_eq!(state.mark(side(g, 0, 0, Dir::S)), Cross);
    assert_eq!(state.n_unknown(), 60 - 6);
}

#[test]
fn loop_lets_the_full_loop_close() {
    let mut state = hand_built(2, &[], &[(0, Line), (1, Line), (2, Line)]);
    assert_eq!(propagate(&mut state, Rules::LOOP), Ok(false));
    assert_eq!(state.mark(3), Mark::Unknown);
    assert_eq!(propagate(&mut state, Rules::LOOP | Rules::CELL), Ok(true));
    assert_eq!(state.mark(3), Line);
    assert!(state.to_solution().is_some());
}

#[test]
fn loop_reports_a_loop_that_misses_cells() {
    let g = Grid::new(4);
    let (path, closing) = hook(g);
    let mut state = hand_built(4, &[], &path);
    state.set(closing, Line);
    assert_eq!(propagate(&mut state, Rules::EXACT), Ok(false));
    assert_eq!(propagate(&mut state, Rules::LOOP), Err(Contradiction));
}

#[test]
fn loop_abstains_while_a_cell_has_three_lines() {
    let g = Grid::new(6);
    let (path, closing) = hook(g);
    let overfull = [Dir::N, Dir::E, Dir::S].map(|d| (side(g, 3, 3, d), Line));
    let mut state = hand_built(6, &[], &overfull);
    for (side, mark) in path {
        state.set(side, mark);
    }
    // The paths are not maintained in such a state, so LOOP keeps quiet and
    // leaves the verdict to CELL.
    assert_eq!(propagate(&mut state, Rules::LOOP), Ok(false));
    assert_eq!(state.mark(closing), Mark::Unknown);
    state.set(closing, Line);
    assert_eq!(propagate(&mut state, Rules::LOOP), Ok(false));
    assert_eq!(propagate(&mut state, Rules::CELL), Err(Contradiction));

    // The same when the path was there first and its ends are still known.
    let mut state = hand_built(6, &[], &path);
    for (side, mark) in overfull {
        state.set(side, mark);
    }
    for rules in [Rules::LOOP, Rules::JUNCTION] {
        let start = state.checkpoint();
        assert!(propagate(&mut state, rules).is_ok(), "{rules}");
        assert_eq!(state.mark(closing), Mark::Unknown, "{rules}");
        state.rollback(start);
    }
}

// ----- EXACT -----

#[test]
fn exact_crosses_the_rest_when_the_count_is_reached() {
    let g = Grid::new(6);
    for line in g.lines() {
        let along: Vec<SideId> = g.line_sides(line).collect();
        let mut state = hand_built(6, &[Clue::Count(line, 0)], &[]);
        assert_eq!(propagate(&mut state, Rules::EXACT), Ok(true));
        let expect = along.iter().map(|&s| (s, Cross)).collect();
        assert_eq!(decided(&state), sorted(expect), "{line}");
        assert_no_labels(&state);

        // One line on it is not enough for a count of 2, a second one is.
        let mut state = hand_built(6, &[Clue::Count(line, 2)], &[(along[1], Line)]);
        assert_eq!(propagate(&mut state, Rules::EXACT), Ok(false));
        state.set(along[4], Line);
        assert_eq!(propagate(&mut state, Rules::EXACT), Ok(true));
        let marks = [Cross, Line, Cross, Cross, Line, Cross];
        let expect = along.iter().copied().zip(marks).collect();
        assert_eq!(decided(&state), sorted(expect), "{line}");
    }
}

#[test]
fn exact_lines_the_rest_when_every_open_side_is_needed() {
    let g = Grid::new(6);
    for line in g.lines() {
        let along: Vec<SideId> = g.line_sides(line).collect();
        let mut state = hand_built(6, &[Clue::Count(line, 6)], &[]);
        assert_eq!(propagate(&mut state, Rules::EXACT), Ok(true));
        let expect = along.iter().map(|&s| (s, Line)).collect();
        assert_eq!(decided(&state), sorted(expect), "{line}");
        assert_no_labels(&state);

        // A wall leaves five places for a count of 4, a cross on top just four.
        let clues = [Clue::Count(line, 4), Clue::Wall(along[2])];
        let mut state = hand_built(6, &clues, &[]);
        assert_eq!(propagate(&mut state, Rules::EXACT), Ok(false));
        state.set(along[5], Cross);
        assert_eq!(propagate(&mut state, Rules::EXACT), Ok(true));
        let marks = [Line, Line, Cross, Line, Line, Cross];
        let expect = along.iter().copied().zip(marks).collect();
        assert_eq!(decided(&state), sorted(expect), "{line}");
    }
}

#[test]
fn exact_serves_every_count_by_itself() {
    // Two counts that meet at the centre of the board, both settled at once,
    // and a third one that has nothing to say yet.
    let g = Grid::new(4);
    let clues = [
        Clue::Count(vertical(2), 0),
        Clue::Count(horizontal(2), 4),
        Clue::Count(horizontal(3), 2),
    ];
    let mut state = hand_built(4, &clues, &[]);
    propagate(&mut state, Rules::EXACT).unwrap();
    let crosses = g.line_sides(vertical(2)).map(|s| (s, Cross));
    let lines = g.line_sides(horizontal(2)).map(|s| (s, Line));
    assert_eq!(decided(&state), sorted(crosses.chain(lines).collect()));
}

#[test]
fn exact_contradictions() {
    let g = Grid::new(6);
    for line in g.lines() {
        let along: Vec<SideId> = g.line_sides(line).collect();
        let three_lines = [0, 2, 4].map(|i| (along[i], Line));
        let mut state = hand_built(6, &[Clue::Count(line, 2)], &three_lines);
        assert!(propagate(&mut state, Rules::CELL | Rules::LOOP).is_ok());
        assert_eq!(propagate(&mut state, Rules::EXACT), Err(Contradiction));

        let three_crosses = [0, 2, 4].map(|i| (along[i], Cross));
        let mut state = hand_built(6, &[Clue::Count(line, 4)], &three_crosses);
        assert_eq!(propagate(&mut state, Rules::EXACT), Err(Contradiction));

        // Unmeetable as given: a wall on a line that is crossed everywhere.
        let clues = [Clue::Count(line, 6), Clue::Wall(along[3])];
        let mut state = hand_built(6, &clues, &[]);
        assert_eq!(propagate(&mut state, Rules::EXACT), Err(Contradiction));
        let mut state = hand_built(6, &clues, &[]);
        assert!(propagate(&mut state, Rules::ALL - Rules::EXACT).is_ok());
    }

    // Black cells take places away as walls do.
    let puzzle = with_clues(&board(4, &[(1, 2)]), &[Clue::Count(horizontal(1), 4)]);
    assert_eq!(
        propagate(&mut State::new(&puzzle), Rules::EXACT),
        Err(Contradiction)
    );
}

// ----- LABEL_LINE -----

#[test]
fn label_line_separates_the_end_points() {
    let g = Grid::new(4);
    let (rim, inner) = (side(g, 0, 0, Dir::E), side(g, 1, 1, Dir::E));
    let mut state = hand_built(4, &[], &[(rim, Line), (inner, Line)]);
    assert_eq!(propagate(&mut state, Rules::LABEL_LINE), Ok(true));
    // The side at the rim has one end point on the frame: the other is inside.
    assert_eq!(state.label(g.point(1, 1)), Some(true));
    // An inner side only relates its end points.
    let (p, q) = g.side_points(inner);
    assert_eq!(state.relation(p, q), Some(true));
    assert_eq!((state.label(p), state.label(q)), (None, None));
    assert_eq!(decided(&state), sorted(vec![(rim, Line), (inner, Line)]));
    assert_eq!(propagate(&mut state, Rules::LABEL_LINE), Ok(false));
}

#[test]
fn label_line_contradiction() {
    let g = Grid::new(4);
    let inner = side(g, 1, 1, Dir::E);
    let (p, q) = g.side_points(inner);
    let mut state = hand_built(4, &[], &[(inner, Line)]);
    state.relate(p, q, false).unwrap();
    assert_eq!(propagate(&mut state, Rules::LABEL_CROSS), Ok(false));
    assert_eq!(propagate(&mut state, Rules::LABEL_LINE), Err(Contradiction));
}

// ----- LABEL_FULL -----

#[test]
fn label_full_joins_the_banks_of_a_stretch() {
    let g = Grid::new(6);
    let [nw, ne, se, sw] = corners(g, 2, 2);
    let elsewhere = side(g, 4, 4, Dir::E);
    let marks = [
        (side(g, 2, 2, Dir::N), Line),
        (side(g, 2, 2, Dir::S), Line),
        (side(g, 2, 2, Dir::E), Cross),
        (side(g, 2, 2, Dir::W), Cross),
        (elsewhere, Cross),
    ];
    let mut state = hand_built(6, &[], &marks);
    assert_eq!(propagate(&mut state, Rules::LABEL_FULL), Ok(true));
    assert_eq!(state.relation(ne, se), Some(false));
    assert_eq!(state.relation(nw, sw), Some(false));
    // Nothing is said across the two lines, nor about a Cross of a cell that
    // is not full.
    assert_eq!(state.relation(nw, ne), None);
    let (p, q) = g.side_points(elsewhere);
    assert_eq!(state.relation(p, q), None);
    assert_eq!(decided(&state), sorted(marks.to_vec()));
}

#[test]
fn label_full_waits_for_the_second_line() {
    let g = Grid::new(6);
    let cross = side(g, 4, 1, Dir::E);
    let (p, q) = g.side_points(cross);
    let marks = [(side(g, 4, 1, Dir::N), Line), (cross, Cross)];
    let mut state = hand_built(6, &[], &marks);
    // One line is not a stretch yet.
    assert_eq!(propagate(&mut state, Rules::LABEL_FULL), Ok(false));
    assert_eq!(state.relation(p, q), None);
    state.set(side(g, 4, 1, Dir::W), Line);
    assert_eq!(propagate(&mut state, Rules::LABEL_FULL), Ok(true));
    assert_eq!(state.relation(p, q), Some(false));
    // A Cross that arrives at a full cell is seen as well.
    let late = side(g, 4, 1, Dir::S);
    let (p, q) = g.side_points(late);
    state.set(late, Cross);
    assert_eq!(propagate(&mut state, Rules::LABEL_FULL), Ok(true));
    assert_eq!(state.relation(p, q), Some(false));
}

#[test]
fn label_full_contradiction() {
    let g = Grid::new(6);
    let [_, ne, se, _] = corners(g, 2, 2);
    let marks = [
        (side(g, 2, 2, Dir::N), Line),
        (side(g, 2, 2, Dir::S), Line),
        (side(g, 2, 2, Dir::E), Cross),
    ];
    let mut state = hand_built(6, &[], &marks);
    state.relate(ne, se, true).unwrap();
    assert_eq!(propagate(&mut state, Rules::LABEL_LINE), Ok(true));
    assert_eq!(propagate(&mut state, Rules::LABEL_FULL), Err(Contradiction));
}

// ----- LABEL_CROSS -----

#[test]
fn label_cross_joins_the_end_points_of_every_cross() {
    let g = Grid::new(4);
    let wall = side(g, 2, 2, Dir::E);
    let mut state = State::new(&with_clues(&board(4, &[(1, 1)]), &[Clue::Wall(wall)]));
    let by_hand = side(g, 3, 0, Dir::E);
    state.set(by_hand, Cross);
    assert_eq!(propagate(&mut state, Rules::LABEL_CROSS), Ok(true));
    // The four corners of the black cell share one label.
    let [nw, ne, se, sw] = corners(g, 1, 1);
    for other in [ne, se, sw] {
        assert_eq!(state.relation(nw, other), Some(false));
    }
    assert_eq!(state.label(nw), None);
    let (p, q) = g.side_points(wall);
    assert_eq!(state.relation(p, q), Some(false));
    // A Cross that touches the frame anchors its inner end point.
    let (p, q) = g.side_points(by_hand);
    assert_eq!((state.label(p), state.label(q)), (Some(false), Some(false)));
    let (p, q) = g.side_points(side(g, 3, 1, Dir::E));
    assert_eq!(state.relation(p, q), None);
}

#[test]
fn label_cross_contradiction() {
    let g = Grid::new(4);
    let inner = side(g, 1, 1, Dir::E);
    let (p, q) = g.side_points(inner);
    let mut state = hand_built(4, &[], &[(inner, Cross)]);
    state.relate(p, q, true).unwrap();
    assert_eq!(propagate(&mut state, Rules::LABEL_FULL), Ok(false));
    assert_eq!(
        propagate(&mut state, Rules::LABEL_CROSS),
        Err(Contradiction)
    );
}

// ----- LABEL_DIAG -----

#[test]
fn label_diag_puts_the_inner_corner_of_a_corner_cell_inside() {
    let g = Grid::new(4);
    let mut state = hand_built(4, &[], &[]);
    assert_eq!(propagate(&mut state, Rules::LABEL_DIAG), Ok(true));
    // In a corner cell three corners are on the frame, so two opposite
    // corners are equal and the other two differ: the fourth is inside.
    let inner = [(1, 1), (1, 3), (3, 1), (3, 3)].map(|(pr, pc)| g.point(pr, pc));
    for p in 0..g.n_points() {
        let expect = if g.is_border_point(p) {
            Some(false)
        } else {
            inner.contains(&p).then_some(true)
        };
        assert_eq!(state.label(p), expect, "point {p}");
    }
    assert!(decided(&state).is_empty());
}

#[test]
fn label_diag_on_an_inner_cell() {
    let g = Grid::new(6);
    let [a, b, c, d] = corners(g, 2, 2);
    let mut state = hand_built(6, &[], &[]);
    state.relate(a, c, false).unwrap();
    propagate(&mut state, Rules::LABEL_DIAG).unwrap();
    assert_eq!(state.relation(b, d), Some(true));

    let mut state = hand_built(6, &[], &[]);
    state.relate(b, d, false).unwrap();
    propagate(&mut state, Rules::LABEL_DIAG).unwrap();
    assert_eq!(state.relation(a, c), Some(true));

    // Different opposite corners say nothing about the other pair.
    let mut state = hand_built(6, &[], &[]);
    state.relate(a, c, true).unwrap();
    propagate(&mut state, Rules::LABEL_DIAG).unwrap();
    assert_eq!(state.relation(b, d), None);
}

#[test]
fn label_diag_contradiction() {
    let g = Grid::new(6);
    let [a, b, c, d] = corners(g, 2, 2);
    let mut state = hand_built(6, &[], &[]);
    state.relate(a, c, false).unwrap();
    state.relate(b, d, false).unwrap();
    assert_eq!(
        propagate(&mut state, Rules::ALL - Rules::LABEL_DIAG),
        Ok(true)
    );
    assert_eq!(propagate(&mut state, Rules::LABEL_DIAG), Err(Contradiction));
}

#[test]
fn label_diag_skips_black_cells() {
    let g = Grid::new(5);
    let mut state = State::new(&board(5, &[(2, 2)]));
    let [a, b, c, d] = corners(g, 2, 2);
    state.relate(a, c, false).unwrap();
    propagate(&mut state, Rules::LABEL_DIAG).unwrap();
    assert_eq!(state.relation(b, d), None);
}

// ----- BANK -----

#[test]
fn bank_marks_sides_from_the_labels_of_their_end_points() {
    let g = Grid::new(6);
    let (different, equal) = (side(g, 1, 1, Dir::E), side(g, 3, 3, Dir::S));
    let mut state = hand_built(6, &[], &[]);
    let (p, q) = g.side_points(different);
    state.relate(p, q, true).unwrap();
    let (p, q) = g.side_points(equal);
    state.relate(p, q, false).unwrap();
    assert_eq!(propagate(&mut state, Rules::BANK), Ok(true));
    assert_eq!(
        decided(&state),
        sorted(vec![(different, Line), (equal, Cross)])
    );
    assert_eq!(propagate(&mut state, Rules::BANK), Ok(false));
}

#[test]
fn bank_and_diag_together_draw_the_corners() {
    let g = Grid::new(4);
    let mut state = hand_built(4, &[], &[]);
    propagate(&mut state, Rules::LABEL_DIAG | Rules::BANK).unwrap();
    let expect = corner_sides(g).into_iter().map(|s| (s, Line)).collect();
    assert_eq!(decided(&state), sorted(expect));
}

#[test]
fn bank_contradictions() {
    let g = Grid::new(6);
    let inner = side(g, 1, 1, Dir::E);
    let (p, q) = g.side_points(inner);
    for (mark, differ) in [(Line, false), (Cross, true)] {
        let mut state = hand_built(6, &[], &[(inner, mark)]);
        state.relate(p, q, differ).unwrap();
        assert_eq!(propagate(&mut state, Rules::BASIC), Ok(true));
        assert_eq!(propagate(&mut state, Rules::BANK), Err(Contradiction));
    }
    // The labels can also turn up after the mark.
    let mut state = hand_built(6, &[], &[(inner, Line)]);
    assert_eq!(propagate(&mut state, Rules::BANK), Ok(false));
    state.relate(p, q, false).unwrap();
    assert_eq!(propagate(&mut state, Rules::BANK), Err(Contradiction));
}

// ----- JUNCTION -----

#[test]
fn junction_takes_the_side_that_avoids_an_early_loop() {
    let g = Grid::new(4);
    // The path (0,0) - (1,0) - (1,1): cell (0,1) touches both of its ends.
    let path = [(side(g, 0, 0, Dir::S), Line), (side(g, 1, 0, Dir::E), Line)];
    let mut state = hand_built(4, &[], &path);
    let sweep = propagate_rounds(&mut state, Rules::JUNCTION, 1);
    assert_eq!((sweep.rounds, sweep.outcome), (1, Outcome::Limit));
    let mut expect = path.to_vec();
    // Cell (0,1) cannot use both sides towards the path, so it goes east.
    expect.push((side(g, 0, 1, Dir::E), Line));
    // Cell (0,0) is completed by its only other side.
    expect.push((side(g, 0, 0, Dir::E), Line));
    // Cell (2,0) cannot enter the full cell (1,0) and needs its other sides.
    expect.push((side(g, 2, 0, Dir::N), Cross));
    expect.push((side(g, 2, 0, Dir::E), Line));
    expect.push((side(g, 2, 0, Dir::S), Line));
    // The remaining corners.
    for s in corner_sides(g) {
        if !expect.iter().any(|&(known, _)| known == s) {
            expect.push((s, Line));
        }
    }
    assert_eq!(decided(&state), sorted(expect));
}

#[test]
fn junction_at_the_end_of_a_path() {
    // A hook in the middle of the board: its ends must not be joined.
    let g = Grid::new(6);
    let path = [
        (side(g, 2, 2, Dir::E), Line),
        (side(g, 2, 3, Dir::S), Line),
        (side(g, 3, 3, Dir::W), Line),
    ];
    let mut state = hand_built(6, &[], &path);
    propagate_rounds(&mut state, Rules::JUNCTION, 1);
    assert_eq!(state.mark(side(g, 2, 2, Dir::S)), Cross);

    // The full loop may close.
    let mut state = hand_built(2, &[], &[(0, Line), (1, Line), (2, Line)]);
    assert_eq!(propagate(&mut state, Rules::JUNCTION), Ok(true));
    assert!(state.to_solution().is_some());
}

/// The sides between cells that follow each other, as lines.
fn chain(g: Grid, cells: &[usize]) -> Vec<(SideId, Mark)> {
    let step = |pair: &[usize]| (g.side_between(pair[0], pair[1]).unwrap(), Line);
    cells.windows(2).map(step).collect()
}

/// A state of a board of size `n` with these black cells and a chain of lines.
fn chained(n: usize, black: &Cells, cells: &[usize]) -> State {
    let mut state = State::new(&board(n, black));
    for (side, mark) in chain(state.grid(), cells) {
        state.set(side, mark);
    }
    state
}

#[test]
fn junction_joins_the_ends_of_a_path_only_when_it_has_every_cell() {
    // From cell 2 round to cell 1, through every cell but 5 and 6.
    let path = [2, 3, 7, 11, 15, 14, 10, 9, 13, 12, 8, 4, 0, 1];
    let closing = Grid::new(4).side_between(1, 2).unwrap();
    for rules in [Rules::LOOP, Rules::JUNCTION] {
        let mut state = chained(4, &[], &path);
        propagate_rounds(&mut state, rules, 1);
        assert_eq!(state.mark(closing), Cross, "{rules}");
    }
    // With the two cells black the path has every cell.
    let mut state = chained(4, &[(1, 1), (1, 2)], &path);
    assert_eq!(propagate(&mut state, Rules::LOOP), Ok(false));
    assert_eq!(propagate(&mut state, Rules::JUNCTION), Ok(true));
    assert_eq!(state.mark(closing), Line);
}

#[test]
fn junction_joins_a_cell_to_both_ends_of_a_path_only_when_it_is_the_last_one() {
    // Round the board of size 3 from cell 1 to cell 3, through every cell but the
    // corner 0 between them and the centre.
    let path = [1, 2, 5, 8, 7, 6, 3];
    let g = Grid::new(3);
    let corner = [g.side_between(0, 1), g.side_between(0, 3)].map(Option::unwrap);
    // With a black centre the corner is the last cell.
    let mut state = chained(3, &[(1, 1)], &path);
    let sweep = propagate_rounds(&mut state, Rules::JUNCTION, 1);
    assert_eq!((sweep.rounds, sweep.outcome), (1, Outcome::Fixpoint));
    assert_eq!(corner.map(|side| state.mark(side)), [Line; 2]);
    assert!(state.to_solution().is_some());
    // With an open one it is not, and it has no other way: a contradiction of the
    // state as it stands.
    let mut state = chained(3, &[], &path);
    let sweep = propagate_rounds(&mut state, Rules::JUNCTION, 1);
    assert_eq!((sweep.rounds, sweep.outcome), (0, Outcome::Contradiction));
}

#[test]
fn junction_contradictions() {
    // The corner cell (0,0) can only be completed by closing a loop of four.
    let g = Grid::new(4);
    let (path, _) = hook(g);
    let mut state = hand_built(4, &[], &path);
    assert_eq!(propagate(&mut state, Rules::CELL), Ok(true));
    let mut state = hand_built(4, &[], &path);
    assert_eq!(propagate(&mut state, Rules::JUNCTION), Err(Contradiction));

    // A cell with a single usable side.
    let g = Grid::new(6);
    let crosses = [Dir::N, Dir::E, Dir::S].map(|d| (side(g, 2, 2, d), Cross));
    let mut state = hand_built(6, &[], &crosses);
    assert_eq!(propagate(&mut state, Rules::JUNCTION), Err(Contradiction));

    // A closed loop of four cells in the middle of the board: each of its
    // cells is complete, which is all CELL looks at.
    let ring = [
        (side(g, 2, 2, Dir::E), Line),
        (side(g, 2, 2, Dir::S), Line),
        (side(g, 3, 3, Dir::N), Line),
        (side(g, 3, 3, Dir::W), Line),
    ];
    let mut state = hand_built(6, &[], &ring);
    assert!(propagate(&mut state, Rules::CELL).is_ok());
    let mut state = hand_built(6, &[], &ring);
    assert_eq!(propagate(&mut state, Rules::JUNCTION), Err(Contradiction));
}

// ----- rounds -----

#[test]
fn rounds_are_counted_one_sweep_at_a_time() {
    let g = Grid::new(6);
    let mut state = hand_built(6, &[], &[]);
    let sweep = propagate_rounds(&mut state, Rules::BASIC, 0);
    assert_eq!((sweep.rounds, sweep.outcome), (0, Outcome::Limit));
    assert!(decided(&state).is_empty());
    // One round draws the corners and nothing else.
    let sweep = propagate_rounds(&mut state, Rules::BASIC, 1);
    assert_eq!((sweep.rounds, sweep.outcome), (1, Outcome::Fixpoint));
    let expect = corner_sides(g).into_iter().map(|s| (s, Line)).collect();
    assert_eq!(decided(&state), sorted(expect));
    let sweep = propagate_rounds(&mut state, Rules::BASIC, 7);
    assert_eq!((sweep.rounds, sweep.outcome), (0, Outcome::Fixpoint));
}

#[test]
fn stopping_at_a_limit_and_going_on_equals_one_run() {
    // A satisfiable position with a long chain of deductions: cell (2,2)
    // takes its two usable sides, which fills cell (3,2), which cuts cell
    // (3,3) down to two sides, one of them on the vertical line 4. A wall on
    // that line leaves five places for its count of 4, which keeps the chain
    // going. Every rule set needs at least six rounds for it.
    let g = Grid::new(6);
    let marks = [
        (side(g, 2, 2, Dir::N), Cross),
        (side(g, 2, 2, Dir::E), Cross),
        (side(g, 3, 2, Dir::S), Line),
        (side(g, 3, 3, Dir::N), Cross),
    ];
    let clues = [
        Clue::Count(vertical(4), 4),
        Clue::Wall(side(g, 5, 3, Dir::E)),
    ];
    for rules in rule_sets() {
        let mut whole = hand_built(6, &clues, &marks);
        let total = propagate_rounds(&mut whole, rules, u32::MAX);
        assert_eq!(total.outcome, Outcome::Fixpoint, "{rules}");
        assert!(total.rounds >= 6, "{rules}");
        assert_eq!(whole.mark(side(g, 3, 3, Dir::E)), Line, "{rules}");
        let mut stepwise = hand_built(6, &clues, &marks);
        let mut rounds = 0;
        loop {
            let sweep = propagate_rounds(&mut stepwise, rules, 1);
            rounds += sweep.rounds;
            if sweep.outcome == Outcome::Fixpoint {
                break;
            }
            assert_eq!((sweep.rounds, sweep.outcome), (1, Outcome::Limit));
        }
        assert_eq!(rounds, total.rounds, "{rules}");
        assert_eq!(snapshot(&stepwise), snapshot(&whole), "{rules}");
    }
}

#[test]
fn contradictions_carry_the_round_they_show_in() {
    let g = Grid::new(6);
    // As given: a cell with three lines.
    let three_lines = [Dir::N, Dir::E, Dir::S].map(|d| (side(g, 2, 2, d), Line));
    let mut state = hand_built(6, &[], &three_lines);
    let sweep = propagate_rounds(&mut state, Rules::BASIC, 9);
    assert_eq!((sweep.rounds, sweep.outcome), (0, Outcome::Contradiction));

    // As given, found while closing the labels.
    let inner = side(g, 1, 1, Dir::E);
    let (p, q) = g.side_points(inner);
    let mut state = hand_built(6, &[], &[(inner, Line)]);
    state.relate(p, q, false).unwrap();
    let sweep = propagate_rounds(&mut state, Rules::FLOW, 0);
    assert_eq!((sweep.rounds, sweep.outcome), (0, Outcome::Contradiction));

    // A corner cell needs a side that an empty grid line rules out: the two
    // rules want one side both ways, and that is one round away.
    let empty = [Clue::Count(vertical(1), 0)];
    let rules = Rules::CELL | Rules::EXACT;
    let mut state = hand_built(6, &empty, &[]);
    let sweep = propagate_rounds(&mut state, rules, 0);
    assert_eq!((sweep.rounds, sweep.outcome), (0, Outcome::Limit));
    let sweep = propagate_rounds(&mut state, rules, 9);
    assert_eq!((sweep.rounds, sweep.outcome), (1, Outcome::Contradiction));

    // Two rounds away. Round 1: cell (2,2) has two usable sides left and takes
    // them, south included; cell (4,1) does the same, east included. Round 2:
    // the cells (3,2) and (4,2) now have two lines each and cross out their
    // other sides, east included. With the cross at (2,2) that leaves three
    // places on the vertical line 3, which needs four.
    let marks = [
        (side(g, 2, 2, Dir::N), Cross),
        (side(g, 2, 2, Dir::E), Cross),
        (side(g, 3, 2, Dir::S), Line),
        (side(g, 4, 1, Dir::N), Cross),
        (side(g, 4, 1, Dir::W), Cross),
    ];
    let four = [Clue::Count(vertical(3), 4)];
    for limit in [0, 1] {
        let mut state = hand_built(6, &four, &marks);
        let sweep = propagate_rounds(&mut state, Rules::BASIC, limit);
        assert_eq!((sweep.rounds, sweep.outcome), (limit, Outcome::Limit));
    }
    for limit in [2, 3, u32::MAX] {
        let mut state = hand_built(6, &four, &marks);
        let sweep = propagate_rounds(&mut state, Rules::BASIC, limit);
        assert_eq!((sweep.rounds, sweep.outcome), (2, Outcome::Contradiction));
    }
}

#[test]
fn label_full_takes_over_when_label_cross_is_switched_off() {
    // With every rule on, the end points of a Cross are related by
    // LABEL_CROSS. A later run with fewer rules has only LABEL_FULL for that,
    // and has to apply it to the marks set in the meantime.
    let g = Grid::new(6);
    let [_, ne, se, _] = corners(g, 2, 2);
    let stretch = [
        (side(g, 2, 2, Dir::N), Line),
        (side(g, 2, 2, Dir::S), Line),
        (side(g, 2, 2, Dir::E), Cross),
    ];
    for narrow in [Rules::LABEL_FULL, Rules::FLOW] {
        let mut state = hand_built(6, &[], &[]);
        assert_eq!(propagate(&mut state, Rules::ALL), Ok(true));
        for (side, mark) in stretch {
            state.set(side, mark);
        }
        assert_eq!(state.relation(ne, se), None);
        assert_eq!(propagate(&mut state, narrow), Ok(true), "{narrow}");
        assert_eq!(state.relation(ne, se), Some(false), "{narrow}");
    }
}

#[test]
fn narrowing_and_widening_the_rules_between_calls() {
    let g = Grid::new(6);
    let mut state = hand_built(6, &[], &[]);
    // Labels first, marks later: BANK has to catch up on what DIAG recorded.
    assert_eq!(propagate(&mut state, Rules::LABEL_DIAG), Ok(true));
    assert!(decided(&state).is_empty());
    assert_eq!(propagate(&mut state, Rules::BANK), Ok(true));
    assert_eq!(decided(&state).len(), 8);
    assert_eq!(propagate(&mut state, Rules::NONE), Ok(false));
    // A mark set under a narrow rule set is still seen by a wider one.
    let by_hand = [(side(g, 2, 2, Dir::N), Line), (side(g, 2, 2, Dir::S), Line)];
    for (side, mark) in by_hand {
        state.set(side, mark);
    }
    assert_eq!(propagate(&mut state, Rules::LOOP), Ok(false));
    assert_eq!(propagate(&mut state, Rules::ALL), Ok(true));
    let mut fresh = hand_built(6, &[], &by_hand);
    propagate(&mut fresh, Rules::ALL).unwrap();
    assert_eq!(snapshot(&state), snapshot(&fresh));
    // And the other way round: narrowing drops what the wide set had queued.
    state.set(side(g, 4, 4, Dir::N), Line);
    fresh.set(side(g, 4, 4, Dir::N), Line);
    assert_eq!(propagate(&mut state, Rules::LABEL_LINE), Ok(true));
    propagate(&mut state, Rules::ALL).unwrap();
    propagate(&mut fresh, Rules::ALL).unwrap();
    assert_eq!(snapshot(&state), snapshot(&fresh));
}

// ----- the board of a player -----

#[test]
fn a_board_is_propagated_like_the_same_marks_set_by_hand() {
    let g = Grid::new(6);
    let puzzle = with_clues(&board(6, &[(2, 4), (2, 5)]), &[Clue::Count(vertical(3), 2)]);
    let marks = [
        (side(g, 1, 1, Dir::E), Line),
        (side(g, 1, 1, Dir::S), Line),
        (side(g, 4, 3, Dir::N), Cross),
    ];
    let mut player = Board::new(&puzzle);
    let mut by_hand = State::new(&puzzle);
    for (side, mark) in marks {
        player.set(side, mark).unwrap();
        by_hand.set(side, mark);
    }
    for rules in rule_sets() {
        let (mut state, mut twin) = (State::with_board(&puzzle, &player), by_hand.clone());
        assert_eq!(propagate(&mut state, rules), Ok(true), "{rules}");
        assert_eq!(propagate(&mut twin, rules), Ok(true), "{rules}");
        assert_eq!(snapshot(&state), snapshot(&twin), "{rules}");
    }
}

#[test]
fn marks_that_contradict_each_other_are_reported_by_the_rules() {
    let g = Grid::new(6);
    let state_of = |puzzle: &Puzzle, marks: &[(SideId, Mark)]| {
        let mut player = Board::new(puzzle);
        for &(side, mark) in marks {
            player.set(side, mark).unwrap();
        }
        State::with_board(puzzle, &player)
    };
    let open = board(6, &[]);
    let (path, closing) = hook(g);
    let loop_of_four = [&path[..], &[(closing, Line)]].concat();
    let counted = with_clues(&open, &[Clue::Count(vertical(2), 2)]);
    let on_the_line: Vec<(SideId, Mark)> =
        g.line_sides(vertical(2)).map(|side| (side, Line)).collect();
    let everywhere = |mark| {
        (0..g.n_sides())
            .map(|side| (side, mark))
            .collect::<Vec<_>>()
    };
    for (name, puzzle, marks, rule) in [
        (
            "four lines at a cell",
            &open,
            Dir::ALL.map(|d| (side(g, 2, 2, d), Line)).to_vec(),
            Rules::CELL,
        ),
        (
            "a cell without a way out",
            &open,
            Dir::ALL.map(|d| (side(g, 2, 2, d), Cross)).to_vec(),
            Rules::CELL,
        ),
        ("a small loop", &open, loop_of_four, Rules::LOOP),
        (
            "too many lines on a line",
            &counted,
            on_the_line,
            Rules::EXACT,
        ),
        (
            "a line on every side",
            &counted,
            everywhere(Line),
            Rules::EXACT,
        ),
        (
            "a cross on every side",
            &counted,
            everywhere(Cross),
            Rules::EXACT,
        ),
    ] {
        for rules in [rule, Rules::BASIC, Rules::ALL] {
            let mut state = state_of(puzzle, &marks);
            let result = propagate(&mut state, rules);
            assert_eq!(result, Err(Contradiction), "{name}, {rules}");
        }
    }
}
