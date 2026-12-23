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
| `generator_version()` | A number. A seed gives the same puzzle for as long as it stays the same. |

- `puzzle`, `solution` and `board` are strings of JSON, the result of `JSON.stringify`.
  Every result is a string of JSON, for `JSON.parse`; that of `generator_version` too.
- `n` is a number and `seed` a `bigint`, of which the lowest 64 bits count.
- `difficulty` is `"easy"`, `"medium"`, `"hard"`, `"expert"` or `"master"`. With
  `undefined` or `null` a puzzle of any difficulty will do.
- What a function cannot use makes it throw an `Error` whose message gives the reason:

  | Message | Reason |
  |---|---|
  | `no puzzle: board size 3 is not in 4..=12` | The generator does not make boards of this size. |
  | `unknown difficulty "Easy": expected …` | The names are in lower case. |
  | `wrong puzzle: …`, `wrong solution: …`, `wrong board: …` | The text is not JSON, or not the serde form of its kind, or what it says is not possible: an odd count, lines that are not one loop, a mark on a wall. |
  | `no hint: the solution does not solve the puzzle` | The two do not belong together. |

The functions are synchronous. A page calls them from a Web Worker, since a large
puzzle can take half a second to make, and a search that is given up longer.

## The limit of `solve_puzzle`

The exact search can take very long on a puzzle that has hardly any clue, so it is given up
after `MAX_NODES`, 5000 nodes. That is a limit on the work and not on the time, so that a
puzzle has the same answer everywhere.

- It has room for the puzzles that people play. Of 12 500 generated ones, 500 of each
  difficulty on the sizes 6, 8, 10, 11 and 12, none took more than 1515 nodes. Of 1200
  others in which a clue had been changed, added or left out, none took more either.
- The boards that take longest have hardly any clue: some black cells, and up to seven
  walls or three counts. None of 300 random ones per size was given up below size 10. The
  longest search, given up or not, took 0.3 s on 10×10, 0.7 s on 12×12 and 1.6 s on 16×16
  boards, in WebAssembly under Node.

## Tests

- `tests/api.rs`: every function against the library crates, and every error.
