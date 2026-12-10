//! Clue kinds and puzzles.

use serde::{Deserialize, Serialize};

use crate::grid::{CellId, Dir, Grid, MAX_N, PointId, SideId};

/// One clue. Every variant under study is a mix of these on top of blocked cells.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum Clue {
    /// The loop never crosses this side.
    Wall { side: SideId },
    /// Exactly `n` of the sides meeting at `point` are crossed.
    Post { point: PointId, n: u8 },
    /// The loop may cross `side` only in one direction, or not at all.
    /// `forward` means from the side's first cell (west or north) to its second.
    OneWay { side: SideId, forward: bool },
    /// The loop leaves `cell` through its side in direction `dir`.
    Arrow { cell: CellId, dir: Dir },
    /// Exactly `n` of `sides` are crossed.
    Count { sides: Vec<SideId>, n: u8 },
    /// Exactly `n` of the sides on one full grid line are crossed; see
    /// [`Grid::line_sides`] for `vertical` and `index`.
    LineCount { vertical: bool, index: usize, n: u8 },
    /// The loop enters this connected group of cells once, passes through all of
    /// its cells and leaves it once.
    Lake { cells: Vec<CellId> },
}

/// "Exactly `n` of `sides` are crossed": the common form of every counting clue.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Exact {
    pub sides: Vec<SideId>,
    pub n: u8,
}

impl Clue {
    /// The counting constraints this clue amounts to. Direction information
    /// (`OneWay`, the direction of an `Arrow`) is not expressible this way and
    /// has to be handled separately.
    ///
    /// A lake yields two constraints: its outline is crossed exactly twice and
    /// its `k` cells are joined by exactly `k - 1` segments (the second follows
    /// from the first for a full solution but helps propagation).
    pub fn exact(&self, grid: Grid) -> Vec<Exact> {
        match self {
            Clue::Wall { side } => vec![Exact {
                sides: vec![*side],
                n: 0,
            }],
            Clue::Post { point, n } => {
                let sides = grid.point_sides(*point).into_iter().flatten().collect();
                vec![Exact { sides, n: *n }]
            }
            Clue::OneWay { .. } => vec![],
            Clue::Arrow { cell, dir } => match grid.cell_side(*cell, *dir) {
                Some(side) => vec![Exact {
                    sides: vec![side],
                    n: 1,
                }],
                // An arrow pointing off the board can never be satisfied.
                None => vec![Exact {
                    sides: vec![],
                    n: 1,
                }],
            },
            Clue::Count { sides, n } => vec![Exact {
                sides: sides.clone(),
                n: *n,
            }],
            Clue::LineCount { vertical, index, n } => {
                vec![Exact {
                    sides: grid.line_sides(*vertical, *index),
                    n: *n,
                }]
            }
            Clue::Lake { cells } => {
                let (outline, inner) = lake_sides(grid, cells);
                let k = u8::try_from(cells.len()).expect("lake too large");
                vec![
                    Exact {
                        sides: outline,
                        n: 2,
                    },
                    Exact {
                        sides: inner,
                        n: k.saturating_sub(1),
                    },
                ]
            }
        }
    }

    /// Checks that the clue names sides, points, cells and a grid line of the
    /// board, and that a lake or a count lists nothing twice. A clue that passes
    /// can be handed to every function of the lab; whether a loop can satisfy
    /// it is another matter (an arrow may point off the board, a number may be
    /// too large).
    pub fn validate(&self, grid: Grid) -> Result<(), String> {
        let side_on_board = |side: SideId| {
            if side < grid.n_sides() {
                Ok(())
            } else {
                Err(format!("side {side} is not on the board"))
            }
        };
        let cell_on_board = |cell: CellId| {
            if cell < grid.n_cells() {
                Ok(())
            } else {
                Err(format!("cell {cell} is not on the board"))
            }
        };
        match self {
            Clue::Wall { side } | Clue::OneWay { side, .. } => side_on_board(*side),
            Clue::Post { point, .. } => {
                if *point < grid.n_points() {
                    Ok(())
                } else {
                    Err(format!("point {point} is not on the board"))
                }
            }
            Clue::Arrow { cell, .. } => cell_on_board(*cell),
            Clue::Count { sides, .. } => {
                let mut seen = vec![false; grid.n_sides()];
                for &side in sides {
                    side_on_board(side)?;
                    if std::mem::replace(&mut seen[side], true) {
                        return Err(format!("side {side} is listed twice"));
                    }
                }
                Ok(())
            }
            Clue::LineCount { index, .. } => {
                if (1..grid.n()).contains(index) {
                    Ok(())
                } else {
                    Err(format!("grid line {index} is not in 1..{}", grid.n()))
                }
            }
            Clue::Lake { cells } => {
                if cells.is_empty() || cells.len() > usize::from(u8::MAX) {
                    return Err(format!("a lake of {} cells", cells.len()));
                }
                let mut seen = vec![false; grid.n_cells()];
                for &cell in cells {
                    cell_on_board(cell)?;
                    if std::mem::replace(&mut seen[cell], true) {
                        return Err(format!("cell {cell} is listed twice"));
                    }
                }
                Ok(())
            }
        }
    }

