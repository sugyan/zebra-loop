# zebra-loop-solver

What can be derived about a Zebra Loop puzzle: a side-state engine that applies a
switchable set of rules to the sides of a board.

```rust
use zebra_loop_core::{Grid, Mark, Puzzle};
use zebra_loop_solver::engine::{Rules, State, propagate};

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
assert!(state.to_solution().is_some());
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

## Tests

- `tests/rules.rs`: every rule on hand-built states, contradictions, round counts and
  the boards of players included.
- `tests/soundness.rs`: no rule set ever contradicts a solution or sets a mark a
  solution disagrees with; incremental propagation equals a rescan; rollback restores
  everything a state shows, and a reset state is a new one.

`tests/common/mod.rs` holds what the test files share: the brute-force enumeration, the
clues that hold in a solved board, and a snapshot of everything a state shows.

## Features

- `serde`: turns on the feature of the same name of `zebra-loop-core`.
