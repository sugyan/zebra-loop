# zebra-loop-solver

Solving Zebra Loop puzzles, in three modules:

| Module | Description |
|---|---|
| `engine` | A side-state engine that applies a switchable set of rules to a board. The other two build on it. |
| `exact` | A search that finds the solutions of a puzzle and tells whether there is only one. |
| `logic` | A solver that goes step by step with named techniques, as a person does, gives the reason of every step, and rates a puzzle by the techniques it needs. |

Nothing is exported from the root of the crate.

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

`rollback` undoes everything that happened since a `checkpoint`, which can be used any
number of times until the state is rolled back to an earlier one or reset. From then on
it is void, also when the trail has grown again. A void checkpoint is noticed, by a
panic, only while the trail is shorter than it was at the checkpoint. Once the trail is
as long again, the rollback goes through and leaves some of the later changes in place;
the state then matches no earlier moment, and `propagate` can take it for a fixpoint
that it is not.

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
| `BANK` | the two banks of the loop, inside and outside: a side whose end points agree is `Cross`, one whose end points differ is `Line` |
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
`exact::solve_within` and `exact::unique_solution_within` take a limit on the number of
nodes besides.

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

So a caller that takes puzzles from anywhere should set a limit. A search that is given
up returns `OutOfNodes`, with the solutions it had found, and claims nothing about the
rest; one that ends within the limit returns what it would have returned without one.

```rust
use zebra_loop_core::Puzzle;
use zebra_loop_solver::exact::{NotUnique, OutOfNodes, unique_solution_within};

let mut counts = [None; 9];
let open = Puzzle::from_ids(10, &[], &[], &counts, &counts).unwrap();
counts[4] = Some(2);
let counted = Puzzle::from_ids(10, &[], &[], &counts, &[None; 9]).unwrap();

let answer = |puzzle| match unique_solution_within(puzzle, 1000) {
    Ok(Ok(_)) => "one solution",
    Ok(Err(NotUnique::NoSolution)) => "no solution",
    Ok(Err(NotUnique::SeveralSolutions)) => "several solutions",
    Err(OutOfNodes(_)) => "it would take too long to say",
};
assert_eq!(answer(&open), "several solutions");
assert_eq!(answer(&counted), "it would take too long to say");
```

On a 10×10 board a node costs 1 to 5 microseconds as long as the search does not probe,
and 30 to 200 microseconds once it does, which is what a long search does nearly all the
time. So 10 000 nodes take about a quarter of a second on the board above, and would
take two seconds if every one of them cost as much as the dearest that were measured.
The test `nodes` in `tests/timing.rs` prints such costs.

Two kinds of board are settled before the search, because propagation does not see that
they have no solution and a search would take exponential time to prove it:

- a loop alternates between dark and light cells, so a board whose open cells are not
  half of each colour has none;
- a loop joins all open cells, so there is none if the first propagation leaves the open
  cells in several groups with only `Cross` sides between them (a row of black cells, a
  line of walls, a line count of 0, a wall with a single gap).

A puzzle with an odd line count would be a third kind. `Puzzle` does not allow one, since
a loop that crosses a grid line has to come back across it.

## Logic solver

`logic::trace(puzzle)` solves a puzzle with techniques that a person can follow. The
solver knows the puzzle and the mark of every side, nothing else, and it never guesses.

```rust
use zebra_loop_core::{Board, Difficulty, Grid, Mark, Puzzle};
use zebra_loop_solver::logic::{Reason, Technique, next_step, rating, solvable, trace};

let grid = Grid::new(4);
let walls = [grid.v_side(1, 1), grid.v_side(2, 1)];
let puzzle = Puzzle::from_ids(4, &[], &walls, &[None; 3], &[None; 3]).unwrap();

// The first step from an empty board: a corner has only two sides.
let step = next_step(&puzzle, &Board::new(&puzzle)).unwrap().unwrap();
assert_eq!(step.technique, Technique::TwoOpenSides);
assert_eq!(step.reason, Reason::TwoOpenSides { cell: 0 });
assert_eq!(
    step.marks,
    [(grid.v_side(0, 0), Mark::Line), (grid.h_side(0, 0), Mark::Line)]
);

// The whole way takes a technique of medium difficulty.
let trace = trace(&puzzle);
assert!(trace.solved);
assert_eq!(trace.difficulty, Some(Difficulty::Medium));
assert_eq!(rating(&puzzle), Some(Difficulty::Medium));
assert!(!solvable(&puzzle, Difficulty::Easy));
```

