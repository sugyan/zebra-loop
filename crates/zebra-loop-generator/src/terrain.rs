//! The black cells of a board.

use std::fmt;
use std::str::FromStr;

use zebra_loop_core::{CellId, Dir, Grid, Rng64};
use zebra_loop_sampler::{Field, LoopTable, sample_black};

use crate::error::GenerateError;
use crate::generate::SIZES;

/// How many sets of black cells [`Terrain::draw`] draws before it gives up.
const TRIES: u32 = 10_000;

/// In 100 further cells of [`Terrain::Rocks`], how many start a rock of their own.
const NEW_ROCK_PERCENT: u64 = 15;

/// Which cells of a board are black.
///
/// A loop visits as many dark as light cells. So the number of black cells is
/// even on a board of even size and odd on one of odd size, and a number that is
/// given has to fit: it is never rounded.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "lowercase")
)]
pub enum Terrain {
    /// One of the terrains of [`Terrain::auto`], drawn anew for every board.
    #[default]
    Auto,
    /// No black cell on a board of even size. One on a board of odd size, which
    /// cannot do without: the same as `Scattered(1)`.
    Open,
    /// So many black cells, every set that leaves a loop equally likely.
    ///
    /// On a crowded board it takes long to find such a set. On 12×12 boards an attempt
    /// of [`generate`](crate::generate()) takes 0.04 s of CPU time on average with 24
    /// black cells, but 1 s with 30 and 8 s with 32, and single ones more than 20 s. With
    /// 34 it may give up, see [`NoLoop`](crate::GenerateError::NoLoop).
    /// So give a small `max_attempts` with a crowded terrain. The README has the numbers.
    Scattered(usize),
    /// So many black cells, grown as clusters: the first one is drawn from all
    /// cells. Each further one is, 15 times in 100, drawn from all cells too;
    /// otherwise it is the neighbour, in a random direction, of a random cell that
    /// is black already. A draw off the board or of a black cell is taken again.
    ///
    /// They are cheap to draw, so that a crowded board costs hardly more time than
    /// others. But on a 12×12 board with 32 black cells or more an attempt may find none
    /// that leaves a loop, see [`NoLoop`](crate::GenerateError::NoLoop): 1 of 400 did
    /// with 32, 20 of 300 with 34.
    Rocks(usize),
}

