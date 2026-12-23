//! Arguments that give no puzzle.

mod common;

use common::params;
use zebra_loop_core::Difficulty;
use zebra_loop_generator::{GenerateError, Params, SIZES, Terrain, generate};

fn error(n: usize, params: &Params) -> GenerateError {
    generate(n, 1, Some(Difficulty::Easy), params).unwrap_err()
}

#[test]
fn sizes_are_limited() {
    for n in [0, 1, 3, 13, 16, 17, usize::MAX] {
        assert_eq!(error(n, &Params::default()), GenerateError::Size(n));
    }
    for n in SIZES {
        assert!(generate(n, 1, None, &Params::default()).is_ok());
    }
    assert_eq!(
        GenerateError::Size(3).to_string(),
        "board size 3 is not in 4..=12"
    );
}

#[test]
fn there_has_to_be_an_attempt() {
    let none = error(6, &params(Terrain::Auto, 0));
    assert_eq!(none, GenerateError::NoAttempts);
    assert_eq!(none.to_string(), "at least one attempt is needed");
}

#[test]
fn the_number_of_black_cells_has_to_fit() {
    let kinds = [Terrain::Scattered, Terrain::Rocks];
    for (n, black) in [(6, 1), (6, 34), (7, 0), (7, 4), (7, 47), (8, usize::MAX)] {
        for terrain in kinds {
            let wrong = error(n, &params(terrain(black), 3));
            assert_eq!(wrong, GenerateError::BlackCells { n, black });
        }
    }
    // The least and the most.
    for (n, black) in [(4, 0), (4, 12), (5, 1), (5, 21)] {
        for terrain in kinds {
            let found = generate(n, 1, None, &params(terrain(black), 1)).unwrap();
            assert_eq!(found.puzzle.black_cells().count(), black);
        }
    }
    let message = |n, black| GenerateError::BlackCells { n, black }.to_string();
    assert_eq!(
        message(6, 3),
        "a board of size 6 cannot have 3 black cells: it takes an even number up to 32"
    );
    assert_eq!(
        message(7, 4),
        "a board of size 7 cannot have 4 black cells: it takes an odd number up to 45"
    );
}

#[test]
fn a_crowded_board_may_have_no_loop() {
    for terrain in [Terrain::Scattered(70), Terrain::Rocks(70)] {
        let none = error(12, &params(terrain, 3));
        assert_eq!(none, GenerateError::NoLoop { n: 12, terrain });
    }
    // Whether others would find a board is not tried after a first attempt that does not.
    let terrain = Terrain::Scattered(18);
    for max_attempts in [1, 100] {
        let none = generate(6, 12, None, &params(terrain, max_attempts)).unwrap_err();
        assert_eq!(none, GenerateError::NoLoop { n: 6, terrain });
    }
    let none = GenerateError::NoLoop {
        n: 12,
        terrain: Terrain::Rocks(70),
    };
    assert_eq!(
        none.to_string(),
        "no board of size 12 with the terrain rocks-70 and a loop was found"
    );
}
