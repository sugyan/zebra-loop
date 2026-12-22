# zebra-loop-sampler

Exact counting, listing and uniform sampling of the loops of a board: closed loops
through every open cell of an `n×n` grid, in graph terms the Hamiltonian cycles of
the grid graph of open cells. Solved boards for the generator are drawn with it, and
tests use it to know every solution of a board.

| Item | Description |
|---|---|
| `Field` | A board as this crate sees it: a size, black cells, and sides that are free, forbidden or forced. |
| `count_loops` | The exact number of loops of a field. `count_loops_with_stats` also tells how much work it was (`ScanStats`). |
| `LoopTable` | All loops of a field: `nth` returns the loop at a position of a fixed order, `rank` finds the position of a loop, `sample` draws loops uniformly. |
| `sample_black` | Random black cells that do not obviously rule out a loop. |
| `sample_solution` | A random solved board. |

```rust
use zebra_loop_core::Rng64;
use zebra_loop_sampler::{Field, LoopTable, count_loops, sample_solution};

// How many loops does a board have?
assert_eq!(count_loops(&Field::open(6)), 1072);

let mut field = Field::open(8);
field.forbid(3); // a wall
field.force(40); // a side the loop has to cross
let count = count_loops(&field);

// All of them, by index, and uniform samples.
let table = LoopTable::new(&field);
assert_eq!(table.count(), count);
let mut rng = Rng64::new(1);
let solution = table.sample(&mut rng).expect("the field has loops");
assert!(!solution.has_line(3) && solution.has_line(40));
let index = table.rank(&solution).expect("it is one of them");
assert_eq!(table.nth(index), solution);

// A random solved 8×8 board with two black cells.
let solved = sample_solution(8, 2, &mut rng).expect("such boards exist");
assert_eq!(solved.n_open(), 62);
```

## Fields

A side of a `Field` is *free* (the loop may cross it), *forbidden* (the loop must not
cross it) or *forced* (the loop must cross it). The sides of a black cell are never
crossed. Forbidding and forcing add up: a side that is forced although it is forbidden
or belongs to a black cell leaves the field without any loop.

`Field::from_puzzle` takes the black cells of a puzzle and its walls, as forbidden
sides. It ignores the line counts, so a field can have more loops than the puzzle has
solutions. `Field::with_black` takes one flag per cell, as the `black_flags` of a puzzle,
a solution or another field give them.

