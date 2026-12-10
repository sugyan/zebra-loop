//! Solved boards.

use serde::{Deserialize, Serialize};

use crate::clue::{Clue, Puzzle};
use crate::grid::{CellId, Dir, Grid};

/// One closed loop through every open cell of a board.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Loop {
    pub n: usize,
    /// Per cell: true if the loop may not enter it.
    pub blocked: Vec<bool>,
    /// Per side: true if the loop crosses it.
    pub lines: Vec<bool>,
}

impl Loop {
    /// Builds a loop and checks that it is one closed loop through every open cell.
    pub fn new(n: usize, blocked: Vec<bool>, lines: Vec<bool>) -> Result<Loop, String> {
        let lp = Loop { n, blocked, lines };
        lp.validate()?;
        Ok(lp)
    }

    /// Builds a loop from the cells in travel order (either direction).
    pub fn from_cycle(n: usize, blocked: Vec<bool>, cycle: &[CellId]) -> Result<Loop, String> {
        let grid = Grid::new(n);
        let mut lines = vec![false; grid.n_sides()];
        for (i, &a) in cycle.iter().enumerate() {
            let b = cycle[(i + 1) % cycle.len()];
            let side = grid
                .side_between(a, b)
                .ok_or_else(|| format!("cells {a} and {b} are not neighbours"))?;
            lines[side] = true;
        }
        Loop::new(n, blocked, lines)
    }

    /// Parses box-drawing art: one glyph per cell out of `─│┌┐└┘`, `#` for a
    /// blocked cell, rows separated by newlines. Surrounding whitespace is ignored.
    pub fn from_ascii(art: &str) -> Result<Loop, String> {
        let rows: Vec<Vec<char>> = art
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .map(|l| l.chars().collect())
            .collect();
        let n = rows.len();
        if rows.iter().any(|r| r.len() != n) {
            return Err(format!("expected {n} rows of {n} glyphs"));
        }
        let grid = Grid::new(n);
        let mut blocked = vec![false; n * n];
        let mut lines = vec![false; grid.n_sides()];
        for (r, row) in rows.iter().enumerate() {
            for (c, &glyph) in row.iter().enumerate() {
                let cell = grid.cell(r, c);
                let dirs: &[Dir] = match glyph {
                    '#' => {
                        blocked[cell] = true;
                        &[]
                    }
                    '─' => &[Dir::E, Dir::W],
                    '│' => &[Dir::N, Dir::S],
                    '┌' => &[Dir::S, Dir::E],
                    '┐' => &[Dir::S, Dir::W],
                    '└' => &[Dir::N, Dir::E],
                    '┘' => &[Dir::N, Dir::W],
                    other => return Err(format!("unknown glyph {other:?}")),
                };
                for &d in dirs {
                    let side = grid
                        .cell_side(cell, d)
                        .ok_or_else(|| format!("cell ({r}, {c}) leaves the board"))?;
                    lines[side] = true;
                }
            }
        }
        Loop::new(n, blocked, lines)
    }

    /// Box-drawing art as accepted by [`Loop::from_ascii`].
    pub fn to_ascii(&self) -> String {
        let grid = self.grid();
        let mut out = String::new();
        for r in 0..self.n {
            for c in 0..self.n {
                let cell = grid.cell(r, c);
                let used = Dir::ALL.map(|d| grid.cell_side(cell, d).is_some_and(|s| self.lines[s]));
                out.push(match (self.blocked[cell], used) {
                    (true, _) => '#',
                    (_, [true, false, true, false]) => '│',
                    (_, [false, true, false, true]) => '─',
                    (_, [false, true, true, false]) => '┌',
                    (_, [false, false, true, true]) => '┐',
                    (_, [true, true, false, false]) => '└',
                    (_, [true, false, false, true]) => '┘',
                    _ => '?',
                });
            }
            out.push('\n');
        }
        out
    }

    pub fn grid(&self) -> Grid {
        Grid::new(self.n)
    }

    pub fn n_open(&self) -> usize {
        self.blocked.iter().filter(|&&b| !b).count()
    }

