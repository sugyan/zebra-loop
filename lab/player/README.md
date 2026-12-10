# Sample player

A single-file page for trying lab puzzles by hand. It has no build step and no
external resources; the samples are embedded as JSON.

## Sample file

`lab samples` (from `lab-cli`) writes one JSON document; the page reads the same
shape. Ids follow `lab/README.md`: cells `r * n + c`, vertical sides first, points
`pr * (n + 1) + pc`.

```jsonc
{
  "version": 1,
  "variants": [
    {
      "id": "posts",                       // referenced by samples[].variant
      "name": { "en": "...", "ja": "..." },
      "rules": { "en": ["..."], "ja": ["..."] }   // one sentence per entry, shown above the board
    }
  ],
  "samples": [
    {
      "id": "posts-8-medium-01",
      "variant": "posts",
      "label": "8×8 Medium",
      "puzzle": {                          // serde form of lab_core::Puzzle
        "n": 8,
        "blocked": [false, true, "..."],   // per cell
        "clues": [
          { "kind": "wall", "side": 12 },
          { "kind": "post", "point": 20, "n": 3 },
          { "kind": "one-way", "side": 7, "forward": true },
          { "kind": "arrow", "cell": 3, "dir": "E" },
          { "kind": "line-count", "vertical": true, "index": 3, "n": 4 },
          { "kind": "count", "sides": [1, 2, 3], "n": 2 },
          { "kind": "lake", "cells": [9, 10, 17] }
        ]
      },
      "solution": [true, false, "..."],    // per side: the loop crosses it
      "steps": [                           // optional solver trace, in order
        {
          "technique": "basic",
          "marks": [[12, "line"], [13, "cross"]],
          "note": "optional explanation"
        }
      ],
      "meta": { "tier": "medium", "seed": 1 }   // free-form, shown as small print
    }
  ]
}
```

Clue semantics (all on top of the base rule: one closed loop through every open
cell, never into a blocked cell):

- `wall`: the loop never crosses this side.
- `post`: exactly `n` of the sides meeting at this grid point are crossed.
- `one-way`: the loop may cross this side only in one direction, or not at all;
  `forward` is from the side's first cell (west or north) to its second.
- `arrow`: the loop leaves this cell through its side in direction `dir`.
- `line-count`: exactly `n` sides of one full grid line are crossed; vertical line
  `index` separates columns `index - 1` and `index`, horizontal line `index`
  separates rows `index - 1` and `index`.
- `count`: exactly `n` of the listed sides are crossed.
- `lake`: the loop enters this group of cells once, passes through all of its
  cells and leaves once.

Whenever a puzzle has a `one-way` or `arrow` clue, the loop is read clockwise: the
inside of the loop is on the right-hand side of the direction of travel.
