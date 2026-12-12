//! Clue statistics of a puzzle.

use lab_core::{Clue, Loop, Puzzle};
use serde::{Deserialize, Serialize};

/// How many clues of each kind a puzzle shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ClueStats {
    pub total: usize,
    pub walls: usize,
    /// Posts by their number, 0 to 4.
    pub posts: [usize; 5],
    /// One-way sides the solved loop crosses.
    pub one_way_live: usize,
    /// One-way sides the solved loop does not cross.
    pub one_way_dead: usize,
    pub arrows: usize,
    pub line_counts: usize,
    pub lakes: usize,
    /// Cells covered by lakes.
    pub lake_cells: usize,
    pub counts: usize,
}

impl ClueStats {
    pub fn n_posts(&self) -> usize {
        self.posts.iter().sum()
    }

    pub fn n_one_way(&self) -> usize {
        self.one_way_live + self.one_way_dead
    }
}

/// Counts the clues of `puzzle`; `lp` is its solution and tells live one-way
/// sides from dead ones.
pub fn clue_stats(puzzle: &Puzzle, lp: &Loop) -> ClueStats {
    let mut stats = ClueStats {
        total: puzzle.clues.len(),
        ..ClueStats::default()
    };
    for clue in &puzzle.clues {
        match clue {
            Clue::Wall { .. } => stats.walls += 1,
            Clue::Post { n, .. } => stats.posts[usize::from(*n).min(4)] += 1,
            Clue::OneWay { side, .. } => {
                if lp.lines[*side] {
                    stats.one_way_live += 1;
                } else {
                    stats.one_way_dead += 1;
                }
            }
            Clue::Arrow { .. } => stats.arrows += 1,
            Clue::LineCount { .. } => stats.line_counts += 1,
            Clue::Lake { cells } => {
                stats.lakes += 1;
                stats.lake_cells += cells.len();
            }
            Clue::Count { .. } => stats.counts += 1,
        }
    }
    stats
}

#[cfg(test)]
mod tests {
    use lab_core::Dir;

    use super::*;

    #[test]
    fn every_kind_of_clue_is_counted_in_its_own_field() {
        let lp = Loop::from_ascii(
            "
            ┌──┐
            │┌┐│
            ││││
            └┘└┘
            ",
        )
        .unwrap();
        let grid = lp.grid();
        let crossed = grid.v_side(0, 0);
        let uncrossed = grid.v_side(2, 1);
        let none = ClueStats::default();
        let cases = [
            (
                Clue::Wall { side: uncrossed },
                ClueStats { walls: 1, ..none },
            ),
            (
                Clue::Post {
                    point: grid.point(1, 2),
                    n: 2,
                },
                ClueStats {
                    posts: [0, 0, 1, 0, 0],
                    ..none
                },
            ),
            (
                Clue::Post {
                    point: grid.point(2, 2),
                    n: 3,
                },
                ClueStats {
                    posts: [0, 0, 0, 1, 0],
                    ..none
                },
            ),
            (
                Clue::OneWay {
                    side: crossed,
                    forward: true,
                },
                ClueStats {
                    one_way_live: 1,
                    ..none
                },
            ),
            (
                Clue::OneWay {
                    side: uncrossed,
                    forward: true,
                },
                ClueStats {
                    one_way_dead: 1,
                    ..none
                },
            ),
            (
                Clue::Arrow {
                    cell: grid.cell(0, 0),
                    dir: Dir::E,
                },
                ClueStats { arrows: 1, ..none },
            ),
            (
                Clue::LineCount {
                    vertical: true,
                    index: 2,
                    n: 2,
                },
                ClueStats {
                    line_counts: 1,
                    ..none
                },
            ),
            (
                Clue::Lake {
                    cells: vec![grid.cell(1, 1), grid.cell(1, 2), grid.cell(2, 1)],
                },
                ClueStats {
                    lakes: 1,
                    lake_cells: 3,
                    ..none
                },
            ),
            (
                Clue::Lake {
                    cells: vec![grid.cell(0, 0), grid.cell(0, 1)],
                },
                ClueStats {
                    lakes: 1,
                    lake_cells: 2,
                    ..none
                },
            ),
            (
                Clue::Count {
                    sides: grid.line_sides(false, 1),
                    n: 2,
                },
                ClueStats { counts: 1, ..none },
            ),
        ];
        let mut all = Puzzle::new(4, vec![false; 16]);
        for (clue, alone) in cases {
            assert!(lp.satisfies(&clue), "{clue:?}");
            let mut puzzle = Puzzle::new(4, vec![false; 16]);
            puzzle.clues.push(clue.clone());
            let expected = ClueStats { total: 1, ..alone };
            assert_eq!(clue_stats(&puzzle, &lp), expected, "{clue:?}");
            all.clues.push(clue);
        }
        let stats = clue_stats(&all, &lp);
        assert_eq!(
            stats,
            ClueStats {
                total: 10,
                walls: 1,
                posts: [0, 0, 1, 1, 0],
                one_way_live: 1,
                one_way_dead: 1,
                arrows: 1,
                line_counts: 1,
                lakes: 2,
                lake_cells: 5,
                counts: 1,
            }
        );
        assert_eq!((stats.n_posts(), stats.n_one_way()), (2, 2));
    }
}
