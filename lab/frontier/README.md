# lab-frontier

Exact counting, unranking and uniform sampling of solved boards: closed loops through
every open cell of an `n`×`n` grid, in graph terms the Hamiltonian cycles of the grid
graph of open cells. The method is a frontier dynamic programme, also known as the
transfer-matrix method or plug DP.

```rust
use lab_core::Rng64;
use lab_frontier::{Board, LoopTable, count_loops, sample_board};

// How many loops does a board have?
let mut board = Board::open(8);
board.forbidden[3] = true; // a wall
board.forced[40] = true; // a side the loop has to cross
let count = count_loops(&board);

// All of them, by index, and uniform samples.
let table = LoopTable::new(&board);
assert_eq!(table.count(), count);
let mut rng = Rng64::new(1);
if let Some(lp) = table.sample(&mut rng) {
    assert_eq!(table.nth(table.rank(&lp).unwrap()), lp);
}

// A random solved 8×8 board with two blocked cells.
let solved = sample_board(8, 2, &mut rng);
```

## What a board is

A `Board` has a size, blocked cells and one of three states per side: free, forbidden
(the loop must not cross it) or forced (the loop must cross it). Sides next to a
blocked cell are never crossed. `Board::from_puzzle` takes the blocked cells, the
walls and the sides of the arrows of a `lab_core::Puzzle`; it ignores the direction
of the arrows and all other clue kinds, so a board can have more loops than the
puzzle has solutions.

## Canonical order

`LoopTable::nth` numbers the loops of a board in the lexicographic order of their
`lines` vectors, `false` before `true`. `LoopTable::rank` is the inverse, and
`LoopTable::sample` is `nth` of one uniform random index, so every loop has exactly
the same probability. Stored indices and seeds stay valid as long as this order and
`lab_core::Rng64` do not change; tests pin both.

## Random boards

`sample_blocked(n, k, rng)` draws `k` blocked cells uniformly from the sets that
leave as many dark as light cells open, give every open cell two open neighbours and
keep the open cells connected. `sample_board` redraws until the set admits a loop
and then draws one loop uniformly.

## Cost

Open boards, release build, one thread of a 4-core x86-64 machine. "Peak" is the
largest number of frontier states in front of one cell, "reached" their sum over all
cells, "kept" the states that occur in some loop and stay in a `LoopTable`.

|  n | loops   | peak    | reached     | `count_loops` | kept       | `LoopTable::new` | table size | one sample |
|---:|:--------|--------:|------------:|--------------:|-----------:|-----------------:|-----------:|-----------:|
|  6 | 1072    |      59 |       1 119 |       0.02 ms |        765 |          0.02 ms |      18 kB |     0.3 µs |
|  8 | 4.6e6   |     341 |      12 852 |        0.2 ms |      9 208 |           0.3 ms |     0.2 MB |     0.8 µs |
| 10 | 4.7e11  |   2 120 |     134 010 |          3 ms |     99 583 |             4 ms |     2.4 MB |     2.5 µs |
| 12 | 1.08e18 |  13 943 |   1 333 112 |         34 ms |  1 015 294 |            55 ms |      24 MB |      14 µs |
| 14 | 5.6e25  |  95 660 |  12 910 377 |         0.4 s | 10 011 537 |            0.7 s |     240 MB |      42 µs |
| 16 | 6.6e34  | 677 909 | 122 924 150 |         5.5 s | 96 642 673 |              9 s |     2.3 GB |      82 µs |

Counting keeps two layers of states (56 bytes per state of the widest layer, 38 MB
at size 16). A table takes 24 bytes per kept state, and building it peaks about a
tenth above its final size. Forbidden and forced sides only remove states, so clues
never make a board more expensive.

```bash
cargo run --release -p lab-frontier --example timing -- 6 8 10 12 14
```

## Tests

- Known loop counts of open boards up to 16×16 and of rectangles.
- An independent depth-first enumeration on thousands of random boards of size 3 to
  6 with blocked cells, forbidden and forced sides, on every board of size 2 and on
  every set of blocked cells of size 3 and 4: equal counts, and `nth` lists exactly
  the same loops in the canonical order.
- A narrow board with more than 2^64 loops: counting, drawing, ranking and
  unranking with indices that need both halves of a `u128`.
- Symmetries of the square and the split "crosses a side or does not" on boards up
  to 10×10.
- Chi-square checks of loop sampling, of blocked-cell sampling and of solved boards,
  with fixed seeds.

`cargo test -p lab-frontier` takes a few seconds; `-- --ignored` adds the 16×16 count
and a 14×14 table (about 250 MB).