impl Terrain {
    /// What [`Terrain::Auto`] chooses from on a board of size `n`, with weights.
    ///
    /// # Panics
    /// If `n` is not in [`SIZES`].
    pub fn auto(n: usize) -> &'static [(Terrain, u64)] {
        use Terrain::{Open, Rocks, Scattered};
        match n {
            4 => &[(Open, 3), (Scattered(2), 1)],
            5 => &[(Open, 2), (Scattered(3), 1), (Rocks(5), 1)],
            6 => &[
                (Open, 2),
                (Scattered(2), 2),
                (Scattered(4), 1),
                (Rocks(4), 1),
            ],
            7 => &[
                (Open, 2),
                (Scattered(3), 2),
                (Scattered(5), 1),
                (Rocks(3), 1),
                (Rocks(5), 1),
            ],
            8 => &[
                (Open, 2),
                (Scattered(2), 2),
                (Scattered(4), 1),
                (Rocks(4), 2),
                (Rocks(6), 1),
            ],
            9 => &[
                (Open, 1),
                (Scattered(3), 2),
                (Scattered(7), 1),
                (Rocks(5), 2),
                (Rocks(9), 1),
            ],
            10 => &[
                (Open, 1),
                (Scattered(4), 2),
                (Scattered(8), 1),
                (Scattered(12), 1),
                (Rocks(6), 2),
                (Rocks(12), 1),
            ],
            11 => &[
                (Open, 1),
                (Scattered(5), 2),
                (Scattered(9), 1),
                (Scattered(13), 1),
                (Rocks(7), 2),
                (Rocks(13), 1),
            ],
            12 => &[
                (Open, 1),
                (Scattered(6), 2),
                (Scattered(12), 1),
                (Scattered(16), 1),
                (Rocks(8), 2),
                (Rocks(16), 1),
            ],
            _ => panic!("board size {n} is not in {SIZES:?}"),
        }
    }

    /// The terrain of one board: `self`, or for `Auto` one of the terrains of
    /// [`Terrain::auto`]. Takes one draw for `Auto` and none for the others.
    ///
    /// # Panics
    /// For `Auto`, if `n` is not in [`SIZES`].
    pub fn choose(self, n: usize, rng: &mut Rng64) -> Terrain {
        if self != Terrain::Auto {
            return self;
        }
        let list = Terrain::auto(n);
        let mut ticket = rng.below(list.iter().map(|&(_, weight)| weight).sum());
        for &(terrain, weight) in list {
            if ticket < weight {
                return terrain;
            }
            ticket -= weight;
        }
        unreachable!("the ticket is below the sum of the weights")
    }

    /// Draws one set of black cells, as one flag per cell. It may leave no loop:
    /// [`Terrain::draw`] is what looks for one that does. `None` if there is no
    /// set to draw, or none was found.
    ///
    /// The random draws of `Scattered`, and of `Open`, are those of
    /// [`sample_black`]. Those of `Rocks` are, for every cell after the first: the
    /// chance of a new rock (`below(100)`), then either a cell (`below(n * n)`) or
    /// one of the black cells in the order in which they came and one of the four
    /// directions of [`Dir::ALL`]. The first cell takes one draw, `below(n * n)`.
    ///
    /// # Panics
    /// If `n` is not a board size, or for `Auto` not in [`SIZES`].
    pub fn candidate(self, n: usize, rng: &mut Rng64) -> Option<Vec<bool>> {
        match self.choose(n, rng) {
            Terrain::Auto => unreachable!("`choose` returns a terrain of its list"),
            Terrain::Open => sample_black(n, n % 2, rng),
            Terrain::Scattered(k) => sample_black(n, k, rng),
            Terrain::Rocks(k) => (k <= n * n).then(|| grow_rocks(Grid::new(n), k, rng)),
        }
    }

    /// Draws sets of black cells until one leaves a loop possible, and returns all
    /// loops of that board.
    ///
    /// # Panics
    /// If `n` is not a board size, or for `Auto` not in [`SIZES`].
    pub fn draw(self, n: usize, rng: &mut Rng64) -> Result<LoopTable, GenerateError> {
        let terrain = self.choose(n, rng);
        terrain.check(n)?;
        let no_loop = GenerateError::NoLoop { n, terrain };
        for _ in 0..TRIES {
            let black = terrain.candidate(n, rng).ok_or(no_loop)?;
            // This costs no more than counting the loops if there is none.
            let table = LoopTable::new(&Field::with_black(n, black));
            if table.count() > 0 {
                return Ok(table);
            }
        }
        Err(no_loop)
    }

    /// Whether a loop could visit the open cells as far as their number goes.
    fn check(self, n: usize) -> Result<(), GenerateError> {
        let black = match self {
            Terrain::Auto | Terrain::Open => return Ok(()),
            Terrain::Scattered(k) | Terrain::Rocks(k) => k,
        };
        if black % 2 == n % 2 && black <= n * n - 4 {
            Ok(())
        } else {
            Err(GenerateError::BlackCells { n, black })
        }
    }
}

impl fmt::Display for Terrain {
    /// `auto`, `open`, `scattered-4` or `rocks-6`, which `FromStr` reads back.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Terrain::Auto => f.pad("auto"),
            Terrain::Open => f.pad("open"),
            Terrain::Scattered(k) => f.pad(&format!("scattered-{k}")),
            Terrain::Rocks(k) => f.pad(&format!("rocks-{k}")),
        }
    }
}

impl FromStr for Terrain {
    type Err = TerrainError;

    /// Reads what `Display` writes, and nothing else: `scattered-04` is no terrain.
    /// Whether the number fits a board is not looked at.
    fn from_str(s: &str) -> Result<Terrain, TerrainError> {
        let terrain = match s.split_once('-') {
            None if s == "auto" => Some(Terrain::Auto),
            None if s == "open" => Some(Terrain::Open),
            Some(("scattered", k)) => k.parse().ok().map(Terrain::Scattered),
            Some(("rocks", k)) => k.parse().ok().map(Terrain::Rocks),
            _ => None,
        };
        terrain
            .filter(|terrain| terrain.to_string() == s)
            .ok_or(TerrainError)
    }
}

/// The text is not the name of a [`Terrain`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TerrainError;

impl fmt::Display for TerrainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "expected a terrain: `auto`, `open`, `scattered-K` or `rocks-K` with a number K, \
             written without a sign and without leading zeros"
        )
    }
}

impl std::error::Error for TerrainError {}

/// `k` black cells in clusters, see [`Terrain::Rocks`].
fn grow_rocks(grid: Grid, k: usize, rng: &mut Rng64) -> Vec<bool> {
    let mut black = vec![false; grid.n_cells()];
    let mut grown: Vec<CellId> = Vec::with_capacity(k);
    while grown.len() < k {
        let cell = if grown.is_empty() || rng.chance(NEW_ROCK_PERCENT, 100) {
            Some(rng.index(grid.n_cells()))
        } else {
            let from = grown[rng.index(grown.len())];
            grid.neighbor(from, Dir::ALL[rng.index(4)])
        };
        if let Some(cell) = cell.filter(|&cell| !black[cell]) {
            black[cell] = true;
            grown.push(cell);
        }
    }
    black
}
