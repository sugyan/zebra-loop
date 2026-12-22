# zebra-loop-solver

Solving Zebra Loop puzzles: a side-state engine that applies a switchable set of rules
to a board, and an exact solver on top of it that finds the solutions of a puzzle and
tells whether there is only one.

```rust
use zebra_loop_core::{Grid, Mark, Puzzle};
use zebra_loop_solver::engine::{Rules, State, propagate};
use zebra_loop_solver::exact::{solve, unique_solution};

// A 4x4 board with two walls in the middle.
let grid = Grid::new(4);
let walls = [grid.v_side(1, 1), grid.v_side(2, 1)];
let puzzle = Puzzle::from_ids(4, &[], &walls, &[None; 3], &[None; 3]).unwrap();

// The basic rules draw the corners and stop.
let mut state = State::new(&puzzle);
assert_eq!(propagate(&mut state, Rules::BASIC), Ok(true));
assert_eq!(state.n_unknown(), 14);

// What if the loop did not cross the middle of the top row? No solution.
let start = state.checkpoint();
state.set(grid.v_side(0, 1), Mark::Cross);
assert!(propagate(&mut state, Rules::ALL).is_err());
state.rollback(start);

// So it does, and the rest follows.
state.set(grid.v_side(0, 1), Mark::Line);
assert_eq!(propagate(&mut state, Rules::ALL), Ok(true));
let solution = state.to_solution().unwrap();

// The search finds the same solution, and no other.
assert_eq!(solve(&puzzle, 2).solutions, [solution.clone()]);
assert_eq!(unique_solution(&puzzle), Ok(solution));
```

## State

`engine::State` is built from a `Puzzle` and holds, with a trail for `checkpoint` and
`rollback`:

- a mark per side: `Unknown`, `Line` (the loop crosses the side) or `Cross`. The
  *givens*, the sides of black cells and the walls, are `Cross` from the start and
  never undone;
- per cell the number of `Line` and `Unknown` sides, and for the cell at each end of
  a path the other end and the length, so that closing a loop is noticed at once;
- one counter per line count, with its tallies;
- point labels (inside or outside the loop) as a union-find with parity: the class
  of the frame points is anchored (outside), every other class is floating, which
  means that only the relations between its points are known.

`State::with_board` starts from the marks of a player as well. They may be wrong: where
they contradict each other or the puzzle in a way that a rule can see, propagation
reports it. `State::reset` turns a state into that of another puzzle, for callers that
go through many of them.

## Rules

Every rule is a flag of `engine::Rules` and can be switched on its own.

| Flag | Derives |
|---|---|
| `CELL` | a cell has exactly two `Line` sides |
| `LOOP` | no side may close a loop that misses a cell |
| `EXACT` | a counter with enough `Line` sides, or with no `Unknown` side to spare |
| `LABEL_LINE` | labels: the end points of a `Line` side differ |
| `LABEL_FULL` | labels: the end points of a `Cross` side of a cell with two `Line` sides agree |
| `LABEL_CROSS` | labels: the end points of every `Cross` side agree |
| `LABEL_DIAG` | labels: if two opposite corners of a cell agree, the other two differ |
| `BANK` | a side whose end points agree is `Cross`, one whose end points differ is `Line` |
| `JUNCTION` | extra, in no preset: a cell is completed by its only viable sides |

Presets: `BASIC = CELL | LOOP | EXACT`, `FLOW = BASIC | LABEL_LINE | LABEL_FULL |
BANK`, `ALL = FLOW | LABEL_CROSS | LABEL_DIAG`. `EXTRA` is the set of rules outside the
presets.

`propagate` runs a rule set to its fixpoint. `propagate_rounds` does the same in
synchronous **rounds** and reports how many were needed: in one round every enabled
rule is evaluated against the state at the start of the round, the marks found are
set together, and the label bookkeeping (the `LABEL_*` rules) is then closed for free.
The number of rounds therefore does not depend on the order in which the engine visits
cells, counters and sides. The documentation of `propagate_rounds` has the full
definition, contradictions included.

Every rule is sound: it rules out no solution that agrees with the state. The rules
together are not complete, so a state without a contradiction may still have no
solution.

## Exact solver

`exact::solve(puzzle, limit)` is a depth-first search over side marks with
`propagate(ALL)` at every node; a leaf counts if it is one closed loop that satisfies
the puzzle. It branches on the lowest `Unknown` side of the lowest cell with the fewest
`Unknown` sides, `Line` first, so results and node counts are reproducible.
`exact::unique_solution` asks for two solutions and returns the only one, or says
whether there is none or more than one; `exact::is_unique` is its yes or no.

