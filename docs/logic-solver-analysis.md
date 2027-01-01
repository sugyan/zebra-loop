# Logic solver analysis

What the logic solver of [`zebra-loop-solver`](../crates/zebra-loop-solver/README.md) and
the [generator](../crates/zebra-loop-generator/README.md) do together: how often each
difficulty comes up, which techniques carry it, and how the hard steps are spread over a
puzzle. It is a snapshot of ladder and generator (`GENERATOR_VERSION` 2) and has to be made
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
| `what-if` | master | A mark from which the easy techniques reach a conflict in at most two rounds is wrong. |
| `deep-what-if` | master | The same with three or four rounds. |

The README of the solver has them in full. Three things matter for reading the tables:

- Every technique is sound and monotone: more marks never take a deduction away. So what a
  set of techniques reaches does not depend on the order of the steps, and "solved without
  this technique" is a property of the puzzle. Both hold as long as the four easy techniques
  are in the set, for some of the others need them to be monotone.
- `area-colours` is tried before `what-if`. A trace has a `what-if` only where counting
  colours has come to its end; where both would do, `area-colours` gets the credit.
- `what-if` and `deep-what-if` are one technique with two limits: a what-if of one or two
  rounds, called a short one here, and one of three or four rounds, a long one. They are the
  only ones that suppose something, and both are of the difficulty master, see [Where master
  begins](#where-master-begins). If `what-if` is switched off, `deep-what-if` also takes the
  marks that need no more than two rounds. So no puzzle changes its difficulty when
  `what-if` is switched off.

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
in which each needs the mark of the one before it is then one round instead of several, if
they are all short or all long: `what-if` and `deep-what-if` are two techniques here, and
each goes on from its own marks only. This count, with *exhaustive* rounds, is in one column
below for comparison.

<!-- BEGIN GENERATED (zebra-loop-analysis report) -->
## Target yield

Automatic terrain, 300 seeds (100 for sizes above 10) for each
size and difficulty, at most 100 attempts. Each cell shows `reached / at once / attempts`: the
percentage of seeds that reached the difficulty exactly, the percentage that did with the
first board, and the mean number of attempts, failed calls included.

| n | easy | medium | hard | expert | master |
|---:|---:|---:|---:|---:|---:|
| 6 | 100.0 / 100.0 / 1.0 | 100.0 / 12.7 / 6.6 | 100.0 / 34.0 / 2.8 | 100.0 / 7.7 / 13.5 | 100.0 / 22.0 / 4.8 |
| 8 | 100.0 / 100.0 / 1.0 | 100.0 / 51.7 / 2.0 | 100.0 / 80.3 / 1.2 | 100.0 / 29.7 / 3.4 | 100.0 / 59.7 / 1.7 |
| 10 | 100.0 / 100.0 / 1.0 | 100.0 / 65.7 / 1.5 | 100.0 / 96.0 / 1.0 | 100.0 / 50.7 / 2.0 | 100.0 / 74.7 / 1.4 |
| 12 | 100.0 / 100.0 / 1.0 | 100.0 / 84.0 / 1.2 | 100.0 / 100.0 / 1.0 | 100.0 / 71.0 / 1.4 | 100.0 / 87.0 / 1.2 |

### By terrain

The same for each terrain that the automatic one chooses from, with as many seeds for each
cell.

| n | Terrain | easy | medium | hard | expert | master |
|---:|---|---:|---:|---:|---:|---:|
| 6 | open | 100.0 / 100.0 / 1.0 | 100.0 / 19.0 / 5.8 | 100.0 / 49.7 / 1.9 | 100.0 / 18.0 / 6.9 | 100.0 / 37.7 / 2.8 |
| 6 | scattered-2 | 100.0 / 100.0 / 1.0 | 100.0 / 16.7 / 6.3 | 100.0 / 35.0 / 3.0 | 99.7 / 6.3 / 20.5 | 100.0 / 16.0 / 6.3 |
| 6 | scattered-4 | 100.0 / 100.0 / 1.0 | 100.0 / 5.7 / 10.9 | 100.0 / 15.3 / 6.1 | 95.7 / 2.0 / 29.4 | 99.7 / 4.0 / 18.6 |
| 6 | rocks-4 | 100.0 / 100.0 / 1.0 | 100.0 / 10.3 / 10.1 | 100.0 / 24.0 / 4.0 | 99.0 / 3.3 / 25.8 | 100.0 / 13.0 / 9.2 |
| 8 | open | 100.0 / 100.0 / 1.0 | 100.0 / 56.7 / 1.8 | 100.0 / 89.7 / 1.1 | 100.0 / 44.7 / 2.3 | 100.0 / 74.7 / 1.3 |
| 8 | scattered-2 | 100.0 / 100.0 / 1.0 | 100.0 / 54.3 / 1.9 | 100.0 / 87.3 / 1.1 | 100.0 / 26.7 / 3.6 | 100.0 / 53.0 / 1.9 |
| 8 | scattered-4 | 100.0 / 100.0 / 1.0 | 100.0 / 38.3 / 2.5 | 100.0 / 75.7 / 1.3 | 100.0 / 20.0 / 4.5 | 100.0 / 34.7 / 2.6 |
| 8 | rocks-4 | 100.0 / 100.0 / 1.0 | 100.0 / 43.3 / 2.3 | 100.0 / 75.0 / 1.3 | 100.0 / 21.0 / 4.1 | 100.0 / 56.3 / 1.8 |
| 8 | rocks-6 | 100.0 / 100.0 / 1.0 | 100.0 / 32.0 / 2.9 | 100.0 / 73.0 / 1.3 | 100.0 / 23.3 / 4.9 | 100.0 / 40.3 / 2.7 |
| 10 | open | 100.0 / 100.0 / 1.0 | 100.0 / 79.7 / 1.3 | 100.0 / 98.7 / 1.0 | 100.0 / 71.3 / 1.4 | 100.0 / 91.3 / 1.1 |
| 10 | scattered-4 | 100.0 / 100.0 / 1.0 | 100.0 / 76.7 / 1.3 | 100.0 / 97.7 / 1.0 | 100.0 / 48.7 / 2.0 | 100.0 / 75.3 / 1.3 |
| 10 | scattered-8 | 100.0 / 100.0 / 1.0 | 100.0 / 60.7 / 1.6 | 100.0 / 94.3 / 1.1 | 100.0 / 37.7 / 2.6 | 100.0 / 56.0 / 1.8 |
| 10 | scattered-12 | 100.0 / 100.0 / 1.0 | 100.0 / 55.3 / 1.8 | 100.0 / 79.3 / 1.3 | 100.0 / 29.3 / 3.5 | 100.0 / 37.7 / 2.7 |
| 10 | rocks-6 | 100.0 / 100.0 / 1.0 | 100.0 / 70.7 / 1.4 | 100.0 / 96.3 / 1.0 | 100.0 / 54.0 / 1.8 | 100.0 / 79.0 / 1.3 |
| 10 | rocks-12 | 100.0 / 100.0 / 1.0 | 100.0 / 68.3 / 1.5 | 100.0 / 92.7 / 1.1 | 100.0 / 37.3 / 2.8 | 100.0 / 60.7 / 1.6 |
| 12 | open | 100.0 / 100.0 / 1.0 | 100.0 / 96.0 / 1.0 | 100.0 / 100.0 / 1.0 | 100.0 / 96.0 / 1.0 | 100.0 / 99.0 / 1.0 |
| 12 | scattered-6 | 100.0 / 100.0 / 1.0 | 100.0 / 90.0 / 1.1 | 100.0 / 100.0 / 1.0 | 100.0 / 82.0 / 1.2 | 100.0 / 89.0 / 1.1 |
| 12 | scattered-12 | 100.0 / 100.0 / 1.0 | 100.0 / 82.0 / 1.2 | 100.0 / 100.0 / 1.0 | 100.0 / 62.0 / 1.6 | 100.0 / 73.0 / 1.4 |
| 12 | scattered-16 | 100.0 / 100.0 / 1.0 | 100.0 / 76.0 / 1.4 | 100.0 / 99.0 / 1.0 | 100.0 / 60.0 / 1.8 | 100.0 / 63.0 / 1.6 |
| 12 | rocks-8 | 100.0 / 100.0 / 1.0 | 100.0 / 88.0 / 1.1 | 100.0 / 100.0 / 1.0 | 100.0 / 69.0 / 1.4 | 100.0 / 93.0 / 1.1 |
| 12 | rocks-16 | 100.0 / 100.0 / 1.0 | 100.0 / 83.0 / 1.2 | 100.0 / 98.0 / 1.0 | 100.0 / 66.0 / 1.5 | 100.0 / 78.0 / 1.3 |

## Technique necessity

The puzzles of the table of target yield that reached the difficulty (automatic terrain),
solved again with one technique switched off. Each cell shows `used / harder / unsolvable`:
how many puzzles have a step of it in their trace, how many are still solved but take a
harder technique, and how many are not solved any more.

### Without `row-count`

| n | medium | hard | expert | master |
|---:|---:|---:|---:|---:|
| 6 | 123 / 121 / 0 | 57 / 16 / 0 | 67 / 14 / 0 | 25 / 0 / 1 |
| 8 | 199 / 193 / 2 | 115 / 24 / 0 | 94 / 22 / 3 | 79 / 0 / 3 |
| 10 | 217 / 214 / 2 | 135 / 45 / 4 | 142 / 35 / 10 | 113 / 0 / 9 |
| 12 | 82 / 82 / 0 | 64 / 15 / 1 | 56 / 11 / 5 | 55 / 0 / 7 |

### Without `ways-through`

| n | medium | hard | expert | master |
|---:|---:|---:|---:|---:|
| 6 | 220 / 214 / 0 | 186 / 96 / 0 | 238 / 0 / 0 | 179 / 0 / 0 |
| 8 | 191 / 181 / 0 | 213 / 98 / 0 | 244 / 2 / 0 | 221 / 0 / 0 |
| 10 | 200 / 177 / 0 | 262 / 113 / 0 | 271 / 3 / 0 | 257 / 0 / 0 |
| 12 | 79 / 73 / 0 | 98 / 58 / 0 | 96 / 2 / 0 | 97 / 0 / 0 |

### Without `two-ways-in`

| n | medium | hard | expert | master |
|---:|---:|---:|---:|---:|
| 6 | 17 / 17 / 0 | 61 / 61 / 0 | 80 / 0 / 0 | 38 / 0 / 0 |
| 8 | 30 / 30 / 0 | 65 / 62 / 0 | 88 / 0 / 0 | 60 / 0 / 0 |
| 10 | 58 / 58 / 0 | 115 / 102 / 0 | 137 / 0 / 0 | 95 / 0 / 0 |
| 12 | 28 / 28 / 0 | 50 / 43 / 0 | 57 / 0 / 0 | 42 / 0 / 0 |

### Without `line-colours`

| n | medium | hard | expert | master |
|---:|---:|---:|---:|---:|
| 6 | 0 / 0 / 0 | 300 / 299 / 1 | 280 / 261 / 5 | 284 / 0 / 4 |
| 8 | 0 / 0 / 0 | 300 / 273 / 27 | 296 / 234 / 43 | 294 / 0 / 70 |
| 10 | 0 / 0 / 0 | 300 / 244 / 56 | 299 / 197 / 90 | 296 / 0 / 126 |
| 12 | 0 / 0 / 0 | 100 / 58 / 42 | 100 / 47 / 53 | 99 / 0 / 66 |

### Without `area-colours`

| n | medium | hard | expert | master |
|---:|---:|---:|---:|---:|
| 6 | 0 / 0 / 0 | 0 / 0 / 0 | 300 / 298 / 2 | 169 / 0 / 0 |
| 8 | 0 / 0 / 0 | 0 / 0 / 0 | 300 / 283 / 17 | 234 / 0 / 20 |
| 10 | 0 / 0 / 0 | 0 / 0 / 0 | 300 / 262 / 38 | 267 / 0 / 43 |
| 12 | 0 / 0 / 0 | 0 / 0 / 0 | 100 / 73 / 27 | 95 / 0 / 26 |

### Without `what-if`

| n | medium | hard | expert | master |
|---:|---:|---:|---:|---:|
| 6 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 193 / 0 / 0 |
| 8 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 213 / 0 / 0 |
| 10 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 233 / 0 / 0 |
| 12 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 86 / 0 / 0 |

### Without `deep-what-if`

| n | medium | hard | expert | master |
|---:|---:|---:|---:|---:|
| 6 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 192 / 0 / 192 |
| 8 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 231 / 0 / 231 |
| 10 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 252 / 0 / 252 |
| 12 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 88 / 0 / 88 |

## Batch results

Puzzles for which no difficulty was asked: the first board of each seed, thinned under the
whole ladder. Automatic terrain, 300 seeds (100 for sizes above 10)
for each size. The columns easy to master count puzzles.

| n | puzzles | easy | medium | hard | expert | master | walls: median | counts: median |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 6 | 300 | 157 | 15 | 52 | 10 | 66 | 0 | 4 |
| 8 | 300 | 26 | 6 | 64 | 25 | 179 | 1 | 8 |
| 10 | 300 | 4 | 0 | 40 | 32 | 224 | 2 | 12 |
| 12 | 100 | 0 | 0 | 6 | 7 | 87 | 5 | 15 |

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
| 6 | expert | 300 | 1, 1, 3 | 233 | 65 | 2 | 0 | 0 | 1 | 1 | 28 |
| 6 | master | 300 | 1, 1, 8 | 164 | 83 | 38 | 7 | 8 | 2 | 1 | 7 |
| 8 | medium | 300 | 1, 1, 6 | 199 | 67 | 24 | 7 | 3 | 2 | 1 | 0 |
| 8 | hard | 300 | 1, 2, 7 | 73 | 113 | 60 | 33 | 21 | 3 | 1 | 10 |
| 8 | expert | 300 | 1, 1, 4 | 194 | 80 | 20 | 6 | 0 | 1 | 1 | 18 |
| 8 | master | 300 | 1, 2, 10 | 96 | 76 | 48 | 35 | 45 | 3 | 2 | 11 |
| 10 | medium | 300 | 1, 2, 6 | 129 | 107 | 46 | 13 | 5 | 2 | 1 | 0 |
| 10 | hard | 300 | 1, 3, 11 | 35 | 61 | 57 | 61 | 86 | 4 | 2 | 6 |
| 10 | expert | 300 | 1, 1, 5 | 163 | 91 | 33 | 12 | 1 | 2 | 1 | 16 |
| 10 | master | 300 | 1, 3, 11 | 47 | 64 | 49 | 44 | 96 | 5 | 2 | 9 |
| 12 | medium | 100 | 1, 2, 7 | 27 | 34 | 21 | 8 | 10 | 3 | 2 | 0 |
| 12 | hard | 100 | 1, 6, 12 | 2 | 5 | 8 | 7 | 78 | 7 | 2 | 4 |
| 12 | expert | 100 | 1, 2, 9 | 28 | 32 | 21 | 12 | 7 | 3 | 1 | 14 |
| 12 | master | 100 | 1, 5, 15 | 13 | 14 | 10 | 13 | 50 | 6 | 2 | 8 |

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
| 276 | 4 | 10 | 5 |
| 167 | 4 | 5 | 2 |
| 181 | 4 | 5 | 2 |
| 285 | 4 | 5 | 2 |
| 60 | 4 | 4 | 1 |
| 199 | 4 | 4 | 1 |
| 211 | 3 | 7 | 4 |
| 96 | 3 | 5 | 2 |
| 113 | 3 | 5 | 2 |
| 275 | 3 | 5 | 2 |

**Smoothest 10** of 300:

| seed | stalls | top steps | longest stall |
|---:|---:|---:|---:|
| 299 | 1 | 1 | 1 |
| 298 | 1 | 1 | 1 |
| 297 | 1 | 1 | 1 |
| 295 | 1 | 1 | 1 |
| 290 | 1 | 1 | 1 |
| 289 | 1 | 1 | 1 |
| 288 | 1 | 1 | 1 |
| 286 | 1 | 1 | 1 |
| 284 | 1 | 1 | 1 |
| 283 | 1 | 1 | 1 |

### master

**Grindiest 10** of 300:

| seed | stalls | top steps | longest stall |
|---:|---:|---:|---:|
| 291 | 10 | 10 | 1 |
| 253 | 9 | 15 | 3 |
| 149 | 9 | 11 | 2 |
| 156 | 8 | 11 | 2 |
| 18 | 8 | 9 | 2 |
| 32 | 7 | 10 | 3 |
| 248 | 7 | 9 | 2 |
| 49 | 7 | 8 | 2 |
| 147 | 6 | 12 | 4 |
| 249 | 6 | 11 | 3 |

**Smoothest 10** of 300:

| seed | stalls | top steps | longest stall |
|---:|---:|---:|---:|
| 298 | 1 | 1 | 1 |
| 297 | 1 | 1 | 1 |
| 296 | 1 | 1 | 1 |
| 287 | 1 | 1 | 1 |
| 286 | 1 | 1 | 1 |
| 285 | 1 | 1 | 1 |
| 279 | 1 | 1 | 1 |
| 277 | 1 | 1 | 1 |
| 272 | 1 | 1 | 1 |
| 260 | 1 | 1 | 1 |

## Bottleneck count

The same puzzles. The columns from count 1 to 5 or more count puzzles; the widths and
cascades are those of all their rounds.

| n | Difficulty | puzzles | count 1 | 2 | 3 | 4 | 5 or more | median, max | width: quartiles | width 1, % | cascade: quartiles | cascade 0, % |
|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 6 | medium | 300 | 253 | 40 | 6 | 1 | 0 | 1, 4 | 1 1 2 | 57.5 | 13 21 30 | 4.2 |
| 6 | hard | 300 | 215 | 73 | 11 | 1 | 0 | 1, 4 | 1 1 2 | 56.8 | 11 19 28 | 0.0 |
| 6 | expert | 300 | 251 | 49 | 0 | 0 | 0 | 1, 2 | 1 2 3 | 46.4 | 14 22 28 | 0.0 |
| 6 | master | 300 | 240 | 45 | 14 | 1 | 0 | 1, 4 | 4 8 12 | 6.6 | 4 11 20 | 7.2 |
| 8 | medium | 300 | 187 | 81 | 21 | 8 | 3 | 1, 5 | 1 1 2 | 64.5 | 13 29 46 | 8.3 |
| 8 | hard | 300 | 144 | 94 | 47 | 13 | 2 | 2, 5 | 1 2 3 | 42.1 | 13 29 45 | 0.0 |
| 8 | expert | 300 | 223 | 70 | 6 | 1 | 0 | 1, 4 | 1 2 3 | 38.7 | 20 35 49 | 0.3 |
| 8 | master | 300 | 144 | 78 | 37 | 26 | 15 | 2, 9 | 3 5 9 | 11.7 | 3 12 30 | 12.6 |
| 10 | medium | 300 | 128 | 116 | 40 | 13 | 3 | 2, 5 | 1 1 2 | 55.4 | 18 37 59 | 5.3 |
| 10 | hard | 300 | 87 | 105 | 59 | 34 | 15 | 2, 8 | 1 2 3 | 40.8 | 17 34 53 | 0.0 |
| 10 | expert | 300 | 213 | 72 | 11 | 4 | 0 | 1, 4 | 1 3 5 | 28.8 | 27 51 76 | 1.2 |
| 10 | master | 300 | 83 | 83 | 64 | 38 | 32 | 2, 10 | 3 5 8 | 12.2 | 3 14 35 | 12.5 |
| 12 | medium | 100 | 26 | 39 | 17 | 12 | 6 | 2, 6 | 1 2 2 | 49.1 | 17 43 74 | 6.0 |
| 12 | hard | 100 | 8 | 18 | 20 | 23 | 31 | 4, 8 | 1 2 3 | 48.0 | 16 31 55 | 0.0 |
| 12 | expert | 100 | 59 | 23 | 13 | 4 | 1 | 1, 7 | 2 3 5 | 22.8 | 29 60 102 | 0.6 |
| 12 | master | 100 | 27 | 14 | 16 | 16 | 27 | 3, 10 | 3 5 10 | 10.3 | 3 13 39 | 10.0 |

## Puzzles with a single bottleneck

The same puzzles again, by the top-tier steps of the trace and by the bottleneck count, its
rounds. A puzzle never has more rounds than steps. The columns from `1 step: 1 round` to
`3 or more` count puzzles. The last four are percentages of the puzzles, the third of them of
those with 2 or more steps.

| n | Difficulty | puzzles | 1 step: 1 round | 2 steps: 1 round | 2 rounds | 3 or more steps: 1 round | 2 rounds | 3 or more | 1 step, % | 1 round, % | 1 round among 2 or more steps, % | 1 exhaustive round, % |
|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 6 | medium | 300 | 192 | 58 | 21 | 3 | 19 | 7 | 64.0 | 84.3 | 56.5 | 84.3 |
| 6 | hard | 300 | 138 | 56 | 47 | 21 | 26 | 12 | 46.0 | 71.7 | 47.5 | 71.7 |
| 6 | expert | 300 | 182 | 52 | 24 | 17 | 25 | 0 | 60.7 | 83.7 | 58.5 | 84.0 |
| 6 | master | 300 | 130 | 68 | 11 | 42 | 34 | 15 | 43.3 | 80.0 | 64.7 | 97.0 |
| 8 | medium | 300 | 149 | 30 | 55 | 8 | 26 | 32 | 49.7 | 62.3 | 25.2 | 62.3 |
| 8 | hard | 300 | 46 | 53 | 34 | 45 | 60 | 62 | 15.3 | 48.0 | 38.6 | 48.0 |
| 8 | expert | 300 | 157 | 46 | 42 | 20 | 28 | 7 | 52.3 | 74.3 | 46.2 | 81.3 |
| 8 | master | 300 | 66 | 42 | 15 | 36 | 63 | 78 | 22.0 | 48.0 | 33.3 | 76.7 |
| 10 | medium | 300 | 90 | 25 | 63 | 13 | 53 | 56 | 30.0 | 42.7 | 18.1 | 42.7 |
| 10 | hard | 300 | 22 | 29 | 13 | 36 | 92 | 108 | 7.3 | 29.0 | 23.4 | 29.0 |
| 10 | expert | 300 | 122 | 55 | 33 | 36 | 39 | 15 | 40.7 | 71.0 | 51.1 | 81.3 |
| 10 | master | 300 | 35 | 14 | 21 | 34 | 62 | 134 | 11.7 | 27.7 | 18.1 | 55.7 |
| 12 | medium | 100 | 21 | 2 | 12 | 3 | 27 | 35 | 21.0 | 26.0 | 6.3 | 26.0 |
| 12 | hard | 100 | 2 | 0 | 3 | 6 | 15 | 74 | 2.0 | 8.0 | 6.1 | 8.0 |
| 12 | expert | 100 | 21 | 17 | 3 | 21 | 20 | 18 | 21.0 | 59.0 | 48.1 | 63.0 |
| 12 | master | 100 | 10 | 9 | 1 | 8 | 13 | 59 | 10.0 | 27.0 | 18.9 | 41.0 |

## What master puzzles are made of

The puzzles of the tables of target yield that reached the difficulty, on the open and on
the automatic terrain, by the two techniques of that difficulty in their trace:

| n | Terrain | puzzles | only `what-if`, % | both, % | only `deep-what-if`, % | `what-if` steps: mean | `deep-what-if` steps: mean |
|---:|---|---:|---:|---:|---:|---:|---:|
| 6 | open | 300 | 36.0 | 30.3 | 33.7 | 1.0 | 1.3 |
| 6 | auto | 300 | 36.0 | 28.3 | 35.7 | 0.9 | 1.2 |
| 8 | open | 300 | 15.7 | 55.7 | 28.7 | 1.5 | 3.1 |
| 8 | auto | 300 | 23.0 | 48.0 | 29.0 | 1.3 | 2.3 |
| 10 | open | 300 | 7.7 | 75.0 | 17.3 | 2.3 | 4.5 |
| 10 | auto | 300 | 16.0 | 61.7 | 22.3 | 1.9 | 3.4 |
| 12 | open | 100 | 2.0 | 89.0 | 9.0 | 3.6 | 6.2 |
| 12 | auto | 100 | 12.0 | 74.0 | 14.0 | 2.7 | 4.2 |

And by the number of steps of both together, and how many rounds these steps take:

| n | Terrain | puzzles | 1 step, % | 2 | 3 | 4 | 5 or more | steps: mean, max | steps of 1 round, % | of 2 | of 3 | of 4 | puzzles with one of 4 rounds, % |
|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 6 | open | 300 | 43.0 | 25.3 | 11.7 | 9.7 | 10.3 | 2.2, 7 | 0.9 | 42.3 | 36.2 | 20.6 | 30.0 |
| 6 | auto | 300 | 43.3 | 26.3 | 18.0 | 6.0 | 6.3 | 2.1, 8 | 1.4 | 41.9 | 35.2 | 21.5 | 29.7 |
| 8 | open | 300 | 15.0 | 17.3 | 13.7 | 12.7 | 41.3 | 4.5, 15 | 1.2 | 30.8 | 40.9 | 27.1 | 50.7 |
| 8 | auto | 300 | 22.0 | 19.0 | 14.3 | 15.0 | 29.7 | 3.6, 15 | 1.6 | 35.4 | 38.8 | 24.2 | 43.3 |
| 10 | open | 300 | 5.7 | 8.7 | 9.3 | 10.3 | 66.0 | 6.8, 21 | 1.8 | 31.8 | 38.2 | 28.3 | 69.0 |
| 10 | auto | 300 | 11.7 | 11.7 | 13.3 | 12.3 | 51.0 | 5.2, 18 | 2.5 | 33.3 | 39.3 | 24.8 | 58.0 |
| 12 | open | 100 | 2.0 | 2.0 | 4.0 | 7.0 | 85.0 | 9.8, 26 | 2.4 | 34.6 | 38.4 | 24.6 | 77.0 |
| 12 | auto | 100 | 10.0 | 10.0 | 6.0 | 7.0 | 67.0 | 7.0, 23 | 2.2 | 37.1 | 37.1 | 23.7 | 54.0 |
<!-- END GENERATED -->

## Observations

The numbers are those of the tables above. A share of a half among 300 puzzles has a
standard error of 3 percentage points, among 100 puzzles one of 5, so small differences
between neighbouring cells mean nothing. Sentences that begin with *Reading* are an
interpretation.

1. **Every difficulty is within reach from size 6 up.** On the automatic terrain no call out
   of 300 for each size and difficulty (100 at size 12) missed its difficulty. The only
   cells below 100% are on 6×6 boards with black cells: expert with 95.7% on four scattered
   cells, 99.0% on rocks of four and 99.7% on two scattered cells, with 21 to 29 attempts on
   average, and master with 99.7% on four scattered cells. With more seeds some calls for a
   6×6 expert puzzle miss it on the automatic terrain too: 8 of 24,000.

2. **Expert and medium are thin on small boards.** At size 6 one board in 13 gives an expert
   puzzle, one in eight a medium one, more than one in five a master one, and one in three a
   hard one. At size 10 it is one in two or more for all of them, and expert is still the
   least. Easy never fails, since what the easy techniques solve is easy by definition.
   *Reading:* medium and expert lie between two difficulties that are easy to reach. A
   puzzle that is thinned under the cap expert often turns out hard, because it never comes
   to a count of an area.

3. **Black cells cost most at the top.** On 10×10 boards twelve scattered cells instead of
   none take medium from 80% at once to 55%, expert from 71% to 29% and master from 91% to
   38%. Rocks of as many cells cost less: 68%, 37% and 61%. *Reading:* the generator evens
   this out by trying again, so a player does not see it, except in the share of terrains: a
   call for an expert or a master puzzle is more likely to end on an open board than the
   weights of the automatic terrain say.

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

6. **Expert is one technique too.** Every expert puzzle uses `area-colours`, and without it
   none is an expert puzzle any more. Most are still solved then, by a what-if, which makes
   them master puzzles, but 0.7% are not at size 6, 6% at size 8, 13% at size 10 and 27% at
   size 12. Nearly all of them need `line-colours` as well: 89% at size 6, 92% at size 8,
   96% at size 10 and all at size 12. *Reading:* on small boards nearly every colour count
   of an area could be replaced by a supposition. On large ones the counts prove things that
   no what-if of four rounds does: at size 12, 26 of 100 master puzzles are not solved
   without them.

7. **Most master puzzles take a long what-if.** `deep-what-if` is used by 64% of them at
   size 6, 77% at size 8, 84% at size 10 and 88% at size 12, and what uses it is not solved
   without it. The others get by with short ones. The what-ifs can nearly always do the work
   of the medium techniques: only without `row-count` some master puzzles are not solved, 20
   of 1000. They cannot do that of `line-colours`: without it 1% of the master puzzles are
   not solved at size 6, 23% at size 8, 42% at size 10 and 66% at size 12.

8. **Without a target the generator drifts to both ends.** At size 6 half of the puzzles
   come out easy, from size 8 up most are master puzzles: 60%, 75% and 87% at sizes 8, 10
   and 12. Medium practically does not occur, with 15 of 300 at size 6 and none in 400 at
   sizes 10 and 12, and expert is rare, with 3 to 11%. *Reading:* thinning under a high cap
   goes on until something hard is needed. Whoever wants a medium or an expert puzzle has to
   ask for one. No puzzle of the generator is beyond the ladder, since it takes no clue away
   that the ladder needs, so there is no column for unsolved puzzles.

9. **Hard and master puzzles get grindier with the size, medium and expert ones hardly.**
   The median number of stalls at sizes 6, 8, 10 and 12 is 1, 2, 3 and 6 for hard puzzles
   and 1, 2, 3 and 5 for master ones; at size 12, 78 of 100 hard and 50 of 100 master
   puzzles have five stalls or more. For medium and expert it goes from 1 to 2. After most
   stalls the solver comes down to easy steps. From hard up, 4 to 28% of the stalls end in a
   step of a difficulty in between.

10. **One label covers a wide range, and master the widest.** At size 8 the hard puzzles
    have between 1 and 7 stalls, the expert ones between 1 and 4 and the master ones between
    1 and 10. Two in three expert puzzles and one in three master puzzles have a single one.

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
| 6 | 84 | 72 | 84 | 80 |
| 8 | 62 | 48 | 74 | 48 |
| 10 | 43 | 29 | 71 | 28 |

At size 6 that is seven in ten puzzles or more, at size 8 about half of the hard and the
master ones and more of the others. The share falls with the size, for expert puzzles the
least: at size 10 it is still seven in ten.

**How the two numbers relate.** One top step is one round, always. The other way round it
does not hold: many puzzles have two or more top steps that are all there at the first
stall. Of the puzzles with two top steps or more, so many in 100 still have a count of 1:

| n | medium | hard | expert | master |
|---:|---:|---:|---:|---:|
| 6 | 56 | 48 | 58 | 65 |
| 8 | 25 | 39 | 46 | 33 |
| 10 | 18 | 23 | 51 | 18 |

So a fifth to two thirds of what a band from two top steps up lets through are still puzzles
that need a single hard idea.

**It matters what a round is.** With exhaustive rounds, the medium and hard puzzles have a
single round exactly as often as before. Of the master puzzles many more have a single round
then, 77% at size 8 instead of 48%. Of those with several bottlenecks it is 85% at size 6,
55% at size 8, 39% at size 10 and 19% at size 12. For expert puzzles the difference is
smaller, 81% at size 8 instead of 74%. *Reading:* the puzzles that come down to one round
have several bottlenecks only because of a chain of what-ifs or of areas, one resting on the
one before it and on nothing easier in between. Whether a person takes such a chain as one
idea or as several is not something that these numbers can say.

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
| 6 | medium | 2 to 4 | 35.3 | 24.3 | 66.0 | 100.0 | 6.65, 18.30 | 2.1, 8.4 | 4.8, 17.4 |
| 6 | medium | 2 or more | 36.0 | 24.3 | 66.7 | 100.0 | 6.65, 18.13 | 2.1, 8.4 | 4.5, 16.7 |
| 6 | medium | 2 or more rounds | 15.7 | 11.7 | 37.7 | 93.3 | 6.65, 37.18 | 2.1, 8.4 | 10.7, 34.8 |
| 6 | hard | 2 to 4 | 52.7 | 65.0 | 98.3 | 100.0 | 2.77, 5.26 | 0.8, 2.6 | 1.7, 7.0 |
| 6 | hard | 2 or more | 54.0 | 66.0 | 98.7 | 100.0 | 2.77, 5.09 | 0.8, 2.6 | 1.7, 7.7 |
| 6 | hard | 2 or more rounds | 28.3 | 44.3 | 87.0 | 100.0 | 2.77, 10.40 | 0.8, 2.6 | 2.6, 15.4 |
| 6 | expert | 2 to 4 | 39.0 | 14.3 | 46.3 | 96.7 | 13.45, 30.55 | 6.7, 30.8 | 16.5, 66.0 |
| 6 | expert | 2 or more | 39.3 | 14.3 | 46.7 | 96.7 | 13.45, 30.27 | 6.7, 30.8 | 14.7, 56.6 |
| 6 | expert | 2 or more rounds | 16.3 | 7.0 | 21.0 | 67.7 | 13.45, 59.83 | 6.7, 30.8 | 40.0, 70.3 |
| 6 | master | 2 to 4 | 50.3 | 42.0 | 87.3 | 100.0 | 4.75, 10.05 | 4.0, 14.3 | 9.8, 36.9 |
| 6 | master | 2 or more | 56.7 | 47.0 | 92.3 | 100.0 | 4.75, 8.50 | 4.0, 14.3 | 9.0, 29.3 |
| 6 | master | 2 or more rounds | 20.0 | 22.7 | 58.7 | 99.3 | 4.75, 23.55 | 4.0, 14.3 | 21.0, 82.1 |
| 8 | medium | 2 to 4 | 46.3 | 73.7 | 99.3 | 100.0 | 1.97, 4.37 | 1.4, 5.4 | 3.9, 14.7 |
| 8 | medium | 2 or more | 50.3 | 77.0 | 99.7 | 100.0 | 1.97, 4.01 | 1.4, 5.4 | 3.7, 13.9 |
| 8 | medium | 2 or more rounds | 37.7 | 66.3 | 98.0 | 100.0 | 1.97, 5.35 | 1.4, 5.4 | 4.5, 17.7 |
| 8 | hard | 2 to 4 | 66.0 | 96.7 | 100.0 | 100.0 | 1.25, 1.92 | 1.4, 3.2 | 2.1, 8.8 |
| 8 | hard | 2 or more | 84.7 | 99.7 | 100.0 | 100.0 | 1.25, 1.46 | 1.4, 3.2 | 1.9, 6.8 |
| 8 | hard | 2 or more rounds | 52.0 | 93.7 | 100.0 | 100.0 | 1.25, 2.29 | 1.4, 3.2 | 2.6, 9.1 |
| 8 | expert | 2 to 4 | 45.0 | 49.3 | 93.7 | 100.0 | 3.35, 7.81 | 8.6, 28.3 | 19.6, 77.8 |
| 8 | expert | 2 or more | 47.7 | 51.3 | 95.3 | 100.0 | 3.35, 7.32 | 8.6, 28.3 | 17.8, 61.5 |
| 8 | expert | 2 or more rounds | 25.7 | 28.0 | 73.0 | 100.0 | 3.35, 16.39 | 8.6, 28.3 | 40.1, 157.1 |
| 8 | master | 2 to 4 | 48.3 | 79.7 | 100.0 | 100.0 | 1.70, 3.71 | 8.9, 20.4 | 21.9, 81.5 |
| 8 | master | 2 or more | 78.0 | 94.7 | 100.0 | 100.0 | 1.70, 2.16 | 8.9, 20.4 | 22.4, 54.0 |
| 8 | master | 2 or more rounds | 52.0 | 81.7 | 100.0 | 100.0 | 1.70, 3.39 | 8.9, 20.4 | 20.2, 56.4 |
| 10 | medium | 2 to 4 | 62.3 | 93.7 | 100.0 | 100.0 | 1.45, 2.49 | 3.6, 9.8 | 6.6, 22.6 |
| 10 | medium | 2 or more | 70.0 | 95.3 | 100.0 | 100.0 | 1.45, 2.16 | 3.6, 9.8 | 6.4, 18.4 |
| 10 | medium | 2 or more rounds | 57.3 | 92.7 | 100.0 | 100.0 | 1.45, 2.61 | 3.6, 9.8 | 6.6, 21.9 |
| 10 | hard | 3 to 6 | 61.0 | 99.3 | 100.0 | 100.0 | 1.04, 1.64 | 4.1, 8.3 | 6.8, 18.5 |
| 10 | hard | 2 or more | 92.7 | 100.0 | 100.0 | 100.0 | 1.04, 1.12 | 4.1, 8.3 | 4.5, 9.0 |
| 10 | hard | 2 or more rounds | 71.0 | 99.3 | 100.0 | 100.0 | 1.04, 1.48 | 4.1, 8.3 | 5.9, 14.6 |
| 10 | expert | 2 to 4 | 51.0 | 79.3 | 99.7 | 100.0 | 1.97, 3.75 | 19.6, 45.4 | 32.0, 99.5 |
| 10 | expert | 2 or more | 59.3 | 84.0 | 99.7 | 100.0 | 1.97, 3.33 | 19.6, 45.4 | 28.3, 83.1 |
| 10 | expert | 2 or more rounds | 29.0 | 51.0 | 97.3 | 100.0 | 1.97, 7.15 | 19.6, 45.4 | 56.9, 183.8 |
| 10 | master | 3 to 6 | 45.7 | 82.0 | 100.0 | 100.0 | 1.35, 3.33 | 25.3, 55.8 | 63.7, 263.4 |
| 10 | master | 2 or more | 88.3 | 99.0 | 100.0 | 100.0 | 1.35, 1.53 | 25.3, 55.8 | 43.3, 85.7 |
| 10 | master | 2 or more rounds | 72.3 | 97.0 | 100.0 | 100.0 | 1.35, 1.90 | 25.3, 55.8 | 41.4, 100.6 |
<!-- END GENERATED -->

- Two top steps or more cost up to 2.2 times the attempts at sizes 8 and 10, and 1.8 to 2.7
  times as many at size 6. Every seed still gets there within 100 attempts, but for 3% of
  those for an expert puzzle of size 6. With 5000 seeds it is 5% of them, and 0.5% of those
  for a medium puzzle of that size (`bands -n 6 --seeds 5000 --filter steps`).
- The proposed band costs more than that where many puzzles are above its upper end: up to
  2.2 times the attempts, for master puzzles of size 10. For medium and expert puzzles it is
  about the same.
- A bottleneck count of two or more costs about as much as the proposed band for medium and
  hard puzzles of sizes 8 and 10, less for master ones and about twice as much for expert
  ones. **At size 6 it is expensive**: 24 to 60 attempts on average for medium, expert and
  master, and a third of the seeds for expert and 7% of those for medium find no such puzzle
  in 100 attempts. In time the median call still takes some 10 to 40 ms.

**What it would take to filter by the count.** The generator cannot do it, because
`logic::bottleneck` of the solver is behind the feature `analysis-hooks`. The module
`logic/bottleneck.rs` would have to leave the feature: `compute_bottlenecks` with its two
result types, and `Sweep` if exhaustive rounds are to be offered too. It uses nothing else
from behind the feature, only the closure of `solvable` and the lists of steps of
`all_steps`. `Params` would need to say which number its band is about, and the bands to
propose would have to be chosen anew, per size: the count is lower than the number of top
steps. A call with this filter takes no longer per attempt than one with a band. As long as
the filter is off by default, no seed gives another puzzle.

## Where master begins

**At the first supposition.** Up to expert every step can be read off the board as it is. A
what-if puts a mark on trial and follows it until a rule breaks. That is another way of
thinking, and not every player likes it. Whether a short one still fits in the head depends
on the person, and the rounds only say how far the solver had to follow it. So neither the
length of the what-ifs nor their number has a part in the difficulty: one short what-if
makes a master puzzle.

**Expert.** Nearly all of these puzzles are hard ones in which some areas have to be counted
as well. Most of these areas are small: half of them have six cells or fewer, and four in
five are rectangles. The median number of `area-colours` steps is 1 at sizes 6 and 8, 2 at
size 10 and 2 to 3 at size 12.

**Master.** The numbers are in the tables of the section [What master puzzles are made
of](#what-master-puzzles-are-made-of). Short what-ifs are enough for 36% of these puzzles at
size 6, 23% at size 8 and 16% at size 10 on the automatic terrain, and for 36%, 16% and 8%
on open boards. All the others have a long one. The number of what-ifs grows with the size:
2.1, 3.6 and 5.2 on average at sizes 6, 8 and 10, more on open boards (2.2, 4.5 and 6.8). A
single one is enough for 43% of the master puzzles at size 6, 22% at size 8 and 12% at size
10. Five or more take 6%, 30% and 51%. The rounds depend little on size and terrain:
from size 8 up about a third of the steps take two rounds, two in five take three and a
quarter take four. One round is rare. Because larger puzzles have more of them, more puzzles
have at least one of four rounds: 30%, 43% and 58%.

*Reading:* master is the widest difficulty. It reaches from a puzzle with one short
supposition to one with 26, and it is their number that varies, more than their length.
Who wants to show that to a player can give the number of what-ifs beside the difficulty.

## What these numbers do not say

- **None of it has been held against players.** Which puzzle feels harder is an open
  question. Stalls, top steps and rounds are three candidates for a grade inside a
  difficulty, no more.
- **They count what there is to be found, not how hard it is to find.** Width is the only
  hint: a round of width 1 leaves one step on the whole board. Such rounds are the rule for
  medium puzzles (49 to 65% of the rounds), less common for expert ones (23 to 46%) and rare
  for master ones (7 to 12%), where there is mostly another step to take if one is
  overlooked.
- **They cannot be compared between sizes.** A bottleneck count of 2 is above the usual at
  size 6 and below it at size 12, at least for hard puzzles. A grade would have to be
  relative to size and difficulty.
- **They cannot be compared between difficulties either.** A round is one of the top tier,
  whatever that is. That hard and master puzzles of size 8 have about as many rounds does
  not make them alike.
- **A long stall counts as smooth.** The ranking puts one unbroken burst of top steps at the
  smooth end: the master puzzle of size 8 with the seed 288 has one stall of six steps and
  ranks behind every puzzle with two stalls of one step each.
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
cargo run --release -p zebra-loop-analysis -- technique-necessity -n 8 --difficulty master --samples 300 --disable deep-what-if
cargo run --release -p zebra-loop-analysis -- batch-difficulty -n 8 --seeds 300
```

The report was made with its defaults: sizes 6, 8, 10 and 12, seeds 0 to 299 for each size,
difficulty and terrain, 0 to 99 for size 12, and at most 100 attempts for each seed. It
takes 8 to 15 minutes on one core. A test repeats it and compares every byte, and the table
of costs without its times:

```bash
cargo test --release -p zebra-loop-analysis --test document -- --ignored
```
