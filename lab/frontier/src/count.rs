//! Counting loops with one forward pass over the frontier automaton.

use crate::Board;
use crate::frontier::{Scan, expand};

/// How large the frontier automaton of one board is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ScanStats {
    /// Number of scanned cells: all cells up to the last open one.
    pub layers: usize,
    /// Largest number of distinct frontier states in front of one cell.
    pub peak_states: usize,
    /// Number of distinct frontier states, summed over all cells.
    pub total_states: u64,
}

/// The exact number of loops on `board`: closed paths through every open cell that
/// cross no forbidden side and every forced side. A loop counts once, not once per
/// direction of travel.
///
/// Only two layers of the automaton are alive at any time, so the memory need is
/// proportional to [`ScanStats::peak_states`].
///
/// Sums are taken modulo 2^128. The result is exact whenever the true count is
/// below 2^128; the open 16×16 board has about 6.6e34 loops, the limit is about
/// 3.4e38.
///
/// # Panics
/// If the board is malformed; see [`Board`].
pub fn count_loops(board: &Board) -> u128 {
    count_loops_with_stats(board).0
}

/// [`count_loops`] together with the size of the automaton it walked. If the board
/// has no loop, the statistics cover the layers up to the one where the last state
/// died; they are all zero if a simple check rules a loop out before the scan (for
/// example unequal numbers of dark and light open cells).
pub fn count_loops_with_stats(board: &Board) -> (u128, ScanStats) {
    let mut stats = ScanStats::default();
    let Some(scan) = Scan::new(board) else {
        return (0, stats);
    };
    // Number of ways to reach each state of the current layer.
    let mut states = vec![0u64];
    let mut ways = vec![1u128];
    let mut next_ways = Vec::new();
    let mut edges = Vec::new();
    for rule in scan.rules() {
        stats.layers += 1;
        stats.peak_states = stats.peak_states.max(states.len());
        stats.total_states += states.len() as u64;

        expand(rule, &states, &mut edges);
        states.clear();
        next_ways.clear();
        for edge in &edges {
            let add = ways[edge.from()];
            match next_ways.last_mut() {
                Some(sum) if states.last() == Some(&edge.to()) => {
                    *sum = u128::wrapping_add(*sum, add);
                }
                _ => {
                    states.push(edge.to());
                    next_ways.push(add);
                }
            }
        }
        std::mem::swap(&mut ways, &mut next_ways);
        if states.is_empty() {
            return (0, stats);
        }
    }
    // The only move across the last open cell closes the loop and leaves the
    // empty frontier.
    debug_assert_eq!(states, [0]);
    (ways[0], stats)
}