    /// For the two directed clue kinds: the side and whether a crossing must go
    /// forward. `must_cross` is true for an arrow, false for a one-way side.
    pub fn directed(&self, grid: Grid) -> Option<Directed> {
        match self {
            Clue::OneWay { side, forward } => Some(Directed {
                side: *side,
                forward: *forward,
                must_cross: false,
            }),
            Clue::Arrow { cell, dir } => {
                let side = grid.cell_side(*cell, *dir)?;
                let forward = grid.side_cells(side).0 == *cell;
                Some(Directed {
                    side,
                    forward,
                    must_cross: true,
                })
            }
            _ => None,
        }
    }
}

/// A direction requirement on one side; see [`Clue::directed`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Directed {
    pub side: SideId,
    pub forward: bool,
    pub must_cross: bool,
}

/// `(outline, inner)` sides of a group of cells: sides with exactly one cell in
/// the group, and sides with both cells in it. Both lists are sorted.
pub fn lake_sides(grid: Grid, cells: &[CellId]) -> (Vec<SideId>, Vec<SideId>) {
    let mut member = vec![false; grid.n_cells()];
    for &c in cells {
        member[c] = true;
    }
    let mut outline = Vec::new();
    let mut inner = Vec::new();
    for side in 0..grid.n_sides() {
        let (a, b) = grid.side_cells(side);
        match (member[a], member[b]) {
            (true, true) => inner.push(side),
            (false, false) => {}
            _ => outline.push(side),
        }
    }
    (outline, inner)
}

/// A puzzle: board size, blocked cells and clues. Every variant shares the base
/// rule (one closed loop through every open cell).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Puzzle {
    pub n: usize,
    /// Per cell: true if the loop may not enter it.
    pub blocked: Vec<bool>,
    pub clues: Vec<Clue>,
}

impl Puzzle {
    /// A puzzle without clues.
    ///
    /// # Panics
    /// If `blocked` does not have `n * n` entries.
    pub fn new(n: usize, blocked: Vec<bool>) -> Puzzle {
        assert_eq!(blocked.len(), n * n, "blocked must have n*n entries");
        Puzzle {
            n,
            blocked,
            clues: Vec::new(),
        }
    }

    /// Checks that the puzzle is well-formed: a board size in `2..=MAX_N`, one
    /// blocked flag per cell and clues that pass [`Clue::validate`]. A puzzle
    /// built by hand or read from a file should be checked before anything
    /// else is done with it: the other functions of the lab assume all this
    /// and panic, or read a wrong id as another one, where it does not hold.
    pub fn validate(&self) -> Result<(), String> {
        if !(2..=MAX_N).contains(&self.n) {
            return Err(format!("board size {} is not in 2..={MAX_N}", self.n));
        }
        if self.blocked.len() != self.n * self.n {
            return Err(format!(
                "{} blocked flags for {} cells",
                self.blocked.len(),
                self.n * self.n
            ));
        }
        let grid = self.grid();
        for (number, clue) in self.clues.iter().enumerate() {
            clue.validate(grid)
                .map_err(|why| format!("clue {number}: {why}"))?;
        }
        Ok(())
    }

    pub fn grid(&self) -> Grid {
        Grid::new(self.n)
    }

    pub fn n_open(&self) -> usize {
        self.blocked.iter().filter(|&&b| !b).count()
    }

    pub fn is_open(&self, cell: CellId) -> bool {
        !self.blocked[cell]
    }

    /// A side the loop could cross at all: both of its cells are open.
    pub fn side_is_open(&self, side: SideId) -> bool {
        let (a, b) = self.grid().side_cells(side);
        !self.blocked[a] && !self.blocked[b]
    }