| Function | Description |
|---|---|
| `trace`, `trace_from` | All steps from the givens or from the marks of a board, how the trace ended, its difficulty, and how often each technique was used. |
| `next_step` | The first step from the marks of a board. |
| `all_steps` | Every step that one technique has on a board. |
| `solvable` | Whether the techniques up to a difficulty solve a puzzle; the answer of a trace without its steps. |
| `rating` | The lowest difficulty that solves a puzzle, `None` if the ladder does not. |
| `hint` | What helps a player who has the marks of a board: the loop is complete, or these marks are wrong, or this is the next step. |
| `describe` | A step in plain English. |

### The ladder

The table `LADDER` holds the techniques in order, with their ids and difficulties. A
trace always takes the first technique of the ladder that has a step, and of its steps
the one at the smallest place; the documentation of the module lists the order of the
places. A puzzle is as difficult as the hardest technique in its trace.

| # | Difficulty | Technique |
|---:|---|---|
| 1 | easy | `full-cell` |
| 2 | easy | `two-open-sides` |
| 3 | easy | `no-early-loop` |
| 4 | easy | `line-count` |
| 5 | medium | `row-count` |
| 6 | medium | `ways-through` |
| 7 | medium | `two-ways-in` |
| 8 | hard | `line-colours` |
| 9 | expert | `area-colours` |
| 10 | master | `what-if` |
| 11 | master | `deep-what-if` |

A *chain* is a path of two or more cells joined by lines. A side is *open* while it has
no mark.

- **`full-cell`**: the loop passes through a cell once. A cell with two lines gets
  crosses on its open sides.
- **`two-open-sides`**: the loop enters every open cell and leaves it. A cell with only
  two sides that are not crosses has lines on both.
- **`no-early-loop`**: a side between the two ends of a chain would close a loop. It is
  a cross unless the chain holds every open cell.
- **`line-count`**: a grid line with a count that has all its lines gets crosses on its
  open sides. If it needs all its open sides, they are lines.
- **`row-count`**: the same for the lines between the cells of a row or column. Every
  cell has two lines; a line inside the row is counted for two cells and a line across
  one of its two boundaries for one. So there are `cells - (a + b) / 2` lines inside
  the row, where the loop crosses its boundaries `a` and `b` times. A boundary is known
  if it is the frame, has a count, or has no open side left.
- **`ways-through`**: a cell without lines has three open sides, and two of them lead to
  the two ends of one chain. Taking both would close a loop that misses a cell, so the
  third side is a line.
- **`two-ways-in`**: if two sides are the only way between two parts of the board, the
  loop goes in by one and out by the other. Both are lines.
- **`line-colours`**: take the cells between a counted grid line and the frame. Every
  line joins a dark cell and a light one, so the loop crosses the grid line at a dark
  one of these cells `count / 2 + dark - light` times, and at a light one
  `count / 2 - dark + light` times. For each colour this decides the open sides as a
  count does.
- **`area-colours`**: the same for the outline of any area. The loop leaves the area
  `2 * (dark - light)` more times at a dark cell than at a light one, and at least twice
  in all. If the marks on the outline leave one pair of numbers for that, it decides the
  open sides at the cells of each colour. The areas are the rectangles of cells and the
  parts of the board that two or three sides join to the rest. Bands of rows or columns
  with a count on every grid line around them are left out: `line-colours` has said
  everything about them.
- **`what-if`**: suppose that an open side is a line, or that it is a cross, and apply
  the first four techniques in *rounds*. If a rule is broken after at most two rounds
  (`MAX_ROUNDS`), the side has the other mark.
- **`deep-what-if`**: the same where it takes three or four rounds (`MAX_DEEP_ROUNDS`). The
  two are also called a short and a long what-if.

A *round* takes every step that the four techniques have on the board as it is at the
start of the round, and then sets all their marks together. If two techniques mark one
side, the first one on the ladder does. The board is checked before the first round and
after each: a rule is broken if a cell has more than two lines, or fewer than two sides
that are not crosses, if a count is exceeded or out of reach, or if the lines close a
loop that misses an open cell. So the number of rounds, and what each of them marks, does
not depend on the order in which cells, sides and grid lines are visited.

