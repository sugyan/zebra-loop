# lab-engine

A side-state engine for the loop puzzle of the lab: propagation with switchable
rules, an exact solver for every mix of clue kinds, and difficulty tiers that do not
depend on named solving techniques.

```rust
use lab_core::{Clue, Grid, Puzzle};
use lab_engine::agnostic::{self, Tier, UNBOUNDED};
use lab_engine::{Rules, State, propagate, solve};

// A 4x4 board with two walls in the middle.
let grid = Grid::new(4);
let mut puzzle = Puzzle::new(4, vec![false; 16]);
puzzle.clues.push(Clue::Wall { side: grid.v_side(1, 1) });
puzzle.clues.push(Clue::Wall { side: grid.v_side(2, 1) });

// The basic rules draw the corners and stop.
let mut state = State::new(&puzzle);
assert_eq!(propagate(&mut state, Rules::BASIC), Ok(true));
assert_eq!(state.n_unknown(), 14);

// The search finds the one solution.
assert_eq!(solve(&puzzle, 2).loops.len(), 1);

// How deep do what-ifs have to look? That depends on the rules they may use.
let basic = agnostic::trace(&puzzle, Rules::BASIC, Some(UNBOUNDED));
assert_eq!((basic.tier, basic.steps.len()), (Tier::D2, 3));
assert_eq!((basic.first_pass, basic.undecided_before), (8, 22));
assert_eq!(agnostic::trace(&puzzle, Rules::ALL, Some(UNBOUNDED)).tier, Tier::D1);
assert!(agnostic::solvable_within(&puzzle, Rules::ALL, Some(1)));
assert!(!agnostic::solvable_within(&puzzle, Rules::ALL, None));
```

## State

`State` is built from a `Puzzle` and holds, with a trail for `checkpoint` and
`rollback`:

- a mark per side: `Unknown`, `Line` (the loop crosses the side) or `Cross`. The
  *givens* are set from the start and never undone: sides of blocked cells and of
  `Wall` clues are `Cross`, the exit side of an `Arrow` clue is `Line`;
- per cell the number of `Line` and `Unknown` sides, and for the cell at each end of
  a path the other end and the length, so that closing a loop is noticed at once;
- one counter per entry of `Clue::exact`, with its tallies and the index of its clue;
- point labels (inside or outside the loop) as a union-find with parity: the class
  of the frame points is anchored (outside), every other class is floating, which
  means that only the relations between its points are known;
- the direction requirements of `Clue::directed`.

## Rules

Every rule is a flag of `Rules` and can be switched on its own.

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
| `ONEWAY` | labels from a crossed one-way side or arrow; `Cross` for a one-way side that could only be crossed the wrong way |
| `JUNCTION` | extra, in no preset: a cell is completed by its only viable sides |

Presets: `BASIC = CELL | LOOP | EXACT`, `FLOW = BASIC | LABEL_LINE | LABEL_FULL |
BANK | ONEWAY`, `ALL = FLOW | LABEL_CROSS | LABEL_DIAG`. `EXTRA` is the set of rules
outside the presets.

`propagate` runs a rule set to its fixpoint. `propagate_rounds` does the same in
synchronous **rounds** and reports how many were needed: in one round every enabled
rule is evaluated against the state at the start of the round, the marks found are
set together, and the label bookkeeping (the `LABEL_*` rules and the labelling half
of `ONEWAY`) is then closed for free. The number of rounds therefore does not depend
on the order in which the engine visits cells, counters and sides. The
documentation of `propagate_rounds` has the full definition, contradictions
included.

## Solver

`solve(puzzle, limit)` is a depth-first search over side marks with `propagate(ALL)`
at every node; a leaf counts if `Loop::new` and `Loop::satisfies_all` accept it. It
branches on the lowest `Unknown` side of the lowest cell with the fewest `Unknown`
sides, `Line` first, so results and node counts are reproducible. `is_unique` asks
for two solutions. `solve_random` searches with random choices and restarts; it is a
source of varied solved boards, not a uniform sampler. Random choices take very long
to find out that a puzzle has no solution, so the search of `solve` takes turns with
them on a budget that doubles, and answers `None` once it is through the puzzle.

Propagation is local, so a wrong choice can leave one part of the board without a
solution while the search goes through everything the rest of the board allows. One
12×12 puzzle that single what-ifs solve in 20 ms kept the plain search busy for
minutes. The search therefore counts its dead ends since the last solution, and
while there are `PATIENCE` (256) or more of them it also *probes* every node: each
`Unknown` side is tried with either mark, and a mark that propagation refutes gives
the side the other one. With that the same puzzle takes 1151 nodes and 20 ms.