Cells and sides have the ids of
[`zebra-loop-core`](../zebra-loop-core/README.md#conventions).

## Canonical order

`LoopTable::nth` numbers the loops of a field in the lexicographic order of their
flags per side (whether the loop crosses it, in the order of the side ids), `false`
before `true`. `LoopTable::rank` is the inverse, and `LoopTable::sample` is `nth` of
one uniform random index, so every loop has exactly the same probability.

Stored indices and seeds stay valid as long as this order and the generator
`Rng64` do not change; tests pin both. No result depends on the iteration order of a
hash table or on the width of `usize`.

## Random boards

`sample_black(n, k, rng)` draws `k` black cells uniformly from the sets that leave as
many dark as light cells open, give every open cell two open neighbours and keep the
open cells connected. `k` has to be even for even `n` and odd for odd `n`.
`sample_solution` redraws until the set admits a loop and then draws one loop uniformly.

The result is `None` when no such set exists, but also when the tries run out although
there are some: `sample_black` gives up after 100 000 draws, `sample_solution` after
1000 sets in a row without a loop, or when `sample_black` does. `sample_black` starts to
give up when about half of the cells are black at size 6, a third at size 8 and 28 % at
size 10; `sample_solution` starts at about the same share on the small boards, at a
quarter at size 10 and at a fifth at size 12. Just around there it also takes longest:
seconds at size 10, and more than ten seconds at size 12.

|  n | `k` | black | `sample_black` gives up | `sample_solution` gives up | mean time | longest |
|---:|----:|------:|------------------------:|---------------------------:|----------:|--------:|
|  6 |  16 |  44 % |                     0 % |                        0 % |     10 ms |   60 ms |
|    |  18 |  50 % |                     2 % |                        7 % |     30 ms |   0.2 s |
|    |  20 |  56 % |                    16 % |                       39 % |     40 ms |   0.1 s |
|    |  24 |  67 % |                    50 % |                       75 % |     40 ms |   0.1 s |
|  8 |  20 |  31 % |                     0 % |                        0 % |     0.2 s |   0.7 s |
|    |  22 |  34 % |                     2 % |                       62 % |     0.3 s |   1.9 s |
|    |  24 |  38 % |                    50 % |                       98 % |     0.1 s |   0.3 s |
|    |  28 |  44 % |                    96 % |                      100 % |     60 ms |   0.1 s |
| 10 |  24 |  24 % |                     0 % |                        0 % |     0.3 s |   1.2 s |
|    |  26 |  26 % |                     0 % |                        5 % |     1.4 s |   5.8 s |
|    |  28 |  28 % |                     4 % |                       87 % |     0.9 s |   4.8 s |
|    |  32 |  32 % |                    76 % |                      100 % |     0.1 s |   0.3 s |
| 12 |  30 |  21 % |                     0 % |                       15 % |     0.7 s |   1.5 s |
|    |  32 |  22 % |                     0 % |                       55 % |       3 s |     5 s |
|    |  34 |  24 % |                     0 % |                       90 % |       9 s |    13 s |

These are the shares of the seeds from 0 on: 200 of them at the sizes 6 and 8, 200 and
100 at size 10, 50 and 20 at size 12. The times are the CPU time of `sample_solution` in
a release build on a 4-core x86-64 machine. When only a ring of a few cells is left
open, sets are found again: from `k = 30` on at size 6, and with `k = 60` at size 8.

## Method

The method is a frontier dynamic programme, also known as the transfer-matrix method
or plug DP. The cells are scanned in row-major order. A *frontier state* records which
sides between scanned and unscanned cells are crossed and how the paths drawn so far
pair them up; boards that agree on this state can be completed in the same ways.
Counting adds up, layer by layer, the number of ways to reach each state. A table
works backwards from the closed loop instead: for every state it keeps where the two
possible moves lead and how many loops take the first one, which is what choosing the
`index`-th loop needs.

The number of states grows exponentially with the width of the board, but not with its
area.

## Cost

Open boards, release build, one thread of a 4-core x86-64 machine. The times are from
one run on one machine. "Peak" is the largest number of frontier states in front of
one cell, "reached" their sum over all cells, "kept" the states that occur in some
loop and stay in a `LoopTable`.

|  n | loops   | peak   | reached    | `count_loops` | kept       | `LoopTable::new` | table size | one sample |
|---:|:--------|-------:|-----------:|--------------:|-----------:|-----------------:|-----------:|-----------:|
|  6 | 1072    |     59 |      1 119 |       0.01 ms |        765 |          0.02 ms |      18 kB |     1.3 µs |
|  8 | 4.6e6   |    341 |     12 852 |        0.3 ms |      9 208 |           0.3 ms |     0.2 MB |     2.7 µs |
| 10 | 4.7e11  |  2 120 |    134 010 |          3 ms |     99 583 |             3 ms |     2.4 MB |     3.9 µs |
| 12 | 1.08e18 | 13 943 |  1 333 112 |         27 ms |  1 015 294 |            42 ms |      24 MB |      20 µs |
| 14 | 5.6e25  | 95 660 | 12 910 377 |         0.3 s | 10 011 537 |            0.5 s |     240 MB |      41 µs |

Counting keeps two layers of states, 56 bytes per state of the widest layer. The lists
that hold them grow by doubling, so the peak is higher than that, 1.4 to 1.9 times as
high on open boards of size 6 to 16. A table takes 24 bytes per kept state.
While it is built it takes a fifth more than that at size 6, 6 % more at size 8 and less
than 4 % more from size 10 on. At size 16, the largest board, counting takes a few
seconds and some 60 MB, while a table has about a hundred million states and takes more
than 2 GB. Forbidden and forced sides only remove states, so they never make a board
more expensive.

```bash
cargo run --release -p zebra-loop-sampler --example cost -- 6 8 10 12 14
```

## Tests

- Known loop counts of open boards up to 16×16 and of rectangles.
- An independent depth-first enumeration on thousands of random fields of size 3 to 6
  with black cells, forbidden and forced sides, on every field of size 2 and on every
  set of black cells of size 3 and 4: equal counts, and `nth` lists exactly the same
  loops in the canonical order.
- A narrow board with more than 2^64 loops: counting, drawing, ranking and unranking
  with indices that need both halves of a `u128`.
- Symmetries of the square and the split "crosses a side or does not" on boards up to
  10×10.
- Chi-square checks of loop sampling, of black-cell sampling and of solved boards,
  with fixed seeds.
- Counts, loops by index and draws of fixed seeds on boards of size 4 to 10, pinned in
  [`tests/data/pinned.txt`](tests/data/pinned.txt). The binary `sampler` of
  [`lab-pins`](../../lab/pins/README.md) writes the file.

`cargo test -p zebra-loop-sampler` takes a few seconds; `-- --ignored` adds the 16×16
count and a 14×14 table (about 250 MB).