Most of what the rounds mark has nothing to do with the broken rule. The reason of the
step keeps, round by round, only the marks that the conflict rests on: the lines or the
crosses that make it, those that the techniques read to derive these, and so on back to
the assumption. A mark rests on the two lines of the cell for `full-cell`, on the crosses
of the cell for `two-open-sides`, on the lines of the chain for `no-early-loop`, and for
`line-count` on the lines across the grid line if they reach the count, or on the crosses
on it if the count needs all open sides. The kept marks are enough to follow the step:
each of them is a step of its technique on a board without the marks that are left out.
No round is left empty, since a mark that rests on nothing of the round before it would
have been made earlier; so the length of the list is the number of rounds. The numbers in
the conflict itself are those of the board with the assumption and the kept marks, and no
others: who puts them on the board, or draws them, counts what the reason says.

The two what-ifs are the only techniques that suppose something; the others read their
marks off the board as it is. A puzzle that the ladder solves is of the difficulty master
exactly if it takes a what-if, however short it is and however many there are. So whoever
does not want to suppose anything can take every puzzle up to expert. How long a
supposition may be to be followed in the head depends on the person, so there is no length
up to which it could count as expert for everybody.

### Model

Every technique is *sound*: what it derives holds in every solution that agrees with the
marks. And every technique is *monotone*: with more marks or more clues it derives what
it derived before, or finds it marked already. For `no-early-loop` and `ways-through`
this holds together with the techniques above them, for `area-colours`, which leaves a
band to `line-colours` once it has its counts, together with that one, and for
`deep-what-if`, which leaves the marks that take fewer rounds to `what-if`, together with
`what-if`. So the marks that a set of techniques from the top of the ladder down to some
difficulty reaches do not depend on the order of the steps, and `solvable` is free to
take another way: the engine propagates `BASIC`, which is the easy techniques, and
`JUNCTION`, which adds `ways-through` to them, and the other techniques are applied to
the whole board at once whenever the engine has come to rest. The rounds of the what-ifs,
which only the cap master has, are those that `propagate_rounds` counts with the rules
`BASIC`.

A puzzle that a trace solves has one solution. A trace that finds a contradiction shows
that there is none; one that gets stuck shows nothing.

### Steps and reasons

A `Step` is one application of a technique at one place: the technique, the marks it
proves, and a `Reason`. The reason is data, not a sentence: the cells, sides, grid lines
and numbers that the deduction rests on, as they are on the board before the step. For
`line-count`, say, it holds the grid line, its count, the lines drawn across it, the
open sides on it, and whether the count is reached or needs them all. That is enough to
say the step in words in any language and to point at the board.

`describe(step, puzzle)` does so in English, for a terminal. It counts rows and columns
from 1 and calls the cell in row 2 and column 3 `r2c3`:

> The vertical grid line between columns 1 and 2 has the count 2. There are 2 lines on it
> already, so the 2 open sides are crosses.

### Hints

`hint(puzzle, solution, board)` answers a player who asks for help. The caller hands in
the solution, which a game has anyway, so nothing is searched for, and a hint cannot
disagree with what the game takes for the solution.

```rust
use zebra_loop_core::{Board, Mark, Puzzle, Solution};
use zebra_loop_solver::logic::{Hint, describe, hint};

// Eight cells around a black one.
let puzzle = Puzzle::from_ids(3, &[4], &[], &[None; 2], &[None; 2]).unwrap();
let solution = Solution::from_ids(3, &[0, 1, 4, 5, 6, 8, 9, 11]).unwrap();
let mut board = Board::new(&puzzle);

board.set(1, Mark::Cross).unwrap();
let mistakes = Hint::Mistakes { sides: vec![1] };
assert_eq!(hint(&puzzle, &solution, &board), Ok(mistakes));

board.set(1, Mark::Unknown).unwrap();
let Ok(Hint::Step(step)) = hint(&puzzle, &solution, &board) else {
    panic!("a corner is left to do");
};
assert_eq!(
    describe(&step, &puzzle),
    "The loop can leave r1c1 on two sides only, so both are lines."
);
```

The first of these that applies is the hint:

