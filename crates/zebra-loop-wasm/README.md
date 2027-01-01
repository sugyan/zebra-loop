# zebra-loop-wasm

The generator, the solvers and the hint of Zebra Loop for JavaScript, as WebAssembly.

The module `api` is plain Rust: functions that take and return values, and one error
type. On top of it lies a thin layer of functions of the same names that are exported with
`wasm-bindgen` and carry these values across as JSON text. So JavaScript gets the same
text, byte for byte, as the native tests see.

## Functions

```js
import init, { generate_puzzle, next_hint } from "zebra-loop-wasm";

await init();
const { puzzle, solution } = JSON.parse(generate_puzzle(8, 42n, "hard"));
const board = { lines: [], crosses: [] };
const hint = JSON.parse(
  next_hint(JSON.stringify(puzzle), JSON.stringify(solution), JSON.stringify(board)),
);
```

| Function | Result, as JSON text |
|---|---|
| `generate_puzzle(n, seed, difficulty?)` | `{ puzzle, solution, difficulty, exact, attempts, version }`: a puzzle of size `n` (4 to 12) from a seed, with the default parameters of the [generator](../zebra-loop-generator/README.md). |
| `next_hint(puzzle, solution, board)` | `{ kind, ... }`: what helps a player who has made these marks, see the [solver](../zebra-loop-solver/README.md#hints). |
| `solve_puzzle(puzzle)` | `{ status, solution? }`: the solution of a puzzle that comes without one, from a link say. |
| `rate_puzzle(puzzle)` | `{ difficulty }`: the lowest difficulty whose techniques solve the puzzle, or `null`. |
| `generator_version()` | A number. The same size, seed and difficulty give the same puzzle for as long as it stays the same. |

- `puzzle`, `solution` and `board` are strings of JSON, the result of `JSON.stringify`.
  Every result is a string of JSON, for `JSON.parse`; that of `generator_version` too.
- `n` is a number that has to be one of the sizes as it stands: nothing is rounded or cut
  off, so 8.9 and 2^32 + 8 are refused. `seed` is a `bigint`, of which the lowest 64 bits
  count. JavaScript converts some values of other types before the module sees them: `""`,
  `[]` and `false` become the seed 0, and `"8"` becomes 8, as a seed and as a size.
  TypeScript refuses such a call, plain JavaScript does not.
- `difficulty` is `"easy"`, `"medium"`, `"hard"`, `"expert"` or `"master"`. With
  `undefined` or `null` a puzzle of any difficulty will do.
- What a function cannot use makes it throw an `Error` whose message gives the reason:

  | Message | Reason |
  |---|---|
  | `no puzzle: board size 3 is not in 4..=12` | The generator does not make boards of this size. |
  | `unknown difficulty "Easy": expected …` | The names are in lower case. |
  | `wrong difficulty: expected a string` | It is no string, and not `undefined` or `null` either. |
  | `wrong puzzle: expected JSON text, …`, and so for `solution` and `board` | It is not a string but the value itself, which has to go through `JSON.stringify`. |
  | `wrong puzzle: …`, `wrong solution: …`, `wrong board: …` | The text is not JSON, or not the form shown below, or what it says is not possible: an odd count, lines that are not one loop, a line on a wall, a side that is marked twice. |
  | `no hint: the solution does not solve the puzzle` | The two do not belong together. |

The functions are synchronous: a large puzzle can take half a second to make, and a
search that is given up some seconds. A page that must not stand still for that long
calls them from a Web Worker.

## What a site can rely on

A site may store the puzzles and solutions that these functions return, hand them in
again and compare them with what the functions return. For that it can rely on two
things, the first for as long as it builds the package from one commit:

- **A solution has one text.** `JSON.stringify` of a parsed `solution` is
  `{"n":…,"lines":[…]}`, with every side that the loop crosses once and in ascending
  order: the text that the Rust crates write natively, see
  [`zebra-loop-core`](../zebra-loop-core/README.md#features). Two solutions are the same
  loop exactly when their texts are equal. A finished board has the lines of the
  solution, so `JSON.stringify({ n, lines: [...lines].sort((a, b) => a - b) })` is that
  text again; `sort()` without a function would order the numbers as text. It is
  compared as text: what parses it and writes it again, such as a JSON column of a
  database, can put the fields in another order or spaces between them. A site keeps it
  as text, or compares `n` and the numbers of `lines` after parsing.
- **The same size, seed and difficulty give one puzzle for each version of the
  generator**, here and natively with the default parameters. `version` in the result of
  `generate_puzzle` goes up whenever they would give another puzzle. There is no way to ask
  a later version of the generator for the puzzles of an earlier one, so a site that keeps
  puzzles stores what `generate_puzzle` returned and not the seed alone: the puzzle with
  its solution, its difficulty and the version, see
  [Versions](../zebra-loop-generator/README.md#versions). Before it hands out puzzles by
  their seeds, it should know [what seeds
  share](../zebra-loop-generator/README.md#what-seeds-share): one seed often has the same
  loop at several difficulties, small boards repeat, and a few puzzles show no clue.

The format itself is not frozen. There is no release yet, and a later commit may change
the shape of what a function returns or the JSON of a `puzzle`, a `solution` and a
`board` ([shown below](#puzzles-solutions-boards)). The text of a solution that a site
has stored may then differ from the text that the functions write. No version number
goes up with such a change. It shows in [`tests/data/wire.json`](tests/data/wire.json),
which has a call for every shape of a result, with its arguments: a site compares the
file of the two commits before it takes a later one. With another version of the
generator the calls of `generate_puzzle` and `generator_version` differ there as well:
the version always, the puzzles often.

What the functions accept need not show in that file. A later commit could refuse a
field that a form does not have, or a puzzle whose ids are not in ascending order, and
the file would be the same. The tests of
[`zebra-loop-core`](../zebra-loop-core/tests/serde.rs) pin what is read, so a site that
hands in what it has stored compares that file as well. The messages of the errors may
change too and are not in `wire.json`, so a site does not tell errors apart by their
words.

Which hint a board gets may change as well, and so may the difficulty that `rate_puzzle`
finds for a stored puzzle, which is why a site stores the difficulty with it. So may the
sizes that `generate_puzzle` makes and [the limit](#the-limit-of-solve_puzzle) after
which `solve_puzzle` answers `unknown`. None of these need show in `wire.json`, which has
a few boards only. A change of the difficulties goes with a new
[version of the generator](../zebra-loop-generator/README.md#versions), which makes its
puzzles by the same techniques; a change of the hints need not.

The functions here take and return JSON only. The
[compact form](../zebra-loop-core/README.md#compact-form) of a puzzle is read and written
by `zebra-loop-core`, which also has test vectors for other implementations.

## Wire format

[`tests/data/wire.json`](tests/data/wire.json) is the golden file of the format, for other
implementations and for types that are written by hand:

- `ladder`: the techniques in their order, each with its difficulty;
- `calls`: a list of `{ "function", "arguments", "result" }`, with the arguments by name
  and the parsed result. The `seed` is a string in decimal there, since a JSON number is
  not exact beyond 2^53 in JavaScript. There is a call for every shape that can come out of
  a function: every technique, every variant of what a reason is made of, every kind of
  hint and every status;
- `steps`: steps that no call returns although their type allows them. It is one,
  `row-count` next to the frame, for the boundary `"frame"`: along the frame `line-count`
  always comes first.

Every JSON block below is a list of examples from that file. Cells, sides, rows and
columns are numbered from 0 and grid lines from 1, as in
[`zebra-loop-core`](../zebra-loop-core/README.md#conventions). All numbers are integers,
and all lists of cells and sides are ascending unless it says otherwise.

### Puzzles, solutions, boards

An item of the ladder; a puzzle, whose `vertical` and `horizontal` hold the count or `null`
per grid line; its solution, whose `lines` are the sides that the loop crosses; and the
marks of a player: in `lines` the sides where the player has drawn the loop, in `crosses`
those that the player has ruled out with a cross. They can be listed in any order when
they are handed in, each side once:

```json
[
  { "technique": "full-cell", "difficulty": "easy" },
  { "n": 5, "black": [12], "walls": [7],
    "vertical": [null, null, null, null], "horizontal": [null, 2, 2, 4] },
  { "n": 5, "lines": [0, 1, 3, 4, 6, 8, 11, 13, 15, 16, 18, 19, 20, 22, 23, 24, 26, 29,
                      30, 33, 35, 36, 37, 39] },
  { "lines": [0, 3, 5, 13, 16, 18, 19, 20, 22, 24, 28, 34, 35, 39], "crosses": [6, 26, 27] }
]
```

### `generate_puzzle`

`exact` tells whether `difficulty` is the one that was asked for. If it is not, all
`attempts` have been used up. From size 7 on that does not happen in practice, and on size 6
only for an expert puzzle, with one seed in 3000. On boards of size 5 more than half of the
seeds have no expert puzzle, about one in 100 has no master puzzle and one in 700 no medium
one. On boards of size 4 one seed in 50 has no hard puzzle, and none has a medium, expert or
master one, as here:

```json
[
  {
    "puzzle": { "n": 4, "black": [], "walls": [],
                "vertical": [2, null, 2], "horizontal": [null, null, 2] },
    "solution": { "n": 4, "lines": [0, 2, 7, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 23] },
    "difficulty": "easy", "exact": false, "attempts": 100, "version": 2
  }
]
```

### `solve_puzzle` and `rate_puzzle`

`none` and `several` are certain. `unknown` means that the search was
[given up](#the-limit-of-solve_puzzle). A puzzle with one solution can have the difficulty
`null`, if the techniques do not lead to it.

```json
[
  { "status": "unique",
    "solution": { "n": 5, "lines": [0, 2, 3, 5, 8, 10, 12, 16, 17, 19, 20, 21, 22, 24, 25,
                                    29, 31, 32, 33, 34, 35, 37, 38, 39] } },
  { "status": "none" },
  { "status": "several" },
  { "status": "unknown" },
  { "difficulty": "master" },
  { "difficulty": null }
]
```

### `next_hint`

The `kind` of a hint is `"solved"`, `"mistakes"` with the sides that are marked wrongly,
`"reveal"` with one line of the solution, or `"step"` with the fields of a step:

- `technique`, its id in the ladder;
- `marks`, pairs of a side and `"line"` or `"cross"`;
- `reason`, an object whose `kind` tells its shape. That is the id of the technique, but
  `"what-if"` for `deep-what-if` as well.

```json
[
  { "kind": "solved" },
  { "kind": "mistakes", "sides": [0, 2] },
  { "kind": "reveal", "side": 5, "mark": "line" },
  { "kind": "step", "technique": "two-open-sides", "marks": [[0, "line"], [20, "line"]],
    "reason": { "kind": "two-open-sides", "cell": 0 } }
]
```

`board` is everything that the player sees marked, each side once. A page that draws
crosses of its own hands them in among the `crosses`, but for those on sides that the
solution has as lines: see [Hints](../zebra-loop-solver/README.md#hints). A cross that
the player made goes in wherever it stands. A cross on a wall or on a side of a black
cell may be listed or left out.

The other reasons follow. What the fields mean is documented at `Reason` in
[`zebra-loop-solver`](../zebra-loop-solver/README.md#steps-and-reasons). A `chain` is in
the order of its lines. `case` is `"reached"` or `"needs-all"`; at `at_dark` and `at_light`
it can also be `null`. `before` and `after` of a `row-count` are numbers or `"frame"`.
`half` is `"before"` or `"after"`, `colour` is `"dark"` or `"light"`. An `area` has one
field, `rectangle` or `cells`.

```json
[
  { "kind": "full-cell", "cell": 1 },
  { "kind": "no-early-loop", "side": 4, "ends": [5, 6], "chain": [5, 0, 1, 6] },
  { "kind": "line-count", "line": { "vertical": false, "index": 4 },
    "count": 2, "drawn": 2, "open": 2, "case": "reached" },
  { "kind": "row-count", "column": false, "index": 2, "cells": 4, "before": 2, "after": 2,
    "joins": 2, "drawn": 0, "open": 2, "case": "needs-all" },
  { "kind": "row-count", "column": false, "index": 0, "cells": 4, "before": "frame",
    "after": 2, "joins": 3, "drawn": 0, "open": 3, "case": "needs-all" },
  { "kind": "ways-through", "cell": 7, "side": 37, "ends": [1, 6], "chain": [1, 0, 6] },
  { "kind": "two-ways-in", "sides": [2, 25], "part": [0, 1, 2, 5, 6, 7] },
  { "kind": "line-colours", "line": { "vertical": true, "index": 3 }, "count": 2,
    "half": "after", "dark": 4, "light": 5, "colour": "dark",
    "need": 0, "drawn": 0, "open": 1, "case": "reached" },
  { "kind": "area-colours",
    "area": { "rectangle": { "top": 0, "left": 1, "bottom": 1, "right": 2 } },
    "dark": 2, "light": 2,
    "at_dark": { "need": 2, "drawn": 1, "open": 1, "case": "needs-all" },
    "at_light": { "need": 2, "drawn": 2, "open": 1, "case": "reached" } },
  { "kind": "area-colours",
    "area": { "cells": [3, 4, 5, 9, 10, 11, 16, 17] },
    "dark": 4, "light": 4,
    "at_dark": { "need": 1, "drawn": 0, "open": 2, "case": null },
    "at_light": { "need": 1, "drawn": 0, "open": 1, "case": "needs-all" } }
]
```

A `what-if` has the mark that is refuted, the rounds with what follows from it (one or two;
three or four for a `deep-what-if`), and the conflict they lead to, whose `kind` is one of
five. The `technique` of a consequence is one of the four easy ones. The `cells` of an
`early-loop` are in the order in which the loop passes through them, from the lowest one on.

```json
[
  { "kind": "what-if", "side": 12, "assumed": "cross",
    "rounds": [
      [{ "side": 22, "mark": "line", "technique": "line-count" },
       { "side": 45, "mark": "line", "technique": "two-open-sides" }],
      [{ "side": 18, "mark": "cross", "technique": "full-cell" },
       { "side": 46, "mark": "cross", "technique": "no-early-loop" }]
    ],
    "conflict": { "kind": "too-few-sides", "cell": 22, "left": 1 } },
  { "kind": "too-many-lines", "cell": 15, "lines": 3 },
  { "kind": "count-exceeded", "line": { "vertical": true, "index": 5 }, "count": 4, "drawn": 5 },
  { "kind": "count-out-of-reach", "line": { "vertical": false, "index": 1 },
    "count": 4, "drawn": 2, "open": 1 },
  { "kind": "early-loop", "cells": [11, 12, 19, 26, 25, 18] }
]
```

### When the format changes

A test fails when the code gives something else than the file. After a change that is meant,
this writes the file again:

```bash
cargo run -p zebra-loop-wasm --example wire > crates/zebra-loop-wasm/tests/data/wire.json
```

The JSON blocks of this file are quoted from that one and are changed by hand:
`the_readme_quotes_the_file` names the first item that is no longer in it. The example of
`generate_puzzle` has the version of the generator, so it changes with every new one.

A new technique, hint, status or variant of a reason needs a call that shows it, or another
test fails. The calls are listed in `tests/support/mod.rs`; a hint is given there by a
puzzle in its compact form and the number of steps that the solver has taken.

## Building

```bash
rustup target add wasm32-unknown-unknown
wasm-pack build --target web crates/zebra-loop-wasm
```

makes the npm package in `pkg/`, which git ignores. The module has about 350 kB, 150 kB
gzipped. It carries no debug information, although the release profile of the workspace
keeps some for native profiles: `wasm-bindgen` leaves it out of what it writes, and the
script in `tests/node` checks that. `wasm-opt`, which `wasm-pack` runs at the end, takes the
module from about 500 kB to its size. Optimizing for size would save another fifth and make
everything about half as slow again. A single codegen unit would save 5%, and 6% together
with link-time optimization, which saves nothing alone. None of them is turned on.

`wasm-pack` fetches both tools when it runs for the first time and does not find them on the
`PATH`. With `--no-opt` it does without `wasm-opt`.

## Cost

`generate_puzzle` in Node 22 on a 4-core x86-64 machine that had other work to do at the
time: median and maximum in milliseconds over 100 seeds each, as `tests/node/wire.mjs 100`
prints them. The README of the generator has the
[native times](../zebra-loop-generator/README.md#cost).

| n | easy | medium | hard | expert | master |
|---:|---:|---:|---:|---:|---:|
| 6 | 0.3, 0.4 | 1.8, 11.1 | 0.9, 5.8 | 5.4, 46.2 | 4.5, 24.2 |
| 7 | 0.5, 0.6 | 2.2, 12.3 | 1.0, 6.3 | 8.1, 48.1 | 6.9, 30.3 |
| 8 | 0.9, 1.2 | 2.4, 8.9 | 1.7, 5.6 | 8.3, 77.3 | 10.9, 33.5 |
| 9 | 1.4, 2.3 | 2.8, 19.3 | 2.7, 5.2 | 13.3, 79.2 | 16.4, 40.3 |
| 10 | 2.5, 6.2 | 4.3, 17.7 | 4.3, 11.4 | 17.4, 76.0 | 28.4, 100.5 |
| 11 | 4.6, 13.3 | 7.5, 23.0 | 8.0, 20.4 | 30.8, 90.4 | 46.7, 128.8 |
| 12 | 11.4, 48.6 | 16.5, 94.9 | 16.5, 54.0 | 49.0, 146.8 | 87.1, 231.3 |

`next_hint` and `rate_puzzle` were measured on puzzles of size 12, those of the seeds 0 to
99 for each difficulty, on such a machine too. Each call was made three times and the
fastest of them counts; the maximum is what this sample gave and not a bound. The hints are
all those from the empty board to the solution, 76 352 of them. Half took less than 0.03 ms,
and the longest, a `deep-what-if` in a master puzzle, took 14 ms. A rating of a master
puzzle took 2.4 ms in the median and 6 ms at most, and those of the other difficulties took
less.

### The limit of `solve_puzzle`

The exact search can take very long on a puzzle whose clues leave much open, so it is given
up after `MAX_NODES`, 5000 nodes. That is a limit on the work and not on the time, so that a
puzzle has the same answer everywhere.

- It has room for the puzzles that people play. Of 12 500 generated ones, 500 of each
  difficulty on the sizes 6, 8, 10, 11 and 12, none took more than 1515 nodes. Of 1200
  others in which a clue had been changed, added or left out, none took more either. The
  puzzle with the 1515 nodes takes less than 0.2 s of CPU time in WebAssembly under Node,
  and most take less than a millisecond.
- Other puzzles can take much longer before the search ends or is given up, for a node costs
  more on a larger board and where the search is in trouble. The slowest boards that a hunt
  for slow ones came upon took about 1 s of CPU time on 10×10, 2 s on 12×12 and 6 to 9 s on
  16×16, on a machine that had other work to do. That is what was found and not a bound.
  These boards have no black cell, 13 to 24 walls and 5 to 13 counts; boards with hardly any
  clue are given up as well, but sooner. On smaller boards that is rare: of some 90 000 9×9
  boards with random clues two were given up, and none of 160 000 8×8 boards.

## Tests

- `tests/api.rs`: every function of `api` against the library crates, and every error of
  that module. A test in `src/lib.rs` holds the message about a wrong size to that of the
  generator.
- `tests/wire.rs`: the golden file is what the code gives, it shows everything that can
  cross, and the examples above are in it.
- `tests/node/wire.mjs`: the built package, in Node. Every call of the golden file has to
  return the same text as natively, and wrong arguments have to throw an `Error`. This is
  what shows that a seed gives the same puzzle on both sides, and the only test of the two
  messages about arguments that are no string, `wrong difficulty: expected a string` and
  `expected JSON text, …`. It takes the package as
  `wasm-pack` left it:

  ```bash
  node crates/zebra-loop-wasm/tests/node/wire.mjs
  ```

The tests of this crate and of those below it also run as 32-bit WebAssembly, see
[Development](../../README.md#development).