    /// Checks the base rule: every open cell has exactly two crossed sides, no
    /// crossed side touches a blocked cell, and the crossed sides form one loop.
    pub fn validate(&self) -> Result<(), String> {
        let grid = self.grid();
        if self.blocked.len() != grid.n_cells() || self.lines.len() != grid.n_sides() {
            return Err("wrong vector lengths".into());
        }
        let mut degree = vec![0usize; grid.n_cells()];
        for side in 0..grid.n_sides() {
            if self.lines[side] {
                let (a, b) = grid.side_cells(side);
                if self.blocked[a] || self.blocked[b] {
                    return Err(format!("side {side} is crossed next to a blocked cell"));
                }
                degree[a] += 1;
                degree[b] += 1;
            }
        }
        let Some(start) = (0..grid.n_cells()).find(|&c| !self.blocked[c]) else {
            return Err("no open cell".into());
        };
        for (cell, (&deg, &blocked)) in degree.iter().zip(&self.blocked).enumerate() {
            if !blocked && deg != 2 {
                return Err(format!("cell {cell} has {deg} crossed sides"));
            }
        }
        // Walk the loop that contains `start`; it has to cover every open cell.
        let (mut prev, mut cur, mut steps) = (usize::MAX, start, 0usize);
        loop {
            let next = Dir::ALL.into_iter().find_map(|d| {
                let side = grid.cell_side(cur, d)?;
                let nb = grid.neighbor(cur, d)?;
                (self.lines[side] && nb != prev).then_some(nb)
            });
            // A two-cell "loop" would need the same side twice, so `next` exists.
            let Some(next) = next else {
                return Err(format!("dead end at cell {cur}"));
            };
            steps += 1;
            prev = cur;
            cur = next;
            if cur == start {
                break;
            }
            if steps > grid.n_cells() {
                return Err("walk does not close".into());
            }
        }
        if steps != self.n_open() {
            return Err(format!(
                "loop covers {steps} of {} open cells",
                self.n_open()
            ));
        }
        Ok(())
    }

    /// Per point: true if the point is inside the loop. Points on the outer frame
    /// are outside.
    pub fn inside(&self) -> Vec<bool> {
        let grid = self.grid();
        let mut inside = vec![false; grid.n_points()];
        for pc in 1..self.n {
            // Walk down the grid line from the frame; each crossed side flips.
            let mut flag = false;
            for pr in 1..self.n {
                if self.lines[grid.v_side(pr - 1, pc - 1)] {
                    flag = !flag;
                }
                inside[grid.point(pr, pc)] = flag;
            }
        }
        inside
    }

    /// Per side: `None` if the loop does not cross it, otherwise whether the
    /// clockwise loop crosses it forward (first cell to second cell).
    pub fn forward(&self) -> Vec<Option<bool>> {
        let grid = self.grid();
        let inside = self.inside();
        (0..grid.n_sides())
            .map(|s| self.lines[s].then(|| inside[grid.side_right_point(s)]))
            .collect()
    }

    /// The cells in clockwise travel order, starting at the first open cell in
    /// row-major order.
    pub fn cycle(&self) -> Vec<CellId> {
        let grid = self.grid();
        let forward = self.forward();
        let start = (0..grid.n_cells())
            .find(|&c| !self.blocked[c])
            .expect("a loop has open cells");
        let mut out = vec![start];
        let mut cur = start;
        loop {
            let next = Dir::ALL.into_iter().find_map(|d| {
                let side = grid.cell_side(cur, d)?;
                let fwd = forward[side]?;
                // The loop leaves `cur` through this side if it travels away from it.
                ((grid.side_cells(side).0 == cur) == fwd).then(|| grid.neighbor(cur, d))?
            });
            let next = next.expect("a valid loop leaves every cell once");
            if next == start {
                return out;
            }
            out.push(next);
            cur = next;
        }
    }

    /// Whether the loop satisfies one clue.
    pub fn satisfies(&self, clue: &Clue) -> bool {
        self.satisfies_with(clue, &self.forward())
    }

    /// Whether the loop is a solution of `puzzle`: same board, every clue holds.
    pub fn satisfies_all(&self, puzzle: &Puzzle) -> bool {
        if puzzle.n != self.n || puzzle.blocked != self.blocked {
            return false;
        }
        let forward = self.forward();
        puzzle
            .clues
            .iter()
            .all(|clue| self.satisfies_with(clue, &forward))
    }