1. `Solved`: the lines on the board are the solution, whatever crosses there are;
2. `Mistakes`: the marks that the solution does not have;
3. `Step`: what `next_step` gives, with all eleven techniques;
4. `Reveal`: one line of the solution, where no technique has a step.

Who follows the hints comes to the solution from any board. In a puzzle that the ladder
solves, a `Step` is never of a technique above the difficulty of the puzzle: it comes only
where every mark is right, and from such a board the techniques up to that difficulty still
solve the puzzle. So no hint supposes anything in a puzzle below master. A solution of
another puzzle and a board of another puzzle are errors.

The board is everything that the player sees marked, whoever marked it. A program that
draws crosses of its own, for example on the free sides of a cell that has two lines,
hands them in with the crosses of the player: without those of that example, the first
hints would only repeat them. It leaves out its crosses on sides that are lines of the
solution. Such a cross can only follow from a wrong mark of the player, and that mark is
the mistake that the hint should name, not a cross that the player never made. A cross
that the player made is handed in wherever it stands, so the program keeps its own
crosses apart from those of the player.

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

A call of `logic::solvable` on a puzzle that is being thinned out takes about 10 to 40
microseconds up to the difficulty hard. At expert it takes about 50 on 8×8 and 120 on
10×10 boards, at master 120 and 300. A hint takes some ten microseconds. If it is a
`what-if` it takes about half a millisecond on an 8×8 board and one on a 10×10 board, and
up to twice as long if it is a `deep-what-if`.

### What the ladder gives

The example `ladder` thins solved boards that carry every wall and count for as long as
the techniques up to a difficulty, the *cap*, solve them. A puzzle is *exact* if the cap
below does not solve it.

```bash
cargo run --release -p zebra-loop-solver --example ladder -- 100
```

For each kind of board, 100 boards and three random orders of the clues for each:
*boards* is how many boards gave an exact puzzle, *puzzles* how many of the 300 attempts
did, *walls* and *counts* are the medians of what is left of the clues, and *µs* is the
time of one call of `solvable`. Then the mean number of steps of the techniques above the
easy ones. The example prints more: all techniques, how many of the puzzles need each,
medians, and the rounds of the what-ifs and the marks in their reasons.

