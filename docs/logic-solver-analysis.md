# Logic solver analysis

What the logic solver of [`zebra-loop-solver`](../crates/zebra-loop-solver/README.md) and
the [generator](../crates/zebra-loop-generator/README.md) do together: how often each
difficulty comes up, which techniques carry it, and how the hard steps are spread over a
puzzle. It is a snapshot of ladder and generator (`GENERATOR_VERSION` 1) and has to be made
again when one of them changes.

The two parts between the lines `BEGIN GENERATED` and `END GENERATED` are printed by
[`zebra-loop-analysis`](../crates/zebra-loop-analysis/README.md):

```bash
cargo run --release -p zebra-loop-analysis -- report
cargo run --release -p zebra-loop-analysis -- \
  bands -n 6,8,10 --seeds 300 --filter band,steps,rounds
```

Everything else is written by hand: the techniques, the definitions, and what the numbers
say. Puzzles are not printed here; `explain` shows any of them from its seed, see
[Reproduction](#reproduction).

There are two views of the same generator:

1. **With a target** ([Target yield](#target-yield), [Technique
   necessity](#technique-necessity) and everything from [Difficulty
   texture](#difficulty-texture) on): a difficulty is asked for. This is what players get.
2. **Without one** ([Batch results](#batch-results), [Technique usage](#technique-usage)):
   what comes out if clues are taken away for as long as the whole ladder solves the puzzle.

## Implemented techniques

The solver tries the techniques in the order of this table, the *ladder*, and takes the
first step that it finds. So a step of a technique means that no technique above it had one
anywhere on the board. A puzzle is as difficult as the hardest technique in its trace.

| Technique | Difficulty | Deduction |
|---|---|---|
| `full-cell` | easy | A cell with two lines gets crosses on its other sides. |
| `two-open-sides` | easy | A cell with only two sides left has lines on both. |
| `no-early-loop` | easy | A side that would close a loop before every cell is in it is a cross. |
| `line-count` | easy | A grid line that has all the lines of its count gets crosses; one that needs all its open sides gets lines. |
| `row-count` | medium | The same for the lines along a row or column. Their number follows from the crossings of the two grid lines beside it. |
| `ways-through` | medium | A cell that would close a loop early with two of its three open sides takes the third. |
| `two-ways-in` | medium | Two sides that are the only way between two parts of the board are lines. |
| `line-colours` | hard | A counted grid line, seen from the dark or the light cells along it: how often the loop crosses it at each colour follows from the count and the cells behind it. |
| `area-colours` | expert | The same for the outline of any rectangle, or of a part of the board that two or three sides join to the rest. |
| `what-if` | expert | A mark from which the easy techniques reach a conflict in at most two rounds is wrong. |
| `deep-what-if` | master | The same with three or four rounds. |

The README of the solver has them in full. Three things matter for reading the tables:

- Every technique is sound and monotone: more marks never take a deduction away. So what a
  set of techniques reaches does not depend on the order of the steps, and "solved without
  this technique" is a property of the puzzle. Both hold as long as the four easy techniques
  are in the set, for some of the others need them to be monotone.
- `area-colours` is tried before `what-if`. A trace has a `what-if` only where counting
  colours has come to its end; where both would do, `area-colours` gets the credit.
- `what-if` and `deep-what-if` are one technique with two limits. If `what-if` is switched
  off, `deep-what-if` also takes the marks that need no more than two rounds. So a puzzle
  without `what-if` can become harder, but never unsolvable.

## What is measured

**Used, harder, unsolvable.** A puzzle is solved once with the whole ladder and once with
some techniques switched off. It *used* them if its trace has a step of one of them. It is
*harder* if the rest of the ladder solves it with a difficulty above its own, *unsolvable*
if the rest gets stuck. An easy technique also works inside the rounds of the what-ifs. That
is not counted as used, but if it is switched off it is missing there as well. A puzzle can
use a technique without needing it: `used` minus the other two are the puzzles in which
something of the same difficulty or below stands in.

**Texture.** Put the steps of a trace in *bursts*, runs of steps of one difficulty that are
as long as they can be. The *top tier* is the difficulty of the puzzle. Then

- the *stalls* are the bursts of the top tier: how often the solver had run out of easier
  steps and got back to them later;
- the *top steps* are the steps in them;
- the *longest stall* is the longest of them;
- the *relief* of a stall is the difficulty of the step after it.

The *grindiest* puzzles have the most stalls, among those with as many the most top steps,
then the longest stall. The *smoothest* are at the other end. All steps of an easy puzzle
are one burst, so easy puzzles have no texture.

**Bottleneck count.** This one does not depend on the order in which the solver looks at the
board. Apply every technique below the top tier until none has a step. Then do *rounds*
until the puzzle is solved: take all steps that the techniques of the top tier have on the
board as it is, set all their marks at once, and apply the easier techniques again to the
end. The number of rounds is the bottleneck count: how often it takes a hard idea to go on,
if one finds everything that there is to find each time. A round has

- a *width*: the steps there were to choose from. A step counts if it marks something that
  no earlier step of the same technique in the round has marked, so two areas that prove the
  same marks count once;
- a *cascade*: the sides, lines and crosses alike, that the easier techniques marked after
  it. With a cascade of 0 the round only prepared the next one, or it was the last and
  completed the board itself.

A trace needs at least one top step for every round, so the count is never above the number
of top steps. That number is what `bottlenecks` of the generator gives and what its bands
are about.

*All steps at once* means the steps that are there at the start of the round. One can also
let each technique go on from its own marks until it finds nothing more. A chain of what-ifs
in which each needs the mark of the one before it is then one round instead of several. This
count, with *exhaustive* rounds, is in one column below for comparison.

<!-- BEGIN GENERATED (zebra-loop-analysis report) -->
## Target yield

Automatic terrain, 300 seeds (100 for sizes above 10) for each
size and difficulty, at most 100 attempts. Each cell shows `reached / at once / attempts`: the
percentage of seeds that reached the difficulty exactly, the percentage that did with the
first board, and the mean number of attempts, failed calls included.

| n | easy | medium | hard | expert | master |
|---:|---:|---:|---:|---:|---:|
| 6 | 100.0 / 100.0 / 1.0 | 100.0 / 12.7 / 6.6 | 100.0 / 34.0 / 2.8 | 100.0 / 18.0 / 5.6 | 100.0 / 15.7 / 8.0 |
| 8 | 100.0 / 100.0 / 1.0 | 100.0 / 51.7 / 2.0 | 100.0 / 80.3 / 1.2 | 100.0 / 49.3 / 2.0 | 100.0 / 47.3 / 2.2 |
| 10 | 100.0 / 100.0 / 1.0 | 100.0 / 65.7 / 1.5 | 100.0 / 96.0 / 1.0 | 100.0 / 74.0 / 1.4 | 100.0 / 61.3 / 1.6 |
| 12 | 100.0 / 100.0 / 1.0 | 100.0 / 84.0 / 1.2 | 100.0 / 100.0 / 1.0 | 100.0 / 91.0 / 1.1 | 100.0 / 75.0 / 1.4 |

### By terrain

The same for each terrain that the automatic one chooses from, with as many seeds for each
cell.

| n | Terrain | easy | medium | hard | expert | master |
|---:|---|---:|---:|---:|---:|---:|
| 6 | open | 100.0 / 100.0 / 1.0 | 100.0 / 19.0 / 5.8 | 100.0 / 49.7 / 1.9 | 100.0 / 33.3 / 3.3 | 100.0 / 23.7 / 4.6 |
| 6 | scattered-2 | 100.0 / 100.0 / 1.0 | 100.0 / 16.7 / 6.3 | 100.0 / 35.0 / 3.0 | 100.0 / 15.3 / 6.9 | 100.0 / 7.3 / 11.5 |
| 6 | scattered-4 | 100.0 / 100.0 / 1.0 | 100.0 / 5.7 / 10.9 | 100.0 / 15.3 / 6.1 | 100.0 / 5.0 / 14.4 | 89.0 / 1.3 / 38.8 |
| 6 | rocks-4 | 100.0 / 100.0 / 1.0 | 100.0 / 10.3 / 10.1 | 100.0 / 24.0 / 4.0 | 100.0 / 9.3 / 10.2 | 100.0 / 9.7 / 16.0 |
| 8 | open | 100.0 / 100.0 / 1.0 | 100.0 / 56.7 / 1.8 | 100.0 / 89.7 / 1.1 | 100.0 / 70.7 / 1.4 | 100.0 / 62.3 / 1.6 |
| 8 | scattered-2 | 100.0 / 100.0 / 1.0 | 100.0 / 54.3 / 1.9 | 100.0 / 87.3 / 1.1 | 100.0 / 44.3 / 2.0 | 100.0 / 38.0 / 2.6 |
| 8 | scattered-4 | 100.0 / 100.0 / 1.0 | 100.0 / 38.3 / 2.5 | 100.0 / 75.7 / 1.3 | 100.0 / 33.7 / 2.7 | 100.0 / 23.3 / 3.7 |
| 8 | rocks-4 | 100.0 / 100.0 / 1.0 | 100.0 / 43.3 / 2.3 | 100.0 / 75.0 / 1.3 | 100.0 / 47.3 / 2.0 | 100.0 / 39.0 / 2.6 |
| 8 | rocks-6 | 100.0 / 100.0 / 1.0 | 100.0 / 32.0 / 2.9 | 100.0 / 73.0 / 1.3 | 100.0 / 41.0 / 2.6 | 100.0 / 30.0 / 3.6 |
| 10 | open | 100.0 / 100.0 / 1.0 | 100.0 / 79.7 / 1.3 | 100.0 / 98.7 / 1.0 | 100.0 / 86.0 / 1.1 | 100.0 / 84.7 / 1.2 |
| 10 | scattered-4 | 100.0 / 100.0 / 1.0 | 100.0 / 76.7 / 1.3 | 100.0 / 97.7 / 1.0 | 100.0 / 74.7 / 1.4 | 100.0 / 63.7 / 1.5 |
| 10 | scattered-8 | 100.0 / 100.0 / 1.0 | 100.0 / 60.7 / 1.6 | 100.0 / 94.3 / 1.1 | 100.0 / 55.7 / 1.8 | 100.0 / 46.0 / 2.3 |
| 10 | scattered-12 | 100.0 / 100.0 / 1.0 | 100.0 / 55.3 / 1.8 | 100.0 / 79.3 / 1.3 | 100.0 / 44.3 / 2.3 | 100.0 / 26.0 / 4.1 |
| 10 | rocks-6 | 100.0 / 100.0 / 1.0 | 100.0 / 70.7 / 1.4 | 100.0 / 96.3 / 1.0 | 100.0 / 75.3 / 1.3 | 100.0 / 68.3 / 1.5 |
| 10 | rocks-12 | 100.0 / 100.0 / 1.0 | 100.0 / 68.3 / 1.5 | 100.0 / 92.7 / 1.1 | 100.0 / 58.7 / 1.7 | 100.0 / 46.7 / 2.1 |
| 12 | open | 100.0 / 100.0 / 1.0 | 100.0 / 96.0 / 1.0 | 100.0 / 100.0 / 1.0 | 100.0 / 100.0 / 1.0 | 100.0 / 97.0 / 1.0 |
| 12 | scattered-6 | 100.0 / 100.0 / 1.0 | 100.0 / 90.0 / 1.1 | 100.0 / 100.0 / 1.0 | 100.0 / 91.0 / 1.1 | 100.0 / 81.0 / 1.2 |
| 12 | scattered-12 | 100.0 / 100.0 / 1.0 | 100.0 / 82.0 / 1.2 | 100.0 / 100.0 / 1.0 | 100.0 / 79.0 / 1.2 | 100.0 / 59.0 / 1.8 |
| 12 | scattered-16 | 100.0 / 100.0 / 1.0 | 100.0 / 76.0 / 1.4 | 100.0 / 99.0 / 1.0 | 100.0 / 77.0 / 1.4 | 100.0 / 47.0 / 2.1 |
| 12 | rocks-8 | 100.0 / 100.0 / 1.0 | 100.0 / 88.0 / 1.1 | 100.0 / 100.0 / 1.0 | 100.0 / 87.0 / 1.1 | 100.0 / 86.0 / 1.1 |
| 12 | rocks-16 | 100.0 / 100.0 / 1.0 | 100.0 / 83.0 / 1.2 | 100.0 / 98.0 / 1.0 | 100.0 / 86.0 / 1.2 | 100.0 / 65.0 / 1.5 |

## Technique necessity

The puzzles of the table of target yield that reached the difficulty (automatic terrain),
solved again with techniques switched off. Each cell shows `used / harder / unsolvable`:
how many puzzles have a step of a technique that is switched off in their trace, how many
are still solved but take a harder technique, and how many are not solved any more.

### Without `row-count`

| n | medium | hard | expert | master |
|---:|---:|---:|---:|---:|
| 6 | 123 / 121 / 0 | 57 / 16 / 0 | 36 / 9 / 0 | 25 / 0 / 2 |
| 8 | 199 / 193 / 2 | 115 / 24 / 0 | 84 / 22 / 2 | 74 / 0 / 3 |
| 10 | 217 / 214 / 2 | 135 / 45 / 4 | 124 / 23 / 2 | 117 / 0 / 11 |
| 12 | 82 / 82 / 0 | 64 / 15 / 1 | 53 / 6 / 6 | 57 / 0 / 6 |

### Without `ways-through`

| n | medium | hard | expert | master |
|---:|---:|---:|---:|---:|
| 6 | 220 / 214 / 0 | 186 / 96 / 0 | 203 / 0 / 0 | 174 / 0 / 0 |
| 8 | 191 / 181 / 0 | 213 / 98 / 0 | 239 / 0 / 0 | 219 / 0 / 0 |
| 10 | 200 / 177 / 0 | 262 / 113 / 0 | 256 / 0 / 0 | 258 / 0 / 0 |
| 12 | 79 / 73 / 0 | 98 / 58 / 0 | 97 / 0 / 0 | 96 / 0 / 0 |

### Without `two-ways-in`

| n | medium | hard | expert | master |
|---:|---:|---:|---:|---:|
| 6 | 17 / 17 / 0 | 61 / 61 / 0 | 42 / 0 / 0 | 53 / 0 / 0 |
| 8 | 30 / 30 / 0 | 65 / 62 / 0 | 75 / 0 / 0 | 61 / 0 / 0 |
| 10 | 58 / 58 / 0 | 115 / 102 / 0 | 107 / 0 / 0 | 90 / 0 / 0 |
| 12 | 28 / 28 / 0 | 50 / 43 / 0 | 51 / 0 / 0 | 40 / 0 / 0 |

### Without `line-colours`

| n | medium | hard | expert | master |
|---:|---:|---:|---:|---:|
| 6 | 0 / 0 / 0 | 300 / 299 / 1 | 282 / 113 / 2 | 280 / 0 / 7 |
| 8 | 0 / 0 / 0 | 300 / 273 / 27 | 296 / 119 / 39 | 295 / 0 / 82 |
| 10 | 0 / 0 / 0 | 300 / 244 / 56 | 297 / 105 / 80 | 298 / 0 / 139 |
| 12 | 0 / 0 / 0 | 100 / 58 / 42 | 100 / 29 / 53 | 99 / 0 / 68 |

### Without `area-colours`

| n | medium | hard | expert | master |
|---:|---:|---:|---:|---:|
| 6 | 0 / 0 / 0 | 0 / 0 / 0 | 215 / 18 / 1 | 173 / 0 / 1 |
| 8 | 0 / 0 / 0 | 0 / 0 / 0 | 263 / 49 / 12 | 229 / 0 / 22 |
| 10 | 0 / 0 / 0 | 0 / 0 / 0 | 268 / 62 / 28 | 266 / 0 / 45 |
| 12 | 0 / 0 / 0 | 0 / 0 / 0 | 97 / 28 / 22 | 96 / 0 / 33 |

### Without `what-if`

| n | medium | hard | expert | master |
|---:|---:|---:|---:|---:|
| 6 | 0 / 0 / 0 | 0 / 0 / 0 | 199 / 199 / 0 | 126 / 0 / 0 |
| 8 | 0 / 0 / 0 | 0 / 0 / 0 | 200 / 200 / 0 | 181 / 0 / 0 |
| 10 | 0 / 0 / 0 | 0 / 0 / 0 | 195 / 195 / 0 | 223 / 0 / 0 |
| 12 | 0 / 0 / 0 | 0 / 0 / 0 | 80 / 80 / 0 | 84 / 0 / 0 |

### Without `area-colours` and `what-if`

| n | medium | hard | expert | master |
|---:|---:|---:|---:|---:|
| 6 | 0 / 0 / 0 | 0 / 0 / 0 | 300 / 299 / 1 | 224 / 0 / 1 |
| 8 | 0 / 0 / 0 | 0 / 0 / 0 | 300 / 288 / 12 | 273 / 0 / 22 |
| 10 | 0 / 0 / 0 | 0 / 0 / 0 | 300 / 272 / 28 | 289 / 0 / 45 |
| 12 | 0 / 0 / 0 | 0 / 0 / 0 | 100 / 78 / 22 | 98 / 0 / 33 |

### Without `deep-what-if`

| n | medium | hard | expert | master |
|---:|---:|---:|---:|---:|
| 6 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 300 / 0 / 300 |
| 8 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 300 / 0 / 300 |
| 10 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 300 / 0 / 300 |
| 12 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 100 / 0 / 100 |

## Batch results

Puzzles for which no difficulty was asked: the first board of each seed, thinned under the
whole ladder. Automatic terrain, 300 seeds (100 for sizes above 10)
for each size. The columns easy to master count puzzles.

| n | puzzles | easy | medium | hard | expert | master | walls: median | counts: median |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 6 | 300 | 157 | 15 | 52 | 29 | 47 | 0 | 4 |
| 8 | 300 | 26 | 6 | 64 | 62 | 142 | 1 | 8 |
| 10 | 300 | 4 | 0 | 40 | 72 | 184 | 2 | 12 |
| 12 | 100 | 0 | 0 | 6 | 19 | 75 | 5 | 15 |

## Technique usage

The steps of each technique in these puzzles, all together:

| Technique | n=6 | n=8 | n=10 | n=12 |
|---|---:|---:|---:|---:|
| `full-cell` | 3006 | 5982 | 9767 | 4912 |
| `two-open-sides` | 5795 | 10239 | 15306 | 7297 |
| `no-early-loop` | 1083 | 1713 | 2288 | 996 |
| `line-count` | 925 | 1449 | 1804 | 742 |
| `row-count` | 22 | 90 | 130 | 72 |
| `ways-through` | 153 | 391 | 624 | 308 |
| `two-ways-in` | 23 | 58 | 151 | 71 |
| `line-colours` | 247 | 932 | 1528 | 738 |
| `area-colours` | 65 | 339 | 596 | 328 |
| `what-if` | 66 | 225 | 449 | 229 |
| `deep-what-if` | 92 | 422 | 727 | 349 |

The puzzles in which it has a step:

| Technique | n=6 | n=8 | n=10 | n=12 |
|---|---:|---:|---:|---:|
| `full-cell` | 300 | 300 | 300 | 100 |
| `two-open-sides` | 300 | 300 | 300 | 100 |
| `no-early-loop` | 289 | 299 | 300 | 100 |
| `line-count` | 287 | 299 | 300 | 100 |
| `row-count` | 21 | 80 | 106 | 53 |
| `ways-through` | 96 | 196 | 256 | 97 |
| `two-ways-in` | 23 | 54 | 100 | 45 |
| `line-colours` | 122 | 265 | 292 | 99 |
| `area-colours` | 41 | 169 | 231 | 89 |
| `what-if` | 41 | 123 | 182 | 73 |
| `deep-what-if` | 47 | 142 | 184 | 75 |

## Difficulty texture

The puzzles of the table of target yield that reached the difficulty (automatic terrain).
The columns from 1 stall to 5 or more count puzzles; *mid reliefs* are the stalls after which
the solver came down to a difficulty between easy and the top tier.

| n | Difficulty | puzzles | stalls: min, median, max | 1 stall | 2 | 3 | 4 | 5 or more | top steps: median | longest stall: median | mid reliefs, % |
|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 6 | medium | 300 | 1, 1, 4 | 266 | 25 | 8 | 1 | 0 | 1 | 1 | 0 |
| 6 | hard | 300 | 1, 1, 4 | 184 | 87 | 23 | 6 | 0 | 2 | 1 | 20 |
| 6 | expert | 300 | 1, 1, 6 | 213 | 67 | 15 | 2 | 3 | 2 | 1 | 14 |
| 6 | master | 300 | 1, 1, 5 | 174 | 77 | 40 | 7 | 2 | 2 | 1 | 11 |
| 8 | medium | 300 | 1, 1, 6 | 199 | 67 | 24 | 7 | 3 | 2 | 1 | 0 |
| 8 | hard | 300 | 1, 2, 7 | 73 | 113 | 60 | 33 | 21 | 3 | 1 | 10 |
| 8 | expert | 300 | 1, 2, 9 | 130 | 95 | 42 | 18 | 15 | 3 | 2 | 12 |
| 8 | master | 300 | 1, 2, 9 | 109 | 72 | 49 | 40 | 30 | 2 | 1 | 13 |
| 10 | medium | 300 | 1, 2, 6 | 129 | 107 | 46 | 13 | 5 | 2 | 1 | 0 |
| 10 | hard | 300 | 1, 3, 11 | 35 | 61 | 57 | 61 | 86 | 4 | 2 | 6 |
| 10 | expert | 300 | 1, 2, 8 | 109 | 75 | 49 | 39 | 28 | 3 | 2 | 10 |
| 10 | master | 300 | 1, 3, 10 | 66 | 78 | 54 | 46 | 56 | 3 | 1 | 12 |
| 12 | medium | 100 | 1, 2, 7 | 27 | 34 | 21 | 8 | 10 | 3 | 2 | 0 |
| 12 | hard | 100 | 1, 6, 12 | 2 | 5 | 8 | 7 | 78 | 7 | 2 | 4 |
| 12 | expert | 100 | 1, 3, 10 | 12 | 24 | 19 | 10 | 35 | 4 | 2 | 12 |
| 12 | master | 100 | 1, 3, 13 | 18 | 18 | 17 | 14 | 33 | 4 | 2 | 12 |

The puzzles at both ends for size 8, by stalls, then top steps, then longest stall:

### medium

**Grindiest 10** of 300:

| seed | stalls | top steps | longest stall |
|---:|---:|---:|---:|
| 254 | 6 | 6 | 1 |
| 88 | 5 | 6 | 2 |
| 269 | 5 | 5 | 1 |
| 87 | 4 | 9 | 4 |
| 25 | 4 | 6 | 3 |
| 273 | 4 | 5 | 2 |
| 66 | 4 | 4 | 1 |
| 129 | 4 | 4 | 1 |
| 169 | 4 | 4 | 1 |
| 261 | 4 | 4 | 1 |

**Smoothest 10** of 300:

| seed | stalls | top steps | longest stall |
|---:|---:|---:|---:|
| 298 | 1 | 1 | 1 |
| 296 | 1 | 1 | 1 |
| 295 | 1 | 1 | 1 |
| 294 | 1 | 1 | 1 |
| 293 | 1 | 1 | 1 |
| 291 | 1 | 1 | 1 |
| 290 | 1 | 1 | 1 |
| 289 | 1 | 1 | 1 |
| 285 | 1 | 1 | 1 |
| 284 | 1 | 1 | 1 |

### hard

**Grindiest 10** of 300:

| seed | stalls | top steps | longest stall |
|---:|---:|---:|---:|
| 176 | 7 | 8 | 2 |
| 293 | 6 | 8 | 3 |
| 290 | 6 | 8 | 2 |
| 42 | 6 | 7 | 2 |
| 222 | 5 | 7 | 3 |
| 33 | 5 | 6 | 2 |
| 59 | 5 | 6 | 2 |
| 139 | 5 | 6 | 2 |
| 244 | 5 | 6 | 2 |
| 250 | 5 | 6 | 2 |

**Smoothest 10** of 300:

| seed | stalls | top steps | longest stall |
|---:|---:|---:|---:|
| 298 | 1 | 1 | 1 |
| 295 | 1 | 1 | 1 |
| 287 | 1 | 1 | 1 |
| 285 | 1 | 1 | 1 |
| 260 | 1 | 1 | 1 |
| 243 | 1 | 1 | 1 |
| 241 | 1 | 1 | 1 |
| 238 | 1 | 1 | 1 |
| 231 | 1 | 1 | 1 |
| 217 | 1 | 1 | 1 |

### expert

**Grindiest 10** of 300:

| seed | stalls | top steps | longest stall |
|---:|---:|---:|---:|
| 92 | 9 | 14 | 3 |
| 43 | 8 | 9 | 2 |
| 268 | 7 | 9 | 3 |
| 87 | 6 | 9 | 3 |
| 262 | 6 | 7 | 2 |
| 44 | 6 | 6 | 1 |
| 33 | 5 | 7 | 3 |
| 210 | 5 | 7 | 3 |
| 18 | 5 | 7 | 2 |
| 82 | 5 | 6 | 2 |

**Smoothest 10** of 300:

| seed | stalls | top steps | longest stall |
|---:|---:|---:|---:|
| 297 | 1 | 1 | 1 |
| 289 | 1 | 1 | 1 |
| 286 | 1 | 1 | 1 |
| 284 | 1 | 1 | 1 |
| 277 | 1 | 1 | 1 |
| 276 | 1 | 1 | 1 |
| 274 | 1 | 1 | 1 |
| 265 | 1 | 1 | 1 |
| 261 | 1 | 1 | 1 |
| 259 | 1 | 1 | 1 |

### master

**Grindiest 10** of 300:

| seed | stalls | top steps | longest stall |
|---:|---:|---:|---:|
| 291 | 9 | 9 | 1 |
| 268 | 8 | 15 | 3 |
| 83 | 6 | 10 | 4 |
| 31 | 6 | 9 | 3 |
| 32 | 6 | 9 | 3 |
| 253 | 6 | 9 | 3 |
| 249 | 6 | 9 | 2 |
| 98 | 6 | 8 | 3 |
| 40 | 6 | 8 | 2 |
| 146 | 6 | 8 | 2 |

**Smoothest 10** of 300:

| seed | stalls | top steps | longest stall |
|---:|---:|---:|---:|
| 297 | 1 | 1 | 1 |
| 296 | 1 | 1 | 1 |
| 295 | 1 | 1 | 1 |
| 292 | 1 | 1 | 1 |
| 290 | 1 | 1 | 1 |
| 285 | 1 | 1 | 1 |
| 278 | 1 | 1 | 1 |
| 277 | 1 | 1 | 1 |
| 273 | 1 | 1 | 1 |
| 272 | 1 | 1 | 1 |

## Bottleneck count

The same puzzles. The columns from count 1 to 5 or more count puzzles; the widths and
cascades are those of all their rounds.

| n | Difficulty | puzzles | count 1 | 2 | 3 | 4 | 5 or more | median, max | width: quartiles | width 1, % | cascade: quartiles | cascade 0, % |
|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 6 | medium | 300 | 253 | 40 | 6 | 1 | 0 | 1, 4 | 1 1 2 | 57.5 | 13 21 30 | 4.2 |
| 6 | hard | 300 | 215 | 73 | 11 | 1 | 0 | 1, 4 | 1 1 2 | 56.8 | 11 19 28 | 0.0 |
| 6 | expert | 300 | 241 | 48 | 7 | 3 | 1 | 1, 5 | 2 3 5 | 15.5 | 11 16 24 | 4.5 |
| 6 | master | 300 | 234 | 46 | 17 | 3 | 0 | 1, 4 | 2 4 8 | 11.8 | 5 15 24 | 8.7 |
| 8 | medium | 300 | 187 | 81 | 21 | 8 | 3 | 1, 5 | 1 1 2 | 64.5 | 13 29 46 | 8.3 |
| 8 | hard | 300 | 144 | 94 | 47 | 13 | 2 | 2, 5 | 1 2 3 | 42.1 | 13 29 45 | 0.0 |
| 8 | expert | 300 | 153 | 92 | 37 | 12 | 6 | 1, 7 | 2 4 6 | 23.8 | 7 19 38 | 5.9 |
| 8 | master | 300 | 147 | 77 | 42 | 24 | 10 | 2, 8 | 2 4 6 | 17.6 | 3 15 33 | 12.4 |
| 10 | medium | 300 | 128 | 116 | 40 | 13 | 3 | 2, 5 | 1 1 2 | 55.4 | 18 37 59 | 5.3 |
| 10 | hard | 300 | 87 | 105 | 59 | 34 | 15 | 2, 8 | 1 2 3 | 40.8 | 17 34 53 | 0.0 |
| 10 | expert | 300 | 135 | 89 | 45 | 22 | 9 | 2, 7 | 2 4 7 | 19.7 | 9 23 52 | 5.1 |
| 10 | master | 300 | 106 | 89 | 52 | 29 | 24 | 2, 8 | 2 4 6 | 16.8 | 4 18 43 | 11.3 |
| 12 | medium | 100 | 26 | 39 | 17 | 12 | 6 | 2, 6 | 1 2 2 | 49.1 | 17 43 74 | 6.0 |
| 12 | hard | 100 | 8 | 18 | 20 | 23 | 31 | 4, 8 | 1 2 3 | 48.0 | 16 31 55 | 0.0 |
| 12 | expert | 100 | 24 | 34 | 17 | 11 | 14 | 2, 8 | 2 4 7 | 14.6 | 9 27 62 | 4.5 |
| 12 | master | 100 | 30 | 26 | 11 | 14 | 19 | 2, 10 | 2 4 6 | 14.7 | 4 20 47 | 10.1 |

## Puzzles with a single bottleneck

The same puzzles again, by the top-tier steps of the trace and by the bottleneck count, its
rounds. A puzzle never has more rounds than steps. The columns from `1 step: 1 round` to
`3 or more` count puzzles. The last four are percentages of the puzzles, the third of them of
those with 2 or more steps.

| n | Difficulty | puzzles | 1 step: 1 round | 2 steps: 1 round | 2 rounds | 3 or more steps: 1 round | 2 rounds | 3 or more | 1 step, % | 1 round, % | 1 round among 2 or more steps, % | 1 exhaustive round, % |
|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 6 | medium | 300 | 192 | 58 | 21 | 3 | 19 | 7 | 64.0 | 84.3 | 56.5 | 84.3 |
| 6 | hard | 300 | 138 | 56 | 47 | 21 | 26 | 12 | 46.0 | 71.7 | 47.5 | 71.7 |
| 6 | expert | 300 | 112 | 66 | 24 | 63 | 24 | 11 | 37.3 | 80.3 | 68.6 | 96.3 |
| 6 | master | 300 | 146 | 55 | 18 | 33 | 28 | 20 | 48.7 | 78.0 | 57.1 | 95.3 |
| 8 | medium | 300 | 149 | 30 | 55 | 8 | 26 | 32 | 49.7 | 62.3 | 25.2 | 62.3 |
| 8 | hard | 300 | 46 | 53 | 34 | 45 | 60 | 62 | 15.3 | 48.0 | 38.6 | 48.0 |
| 8 | expert | 300 | 75 | 41 | 27 | 37 | 65 | 55 | 25.0 | 51.0 | 34.7 | 85.0 |
| 8 | master | 300 | 79 | 49 | 23 | 19 | 54 | 76 | 26.3 | 49.0 | 30.8 | 76.7 |
| 10 | medium | 300 | 90 | 25 | 63 | 13 | 53 | 56 | 30.0 | 42.7 | 18.1 | 42.7 |
| 10 | hard | 300 | 22 | 29 | 13 | 36 | 92 | 108 | 7.3 | 29.0 | 23.4 | 29.0 |
| 10 | expert | 300 | 63 | 35 | 25 | 37 | 64 | 76 | 21.0 | 45.0 | 30.4 | 74.7 |
| 10 | master | 300 | 51 | 27 | 30 | 28 | 59 | 105 | 17.0 | 35.3 | 22.1 | 65.7 |
| 12 | medium | 100 | 21 | 2 | 12 | 3 | 27 | 35 | 21.0 | 26.0 | 6.3 | 26.0 |
| 12 | hard | 100 | 2 | 0 | 3 | 6 | 15 | 74 | 2.0 | 8.0 | 6.1 | 8.0 |
| 12 | expert | 100 | 5 | 7 | 2 | 12 | 32 | 42 | 5.0 | 24.0 | 20.0 | 48.0 |
| 12 | master | 100 | 14 | 10 | 7 | 6 | 19 | 44 | 14.0 | 30.0 | 18.6 | 44.0 |

## What expert and master puzzles are made of

The puzzles of the tables of target yield that reached the difficulty, on the open and on
the automatic terrain. Expert puzzles by the techniques of that difficulty in their trace:

| n | Terrain | puzzles | only `area-colours`, % | both, % | only `what-if`, % | `area-colours` steps: mean | `what-if` steps: mean |
|---:|---|---:|---:|---:|---:|---:|---:|
| 6 | open | 300 | 32.0 | 52.0 | 16.0 | 1.4 | 0.9 |
| 6 | auto | 300 | 33.7 | 38.0 | 28.3 | 1.2 | 1.0 |
| 8 | open | 300 | 36.7 | 52.0 | 11.3 | 1.8 | 1.3 |
| 8 | auto | 300 | 33.3 | 54.3 | 12.3 | 1.7 | 1.3 |
| 10 | open | 300 | 27.3 | 66.3 | 6.3 | 2.6 | 1.9 |
| 10 | auto | 300 | 35.0 | 54.3 | 10.7 | 2.1 | 1.3 |
| 12 | open | 100 | 22.0 | 78.0 | 0.0 | 4.2 | 2.5 |
| 12 | auto | 100 | 20.0 | 77.0 | 3.0 | 3.5 | 2.1 |

Master puzzles by the number of `deep-what-if` steps in their trace, and how many rounds
these steps take:

| n | Terrain | puzzles | 1 step, % | 2 | 3 | 4 | 5 or more | steps: mean, max | steps of 3 rounds, % | of 4 rounds, % | puzzles with one of 4 rounds, % |
|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 6 | open | 300 | 43.7 | 31.0 | 13.7 | 7.0 | 4.7 | 2.0, 7 | 61.5 | 38.5 | 47.7 |
| 6 | auto | 300 | 48.7 | 24.3 | 16.7 | 6.0 | 4.3 | 1.9, 7 | 62.2 | 37.8 | 47.3 |
| 8 | open | 300 | 25.0 | 17.7 | 14.7 | 11.3 | 31.3 | 3.6, 13 | 59.6 | 40.4 | 60.0 |
| 8 | auto | 300 | 26.3 | 24.0 | 14.7 | 13.3 | 21.7 | 3.1, 15 | 60.3 | 39.7 | 57.7 |
| 10 | open | 300 | 11.3 | 15.7 | 14.7 | 12.3 | 46.0 | 4.9, 15 | 58.1 | 41.9 | 74.3 |
| 10 | auto | 300 | 17.0 | 19.0 | 14.3 | 15.3 | 34.3 | 4.0, 15 | 61.2 | 38.8 | 67.0 |
| 12 | open | 100 | 5.0 | 13.0 | 15.0 | 10.0 | 57.0 | 6.2, 17 | 61.1 | 38.9 | 78.0 |
| 12 | auto | 100 | 14.0 | 17.0 | 10.0 | 10.0 | 49.0 | 4.8, 18 | 62.0 | 38.0 | 62.0 |
<!-- END GENERATED -->

## Observations

The numbers are those of the tables above. A share of a half among 300 puzzles has a
standard error of 3 percentage points, among 100 puzzles one of 5, so small differences
between neighbouring cells mean nothing. Sentences that begin with *Reading* are an
interpretation.

1. **Every difficulty is within reach from size 6 up.** On the automatic terrain no call out
   of 300 for each size and difficulty (100 at size 12) missed its difficulty. The only cell
   below 100% is master on 6×6 boards with four scattered black cells: 89%, with 39 attempts
   on average.

2. **Medium, expert and master are thin on small boards.** At size 6 one board in eight
   gives a medium puzzle, one in six an expert or master one, and one in three a hard one.
   At size 10 it is three in five or more for all of them. Easy never fails, since what the
   easy techniques solve is easy by definition.

3. **Black cells cost most at the top.** On 10×10 boards twelve scattered cells instead of
   none take medium from 80% at once to 55%, and master from 85% to 26%. Rocks of as many
   cells cost less: 68% and 47%. *Reading:* the generator evens this out by trying again, so
   a player does not see it, except in the share of terrains: a call for a master puzzle is
   more likely to end on an open board than the weights of the automatic terrain say.

4. **Medium rests on two techniques.** `row-count` is used by 41% of the medium puzzles at
   size 6 and 66 to 82% above, `ways-through` by 64 to 79%. About nine in ten puzzles or
   more that use one of them need it. `two-ways-in` is a guest: 6% at size 6 and 28% at size
   12, but where it occurs in a medium puzzle nothing of the same difficulty stands in for
   it. Without one of them medium puzzles become harder, seldom unsolvable: 4 of 1000
   without `row-count`.

5. **Hard is one technique.** Every hard puzzle uses `line-colours`, because there is no
   other technique of that difficulty. Without it most are still solved, by counting areas
   or by a what-if, but the share that is not grows from 0.3% at size 6 to 42% at size 12.
   The medium techniques still matter: a third of the hard puzzles or somewhat more become
   harder without `ways-through`, and 58 of 100 at size 12.

6. **Expert is `what-if` with `area-colours` in front of it.** 65 to 67% of the expert
   puzzles have a `what-if` (80% at size 12), and then they need it. `area-colours` is used
   by more of them, 72 to 97%, but fewer need it: without it 6% become harder or unsolvable
   at size 6, 20% at size 8, 30% at size 10 and 50% at size 12. *Reading:* on small boards
   most colour counts of an area could as well be a short what-if. On large ones they prove
   things that no what-if of four rounds does: at size 12 a third of the master puzzles are
   not solved without them.

7. **`deep-what-if` is all there is of master.** By definition no master puzzle is solved
   without it. The what-ifs can nearly always do the work of the medium techniques: only
   without `row-count` some master puzzles are not solved, 22 of 1000. They cannot do that
   of `line-colours`: without it 2% of the master puzzles are not solved at size 6, 27% at
   size 8, 46% at size 10 and 68% at size 12.

8. **Without a target the generator drifts to both ends.** At size 6 half of the puzzles
   come out easy, from size 8 up master is the most common, with 75% at size 12. Medium
   practically does not occur: 15 of 300 at size 6, none in 400 at sizes 10 and 12.
   *Reading:* thinning under a high cap goes on until something hard is needed. Whoever
   wants a medium puzzle has to ask for one. No puzzle of the generator is beyond the
   ladder, since it takes no clue away that the ladder needs, so there is no column for
   unsolved puzzles.

9. **Hard puzzles get grindier with the size, medium ones hardly.** The median number of
   stalls of hard puzzles is 1, 2, 3 and 6 at sizes 6, 8, 10 and 12; at size 12, 78 of 100
   have five stalls or more. For medium it goes from 1 to 2, for expert and master from 1 to
   3. After most stalls the solver comes down to easy steps. From hard up, 4 to 20% of the
   stalls end in a step of a difficulty in between.

10. **One label covers a wide range.** At size 8 the hard puzzles have between 1 and 7
    stalls, the expert and master ones between 1 and 9. Two in five expert puzzles and one
    in three master puzzles have a single one.

11. **Stalls and rounds are different things.** Seed 293 is the second grindiest hard puzzle
    of size 8, with 6 stalls and 8 top steps, but its bottleneck count is 2: `line-colours`
    has five steps at the first stall, and the trace comes back to them one after the other
    because each opens some easier steps first. *Reading:* the texture says how the solver
    goes through a puzzle, the count what the puzzle demands.

## Puzzles with one bottleneck, and what a band costs

The generator can keep to a *band* of top steps (`Params::band`, off by default). The table
[Puzzles with a single bottleneck](#puzzles-with-a-single-bottleneck) has this number and
the bottleneck count for the same puzzles.

**How many puzzles have one bottleneck.** The percentages with a bottleneck count of 1:

| n | medium | hard | expert | master |
|---:|---:|---:|---:|---:|
| 6 | 84 | 72 | 80 | 78 |
| 8 | 62 | 48 | 51 | 49 |
| 10 | 43 | 29 | 45 | 35 |

At size 6 that is seven in ten puzzles or more, at size 8 about half of them, for medium
somewhat more. The share falls with the size.

**How the two numbers relate.** One top step is one round, always. The other way round it
does not hold: many puzzles have two or more top steps that are all there at the first
stall. Of the puzzles with two top steps or more, so many in 100 still have a count of 1:

| n | medium | hard | expert | master |
|---:|---:|---:|---:|---:|
| 6 | 56 | 48 | 69 | 57 |
| 8 | 25 | 39 | 35 | 31 |
| 10 | 18 | 23 | 30 | 22 |

So a fifth to two thirds of what a band from two top steps up lets through are still puzzles
that need a single hard idea.

**It matters what a round is.** With exhaustive rounds, the medium and hard puzzles have a
single round exactly as often as before. Of the expert and master puzzles many more have a
single round then, 85% and 77% at size 8 instead of 51% and 49%. Of those with several
bottlenecks, more than half at sizes 6 and 8, about half at size 10 and a fifth to a third
at size 12 have a single exhaustive round. *Reading:* they have several only because of a
chain of what-ifs or of areas, one resting on the one before it, with nothing easier in
between. Whether a person takes such a chain as one idea or as several is not something that
these numbers can say.

**What it costs to ask for more.** Calls of the generator without a filter and with one of
three: the proposed band; two top steps or more; a bottleneck count of two or more. *In it
without* is the share of the calls without a filter that give such a puzzle anyway; the
columns `within` are the shares of the seeds that end with a puzzle of the difficulty and in
the filter after so many attempts. A call that finds none still returns a puzzle of the
difficulty, only one that the filter would not take. The generator knows no filter by the
bottleneck count; for these rows the analysis goes through the same attempts itself. The
times are from one core of a shared x86-64 machine and differ from run to run, a second one
was up to twice as slow; the rest does not.

<!-- BEGIN GENERATED (zebra-loop-analysis bands -n 6,8,10 --seeds 300 --filter band,steps,rounds) -->
Automatic terrain without a filter and with one, 300 seeds

| n | Difficulty | band | in it without | within 5 | within 20 | within 100 | attempts: without, with | ms: median, 95%, without | with |
|---:|---|---|---:|---:|---:|---:|---:|---:|---:|
| 6 | medium | 2 to 4 | 35.3 | 24.3 | 66.0 | 100.0 | 6.65, 18.30 | 1.6, 7.4 | 4.9, 17.5 |
| 6 | medium | 2 or more | 36.0 | 24.3 | 66.7 | 100.0 | 6.65, 18.13 | 1.6, 7.4 | 4.4, 17.1 |
| 6 | medium | 2 or more rounds | 15.7 | 11.7 | 37.7 | 93.3 | 6.65, 37.18 | 1.6, 7.4 | 9.7, 33.5 |
| 6 | hard | 2 to 4 | 52.7 | 65.0 | 98.3 | 100.0 | 2.77, 5.26 | 0.8, 2.5 | 1.7, 5.6 |
| 6 | hard | 2 or more | 54.0 | 66.0 | 98.7 | 100.0 | 2.77, 5.09 | 0.8, 2.5 | 2.1, 6.3 |
| 6 | hard | 2 or more rounds | 28.3 | 44.3 | 87.0 | 100.0 | 2.77, 10.40 | 0.8, 2.5 | 2.6, 12.9 |
| 6 | expert | 2 to 4 | 58.0 | 41.3 | 90.0 | 100.0 | 5.59, 9.20 | 3.3, 11.2 | 6.2, 19.8 |
| 6 | expert | 2 or more | 62.7 | 44.0 | 92.0 | 100.0 | 5.59, 8.59 | 3.3, 11.2 | 5.9, 19.3 |
| 6 | expert | 2 or more rounds | 19.7 | 18.7 | 56.7 | 99.3 | 5.59, 22.91 | 3.3, 11.2 | 18.2, 72.4 |
| 6 | master | 2 to 4 | 47.0 | 28.0 | 67.7 | 99.3 | 7.95, 18.35 | 5.9, 25.9 | 21.2, 77.0 |
| 6 | master | 2 or more | 51.3 | 29.3 | 72.0 | 99.7 | 7.95, 16.41 | 5.9, 25.9 | 16.0, 53.3 |
| 6 | master | 2 or more rounds | 22.0 | 15.3 | 39.0 | 94.0 | 7.95, 35.99 | 5.9, 25.9 | 41.8, 145.5 |
| 8 | medium | 2 to 4 | 46.3 | 73.7 | 99.3 | 100.0 | 1.97, 4.37 | 1.4, 5.4 | 4.0, 16.7 |
| 8 | medium | 2 or more | 50.3 | 77.0 | 99.7 | 100.0 | 1.97, 4.01 | 1.4, 5.4 | 4.1, 15.6 |
| 8 | medium | 2 or more rounds | 37.7 | 66.3 | 98.0 | 100.0 | 1.97, 5.35 | 1.4, 5.4 | 4.6, 18.5 |
| 8 | hard | 2 to 4 | 66.0 | 96.7 | 100.0 | 100.0 | 1.25, 1.92 | 1.9, 4.2 | 3.0, 9.3 |
| 8 | hard | 2 or more | 84.7 | 99.7 | 100.0 | 100.0 | 1.25, 1.46 | 1.9, 4.2 | 2.6, 6.5 |
| 8 | hard | 2 or more rounds | 52.0 | 93.7 | 100.0 | 100.0 | 1.25, 2.29 | 1.9, 4.2 | 3.9, 11.9 |
| 8 | expert | 2 to 4 | 55.7 | 79.7 | 100.0 | 100.0 | 1.97, 3.61 | 8.7, 23.9 | 13.7, 46.4 |
| 8 | expert | 2 or more | 75.0 | 88.3 | 100.0 | 100.0 | 1.97, 2.80 | 8.7, 23.9 | 11.3, 33.0 |
| 8 | expert | 2 or more rounds | 49.0 | 69.3 | 99.3 | 100.0 | 1.97, 4.51 | 8.7, 23.9 | 17.3, 63.1 |
| 8 | master | 2 to 4 | 52.0 | 71.7 | 99.3 | 100.0 | 2.19, 4.48 | 11.2, 30.6 | 32.1, 108.7 |
| 8 | master | 2 or more | 73.7 | 84.7 | 100.0 | 100.0 | 2.19, 3.12 | 11.2, 30.6 | 23.7, 64.1 |
| 8 | master | 2 or more rounds | 51.0 | 70.7 | 100.0 | 100.0 | 2.19, 4.41 | 11.2, 30.6 | 28.1, 103.8 |
| 10 | medium | 2 to 4 | 62.3 | 93.7 | 100.0 | 100.0 | 1.45, 2.49 | 3.7, 10.3 | 7.0, 23.1 |
| 10 | medium | 2 or more | 70.0 | 95.3 | 100.0 | 100.0 | 1.45, 2.16 | 3.7, 10.3 | 6.5, 19.1 |
| 10 | medium | 2 or more rounds | 57.3 | 92.7 | 100.0 | 100.0 | 1.45, 2.61 | 3.7, 10.3 | 6.8, 23.6 |
| 10 | hard | 3 to 6 | 61.0 | 99.3 | 100.0 | 100.0 | 1.04, 1.64 | 3.8, 7.7 | 5.9, 17.6 |
| 10 | hard | 2 or more | 92.7 | 100.0 | 100.0 | 100.0 | 1.04, 1.12 | 3.8, 7.7 | 4.6, 9.0 |
| 10 | hard | 2 or more rounds | 71.0 | 99.3 | 100.0 | 100.0 | 1.04, 1.48 | 3.8, 7.7 | 5.0, 12.4 |
| 10 | expert | 2 to 4 | 54.0 | 90.3 | 100.0 | 100.0 | 1.36, 2.73 | 17.9, 37.2 | 33.8, 123.8 |
| 10 | expert | 2 or more | 79.0 | 99.3 | 100.0 | 100.0 | 1.36, 1.77 | 17.9, 37.2 | 26.7, 59.4 |
| 10 | expert | 2 or more rounds | 55.0 | 90.7 | 100.0 | 100.0 | 1.36, 2.63 | 17.9, 37.2 | 34.8, 94.6 |
| 10 | master | 2 to 4 | 48.7 | 80.0 | 99.7 | 100.0 | 1.61, 3.54 | 31.0, 72.9 | 76.0, 312.9 |
| 10 | master | 2 or more | 83.0 | 95.0 | 100.0 | 100.0 | 1.61, 2.05 | 31.0, 72.9 | 55.0, 136.0 |
| 10 | master | 2 or more rounds | 64.7 | 89.0 | 99.7 | 100.0 | 1.61, 2.75 | 31.0, 72.9 | 53.8, 162.0 |
<!-- END GENERATED -->

- Two top steps or more cost up to twice the attempts at sizes 8 and 10, and 1.5 to 2.7
  times as many at size 6. Practically every seed still gets there within 100 attempts.
- The proposed band costs more than that where many puzzles are above its upper end: up to
  1.7 times the attempts, for master puzzles of size 10. For medium puzzles it is about the
  same.
- A bottleneck count of two or more costs about as much as the proposed band at sizes 8 and
  10: between a fifth less and a quarter more attempts. **At size 6 it is expensive**: 23 to
  37 attempts on average for medium, expert and master, and 6 to 7% of the seeds for medium
  and master find no such puzzle in 100 attempts. In time the median call still takes some
  10 to 42 ms.

**What it would take to filter by the count.** The generator cannot do it, because
`logic::bottleneck` of the solver is behind the feature `analysis-hooks`. The module
`logic/bottleneck.rs` would have to leave the feature: `compute_bottlenecks` with its two
result types, and `Sweep` if exhaustive rounds are to be offered too. It uses nothing else
from behind the feature, only the closure of `solvable` and the lists of steps of
`all_steps`. `Params` would need to say which number its band is about, and the bands to
propose would have to be chosen anew, per size: the count is lower than the number of top
steps. A call with this filter takes no longer per attempt than one with a band. As long as
the filter is off by default, no seed gives another puzzle.

## What the two highest difficulties are made of

The numbers are in the tables of the section [What expert and master puzzles are made
of](#what-expert-and-master-puzzles-are-made-of).

**Expert.** A third of the expert puzzles need no `what-if`: 34%, 33% and 35% at sizes 6, 8
and 10 on the automatic terrain, 32%, 37% and 27% on open boards. They are solved by
counting colours alone. Most of the others have both techniques. Those with nothing but
`what-if` are 28% at size 6, 12% at size 8 and 11% at size 10 (16%, 11% and 6% on open
boards). At size 12 the puzzles with both take over: 77 and 78 of 100.

*Reading:* expert is two kinds of puzzle under one name. One is a hard puzzle with larger
areas, the other asks for a supposition. A player who dislikes suppositions meets one in two
of three expert puzzles.

**Master.** The number of `deep-what-if` steps grows with the size: 1.9, 3.1 and 4.0 on
average at sizes 6, 8 and 10, a little more on open boards (2.0, 3.6 and 4.9). A single one
is enough for 49% of the master puzzles at size 6, 26% at size 8 and 17% at size 10. Five or
more take 4%, 22% and 34%. The rounds do not depend on size or terrain: about six in ten of
these steps take three rounds and four in ten take four. Because larger puzzles have more of
them, more puzzles have at least one of four rounds: 47%, 58% and 67%.

*Reading:* master differs from expert in the length of a supposition, and within master it
is the number of long suppositions that varies, not their length.

## What these numbers do not say

- **None of it has been held against players.** Which puzzle feels harder is an open
  question. Stalls, top steps and rounds are three candidates for a grade inside a
  difficulty, no more.
- **They count what there is to be found, not how hard it is to find.** Width is the only
  hint: a round of width 1 leaves one step on the whole board. Such rounds are the rule for
  medium puzzles (49 to 65% of the rounds) and rare for expert and master ones (12 to 24%),
  where there is mostly another step to take if one is overlooked.
- **They cannot be compared between sizes.** A bottleneck count of 2 is above the usual at
  size 6 and below it at size 12, at least for hard puzzles. A grade would have to be
  relative to size and difficulty.
- **They cannot be compared between difficulties either.** A round is one of the top tier,
  whatever that is. That expert and hard puzzles of size 8 have about as many rounds does
  not make them alike.
- **A long stall counts as smooth.** The ranking puts one unbroken burst of top steps at the
  smooth end: the expert puzzles of size 8 with the seeds 220 and 281 have one stall of five
  steps and rank behind every puzzle with two stalls of one step each.
- **Texture depends on the order of the trace, the bottleneck count does not.** Of two steps
  that are there at the same time the solver takes the one at the smaller place, and the
  easy steps that it opens end the burst. The same puzzle with rows and columns exchanged
  can have another texture. Its bottleneck count is the same.
- **They describe the puzzles of this generator.** Thinning takes walls away before counts
  and stops when no clue can be spared. Puzzles made in another way would have other
  numbers.

## Reproduction

```bash
# The tables of this document
cargo run --release -p zebra-loop-analysis -- report > /tmp/report.md
cargo run --release -p zebra-loop-analysis -- bands -n 6,8,10 --seeds 300 --filter band,steps,rounds > /tmp/bands.md

# One puzzle with every step of its trace, with or without some techniques
cargo run --release -p zebra-loop-analysis -- explain -n 8 --seed 293 --difficulty hard
cargo run --release -p zebra-loop-analysis -- explain -n 8 --seed 293 --difficulty hard --disable ways-through,two-ways-in

# Texture: one puzzle, or the ends of a difficulty (the lists above, for size 8)
cargo run --release -p zebra-loop-analysis -- texture -n 8 --seed 293 --difficulty hard
cargo run --release -p zebra-loop-analysis -- texture-scan -n 8 --difficulty hard --samples 300 --top 10 --markdown

# Bottleneck count, round by round
cargo run --release -p zebra-loop-analysis -- bottleneck -n 8 --difficulty hard 0 1 2 293

# The parts of the report one by one
cargo run --release -p zebra-loop-analysis -- target-yield -n 8 --difficulty master --samples 300 --terrain open
cargo run --release -p zebra-loop-analysis -- technique-necessity -n 8 --difficulty expert --samples 300 --disable what-if
cargo run --release -p zebra-loop-analysis -- batch-difficulty -n 8 --seeds 300
```

The report was made with its defaults: sizes 6, 8, 10 and 12, seeds 0 to 299 for each size,
difficulty and terrain, 0 to 99 for size 12, and at most 100 attempts for each seed. It
takes 9 to 15 minutes on one core. A test repeats it and compares every byte, and the table
of costs without its times:

```bash
cargo test --release -p zebra-loop-analysis --test document -- --ignored
```
