# zebra-loop-cli

The command line of the Zebra Loop workspace. It builds the binary `zebra-loop`, which
generates puzzles, solves them, rates them and gives hints.

## Install / run

```bash
# Run via Cargo from the workspace root
cargo run --release -p zebra-loop-cli -- <subcommand> [args]

# Or install the binary on PATH
cargo install --path crates/zebra-loop-cli
zebra-loop <subcommand> [args]
```

`zebra-loop help <subcommand>` lists the arguments. The examples below are real runs;
`puzzle.txt` and `beyond.txt` are in [`tests/data`](tests/data).

`zebra-loop --version`, or `-V`, prints the version of the package and the
[version of the generator](../zebra-loop-generator/README.md#versions):

```console
$ zebra-loop --version
zebra-loop 0.1.0 (generator version 2)
```

## `generate`

```bash
zebra-loop generate [-n <SIZE>] [--seed <SEED>] [--difficulty <LEVEL>]
                    [--terrain <TERRAIN>] [--format art|compact|json] [--solution]
```

- `-n <SIZE>`: the board size, 4 to 12 (default 8).
- `--seed <SEED>`: a number below 2^64. The same arguments give the same puzzle, for as
  long as the
  [version of the generator](../zebra-loop-generator/README.md#versions) stays the same.
  Without a seed a random one is taken and printed on standard error.
- `--difficulty <LEVEL>`: `easy`, `medium`, `hard`, `expert` or `master` (default: any).
- `--terrain <TERRAIN>`: which cells are black. `auto` (the default) draws one of the
  others for every board, `open` has no black cell (one on a board of odd size),
  `scattered-4` has four anywhere, `rocks-6` has six in clusters. The number is even on
  a board of even size and odd on one of odd size. A crowded terrain takes long, since
  nearly all the time goes into looking for black cells that leave a loop: a 12×12 puzzle
  on `scattered-32` that needs all its attempts takes more than ten minutes. The README of
  the generator has [what that costs](../zebra-loop-generator/README.md#crowded-terrain).
- `--format`: the puzzle as [art](../zebra-loop-core/README.md#art) (the default), in its
  [compact form](../zebra-loop-core/README.md#compact-form) or as [JSON](#json).
- `--solution`: also print the solution, as art after a blank line or in the JSON.

The JSON has the
[version of the generator](../zebra-loop-generator/README.md#versions) as `version`. The
same arguments give the same puzzle only for as long as that number stays the same, and
there is no way to ask a later version for the puzzles of an earlier one. So what has to be
shown again later is stored as the puzzle, and not as its seed alone; with it go its
solution, which `--solution` adds, its difficulty, and this number beside a seed that is
kept. The other formats do not have the number; there `zebra-loop --version` tells it.

```console
$ zebra-loop generate -n 5 --seed 95 --difficulty hard
difficulty: hard
          2
  +---+---+---+---+---+
  | .   .   .   .   . |
4 +   +   +   +   +   +
  | .   .   .   .   . |
  +   +   +   +   +   +
  | .   .   #   .   . |
  +   +   +   +   +   +
  | .   . | .   .   . |
  +   +   +   +   +   +
  | .   .   .   .   . |
  +---+---+---+---+---+
$ zebra-loop generate -n 5 --seed 95 --difficulty hard --format compact
difficulty: hard
z1.5.AAgAAA.AAQAAAA.AIABgAA
```

The difficulty goes to standard error, so a file or a pipe gets the puzzle alone. If no
attempt of the generator gives the difficulty asked for, the note says so, and the puzzle
is the hardest one that was found. There are up to 100 attempts. On a crowded terrain one
of them may find no board with a loop; it is the last one then, and an error if it is the
first. A puzzle that is easier than asked for is no error:

```console
$ zebra-loop generate -n 4 --seed 1 --difficulty master --format compact
difficulty: hard (no master puzzle in 100 attempts)
z1.4.AAA.AAAA.AIQBAA
```

## Input

`solve`, `rate` and `hint` read a puzzle from a file or, without one, from standard input.
They take whatever `generate` prints: art, the compact form or JSON, with or without the
solution. A byte order mark at the start is skipped. So the commands can be joined:

```bash
zebra-loop generate -n 8 --seed 42 --difficulty hard | zebra-loop solve --logic
```

## `solve`

```bash
zebra-loop solve [FILE] [--logic] [--format art|compact|json] [--limit <NODES>]
```

Finds the solution with the exact solver, which also proves that there is no other one:

```console
$ zebra-loop solve puzzle.txt
          2
  +---+---+---+---+---+
  | ┌   ┐   ┌   ─   ┐ |
4 +   +   +   +   +   +
  | │   └   ┘   ┌   ┘ |
  +   +   +   +   +   +
  | └   ┐   #   └   ┐ |
  +   +   +   +   +   +
  | ┌   ┘ | ┌   ┐   │ |
  +   +   +   +   +   +
  | └   ─   ┘   └   ┘ |
  +---+---+---+---+---+
```

- `--format`: `art` draws the loop into the puzzle. `compact` lists the ids of the sides
  that the loop crosses, in the form that `hint --lines` takes. `json` is described
  [below](#json).
- `--limit <NODES>`: the number of nodes after which the search gives up (default 20000,
  0 for no limit). The puzzles of the generator take far fewer: of 2000 puzzles up to size
  12, none took more than 1361. Other puzzles can reach the default. The slowest that a hunt
  for slow ones came upon took 6 s of CPU time on a board of size 12 and 21 s on one of size
  16, which is no bound.
- `--logic`: solve the way a person does, step by step. Each step has the name of its
  [technique](../zebra-loop-solver/README.md#logic-solver) and the reason why it holds;
  `r2c3` is the cell in row 2 and column 3.

```console
$ zebra-loop solve puzzle.txt --logic
 1. [two-open-sides] The loop can leave r1c1 on two sides only, so both are lines.
 2. [two-open-sides] The loop can leave r1c5 on two sides only, so both are lines.
 3. [two-open-sides] The loop can leave r4c3 on two sides only, so both are lines.
 4. [two-open-sides] The loop can leave r5c1 on two sides only, so both are lines.
 5. [two-open-sides] The loop can leave r5c5 on two sides only, so both are lines.
 6. [ways-through] Two of the three open sides of r4c2 lead to r4c1 and r5c2, the ends of a chain of lines. Taking both would close a loop of 4 cells and miss the other 20, so there is a line between r3c2 and r4c2.
 7. [line-colours] The part of the board left of the vertical grid line between columns 2 and 3 has 5 dark and 5 light cells. Every line joins a dark cell and a light one, so 1 of the 2 crossings of that grid line is at the dark cells there. There is no line at them yet, and 1 open side is left, so the open side is a line.
 8. [line-colours] The part of the board above the horizontal grid line between rows 1 and 2 has 3 dark and 2 light cells. Every line joins a dark cell and a light one, so 3 of the 4 crossings of that grid line are at the dark cells there. There are 2 lines at them so far and 1 open side left, so the open side is a line.
 9. [full-cell] r2c3 has its two lines, so its open side is a cross.
10. [ways-through] Two of the three open sides of r2c4 lead to r1c4 and r2c5, the ends of a chain of lines. Taking both would close a loop of 4 cells and miss the other 20, so there is a line between r2c4 and r3c4.
11. [two-ways-in] The part of the board with r1c1 has 12 cells and only two ways to the other 12: between r1c3 and r1c4 and between r5c2 and r5c3. The loop goes in by one and out by the other, so both are lines.
12. [full-cell] r1c3 has its two lines, so its open side is a cross.
13. [full-cell] r1c4 has its two lines, so its open side is a cross.
14. [full-cell] r5c2 has its two lines, so its open side is a cross.
15. [full-cell] r5c3 has its two lines, so its open side is a cross.
16. [two-open-sides] The loop can leave r1c2 on two sides only, so both are lines.
17. [full-cell] r2c2 has its two lines, so its 2 open sides are crosses.
18. [two-open-sides] The loop can leave r2c1 on two sides only, so both are lines.
19. [two-open-sides] The loop can leave r2c4 on two sides only, so both are lines.
20. [full-cell] r2c5 has its two lines, so its open side is a cross.
21. [two-open-sides] The loop can leave r3c2 on two sides only, so both are lines.
22. [full-cell] r3c1 has its two lines, so its open side is a cross.
23. [two-open-sides] The loop can leave r3c5 on two sides only, so both are lines.
24. [full-cell] r3c4 has its two lines, so its open side is a cross.
25. [full-cell] r4c5 has its two lines, so its open side is a cross.
26. [two-open-sides] The loop can leave r4c1 on two sides only, so both are lines.
27. [two-open-sides] The loop can leave r4c4 on two sides only, so both are lines.

          2
  +---+---+---+---+---+
  | ┌   ┐   ┌   ─   ┐ |
4 +   +   +   +   +   +
  | │   └   ┘   ┌   ┘ |
  +   +   +   +   +   +
  | └   ┐   #   └   ┐ |
  +   +   +   +   +   +
  | ┌   ┘ | ┌   ┐   │ |
  +   +   +   +   +   +
  | └   ─   ┘   └   ┘ |
  +---+---+---+---+---+

difficulty: hard (27 steps)
```

Where the techniques end before the puzzle is solved, the board is shown as far as it
came. A cell with one line so far has a half line, and `x` is a cross on a side. With
`--format compact` it is given as the options of `hint` that put these marks on the
board. The exact search then says whether the puzzle has a solution that the techniques
do not reach, or no solution, or several.

```console
$ zebra-loop solve beyond.txt --logic
 1. [two-open-sides] The loop can leave r1c1 on two sides only, so both are lines.
 2. [two-open-sides] The loop can leave r1c5 on two sides only, so both are lines.
 3. [two-open-sides] The loop can leave r4c5 on two sides only, so both are lines.
 4. [two-open-sides] The loop can leave r5c1 on two sides only, so both are lines.
 5. [two-open-sides] The loop can leave r5c4 on two sides only, so both are lines.
 6. [full-cell] r4c4 has its two lines, so its 2 open sides are crosses.
 7. [line-count] The horizontal grid line between rows 4 and 5 has the count 4. There are 2 lines on it so far and 2 open sides left, so the 2 open sides are lines.
 8. [full-cell] r5c2 has its two lines, so its open side is a cross.
 9. [no-early-loop] r4c1 and r4c2 are the ends of a chain of lines. A line between them would close a loop of 4 cells and miss the other 20, so there is a cross.
10. [two-open-sides] The loop can leave r4c1 on two sides only, so both are lines.
11. [line-colours] The part of the board above the horizontal grid line between rows 1 and 2 has 3 dark and 2 light cells. Every line joins a dark cell and a light one, so 3 of the 4 crossings of that grid line are at the dark cells there. There are 2 lines at them so far and 1 open side left, so the open side is a line.

  +---+---+---+---+---+
  | ┌   ╴   ╷   ╶   ┐ |
4 +   +   +   +   +   +
  | ╵   .   ╵   .   ╵ |
2 +   +   +   +   +   +
  | ╷   .   .   .   ╷ |
  +   +   +   + x +   +
  | │ x ╷   ╷ x ┌   ┘ |
4 +   +   +   +   +   +
  | └   ┘ x └   ┘   # |
  +---+---+---+---+---+

not solvable by the techniques (stuck after 11 steps)
error: the puzzle has one solution, but the techniques do not reach it
```

## `rate`

```bash
zebra-loop rate [FILE] [--format text|json]
```

Prints the difficulty of a puzzle, which is that of the hardest technique it takes, and
how many steps of each technique `solve --logic` goes through.

```console
$ zebra-loop rate puzzle.txt
difficulty: hard (27 steps)

technique       difficulty  steps
full-cell       easy           10
two-open-sides  easy           12
no-early-loop   easy            0
line-count      easy            0
row-count       medium          0
ways-through    medium          2
two-ways-in     medium          1
line-colours    hard            2
area-colours    expert          0
what-if         master          0
deep-what-if    master          0
```

## `hint`

```bash
zebra-loop hint [FILE] [--lines <SIDES>] [--crosses <SIDES>] [--format text|json]
```

Says what helps a player who has marked some sides with lines and some with crosses: that
the loop is complete, or which marks are wrong, or the next step, or, where no technique
has a step, one line of the solution. `--lines` and `--crosses` take the
[ids of the sides](../zebra-loop-core/README.md#conventions), separated by commas. The
walls and the sides of black cells are crossed out from the start.

```console
$ zebra-loop hint puzzle.txt
[two-open-sides] The loop can leave r1c1 on two sides only, so both are lines.
--lines 0,20
$ zebra-loop hint puzzle.txt --lines 0,20 --crosses 1
[two-open-sides] The loop can leave r1c2 on two sides only, so both are lines.
--lines 21
$ zebra-loop hint puzzle.txt --lines 1,20
The line between r1c2 and r1c3 is wrong (side 1).
```

The second line of a step is what it marks. Both options can be given more than once, so
adding that line to the last command puts the step on the board.

## JSON

`--format json` prints one value on one line. Puzzles, solutions, difficulties and marks
have the serde forms of [zebra-loop-core](../zebra-loop-core/README.md#features), steps
and hints those of [zebra-loop-solver](../zebra-loop-solver/README.md#features).

| Command | Value |
|---|---|
| `generate` | `{ "puzzle", "difficulty", "exact", "attempts", "version" }`, and `"solution"` after the puzzle with `--solution`: the form of the generator's `Generated`, and then the [version of the generator](../zebra-loop-generator/README.md#versions), to be stored with a seed that is kept. |
| `solve` | The solution. |
| `solve --logic` | The solver's `Trace`: steps, outcome, difficulty, counts and marks. |
| `rate` | `{ "difficulty", "counts" }` of that trace. The difficulty is `null` if the techniques do not solve the puzzle. |
| `hint` | The solver's `Hint`. |

## Exit codes

The message of an error goes to standard error and starts with `error:`.

| Code | Meaning |
|---|---|
| 0 | Everything else, also a puzzle easier than asked for and marks that are wrong. |
| 1 | The input cannot be read or is no puzzle, the marks do not fit it, the generator has no board with this terrain, or the output cannot be written, whatever the puzzle is. |
| 2 | The arguments are wrong. |
| 3 | The puzzle has no solution. |
| 4 | The puzzle has more than one solution. |
| 5 | The exact search reached its limit before it was decided whether there is exactly one solution. |
| 6 | The puzzle has exactly one solution, but the techniques do not reach it (`solve --logic`, `rate`). |

A message or a note that cannot be written to standard error changes nothing else: the
output and the code are the same. The help and the version that were asked for end with
code 0 even if they cannot be written.

A reader that closes the pipe before it has read everything, as `head` does, is no error.
The program notices when it writes. It ends there without a message and with code 0,
whatever the puzzle is. Output of up to 8 kB is written in one piece at the end, when the
outcome is known: then a puzzle with one of the codes 3 to 6 has that code as always.

`solve --logic` and `rate` print what they found before they end with one of the codes 3
to 6. `rate` and `hint` search with the default limit of `solve`.

## Tests

- `tests/generate.rs`, `tests/solve.rs`, `tests/rate.rs`, `tests/hint.rs`: the binary
  against the libraries, for every command, format and exit code. Following the hints
  from an empty board on ends in the solution.
- `tests/version.rs`: the line of `--version`.
- `tests/session.rs`: everything that the commands print for one puzzle, pinned in
  `tests/data/session.txt`, and the examples of this file. If the output changes on
  purpose, `cargo test -p zebra-loop-cli --test session -- --ignored` writes both again.