    /// Sides ruled out by `Wall` clues, per side.
    pub fn walls(&self) -> Vec<bool> {
        let mut walls = vec![false; self.grid().n_sides()];
        for clue in &self.clues {
            if let Clue::Wall { side } = clue {
                walls[*side] = true;
            }
        }
        walls
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_forms() {
        let g = Grid::new(4);
        let post = Clue::Post {
            point: g.point(1, 1),
            n: 3,
        };
        let e = post.exact(g);
        assert_eq!(e.len(), 1);
        assert_eq!(e[0].n, 3);
        assert_eq!(e[0].sides.len(), 4);

        let line = Clue::LineCount {
            vertical: true,
            index: 2,
            n: 2,
        };
        assert_eq!(line.exact(g)[0].sides, g.line_sides(true, 2));

        // A 2x2 lake in the top-left corner: 4 inner sides, 4 outline sides.
        let lake = Clue::Lake {
            cells: vec![g.cell(0, 0), g.cell(0, 1), g.cell(1, 0), g.cell(1, 1)],
        };
        let e = lake.exact(g);
        assert_eq!((e[0].sides.len(), e[0].n), (4, 2));
        assert_eq!((e[1].sides.len(), e[1].n), (4, 3));
    }

    #[test]
    fn arrow_direction() {
        let g = Grid::new(4);
        let east = Clue::Arrow {
            cell: g.cell(1, 1),
            dir: Dir::E,
        }
        .directed(g)
        .unwrap();
        assert_eq!(east.side, g.v_side(1, 1));
        assert!(east.forward && east.must_cross);
        let north = Clue::Arrow {
            cell: g.cell(1, 1),
            dir: Dir::N,
        }
        .directed(g)
        .unwrap();
        assert_eq!(north.side, g.h_side(0, 1));
        assert!(!north.forward);
        assert!(
            Clue::Arrow {
                cell: g.cell(0, 0),
                dir: Dir::N
            }
            .directed(g)
            .is_none()
        );
    }

    #[test]
    fn validation_names_what_is_off_the_board() {
        let g = Grid::new(6);
        let mut puzzle = Puzzle::new(6, vec![false; 36]);
        let good = [
            Clue::Wall { side: 59 },
            Clue::OneWay {
                side: 0,
                forward: true,
            },
            Clue::Post { point: 48, n: 9 },
            Clue::Arrow {
                cell: 35,
                dir: Dir::E,
            },
            Clue::Count {
                sides: vec![3, 4],
                n: 1,
            },
            Clue::LineCount {
                vertical: false,
                index: 5,
                n: 2,
            },
            Clue::Lake {
                cells: vec![0, 1, 35],
            },
        ];
        puzzle.clues = good.to_vec();
        assert_eq!(puzzle.validate(), Ok(()));

        let bad = [
            (Clue::Wall { side: 60 }, "side 60 is not on the board"),
            (
                Clue::OneWay {
                    side: 61,
                    forward: false,
                },
                "side 61 is not on the board",
            ),
            (
                Clue::Post { point: 49, n: 0 },
                "point 49 is not on the board",
            ),
            (
                Clue::Arrow {
                    cell: 36,
                    dir: Dir::N,
                },
                "cell 36 is not on the board",
            ),
            (
                Clue::Count {
                    sides: vec![1, 60],
                    n: 1,
                },
                "side 60 is not on the board",
            ),
            (
                Clue::Count {
                    sides: vec![1, 2, 1],
                    n: 1,
                },
                "side 1 is listed twice",
            ),
            (
                Clue::LineCount {
                    vertical: true,
                    index: 0,
                    n: 2,
                },
                "grid line 0 is not in 1..6",
            ),
            (
                Clue::LineCount {
                    vertical: true,
                    index: 6,
                    n: 2,
                },
                "grid line 6 is not in 1..6",
            ),
            (Clue::Lake { cells: vec![] }, "a lake of 0 cells"),
            (
                Clue::Lake { cells: vec![4, 36] },
                "cell 36 is not on the board",
            ),
            (
                Clue::Lake {
                    cells: vec![4, 5, 4],
                },
                "cell 4 is listed twice",
            ),
        ];
        for (clue, why) in bad {
            assert_eq!(clue.validate(g), Err(why.to_string()), "{clue:?}");
            puzzle.clues = vec![good[0].clone(), clue];
            assert_eq!(puzzle.validate(), Err(format!("clue 1: {why}")));
        }

        // Sizes are checked before anything is looked up on a grid.
        for n in [0, 1, MAX_N + 1] {
            let puzzle = Puzzle {
                n,
                blocked: vec![false; n * n],
                clues: Vec::new(),
            };
            assert!(puzzle.validate().is_err(), "size {n}");
        }
        let short = Puzzle {
            n: 6,
            blocked: vec![false; 35],
            clues: Vec::new(),
        };
        assert_eq!(
            short.validate(),
            Err("35 blocked flags for 36 cells".to_string())
        );
    }

    #[test]
    fn serde_shape() {
        let clue = Clue::OneWay {
            side: 7,
            forward: false,
        };
        let json = serde_json::to_string(&clue).unwrap();
        assert_eq!(json, r#"{"kind":"one-way","side":7,"forward":false}"#);
        assert_eq!(serde_json::from_str::<Clue>(&json).unwrap(), clue);

        let clue = Clue::LineCount {
            vertical: true,
            index: 3,
            n: 4,
        };
        let json = serde_json::to_string(&clue).unwrap();
        assert_eq!(
            json,
            r#"{"kind":"line-count","vertical":true,"index":3,"n":4}"#
        );

        let mut puzzle = Puzzle::new(2, vec![false; 4]);
        puzzle.clues.push(Clue::Arrow {
            cell: 0,
            dir: Dir::E,
        });
        let json = serde_json::to_string(&puzzle).unwrap();
        assert_eq!(
            json,
            r#"{"n":2,"blocked":[false,false,false,false],"clues":[{"kind":"arrow","cell":0,"dir":"E"}]}"#
        );
        assert_eq!(serde_json::from_str::<Puzzle>(&json).unwrap(), puzzle);
    }
}