| board, black | cap | boards | puzzles | walls | counts | µs | `row-count` | `ways-through` | `two-ways-in` | `line-colours` | `area-colours` | `what-if` | `deep-what-if` |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 6×6, 0 | easy | 100 | 300 | 1 | 5 | 7 |  |  |  |  |  |  |  |
| 6×6, 0 | medium | 41 | 60 | 1 | 5 | 10 | 0.7 | 0.9 | 0.2 |  |  |  |  |
| 6×6, 0 | hard | 79 | 164 | 1 | 6 | 12 | 0.2 | 1.0 | 0.2 | 2.0 |  |  |  |
| 6×6, 0 | expert | 30 | 44 | 1 | 6 | 22 | 0.5 | 1.3 | 0.4 | 3.0 | 1.7 |  |  |
| 6×6, 0 | master | 64 | 107 | 1 | 6 | 42 | 0.2 | 0.9 | 0.3 | 2.6 | 1.1 | 0.8 | 1.6 |
| 8×8, 0 | easy | 100 | 300 | 5 | 9 | 10 |  |  |  |  |  |  |  |
| 8×8, 0 | medium | 90 | 174 | 4 | 9 | 17 | 1.0 | 0.7 | 0.1 |  |  |  |  |
| 8×8, 0 | hard | 99 | 269 | 4 | 9 | 21 | 0.5 | 1.3 | 0.2 | 3.2 |  |  |  |
| 8×8, 0 | expert | 81 | 138 | 4 | 9 | 53 | 0.6 | 1.7 | 0.4 | 4.1 | 1.9 |  |  |
| 8×8, 0 | master | 96 | 228 | 3 | 10 | 124 | 0.4 | 1.4 | 0.2 | 4.0 | 1.9 | 1.3 | 2.7 |
| 8×8, 2 | easy | 100 | 300 | 3 | 8 | 10 |  |  |  |  |  |  |  |
| 8×8, 2 | medium | 79 | 153 | 3 | 8 | 16 | 0.8 | 0.9 | 0.1 |  |  |  |  |
| 8×8, 2 | hard | 99 | 258 | 2 | 9 | 20 | 0.6 | 1.3 | 0.3 | 3.1 |  |  |  |
| 8×8, 2 | expert | 46 | 66 | 2 | 9 | 47 | 0.4 | 1.8 | 0.3 | 4.3 | 1.8 |  |  |
| 8×8, 2 | master | 89 | 184 | 1 | 9 | 98 | 0.4 | 1.3 | 0.2 | 3.8 | 1.4 | 1.4 | 2.0 |
| 8×8, 6 | easy | 100 | 300 | 0 | 6 | 10 |  |  |  |  |  |  |  |
| 8×8, 6 | medium | 58 | 109 | 0 | 6 | 15 | 0.6 | 0.8 | 0.1 |  |  |  |  |
| 8×8, 6 | hard | 81 | 186 | 0 | 6 | 17 | 0.2 | 1.3 | 0.3 | 2.3 |  |  |  |
| 8×8, 6 | expert | 31 | 45 | 0 | 5 | 36 | 0.2 | 2.0 | 0.4 | 2.1 | 1.3 |  |  |
| 8×8, 6 | master | 58 | 95 | 0 | 7 | 60 | 0.2 | 1.2 | 0.2 | 2.7 | 1.0 | 1.2 | 1.5 |
| 10×10, 0 | easy | 100 | 300 | 11 | 12 | 14 |  |  |  |  |  |  |  |
| 10×10, 0 | medium | 100 | 247 | 10 | 12 | 25 | 1.3 | 1.2 | 0.2 |  |  |  |  |
| 10×10, 0 | hard | 100 | 298 | 8 | 13 | 37 | 0.8 | 2.1 | 0.5 | 5.3 |  |  |  |
| 10×10, 0 | expert | 94 | 207 | 8 | 13 | 125 | 0.7 | 2.3 | 0.4 | 6.2 | 2.5 |  |  |
| 10×10, 0 | master | 100 | 276 | 7 | 13 | 304 | 0.5 | 2.1 | 0.3 | 6.3 | 3.1 | 2.3 | 4.3 |
| 10×10, 2 | easy | 100 | 300 | 8 | 11 | 14 |  |  |  |  |  |  |  |
| 10×10, 2 | medium | 100 | 234 | 8 | 12 | 25 | 1.2 | 1.0 | 0.2 |  |  |  |  |
| 10×10, 2 | hard | 100 | 295 | 5 | 13 | 35 | 0.8 | 2.1 | 0.4 | 5.4 |  |  |  |
| 10×10, 2 | expert | 91 | 177 | 5 | 12 | 113 | 0.9 | 2.5 | 0.4 | 5.9 | 2.5 |  |  |
| 10×10, 2 | master | 98 | 264 | 5 | 13 | 270 | 0.7 | 2.1 | 0.3 | 6.3 | 2.6 | 2.1 | 3.5 |
| 10×10, 8 | easy | 100 | 300 | 3 | 9 | 14 |  |  |  |  |  |  |  |
| 10×10, 8 | medium | 93 | 200 | 2 | 10 | 23 | 0.8 | 1.3 | 0.2 |  |  |  |  |
| 10×10, 8 | hard | 97 | 279 | 1 | 10 | 30 | 0.4 | 2.2 | 0.5 | 4.1 |  |  |  |
| 10×10, 8 | expert | 67 | 124 | 1 | 9 | 88 | 0.4 | 2.6 | 0.7 | 4.6 | 2.1 |  |  |
| 10×10, 8 | master | 85 | 175 | 1 | 10 | 165 | 0.3 | 2.2 | 0.4 | 5.0 | 2.1 | 1.4 | 2.2 |

- Every difficulty comes up on every kind of board. After the easy puzzles the hard ones
  are the most common, and the expert ones are the rarest: 15% of the attempts on 6×6
  boards, and on 8×8 boards with six black cells; 46% on open 8×8 boards and 69% on open
  10×10 boards.
- An expert puzzle has on average one to three colour counts of an area.
- A master puzzle has as many of them, and besides one or two short what-ifs and two to
  four long ones. Between 7 and 36% of these puzzles need no long one: the fewest on open
  10×10 boards, the most on 8×8 boards with six black cells.
- The reason of a `what-if` holds 4 marks, that of a `deep-what-if` 8 or 9 (medians).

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

