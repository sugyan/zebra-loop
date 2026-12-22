# Rule lab

Research code for choosing the rule set. Every variant shares one base rule:

> Draw one closed loop that passes through every open cell exactly once, moving up,
> down, left or right. The loop never enters a blocked cell and never crosses a wall.

The variants differ in the clues they add on top of walls and blocked cells.

| Crate | Purpose |
|---|---|
| `lab-core` | Shared vocabulary: grid ids (cells, sides, points), clue kinds, puzzles, solved loops, a small seedable RNG. |
| `lab-frontier` | Exact counting of loops with a frontier (transfer-matrix) method, and uniform seeded sampling of solved boards. |
| `lab-engine` | Side-state engine with propagation, a generic solution search, and technique-agnostic difficulty tiers. |
| `lab-variants` | Per-variant clue derivation and clue removal. |
| `lab-rate` | Named solving techniques and step traces. |
| `lab-cli` | The `lab` binary: the measurement study and the tables made of it (`study`, `report`), the puzzles of the sample page (`samples`) and their check from scratch (`verify`). |
| `lab-pins` | The writers of the pinned test data that the crates of the product are compared with. |
| `player/` | A single-file page for trying sample puzzles by hand. |

## Conventions

An `n`×`n` grid has

- **cells** `r * n + c` for row `r` and column `c`, both from 0; a cell is *dark*
  when `r + c` is even;
- **sides**: the borders between two neighbouring cells. Side ids list the vertical
  sides first, `r * (n - 1) + c` for the side between `(r, c)` and `(r, c + 1)`, then
  the horizontal ones, `n * (n - 1) + r * n + c` for the side between `(r, c)` and
  `(r + 1, c)`. The outer frame has no side ids because the loop never crosses it;
- **points**: the `(n + 1)`×`(n + 1)` grid corners, `pr * (n + 1) + pc`; point
  `(pr, pc)` is the top-left corner of cell `(pr, pc)`.

The loop runs from cell centre to cell centre, so it *crosses* sides. A side is
crossed exactly when its two end points lie on different sides of the loop (one
inside, one outside); all points on the outer frame are outside.

The loop is always read **clockwise**: the inside is on the right-hand side of the
direction of travel. A side's *forward* direction goes from its first cell (west or
north) to its second cell (east or south).
