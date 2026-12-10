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