`cargo test -p zebra-loop-solver` takes about a minute. Both `frontier_` files and
`logic` have longer runs with many more boards, up to 14×14 for the sampled ones:

```bash
cargo test -p zebra-loop-solver --release --test 'frontier_*' --test logic -- --ignored
```

`tests/logic/` is one test binary for the logic solver:

- `naive.rs` is a second implementation of every technique, reasons included, written
  from the definitions and without anything the crate computes. `soundness.rs` compares
  the lists of all steps with it, contradictions too, and checks every mark against all
  loops of 4×4 and 6×6 boards that solve the puzzle and agree with the marks, on puzzles
  without a solution, and along walks to the solution on 8×8 and 10×10 boards.
- `consistency.rs`: `trace`, `next_step`, `solvable` and `rating` agree; a trace replays
  step by step; steps in random order reach the same marks; more clues and more marks
  never solve less; `ways-through` is what `JUNCTION` adds to the easy techniques, and
  the rounds of `what-if` and `deep-what-if` are those of the engine.
- `what_if.rs`: the marks that the reason of a what-if keeps are steps of their
  techniques round by round, with nothing else on the board, and lead to the conflict,
  whose numbers are those that a count on that board gives.
- `row_count.rs`: the number of lines in a row in every loop of small boards, and
  `row-count` on each of them.
- `examples.rs`: hand-built positions, drawn as pictures, in which a technique is the
  cheapest one with a step; the order of the places; what each technique objects to.
- `lab.rs`: the marks that techniques reach on 320 puzzles, against those of the lab's
  rater, kept in [`tests/data/logic.txt`](tests/data/logic.txt), and on 320 others the
  marks of the lab's colour count against those of `line-colours` and `area-colours`
  ([`tests/data/areas.txt`](tests/data/areas.txt)). The binaries `logic` and `areas` of
  `lab-pins` write the files.
- `hint.rs`: hints from boards between the givens and the solution lead to it; wrong
  marks are found, all of them and no others; what does not belong together is refused.
- `sentences.rs`: every place and every number of a reason is in the sentence that
  `describe` makes of it, in the right words; whole sentences for every branch of the
  wording.
- `json.rs`: the serde forms, with the feature, and that those shown below are right.
- `analysis_hooks.rs` and `bottleneck.rs`, with the feature `analysis-hooks`: with no
  technique switched off the trace is the normal one, switching off more never adds a
  mark, and the rounds of a puzzle are those of a second implementation and, for boards
  of two independent halves, those of the halves side by side.

`tests/common/mod.rs` holds what the test files share: the brute-force enumeration, the
clues that hold in a solved board, and a snapshot of everything a state shows.

## Features

- `serde`: turns on the feature of the same name of `zebra-loop-core`, and `Serialize`
  for `Trace`, `Step`, `Reason`, `Hint`, `Technique` and what they are made of.
- `analysis-hooks`: two modules for the measurements of the workspace, not for programs
  that solve puzzles. `logic::analysis_hooks` traces a puzzle without some of the
  techniques, `logic::bottleneck` counts the rounds of its hardest ones. Nothing else
  changes with the feature.

In the serde forms, techniques, cases, outcomes and the like are their ids in kebab case,
a mark is `"line"` or `"cross"`, a grid line is `{ "vertical": true, "index": 3 }`, and
the frame as a boundary is `"frame"`. In a step, `technique` names the technique and the
`kind` of the reason its shape: that is the id of the technique again, except that a
`deep-what-if` has a reason of the kind `what-if`. Rows, columns, cells and sides are
counted from 0, as everywhere in the crates. One step of each technique:

