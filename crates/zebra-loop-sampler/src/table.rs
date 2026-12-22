//! Unranking and uniform sampling of loops.

use std::fmt;

use zebra_loop_core::{Grid, Rng64, Solution};

use crate::Field;
use crate::frontier::{Scan, expand};

/// "No such state" in [`Node::next`].
const NONE: u32 = u32::MAX;

/// One frontier state in front of one cell, as far as unranking needs it.
#[derive(Clone, Copy)]
struct Node {
    /// The state this one leads to in the following layer if the loop does not
    /// cross the east side of the cell (entry 0) or does cross it (entry 1);
    /// [`NONE`] if no loop continues that way.
    next: [u32; 2],
    /// The number of ways to complete the loop from this state without crossing
    /// the east side of the cell: low and high half of a `u128`. Kept in halves so
    /// that a node takes 24 bytes instead of 32.
    stay: [u64; 2],
}

impl Node {
    fn new(next: [u32; 2], stay: u128) -> Node {
        Node {
            next,
            stay: [stay as u64, (stay >> 64) as u64],
        }
    }

    fn stay(&self) -> u128 {
        u128::from(self.stay[0]) | (u128::from(self.stay[1]) << 64)
    }
}

/// All loops of one field in a form that can be indexed: [`LoopTable::nth`] turns a
/// number below [`LoopTable::count`] into a loop, [`LoopTable::rank`] does the
/// reverse, and [`LoopTable::sample`] draws loops uniformly.
///
/// # Canonical order
///
/// The loops are ordered by their flags per side ([`Solution::has_line`] in the
/// order of the side ids), compared lexicographically with `false < true`. In other
/// words: by which vertical sides they cross, read in row-major order, an uncrossed
/// side first. (The vertical sides have the lowest side ids, and they determine the
/// rest of a loop.)
///
/// # Size
///
/// The table keeps, for every cell, each frontier state that occurs in at least
/// one loop, at 24 bytes per state; [`LoopTable::n_states`] is their number.
/// Building the table takes little more memory than the finished table. On an open
/// field the table has about a million states at size 12, ten million at size 14
/// and a hundred million at size 16.
#[derive(Clone)]
pub struct LoopTable {
    grid: Grid,
    /// Per cell.
    black: Vec<bool>,
    count: u128,
    /// One layer per scanned cell: the states in front of that cell that some loop
    /// passes through. Empty if the field has no loop; otherwise the first layer
    /// holds the empty frontier and nothing else.
    layers: Vec<Vec<Node>>,
}

impl LoopTable {
    /// Builds the table of all loops on `field`.
    ///
    /// # Panics
    /// If the field has 2^128 or more loops.
    pub fn new(field: &Field) -> LoopTable {
        let no_loop = LoopTable {
            grid: field.grid(),
            black: field.black_flags().to_vec(),
            count: 0,
            layers: Vec::new(),
        };
        let Some(scan) = Scan::new(field) else {
            return no_loop;
        };

        // Forward: the moves between all states the scan can reach.
        let mut moves: Vec<Vec<[u32; 2]>> = Vec::with_capacity(scan.rules().len());
        let mut states = vec![0u64];
        let mut edges = Vec::new();
        for rule in scan.rules() {
            expand(rule, &states, &mut edges);
            let mut next = vec![[NONE; 2]; states.len()];
            states.clear();
            for edge in &edges {
                if states.last() != Some(&edge.to()) {
                    states.push(edge.to());
                }
                next[edge.from()][edge.east()] = (states.len() - 1) as u32;
            }
            moves.push(next);
            if states.is_empty() {
                return no_loop;
            }
        }
        // The only move across the last open cell closes the loop and leaves the
        // empty frontier.
        debug_assert_eq!(states, [0]);

        // Backward: count the ways to complete the loop from every state and drop
        // the states that have none. `ways` holds those counts for the kept states
        // of the layer below, `renumber` maps all states of that layer to their
        // position among the kept ones.
        let mut layers = Vec::with_capacity(moves.len());
        let mut ways = vec![1u128];
        let mut renumber = vec![0u32];
        while let Some(next) = moves.pop() {
            let mut nodes = Vec::with_capacity(next.len());
            let mut ways_here = Vec::with_capacity(next.len());
            let mut renumber_here = Vec::with_capacity(next.len());
            for entry in next {
                let next = entry.map(|to| match to {
                    NONE => NONE,
                    to => renumber[to as usize],
                });
                let [stay, cross] = next.map(|to| match to {
                    NONE => 0,
                    to => ways[to as usize],
                });
                let total = stay
                    .checked_add(cross)
                    .expect("the number of loops does not fit in 128 bits");
                if total == 0 {
                    renumber_here.push(NONE);
                } else {
                    renumber_here.push(nodes.len() as u32);
                    nodes.push(Node::new(next, stay));
                    ways_here.push(total);
                }
            }
            nodes.shrink_to_fit();
            layers.push(nodes);
            ways = ways_here;
            renumber = renumber_here;
        }
        layers.reverse();

        // The closed loop is reachable, so the start state survives.
        debug_assert_eq!((ways.len(), layers[0].len()), (1, 1));
        LoopTable {
            count: ways[0],
            layers,
            ..no_loop
        }
    }