    fn satisfies_with(&self, clue: &Clue, forward: &[Option<bool>]) -> bool {
        let grid = self.grid();
        let counts_ok = clue
            .exact(grid)
            .iter()
            .all(|e| e.sides.iter().filter(|&&s| self.lines[s]).count() == usize::from(e.n));
        if !counts_ok {
            return false;
        }
        match clue.directed(grid) {
            Some(d) => match forward[d.side] {
                Some(fwd) => fwd == d.forward,
                None => !d.must_cross,
            },
            None => true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RING: &str = "┌┐\n└┘";
    const NOTCH: &str = "
        ┌──┐
        │┌┐│
        ││││
        └┘└┘";

    #[test]
    fn ring() {
        let lp = Loop::from_ascii(RING).unwrap();
        let g = lp.grid();
        assert_eq!(lp.cycle(), vec![0, 1, 3, 2]);
        let inside = lp.inside();
        assert_eq!(inside.iter().filter(|&&x| x).count(), 1);
        assert!(inside[g.point(1, 1)]);
        let fwd = lp.forward();
        assert_eq!(fwd[g.v_side(0, 0)], Some(true)); // east along the top
        assert_eq!(fwd[g.h_side(0, 1)], Some(true)); // south down the right
        assert_eq!(fwd[g.v_side(1, 0)], Some(false)); // west along the bottom
        assert_eq!(fwd[g.h_side(0, 0)], Some(false)); // north up the left
        assert_eq!(lp.to_ascii().trim(), RING);
    }

    #[test]
    fn notch() {
        let lp = Loop::from_ascii(NOTCH).unwrap();
        let g = lp.grid();
        let inside = lp.inside();
        let expect = [(1, 1), (2, 1), (3, 1), (1, 2), (1, 3), (2, 3), (3, 3)];
        for pr in 0..=4 {
            for pc in 0..=4 {
                assert_eq!(
                    inside[g.point(pr, pc)],
                    expect.contains(&(pr, pc)),
                    "point ({pr}, {pc})"
                );
            }
        }
        // An n×n loop without blocked cells encloses n²/2 - 1 points.
        assert_eq!(inside.iter().filter(|&&x| x).count(), 16 / 2 - 1);

        let cycle = lp.cycle();
        assert_eq!(cycle.len(), 16);
        assert_eq!(&cycle[..5], &[0, 1, 2, 3, 7]);
        assert_eq!(Loop::from_cycle(4, vec![false; 16], &cycle).unwrap(), lp);
        let mut reversed = cycle.clone();
        reversed.reverse();
        assert_eq!(Loop::from_cycle(4, vec![false; 16], &reversed).unwrap(), lp);

        // Every crossed side has exactly one inside end point; uncrossed sides have 0 or 2.
        for side in 0..g.n_sides() {
            let (p, q) = g.side_points(side);
            assert_eq!(inside[p] != inside[q], lp.lines[side], "side {side}");
        }
    }

    #[test]
    fn blocked_centre() {
        let lp = Loop::from_ascii("┌─┐\n│#│\n└─┘").unwrap();
        assert_eq!(lp.n_open(), 8);
        assert_eq!(lp.inside().iter().filter(|&&x| x).count(), 4);
        assert_eq!(lp.cycle(), vec![0, 1, 2, 5, 8, 7, 6, 3]);
    }

    #[test]
    fn rejects_bad_boards() {
        // Two separate rings.
        assert!(Loop::from_ascii("┌┐┌┐\n└┘└┘\n┌┐┌┐\n└┘└┘").is_err());
        // A cell that is not on the loop.
        let g = Grid::new(3);
        let mut lines = vec![false; g.n_sides()];
        for (a, b) in [(0, 1), (1, 4), (4, 3), (3, 0)] {
            lines[g.side_between(a, b).unwrap()] = true;
        }
        assert!(Loop::new(3, vec![false; 9], lines).is_err());
        // A line into a blocked cell.
        assert!(Loop::from_ascii("┌┐\n└#").is_err());
    }

    #[test]
    fn clues() {
        let lp = Loop::from_ascii(NOTCH).unwrap();
        let g = lp.grid();
        let top = g.v_side(0, 0);
        assert!(!lp.satisfies(&Clue::Wall { side: top }));
        assert!(lp.satisfies(&Clue::Wall {
            side: g.v_side(2, 1)
        }));

        assert!(lp.satisfies(&Clue::Post {
            point: g.point(2, 2),
            n: 3
        }));
        assert!(!lp.satisfies(&Clue::Post {
            point: g.point(2, 2),
            n: 2
        }));

        assert!(lp.satisfies(&Clue::OneWay {
            side: top,
            forward: true
        }));
        assert!(!lp.satisfies(&Clue::OneWay {
            side: top,
            forward: false
        }));
        // An unused one-way side is fine in either direction.
        assert!(lp.satisfies(&Clue::OneWay {
            side: g.v_side(2, 1),
            forward: true
        }));
        assert!(lp.satisfies(&Clue::OneWay {
            side: g.v_side(2, 1),
            forward: false
        }));

        assert!(lp.satisfies(&Clue::Arrow {
            cell: g.cell(0, 0),
            dir: Dir::E
        }));
        assert!(!lp.satisfies(&Clue::Arrow {
            cell: g.cell(0, 1),
            dir: Dir::W
        }));
        assert!(!lp.satisfies(&Clue::Arrow {
            cell: g.cell(0, 0),
            dir: Dir::S
        }));
        assert!(!lp.satisfies(&Clue::Arrow {
            cell: g.cell(0, 0),
            dir: Dir::N
        }));

        assert!(lp.satisfies(&Clue::LineCount {
            vertical: true,
            index: 2,
            n: 2
        }));
        assert!(lp.satisfies(&Clue::Count {
            sides: g.line_sides(false, 1),
            n: 2
        }));

        assert!(lp.satisfies(&Clue::Lake {
            cells: vec![g.cell(1, 1), g.cell(1, 2)]
        }));
        // The loop passes through this pair twice.
        assert!(!lp.satisfies(&Clue::Lake {
            cells: vec![g.cell(2, 1), g.cell(2, 2)]
        }));

        let mut puzzle = Puzzle::new(4, vec![false; 16]);
        puzzle.clues.push(Clue::Post {
            point: g.point(2, 2),
            n: 3,
        });
        puzzle.clues.push(Clue::Arrow {
            cell: g.cell(3, 3),
            dir: Dir::W,
        });
        assert!(lp.satisfies_all(&puzzle));
        puzzle.clues.push(Clue::Wall { side: top });
        assert!(!lp.satisfies_all(&puzzle));
    }
}