```json
[
  {
    "technique": "full-cell",
    "marks": [[13, "cross"], [17, "cross"]],
    "reason": { "kind": "full-cell", "cell": 5 }
  },
  {
    "technique": "two-open-sides",
    "marks": [[0, "line"], [12, "line"]],
    "reason": { "kind": "two-open-sides", "cell": 0 }
  },
  {
    "technique": "no-early-loop",
    "marks": [[3, "cross"]],
    "reason": {
      "kind": "no-early-loop", "side": 3,
      "ends": [4, 5],
      "chain": [4, 0, 1, 5]
    }
  },
  {
    "technique": "line-count",
    "marks": [[3, "cross"], [6, "cross"]],
    "reason": {
      "kind": "line-count",
      "line": { "vertical": true, "index": 1 },
      "count": 2, "drawn": 2, "open": 2, "case": "reached"
    }
  },
  {
    "technique": "row-count",
    "marks": [[11, "line"], [12, "line"], [13, "line"], [14, "line"]],
    "reason": {
      "kind": "row-count", "column": false, "index": 2, "cells": 6, "before": 2,
      "after": 2, "joins": 4, "drawn": 0, "open": 4, "case": "needs-all"
    }
  },
  {
    "technique": "ways-through",
    "marks": [[17, "line"]],
    "reason": {
      "kind": "ways-through", "cell": 9, "side": 17,
      "ends": [8, 13],
      "chain": [8, 12, 13]
    }
  },
  {
    "technique": "two-ways-in",
    "marks": [[28, "line"], [47, "line"]],
    "reason": {
      "kind": "two-ways-in",
      "sides": [28, 47],
      "part": [22, 23, 28, 29, 34, 35]
    }
  },
  {
    "technique": "line-colours",
    "marks": [[1, "line"]],
    "reason": {
      "kind": "line-colours",
      "line": { "vertical": true, "index": 2 },
      "count": 2, "half": "before", "dark": 4, "light": 4, "colour": "light", "need": 1,
      "drawn": 0, "open": 1, "case": "needs-all"
    }
  },
  {
    "technique": "area-colours",
    "marks": [[42, "line"]],
    "reason": {
      "kind": "area-colours",
      "area": { "rectangle": { "top": 3, "left": 0, "bottom": 5, "right": 1 } },
      "dark": 3, "light": 3,
      "at_dark": { "need": 1, "drawn": 0, "open": 3, "case": null },
      "at_light": { "need": 1, "drawn": 0, "open": 1, "case": "needs-all" }
    }
  },
  {
    "technique": "what-if",
    "marks": [[46, "cross"]],
    "reason": {
      "kind": "what-if", "side": 46, "assumed": "line",
      "rounds": [
        [
          { "side": 18, "mark": "cross", "technique": "full-cell" },
          { "side": 19, "mark": "cross", "technique": "full-cell" }
        ],
        [
          { "side": 51, "mark": "line", "technique": "two-open-sides" },
          { "side": 53, "mark": "line", "technique": "two-open-sides" }
        ]
      ],
      "conflict": {
        "kind": "count-exceeded",
        "line": { "vertical": false, "index": 4 },
        "count": 4, "drawn": 5
      }
    }
  },
  {
    "technique": "deep-what-if",
    "marks": [[37, "line"]],
    "reason": {
      "kind": "what-if", "side": 37, "assumed": "cross",
      "rounds": [
        [
          { "side": 5, "mark": "line", "technique": "two-open-sides" },
          { "side": 6, "mark": "line", "technique": "two-open-sides" }
        ],
        [
          { "side": 32, "mark": "cross", "technique": "no-early-loop" }
        ],
        [
          { "side": 2, "mark": "line", "technique": "two-open-sides" },
          { "side": 7, "mark": "line", "technique": "two-open-sides" }
        ]
      ],
      "conflict": { "kind": "early-loop", "cells": [0, 1, 2, 3, 9, 8, 7, 6] }
    }
  }
]
```

An area can also be a list of cells, `{ "cells": [0, 1, 4] }`. The conflict at the end of
a what-if is one of

```json
[
  { "kind": "too-many-lines", "cell": 7, "lines": 3 },
  { "kind": "too-few-sides", "cell": 7, "left": 1 },
  { "kind": "count-exceeded", "line": { "vertical": true, "index": 3 }, "count": 4, "drawn": 5 },
  { "kind": "count-out-of-reach", "line": { "vertical": true, "index": 3 }, "count": 4, "drawn": 1, "open": 2 },
  { "kind": "early-loop", "cells": [0, 1, 5, 4] }
]
```

The four hints; the one with a step has the fields of the step besides its `kind`:

```json
[
  { "kind": "solved" },
  { "kind": "mistakes", "sides": [1, 8] },
  {
    "kind": "step",
    "technique": "two-open-sides",
    "marks": [[0, "line"], [6, "line"]],
    "reason": { "kind": "two-open-sides", "cell": 0 }
  },
  { "kind": "reveal", "side": 4, "mark": "line" }
]
```