    /// The number of loops on the field.
    pub fn count(&self) -> u128 {
        self.count
    }

    /// The `index`-th loop of the field in the canonical order (see the type
    /// documentation). `nth(0..count)` lists every loop exactly once.
    ///
    /// # Panics
    /// If `index >= self.count()`.
    pub fn nth(&self, index: u128) -> Solution {
        assert!(
            index < self.count,
            "loop index {index} is not below the number of loops {}",
            self.count
        );
        let grid = self.grid;
        let mut lines = vec![false; grid.n_sides()];
        let mut rest = index;
        let mut state = 0usize;
        for (cell, layer) in self.layers.iter().enumerate() {
            // The loops that do not cross the east side come first.
            let node = &layer[state];
            let stay = node.stay();
            let east = rest >= stay;
            if east {
                rest -= stay;
            }
            debug_assert_ne!(node.next[usize::from(east)], NONE);
            state = node.next[usize::from(east)] as usize;

            let (r, c) = grid.cell_rc(cell);
            if east {
                lines[grid.v_side(r, c)] = true;
            }
            if !self.black[cell] && r + 1 < grid.n() {
                // An open cell has two crossed sides; the south side is the last
                // one to be decided.
                let west = c > 0 && lines[grid.v_side(r, c - 1)];
                let north = r > 0 && lines[grid.h_side(r - 1, c)];
                let used = usize::from(west) + usize::from(north) + usize::from(east);
                lines[grid.h_side(r, c)] = used == 1;
            }
        }
        debug_assert_eq!(rest, 0);
        Solution::new(grid.n(), self.black.clone(), lines)
            .expect("every walk through the table is a loop")
    }

    /// The position of `solution` in the canonical order, such that
    /// `self.nth(rank) == *solution`; `None` if it is not a loop of this field.
    pub fn rank(&self, solution: &Solution) -> Option<u128> {
        let grid = self.grid;
        if self.count == 0 || solution.grid() != grid {
            return None;
        }
        let mut index = 0u128;
        let mut state = 0usize;
        for (cell, layer) in self.layers.iter().enumerate() {
            let node = &layer[state];
            let (r, c) = grid.cell_rc(cell);
            let east = c + 1 < grid.n() && solution.has_line(grid.v_side(r, c));
            if east {
                index += node.stay();
            }
            match node.next[usize::from(east)] {
                NONE => return None,
                to => state = to as usize,
            }
        }
        // The walk has only read vertical sides, but they decide the rest. By
        // induction over the scan, the field and the solution have the same cells
        // black and the same sides crossed: at the first cell where only one of the
        // two is black, no path arrives from the west or north, so the one that is
        // open there crosses the east side and the other cannot. Beyond the last
        // cell of the scan nothing is open, or the solution would have a second loop.
        debug_assert_eq!(self.nth(index), *solution);
        Some(index)
    }

    /// A loop drawn uniformly from all loops of the field, or `None` if the field
    /// has no loop. Every loop has exactly the same probability.
    pub fn sample(&self, rng: &mut Rng64) -> Option<Solution> {
        (self.count > 0).then(|| self.nth(rng.below_u128(self.count)))
    }

    /// The number of frontier states the table keeps, over all cells.
    pub fn n_states(&self) -> usize {
        self.layers.iter().map(Vec::len).sum()
    }
}

impl fmt::Debug for LoopTable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LoopTable")
            .field("n", &self.grid.n())
            .field("count", &self.count)
            .field("n_states", &self.n_states())
            .finish_non_exhaustive()
    }
}
