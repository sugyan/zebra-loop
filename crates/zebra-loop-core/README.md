# zebra-loop-core

Shared types of the Zebra Loop workspace: the ids of a board, puzzles, solutions,
a player's marks, their text forms, and a seedable random number generator. Every
other crate of the workspace builds on them.

## Types

| Type | Description |
|---|---|
| `Grid` | The id arithmetic of an `n×n` board: cells, sides, points, grid lines (`Line`) and directions (`Dir`). |
| `Puzzle` | A board with its black cells, walls and line counts. `Display` and `FromStr` are the [art](#art), `to_compact` and `from_compact` the [compact form](#compact-form). |
| `Solution` | One closed loop through every open cell. `crossings` counts it along a grid line, `satisfies` checks it against a puzzle, `cycle` lists its cells in order, `inside` tells which points lie inside it, `over` draws it into its puzzle. |
| `Board` | What a player has marked: one `Mark` (`Unknown`, `Line`, `Cross`) per side. |
| `Marks` | The marks of a `Board` without its puzzle, as they are stored and sent. |
| `Difficulty` | `Easy`, `Medium`, `Hard`, `Expert`, `Master`, in this order. |
| `Rng64`, `sub_seed` | A random number generator with the same output on every platform, and seeds for sub-tasks. |
| `SizeError`, `PuzzleError`, `SolutionError`, `MarkError`, `ArtError`, `CompactError`, `DifficultyError` | What the constructors and parsers return for wrong input. |

`Puzzle` and `Solution` keep their fields private and are checked however they are
made, so a value of these types is always well formed. For a `Solution` that means
that it is one loop; for a `Puzzle` it does not mean that a loop fits, or that only
one does. Both list their black cells with `black_cells`, and give them with
`black_flags` as one flag per cell, the shape that `Puzzle::new` and `Solution::new` take.

```rust
use zebra_loop_core::{Line, Puzzle, Solution};

// The ring around a black centre crosses each grid line twice.
let count = Some(2);
let puzzle = Puzzle::from_ids(3, &[4], &[], &[count, None], &[None, count]).unwrap();
let ring = Solution::from_ids(3, &[0, 1, 4, 5, 6, 8, 9, 11]).unwrap();

assert!(ring.satisfies(&puzzle));
assert_eq!(ring.crossings(Line { vertical: true, index: 2 }), 2);
assert_eq!(
    ring.over(&puzzle).to_string(),
    "      2
  +---+---+---+
  | ┌   ─   ┐ |
  +   +   +   +
  | │   #   │ |
2 +   +   +   +
  | └   ─   ┘ |
  +---+---+---+"
);
```

## Conventions

Board sizes `n` are in `2..=16` (`MAX_N`); `Grid::try_new` checks one without a
panic. An `n×n` board has

- **cells** `r * n + c` for row `r` and column `c`, both from 0. A cell is *dark*
  when `r + c` is even and *light* otherwise; it is *black* when the loop may not
  enter it, and *open* when the loop passes through it;
- **sides**, the borders between two neighbouring cells. The vertical ones come
  first, `r * (n - 1) + c` for the side between `(r, c)` and `(r, c + 1)`, then the
  horizontal ones, `n * (n - 1) + r * n + c` for the side between `(r, c)` and
  `(r + 1, c)`. The outer frame has no side ids because the loop never crosses it;
- **points**, the `(n + 1)×(n + 1)` corners of the cells, `pr * (n + 1) + pc`; the
  point `(pr, pc)` is the top left corner of the cell `(pr, pc)`;
- **grid lines**, the full lines from frame to frame, `(vertical, index)` with
  `index` in `1..n`. The vertical line `index` separates the columns `index - 1` and
  `index`, the horizontal one the rows `index - 1` and `index`. `Grid::lines` lists
  the vertical ones first, by index, then the horizontal ones.

The loop runs from cell centre to cell centre, so it *crosses* sides. Where a side
is crossed there is a *line*; a *wall* on a side means that the loop does not cross
it. A wall beside a black cell is allowed and says nothing new.

A *line count* is the number of sides on a grid line that the loop crosses. A closed
loop crosses a whole grid line an even number of times, so counts are even; they are
at most `n`. 0 is a count too: it fits where one side of the grid line has black
cells only.

The *givens* of a `Board` are the sides that the puzzle itself rules out: walls and
the sides of black cells. They are crosses from the start and stay so.

`Solution::cycle` runs clockwise from the first open cell in reading order.

A seed gives the same random numbers on every platform, and tests pin them.

## Art

The form for terminals and files. This puzzle has a black cell at `(0, 3)`, a wall
between `(1, 1)` and `(1, 2)`, a wall between `(2, 0)` and `(3, 0)`, the count 2 on
the vertical line 1 and on the horizontal line 2, and the count 4 on the vertical
line 3:

```text
      2       4
  +---+---+---+---+
  | .   .   .   # |
  +   +   +   +   +
  | .   . | .   . |
2 +   +   +   +   +
  | .   .   .   . |
  +---+   +   +   +
  | .   .   .   . |
  +---+---+---+---+
```

- `.` is an open cell and `#` a black one. A wall is `|` between two cells of a row
  and `---` between two cells of a column. The frame is always drawn.
- The count of a vertical grid line stands above its `+`, with its last digit in that
  column. Without any such count there is no line above the frame.
- The count of a horizontal grid line stands left of its row of `+`, with a space
  between. The margin that holds it is 2 columns wide, and 3 from size 10 on, where
  counts can have two digits.
- A `Solution` has the same art without walls and counts, and with the loop in its
  open cells, one of `─│┌┐└┘` in each. `Solution::over` draws it into the art of a
  puzzle.

`FromStr` reads the art of a puzzle, and that of a solution by itself, and gives back
exactly what was drawn. White space of any kind at the end of a line and blank lines
before and after the art are ignored. Anything else out of place is an error that names
the line, the column and what was expected there. A frame of an unsupported size, a count
that no loop can have and cells that do not make one loop are errors too; these name the
line but no column.

## Compact form

One line that is safe in a URL. The puzzle above is

```text
z1.4.EAA.CAAI.EAYBAA
```

that is, `z1.<n>.<black>.<walls>.<counts>`: the version of the form, the size in
decimal, and three fields. Each field is a string of bits:

| Field | Bits | Order |
|---|---|---|
| black | 1 per cell, 1 if black | by cell id |
| walls | 1 per side, 1 if it carries a wall | by side id |
| counts | 5 per grid line, highest bit first: 0 for no count, else `count / 2 + 1` | vertical lines by index, then horizontal ones |

The bits fill bytes from the highest bit down, the last byte is filled up with zeros,
and the bytes are written in base64url (`A–Z a–z 0–9 - _`) without padding. For the
puzzle above:

| Field | Ones or codes | Bytes | Text |
|---|---|---|---|
| black | cell 3 of 16 | `10 00` | `EAA` |
| walls | sides 4 and 20 of 24 | `08 00 08` | `CAAI` |
| counts | 2, 0, 3, 0, 2, 0: 30 bits | `10 06 01 00` | `EAYBAA` |

Every puzzle has exactly one compact form. Other versions, sizes with leading zeros,
fields of another length, unused bits that are not 0 and codes above `n / 2 + 1` are
errors.

[`tests/data/compact.json`](tests/data/compact.json) has test vectors for other
implementations: an array of `{ "compact": …, "puzzle": … }` with the puzzle in its
serde form. A test compares it with what the code gives. If a `compact` differs beside
the same `puzzle`, puzzles that were shared or stored in this form before could no
longer be read. Such a change takes a new version of the form in place of `z1`; whether
the crate goes on reading `z1` beside it is not promised. If a `puzzle` alone differs,
that is a change of the JSON, and the compact form is as it was. If both differ, the
vector may be another puzzle, as after a change of the random numbers. After any change
that is meant, this writes the file again:

```bash
cargo run -p zebra-loop-core --features serde --example compact_vectors \
  > crates/zebra-loop-core/tests/data/compact.json
```

## Features

- `serde`: `Serialize` and `Deserialize` for `Puzzle`, `Solution`, `Marks`, `Mark`,
  `Line` and `Difficulty`. As JSON:

  ```jsonc
  // Puzzle
  { "n": 8,
    "black": [3, 50],                               // cells
    "walls": [12, 77],                              // sides
    "vertical":   [4, null, 6, null, 2, 8, null],   // counts of the vertical lines 1..n
    "horizontal": [2, 6, 4, null, null, null, 4] }  // counts of the horizontal lines 1..n

  // Solution
  { "n": 3, "lines": [0, 1, 4, 5, 6, 8, 9, 11] }    // the sides that the loop crosses

  // Marks
  { "lines": [0, 8], "crosses": [5] }               // sides, as `Board::marks` gives them

  // Mark, of a single side
  "line"                                            // or "unknown", "cross"

  // Line, a grid line
  { "vertical": true, "index": 3 }

  // Difficulty
  "easy"                                            // or "medium", "hard", "expert", "master"
  ```

  The ids of a puzzle and of a solution are written in ascending order; they are read in
  any order, but not twice. Deserializing makes the same checks as the constructors. The
  forms with fields are read
  from objects only, not from arrays with the fields by position. So they are meant for
  formats with named fields, such as JSON. A format that writes a struct as a sequence
  (postcard, MessagePack without names) or has a struct syntax of its own (RON) can write
  `Puzzle`, `Solution`, `Marks` and `Line` but not read them back. Every field has to be
  there, but fields that a form does not have are ignored: a misspelt key beside the right
  ones goes unnoticed. A `Solution` does not say which cells are black: they are those
  without a line, and `Solution::satisfies` tells whether they are those of a puzzle. A
  `Board` needs its puzzle to be read, so its marks travel as `Marks`. `Board::marks`
  gives them in ascending order and without the givens. `Board::from_marks` takes them in
  any order, each side once; a cross on a given is accepted there and changes nothing, and
  a line on one is an error. `Marks` by themselves are two lists that are written as they
  are. A `Line` is read with any index, for it does not know its board.

  A solution has one JSON text. `serde_json::to_string` writes `n` and then `lines`,
  without spaces, and in `lines` every side that the loop crosses once, in ascending
  order. So two solutions are the same loop exactly when their texts are equal, and a
  program may store the text and compare it with another one.
  `a_solution_has_the_documented_json` in [`tests/serde.rs`](tests/serde.rs) pins it. It
  is the text that is compared: what parses it and writes it again, such as a
  `serde_json::Value` or a JSON column of a database, can put the fields in another order
  or spaces between them. A program that cannot keep the text compares the values: two
  `Solution`s are equal exactly when they are the same loop.

  A puzzle has one JSON text as well, without spaces, with the fields in the order above
  and its ids ascending: `a_puzzle_has_the_documented_json` pins it. Two puzzles are equal
  exactly when their texts are, and what is said of keeping the text of a solution holds
  for it too.

  None of these forms is frozen. There is no release yet, and a later commit may change a
  form or a text; the tests of [`tests/serde.rs`](tests/serde.rs) change with it. So a
  program that has stored such texts looks at what has changed in that file before it
  takes a later commit.
