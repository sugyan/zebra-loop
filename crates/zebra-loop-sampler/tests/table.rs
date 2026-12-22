//! Unranking, ranking and the canonical order of a `LoopTable`.

mod common;

use common::{drawn, field_with, fits, lines_of, rectangle};
use zebra_loop_core::{Dir, Grid, Rng64, Solution};
use zebra_loop_sampler::{Field, LoopTable, count_loops};

/// A field of size `n` that has at least one loop, with `dominoes` pairs of
/// neighbouring black cells (and one more black cell if `n` is odd) and a few
/// forbidden sides.
fn random_field(n: usize, dominoes: usize, rng: &mut Rng64) -> Field {
    let grid = Grid::new(n);
    loop {
        let mut black = vec![false; grid.n_cells()];
        if n % 2 == 1 {
            // An odd board has one dark cell too many for a loop.
            let dark: Vec<_> = (0..grid.n_cells()).filter(|&c| grid.is_dark(c)).collect();
            black[dark[rng.index(dark.len())]] = true;
        }
        for _ in 0..dominoes {
            let cell = rng.index(grid.n_cells());
            let dir = [Dir::E, Dir::S][rng.index(2)];
            if let Some(other) = grid.neighbor(cell, dir) {
                black[cell] = true;
                black[other] = true;
            }
        }
        let mut field = Field::with_black(n, black);
        for side in 0..grid.n_sides() {
            if rng.chance(1, 40) {
                field.forbid(side);
            }
        }
        if count_loops(&field) > 0 {
            return field;
        }
    }
}

#[test]
fn the_order_is_lexicographic_in_the_lines() {
    let table = LoopTable::new(&Field::open(6));
    assert_eq!(table.count(), 1072);
    let loops: Vec<Solution> = (0..1072).map(|index| table.nth(index)).collect();
    for pair in loops.windows(2) {
        assert!(lines_of(&pair[0]) < lines_of(&pair[1]));
    }
    // The vertical sides alone, which come first, already decide the order.
    let n_vertical = Grid::new(6).n_v_sides();
    for pair in loops.windows(2) {
        assert!(lines_of(&pair[0])[..n_vertical] < lines_of(&pair[1])[..n_vertical]);
    }
    for (index, lp) in loops.iter().enumerate() {
        assert_eq!(table.rank(lp), Some(index as u128));
    }
}

/// Pins the canonical order: loops stored by index or by seed stay reproducible
/// only as long as these do not move.
#[test]
fn golden_loops() {
    let table = LoopTable::new(&Field::open(6));
    let golden = [
        (
            0,
            "
            ┌┐┌┐┌┐
            ││││││
            ││││││
            ││││││
            │└┘└┘│
            └────┘",
        ),
        (
            535,
            "
            ┌──┐┌┐
            │┌┐└┘│
            └┘│┌┐│
            ┌─┘│└┘
            │┌┐└─┐
            └┘└──┘",
        ),
        (
            1071,
            "
            ┌────┐
            └───┐│
            ┌───┘│
            └───┐│
            ┌───┘│
            └────┘",
        ),
    ];
    for (index, art) in golden {
        assert_eq!(table.nth(index), drawn(art), "{index}");
    }

    let table = LoopTable::new(&field_with(5, &[12]));
    assert_eq!(table.count(), 10);
    let golden = [
        (0, "┌┐┌─┐\n││└┐│\n││#││\n│└─┘│\n└───┘\n"),
        (1, "┌┐┌─┐\n│└┘┌┘\n└┐#└┐\n┌┘┌┐│\n└─┘└┘\n"),
        (9, "┌───┐\n└──┐│\n┌┐#││\n│└─┘│\n└───┘\n"),
    ];
    for (index, art) in golden {
        assert_eq!(table.nth(index), drawn(art), "{index}");
    }
}

#[test]
fn larger_boards_unrank_to_valid_loops() {
    let mut rng = Rng64::new(11);
    for (n, dominoes) in [
        (7, 0),
        (8, 0),
        (8, 1),
        (9, 1),
        (10, 0),
        (10, 1),
        (11, 2),
        (12, 1),
    ] {
        let field = random_field(n, dominoes, &mut rng);
        let table = LoopTable::new(&field);
        let count = table.count();
        assert_eq!(count, count_loops(&field), "{field:?}");
        let mut indices: Vec<u128> = (0..200).map(|_| rng.below_u128(count)).collect();
        indices.extend([0, count - 1]);
        indices.sort_unstable();
        indices.dedup();
        let loops: Vec<Solution> = indices.iter().map(|&index| table.nth(index)).collect();
        for (lp, &index) in loops.iter().zip(&indices) {
            assert!(fits(lp, &field));
            assert_eq!(table.rank(lp), Some(index));
        }
        for pair in loops.windows(2) {
            assert!(lines_of(&pair[0]) < lines_of(&pair[1]));
        }
    }
}

/// The scan stops at the last open cell; black rows and columns around the open
/// part of the board must not confuse the walk through the table.
#[test]
fn tables_of_fields_with_black_borders() {
    for (top, left, rows, cols, count) in [
        (0, 0, 4, 5, 14),
        (3, 2, 4, 5, 14),
        (1, 1, 5, 4, 14),
        (2, 0, 5, 6, 154),
        (1, 3, 6, 4, 37),
        (0, 0, 6, 7, 5320),
    ] {
        let field = rectangle(7, rows, cols, top, left);
        let table = LoopTable::new(&field);
        assert_eq!(table.count(), count);
        let mut previous: Option<Solution> = None;
        for index in 0..count {
            let lp = table.nth(index);
            assert!(fits(&lp, &field));
            assert_eq!(table.rank(&lp), Some(index));
            assert!(previous.is_none_or(|before| lines_of(&before) < lines_of(&lp)));
            previous = Some(lp);
        }
    }
}