Probing does not see everything either. A choice can leave the board without a loop
for reasons that no single what-if shows, and the search then goes through all that
the rest of the board allows before it takes the choice back. This happens where
solutions abound, on boards with few clues or none. The open 10×10 board with the one
clue that the loop crosses the middle vertical line twice has 27.9 billion solutions,
and the search takes 1.3 million nodes and half a minute to find the first. One 12×12
board with 8 blocked cells and no clue has 240 billion loops, and the search had none
after nine minutes; `solve_random` finds one in a few milliseconds. Of 100 boards of
16×16 with 10 random blocked cells and loops, 9 kept `solve(puzzle, 1)` busy for more
than two seconds. Nothing of the kind was seen on puzzles that are unique or nearly
so, like those of the Cost section.

A loop alternates between the two checkerboard colours, so a board whose open cells
are not half of each colour has none. Propagation does not see that and a search
would take exponential time to prove it; both searches reject such a board at once.
The same goes for a puzzle with an odd line count: a loop that crosses a grid line
has to come back across it, so it crosses a whole grid line an even number of times.
And it goes for a board that is cut in two: a loop joins all open cells, so there is
none if the first propagation leaves the open cells in several groups with only
`Cross` sides between them (a row of blocked cells, a line of walls, a line count of
zero, a wall with a single gap).

## Tiers

`agnostic::trace(puzzle, base, max_depth)` solves a puzzle with the base rules plus
*what-ifs*: assume a mark for one side, propagate the base rules, and if the state is
contradictory after `d` rounds the opposite mark is proved by a what-if of depth
`d`. Each step takes a what-if of the smallest depth (ties: lowest side, then the
`Line` assumption). The tier is `P` without any step, `D1`, `D2`, `D4` by the deepest
step, `DINF` beyond that and `XX` if the puzzle is not solved.

`agnostic::solvable_within(puzzle, base, max_depth)` answers only whether the tier
is within a bound (`None`: tier `P`). It keeps its working state between calls and is
meant for clue-removal loops.

## Cost

Release build, one thread of an x86-64 machine. Solved boards come from
`solve_random`; each is dressed with clues of one family (walls, one-way marks,
arrows, posts and line counts, a random mix) and thinned out by a removal loop that
keeps `solvable_within` true. The table gives the mean and the median time of one
call of `solvable_within` inside that loop, in microseconds.

| board | base | `None` | `Some(1)` | `Some(2)` | `Some(4)` |
|---|---|---:|---:|---:|---:|
| 8×8 | `BASIC` | 10 / 9 | 21 / 13 | 26 / 13 | 33 / 14 |
| 8×8 | `FLOW` | 18 / 17 | 54 / 28 | 76 / 36 | 74 / 28 |
| 8×8 | `ALL` | 19 / 17 | 87 / 34 | 76 / 32 | 81 / 31 |
| 10×10 | `BASIC` | 14 / 12 | 33 / 17 | 48 / 18 | 79 / 18 |
| 10×10 | `FLOW` | 24 / 21 | 86 / 38 | 111 / 39 | 125 / 39 |
| 10×10 | `ALL` | 26 / 23 | 129 / 43 | 167 / 43 | 153 / 43 |

The slowest calls take 0.5 to 4 ms. `solve(puzzle, 2)` on the thinned puzzles takes
0.13 ms on average on 8×8 (median 0.06 ms) and 1.2 ms on 10×10 (median 0.08 ms, with
rare searches of up to 0.1 s); `solve_random` needs about 0.05 ms for a clue-free 8×8
board and 0.2 ms for 16×16.

```bash
cargo test -p lab-engine --release --test timing -- --ignored --nocapture
```

## Tests

- `tests/rules.rs`: every rule on hand-built states, contradictions and round counts
  included.
- `tests/exact.rs`: the solver against a brute-force enumeration of all loops, on
  open and blocked boards, on hundreds of random puzzles of every clue kind,
  satisfiable or not, and on clues and boards that nobody would set; on a 16×16 board
  against a known loop; and node for node against a search written from its
  documentation, at every limit where the search probes between its solutions.
- `tests/soundness.rs`: no rule set ever contradicts a solution or sets a mark a
  solution disagrees with; incremental propagation equals a rescan; rollback restores
  everything a state shows, and a reset state is a new one.
- `tests/agnostic.rs`: traces replayed against the definition of a step, and
  `solvable_within` against traces at every bound, also for clues that hold in no
  loop.
- `tests/frontier_exact.rs`: the solver against the frontier method of `lab-frontier`
  on boards that no enumeration reaches: the numbers and the lists of loops of boards
  with walls and blocked cells, every clue kind sifted from those lists, boards that
  are cut in two, sizes up to 16×16.
- `tests/frontier_boards.rs`: propagation, the solver and the tiers on solved boards
  that `lab-frontier` draws uniformly, dressed with clues of every kind: nothing may
  contradict the board the clues were read from.
- `tests/timing.rs`: the measurements of the Cost section, run on request, and their
  pipeline on a small board in every test run.

`tests/common/mod.rs` holds what these files share: the brute-force enumeration, the
clues that can be read off a solved board, and a snapshot of everything a state
shows.
