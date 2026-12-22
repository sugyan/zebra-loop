# lab-rate

Solves a puzzle of the lab step by step with named techniques, the way a
person would, and rates it by the techniques it needs.

- `trace(puzzle, cap)` gives the steps: always the cheapest technique of
  the cap that yields something, at the first place in a fixed order. Each
  step carries its technique, the marks it proves and what to highlight; the
  trace says whether the puzzle was solved, the highest technique used and
  how often each one fired. `next_step` gives one step from given marks, for
  a hint; `all_steps` lists what one technique sees.
- `solvable(puzzle, cap)` gives the same answer as `trace(..).solved`
  without the steps. It is meant for a generator that removes clues while a
  puzzle stays solvable under a cap. `closure` returns the marks reached.
- `rating(puzzle)` is the lowest position on the ladder that solves the
  puzzle.
- `trace_in`, `solvable_in` and `closure_in` take an `Areas` as well: the
  regions that "colour-count" looks at. There are four modes: all of them
  (as the functions without the suffix do), only bands of full rows or
  columns, only bands whose bounding grid lines carry line counts, and only
  the cells on one side of a grid line with a line count (`Lines`). The
  last two solve the same puzzles and reach the same marks: each side of a
  numbered grid line pins how often the loop crosses that line from dark
  and from light cells, and the equations of a band between two numbered
  lines are the difference of the equations of two such sides. Of the two
  sides of a line, a step is on the one with fewer open cells.

The ladder `LADDER` is one table: seventeen techniques in five tiers (basic,
flow, local, regions, what-if) with ids, names and one-sentence explanations
in English and Japanese. A cap is a set of techniques; a technique stands
for everything up to its position, and the presets `EASY`, `MEDIUM`, `HARD`
and `EXPERT` are caps that skip rungs. The crate documentation describes
every technique, the canonical order of the places and the model behind it:
the solver knows the marks of the sides and nothing else, and every
technique is sound and monotone, so the result does not depend on the order
of the steps.

All of it works for every kind of clue, so the same ladder compares the rule
variants.

## Tests

```text
cargo test -p lab-rate
cargo test -p lab-rate -- --ignored    # larger samples, a few minutes
```

- `tests/soundness.rs`: every technique alone against all loops of small
  boards, and along random walks towards the known loop of larger boards.
- `tests/examples.rs`: one hand-built position per technique, drawn as a
  picture, in which it is the cheapest technique with a step.
- `tests/consistency.rs`: `solvable`, `closure`, `rating` and `trace` agree;
  more clues, more marks or a higher cap never solve less; traces replay.
- `tests/areas.rs`: the modes of "colour-count": all regions is the
  default, the band modes are sound, solve no more, count on their bands
  only, and their bulk and step paths agree; the two sides of a grid line
  give the same marks, and `Lines` solves what the numbered bands solve.
- `tests/agnostic.rs`: the what-if caps contain the technique-agnostic tiers
  of `lab-engine`.
- `tests/export.rs`: the serialized form.
- `tests/audit.rs`: a second check of all of the above that shares no code
  with the other tests: boards from 2x2 to 16x16 with blocked cells
  anywhere, clues of every kind at every place, puzzles without a solution,
  caps that are no ladder position, and the bulk path against fresh threads.

## Measurements

```text
cargo run --release -p lab-rate --example techniques [puzzles] [seed]
```

For each clue family and for 8x8 and 10x10 boards the example thins puzzles
and prints the time of `solvable` under each preset, the time of a full
trace, how often each technique fires and how many puzzles need no what-if.