#[test]
fn the_ring_around_a_black_centre() {
    let table = LoopTable::new(&field_with(3, &[4]));
    assert_eq!(table.count(), 1);
    assert_eq!(table.nth(0), drawn("┌─┐ │#│ └─┘"));
    assert_eq!(table.n_states(), 9);
}

#[test]
fn a_table_agrees_with_the_tables_of_its_parts() {
    // Forbidding or forcing one side splits the loops of a field in two; both
    // parts keep their relative order.
    let mut rng = Rng64::new(5);
    let field = random_field(6, 1, &mut rng);
    let table = LoopTable::new(&field);
    assert!(table.count() > 20, "{}", table.count());
    for side in [3, 17, 31, 44, 58] {
        let mut without = field.clone();
        without.forbid(side);
        let mut with = field.clone();
        with.force(side);
        let (without, with) = (LoopTable::new(&without), LoopTable::new(&with));
        assert_eq!(without.count() + with.count(), table.count());

        let (mut next_without, mut next_with) = (0, 0);
        for index in 0..table.count() {
            let lp = table.nth(index);
            if lp.has_line(side) {
                assert_eq!(with.rank(&lp), Some(next_with));
                assert_eq!(without.rank(&lp), None);
                next_with += 1;
            } else {
                assert_eq!(without.rank(&lp), Some(next_without));
                assert_eq!(with.rank(&lp), None);
                next_without += 1;
            }
        }
    }
}

/// Every loop of every set of black cells of size 4, ranked in the table of every
/// such set and of fields with a forbidden or a forced side: a table gives a rank
/// to its own loops and to no other.
#[test]
fn rank_rejects_what_is_not_a_loop_of_the_field() {
    let tables: Vec<(Field, LoopTable)> = (0u32..1 << 16)
        .map(|bits| {
            let black: Vec<_> = (0..16).filter(|cell| bits >> cell & 1 == 1).collect();
            let field = field_with(4, &black);
            let table = LoopTable::new(&field);
            (field, table)
        })
        .filter(|(_, table)| table.count() > 0)
        .collect();
    let loops: Vec<Solution> = tables
        .iter()
        .flat_map(|(_, table)| (0..table.count()).map(|index| table.nth(index)))
        .collect();
    assert_eq!((tables.len(), loops.len()), (196, 213));

    let mut fields = tables;
    for side in 0..Grid::new(4).n_sides() {
        let (mut without, mut with) = (Field::open(4), Field::open(4));
        without.forbid(side);
        with.force(side);
        for field in [without, with] {
            let table = LoopTable::new(&field);
            fields.push((field, table));
        }
    }
    for (field, table) in &fields {
        let mut next = 0;
        for lp in &loops {
            let expected = fits(lp, field).then_some(next);
            assert_eq!(table.rank(lp), expected, "{lp}\non {field:?}");
            next += u128::from(expected.is_some());
        }
        assert_eq!(next, table.count());
    }

    // Loops of another board size. The ring crosses sides 0 and 1, which are the two
    // vertical sides of the only loop of size 2.
    assert_eq!(LoopTable::new(&Field::open(6)).rank(&loops[0]), None);
    let ring = drawn("┌─┐ │#│ └─┘");
    for n in 2..=4 {
        assert_eq!(LoopTable::new(&Field::open(n)).rank(&ring), None, "{n}");
    }
}

#[test]
fn a_field_without_loops_has_an_empty_table() {
    let mut forced_wall = Field::open(4);
    forced_wall.forbid(0);
    forced_wall.force(0);
    let mut rng = Rng64::new(1);
    for field in [
        Field::open(5),
        Field::with_black(3, vec![true; 9]),
        forced_wall,
    ] {
        let table = LoopTable::new(&field);
        assert_eq!(table.count(), 0);
        assert_eq!(table.n_states(), 0);
        assert_eq!(table.sample(&mut rng), None);
    }
    // Asking an empty table costs no random numbers.
    assert_eq!(rng.next_u64(), Rng64::new(1).next_u64());
}

#[test]
#[should_panic(expected = "loop index 6 is not below the number of loops 6")]
fn nth_panics_past_the_end() {
    LoopTable::new(&Field::open(4)).nth(6);
}

#[test]
#[should_panic(expected = "loop index 0 is not below the number of loops 0")]
fn nth_panics_on_an_empty_table() {
    LoopTable::new(&Field::open(3)).nth(0);
}

#[test]
fn debug_output_is_a_summary() {
    let table = LoopTable::new(&Field::open(4));
    let text = format!("{table:?}");
    assert!(
        text.starts_with("LoopTable { n: 4, count: 6, n_states: "),
        "{text}"
    );
    assert!(text.len() < 80, "{text}");
}

#[test]
fn clones_are_independent_tables() {
    let table = LoopTable::new(&Field::open(6));
    let copy = table.clone();
    drop(table);
    assert_eq!(copy.count(), 1072);
    assert_eq!(copy.rank(&copy.nth(1071)), Some(1071));
}