Propagation is local, so a wrong choice can leave one part of the board without a
solution while the search goes through everything the rest of the board allows. The
search therefore counts its dead ends since the last solution, and while there are
`PATIENCE` (256) or more of them it also *probes* every node: each `Unknown` side is
tried with either mark, and a mark that propagation refutes gives the side the other
one. One 12×12 puzzle of the tests takes 1087 nodes that way and would take 366 819
without it.

Probing does not see everything either. A choice can leave the board without a loop
for reasons that no single what-if shows, and the search then goes through all that
the rest of the board allows before it takes the choice back. This happens where
solutions abound, on boards with few clues or none. The open 10×10 board with the one
clue that the loop crosses the middle vertical line twice takes 1.3 million nodes and
half a minute to the first of its solutions. One 12×12 board with eight black cells and
no clue has 240 billion loops, and the search had found none of them after nine minutes.

Two kinds of board are settled before the search, because propagation does not see that
they have no solution and a search would take exponential time to prove it:

- a loop alternates between dark and light cells, so a board whose open cells are not
  half of each colour has none;
- a loop joins all open cells, so there is none if the first propagation leaves the open
  cells in several groups with only `Cross` sides between them (a row of black cells, a
  line of walls, a line count of 0, a wall with a single gap).

A puzzle with an odd line count would be a third kind. `Puzzle` does not allow one, since
a loop that crosses a grid line has to come back across it.

## Cost

Release build, one thread of an x86-64 machine: mean / median / maximum in microseconds
over the 24 puzzles of each size in `tests/data/lab.txt` that have one solution, most of
them with no clue to spare. Every row includes the making of the state.

| | 4×4 | 6×6 | 8×8 | 10×10 |
|---|---:|---:|---:|---:|
| `State::new` | 2 / 2 / 3 | 3 / 3 / 4 | 5 / 5 / 5 | 9 / 9 / 12 |
| `propagate(BASIC)` | 4 / 4 / 5 | 5 / 5 / 6 | 7 / 7 / 7 | 12 / 13 / 16 |
| `propagate(ALL)` | 5 / 5 / 6 | 8 / 8 / 9 | 11 / 10 / 22 | 22 / 20 / 41 |
| `solve(puzzle, 2)` | 6 / 5 / 8 | 10 / 10 / 16 | 51 / 26 / 193 | 2100 / 170 / 21 000 |

```bash
cargo test -p zebra-loop-solver --release --test timing -- --ignored --nocapture
```

## Tests

- `tests/rules.rs`: every rule on hand-built states, contradictions, round counts and
  the boards of players included.
- `tests/soundness.rs`: no rule set ever contradicts a solution or sets a mark a
  solution disagrees with; incremental propagation equals a rescan; rollback restores
  everything a state shows, and a reset state is a new one.
- `tests/exact.rs`: the solver against a brute-force enumeration of all loops, on open
  boards and boards with black cells, on hundreds of random puzzles, satisfiable or not,
  and on clues and boards that nobody would set; on a 16×16 board against a known loop;
  and node for node against a search written from its documentation, at every limit where
  the search probes between its solutions.
- `tests/lab.rs`: the same solutions, node counts, marks and round counts as the engine of
  the [lab](../../lab/engine/README.md), from which this one was ported, for 396 puzzles
  of sizes 4 to 10 that are kept in [`tests/data/lab.txt`](tests/data/lab.txt). The
  binary `solver` of [`lab-pins`](../../lab/pins/README.md) writes the file.
- `tests/frontier_exact.rs`: the solver against the loop tables of
  [`zebra-loop-sampler`](../zebra-loop-sampler/README.md) on boards that no enumeration
  reaches: the numbers and the lists of loops of boards with walls and black cells, line
  counts sifted from those lists, lines marked by a player, boards that are cut in two,
  sizes up to 16×16.
- `tests/frontier_boards.rs`: propagation and the solver on solved boards that
  `zebra-loop-sampler` draws uniformly, dressed with walls and line counts: nothing may
  contradict the board the clues were read from, and puzzles that are thinned out until
  no clue can be spared have that board as their only solution.
- `tests/timing.rs`: the measurements of the Cost section, run on request.

`cargo test -p zebra-loop-solver` takes well under a minute. Both `frontier_` files have
longer runs with many more boards, up to 14×14 for the sampled ones:

```bash
cargo test -p zebra-loop-solver --release --test 'frontier_*' -- --ignored
```

`tests/common/mod.rs` holds what the test files share: the brute-force enumeration, the
clues that hold in a solved board, and a snapshot of everything a state shows.

## Features

- `serde`: turns on the feature of the same name of `zebra-loop-core`.
