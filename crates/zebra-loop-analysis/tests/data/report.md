## Target yield

Automatic terrain, 12 seeds for each
size and difficulty, at most 100 attempts. Each cell shows `reached / at once / attempts`: the
percentage of seeds that reached the difficulty exactly, the percentage that did with the
first board, and the mean number of attempts, failed calls included.

| n | easy | medium | hard | expert | master |
|---:|---:|---:|---:|---:|---:|
| 6 | 100.0 / 100.0 / 1.0 | 100.0 / 16.7 / 8.2 | 100.0 / 16.7 / 3.1 | 100.0 / 0.0 / 5.1 | 100.0 / 8.3 / 8.1 |
| 8 | 100.0 / 100.0 / 1.0 | 100.0 / 66.7 / 1.6 | 100.0 / 66.7 / 1.5 | 100.0 / 58.3 / 2.1 | 100.0 / 41.7 / 2.2 |

### By terrain

The same for each terrain that the automatic one chooses from, with as many seeds for each
cell.

| n | Terrain | easy | medium | hard | expert | master |
|---:|---|---:|---:|---:|---:|---:|
| 6 | open | 100.0 / 100.0 / 1.0 | 100.0 / 33.3 / 3.4 | 100.0 / 33.3 / 2.4 | 100.0 / 0.0 / 6.7 | 100.0 / 25.0 / 4.8 |
| 6 | scattered-2 | 100.0 / 100.0 / 1.0 | 100.0 / 50.0 / 3.8 | 100.0 / 41.7 / 1.8 | 100.0 / 25.0 / 5.8 | 100.0 / 8.3 / 10.2 |
| 6 | scattered-4 | 100.0 / 100.0 / 1.0 | 100.0 / 8.3 / 12.9 | 100.0 / 16.7 / 5.8 | 100.0 / 0.0 / 9.1 | 91.7 / 0.0 / 31.4 |
| 6 | rocks-4 | 100.0 / 100.0 / 1.0 | 100.0 / 0.0 / 6.3 | 100.0 / 25.0 / 3.4 | 100.0 / 8.3 / 6.2 | 100.0 / 16.7 / 16.1 |
| 8 | open | 100.0 / 100.0 / 1.0 | 100.0 / 66.7 / 1.7 | 100.0 / 91.7 / 1.1 | 100.0 / 75.0 / 1.7 | 100.0 / 75.0 / 1.2 |
| 8 | scattered-2 | 100.0 / 100.0 / 1.0 | 100.0 / 75.0 / 1.6 | 100.0 / 91.7 / 1.2 | 100.0 / 25.0 / 2.2 | 100.0 / 50.0 / 2.2 |
| 8 | scattered-4 | 100.0 / 100.0 / 1.0 | 100.0 / 25.0 / 2.4 | 100.0 / 83.3 / 1.2 | 100.0 / 58.3 / 2.7 | 100.0 / 25.0 / 3.2 |
| 8 | rocks-4 | 100.0 / 100.0 / 1.0 | 100.0 / 33.3 / 2.5 | 100.0 / 91.7 / 1.2 | 100.0 / 33.3 / 2.3 | 100.0 / 33.3 / 2.2 |
| 8 | rocks-6 | 100.0 / 100.0 / 1.0 | 100.0 / 33.3 / 2.8 | 100.0 / 83.3 / 1.2 | 100.0 / 58.3 / 2.1 | 100.0 / 33.3 / 2.7 |

## Technique necessity

The puzzles of the table of target yield that reached the difficulty (automatic terrain),
solved again with techniques switched off. Each cell shows `used / harder / unsolvable`:
how many puzzles have a step of a technique that is switched off in their trace, how many
are still solved but take a harder technique, and how many are not solved any more.

### Without `row-count`

| n | medium | hard | expert | master |
|---:|---:|---:|---:|---:|
| 6 | 3 / 2 / 0 | 2 / 1 / 0 | 1 / 1 / 0 | 0 / 0 / 0 |
| 8 | 8 / 8 / 0 | 6 / 2 / 0 | 3 / 0 / 0 | 3 / 0 / 0 |

### Without `ways-through`

| n | medium | hard | expert | master |
|---:|---:|---:|---:|---:|
| 6 | 10 / 10 / 0 | 7 / 2 / 0 | 7 / 0 / 0 | 8 / 0 / 0 |
| 8 | 8 / 7 / 0 | 9 / 3 / 0 | 11 / 0 / 0 | 5 / 0 / 0 |

### Without `two-ways-in`

| n | medium | hard | expert | master |
|---:|---:|---:|---:|---:|
| 6 | 0 / 0 / 0 | 1 / 1 / 0 | 1 / 0 / 0 | 2 / 0 / 0 |
| 8 | 3 / 3 / 0 | 3 / 3 / 0 | 5 / 0 / 0 | 3 / 0 / 0 |

### Without `line-colours`

| n | medium | hard | expert | master |
|---:|---:|---:|---:|---:|
| 6 | 0 / 0 / 0 | 12 / 12 / 0 | 11 / 3 / 0 | 11 / 0 / 1 |
| 8 | 0 / 0 / 0 | 12 / 11 / 1 | 12 / 6 / 1 | 12 / 0 / 6 |

### Without `area-colours`

| n | medium | hard | expert | master |
|---:|---:|---:|---:|---:|
| 6 | 0 / 0 / 0 | 0 / 0 / 0 | 7 / 2 / 0 | 6 / 0 / 0 |
| 8 | 0 / 0 / 0 | 0 / 0 / 0 | 12 / 1 / 0 | 10 / 0 / 0 |

### Without `what-if`

| n | medium | hard | expert | master |
|---:|---:|---:|---:|---:|
| 6 | 0 / 0 / 0 | 0 / 0 / 0 | 8 / 8 / 0 | 8 / 0 / 0 |
| 8 | 0 / 0 / 0 | 0 / 0 / 0 | 8 / 8 / 0 | 8 / 0 / 0 |

### Without `area-colours` and `what-if`

| n | medium | hard | expert | master |
|---:|---:|---:|---:|---:|
| 6 | 0 / 0 / 0 | 0 / 0 / 0 | 12 / 12 / 0 | 10 / 0 / 0 |
| 8 | 0 / 0 / 0 | 0 / 0 / 0 | 12 / 12 / 0 | 11 / 0 / 0 |

### Without `deep-what-if`

| n | medium | hard | expert | master |
|---:|---:|---:|---:|---:|
| 6 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 12 / 0 / 12 |
| 8 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 12 / 0 / 12 |

## Batch results

Puzzles for which no difficulty was asked: the first board of each seed, thinned under the
whole ladder. Automatic terrain, 12 seeds
for each size. The columns easy to master count puzzles.

| n | puzzles | easy | medium | hard | expert | master | walls: median | counts: median |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 6 | 12 | 9 | 0 | 2 | 0 | 1 | 0 | 3 |
| 8 | 12 | 1 | 0 | 3 | 3 | 5 | 1 | 9 |

## Technique usage

The steps of each technique in these puzzles, all together:

| Technique | n=6 | n=8 |
|---|---:|---:|
| `full-cell` | 129 | 233 |
| `two-open-sides` | 221 | 415 |
| `no-early-loop` | 40 | 55 |
| `line-count` | 37 | 60 |
| `row-count` | 0 | 5 |
| `ways-through` | 3 | 15 |
| `two-ways-in` | 1 | 5 |
| `line-colours` | 4 | 32 |
| `area-colours` | 1 | 15 |
| `what-if` | 3 | 7 |
| `deep-what-if` | 3 | 16 |

The puzzles in which it has a step:

| Technique | n=6 | n=8 |
|---|---:|---:|
| `full-cell` | 12 | 12 |
| `two-open-sides` | 12 | 12 |
| `no-early-loop` | 11 | 11 |
| `line-count` | 12 | 12 |
| `row-count` | 0 | 4 |
| `ways-through` | 2 | 8 |
| `two-ways-in` | 1 | 5 |
| `line-colours` | 3 | 11 |
| `area-colours` | 1 | 7 |
| `what-if` | 1 | 5 |
| `deep-what-if` | 1 | 5 |

## Difficulty texture

The puzzles of the table of target yield that reached the difficulty (automatic terrain).
The columns from 1 stall to 5 or more count puzzles; *mid reliefs* are the stalls after which
the solver came down to a difficulty between easy and the top tier.

| n | Difficulty | puzzles | stalls: min, median, max | 1 stall | 2 | 3 | 4 | 5 or more | top steps: median | longest stall: median | mid reliefs, % |
|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 6 | medium | 12 | 1, 1, 1 | 12 | 0 | 0 | 0 | 0 | 1 | 1 | 0 |
| 6 | hard | 12 | 1, 1, 2 | 7 | 5 | 0 | 0 | 0 | 2 | 2 | 12 |
| 6 | expert | 12 | 1, 1, 3 | 7 | 2 | 3 | 0 | 0 | 2 | 1 | 5 |
| 6 | master | 12 | 1, 2, 4 | 6 | 3 | 2 | 1 | 0 | 2 | 1 | 14 |
| 8 | medium | 12 | 1, 2, 3 | 5 | 6 | 1 | 0 | 0 | 2 | 1 | 0 |
| 8 | hard | 12 | 1, 2, 4 | 3 | 4 | 4 | 1 | 0 | 3 | 2 | 0 |
| 8 | expert | 12 | 1, 2, 4 | 5 | 2 | 1 | 4 | 0 | 4 | 2 | 11 |
| 8 | master | 12 | 1, 3, 5 | 4 | 2 | 2 | 2 | 2 | 3 | 1 | 12 |

The puzzles at both ends for size 8, by stalls, then top steps, then longest stall:

### medium

**Grindiest 10** of 12:

| seed | stalls | top steps | longest stall |
|---:|---:|---:|---:|
| 11 | 3 | 6 | 2 |
| 10 | 2 | 4 | 2 |
| 5 | 2 | 3 | 2 |
| 3 | 2 | 2 | 1 |
| 4 | 2 | 2 | 1 |
| 6 | 2 | 2 | 1 |
| 8 | 2 | 2 | 1 |
| 0 | 1 | 1 | 1 |
| 1 | 1 | 1 | 1 |
| 2 | 1 | 1 | 1 |

**Smoothest 10** of 12:

| seed | stalls | top steps | longest stall |
|---:|---:|---:|---:|
| 9 | 1 | 1 | 1 |
| 7 | 1 | 1 | 1 |
| 2 | 1 | 1 | 1 |
| 1 | 1 | 1 | 1 |
| 0 | 1 | 1 | 1 |
| 8 | 2 | 2 | 1 |
| 6 | 2 | 2 | 1 |
| 4 | 2 | 2 | 1 |
| 3 | 2 | 2 | 1 |
| 5 | 2 | 3 | 2 |

### hard

**Grindiest 10** of 12:

| seed | stalls | top steps | longest stall |
|---:|---:|---:|---:|
| 8 | 4 | 5 | 2 |
| 3 | 3 | 5 | 2 |
| 0 | 3 | 4 | 2 |
| 1 | 3 | 4 | 2 |
| 7 | 3 | 3 | 1 |
| 11 | 2 | 5 | 3 |
| 4 | 2 | 2 | 1 |
| 5 | 2 | 2 | 1 |
| 6 | 2 | 2 | 1 |
| 2 | 1 | 2 | 2 |

**Smoothest 10** of 12:

| seed | stalls | top steps | longest stall |
|---:|---:|---:|---:|
| 10 | 1 | 1 | 1 |
| 9 | 1 | 1 | 1 |
| 2 | 1 | 2 | 2 |
| 6 | 2 | 2 | 1 |
| 5 | 2 | 2 | 1 |
| 4 | 2 | 2 | 1 |
| 11 | 2 | 5 | 3 |
| 7 | 3 | 3 | 1 |
| 1 | 3 | 4 | 2 |
| 0 | 3 | 4 | 2 |

### expert

**Grindiest 10** of 12:

| seed | stalls | top steps | longest stall |
|---:|---:|---:|---:|
| 3 | 4 | 5 | 2 |
| 6 | 4 | 5 | 2 |
| 9 | 4 | 5 | 2 |
| 5 | 4 | 4 | 1 |
| 8 | 3 | 4 | 2 |
| 7 | 2 | 4 | 3 |
| 4 | 2 | 3 | 2 |
| 10 | 1 | 2 | 2 |
| 0 | 1 | 1 | 1 |
| 1 | 1 | 1 | 1 |

**Smoothest 10** of 12:

| seed | stalls | top steps | longest stall |
|---:|---:|---:|---:|
| 11 | 1 | 1 | 1 |
| 2 | 1 | 1 | 1 |
| 1 | 1 | 1 | 1 |
| 0 | 1 | 1 | 1 |
| 10 | 1 | 2 | 2 |
| 4 | 2 | 3 | 2 |
| 7 | 2 | 4 | 3 |
| 8 | 3 | 4 | 2 |
| 5 | 4 | 4 | 1 |
| 9 | 4 | 5 | 2 |

### master

**Grindiest 10** of 12:

| seed | stalls | top steps | longest stall |
|---:|---:|---:|---:|
| 4 | 5 | 6 | 2 |
| 7 | 5 | 5 | 1 |
| 5 | 4 | 5 | 2 |
| 8 | 4 | 4 | 1 |
| 6 | 3 | 3 | 1 |
| 9 | 3 | 3 | 1 |
| 0 | 2 | 2 | 1 |
| 2 | 2 | 2 | 1 |
| 11 | 1 | 2 | 2 |
| 1 | 1 | 1 | 1 |

**Smoothest 10** of 12:

| seed | stalls | top steps | longest stall |
|---:|---:|---:|---:|
| 10 | 1 | 1 | 1 |
| 3 | 1 | 1 | 1 |
| 1 | 1 | 1 | 1 |
| 11 | 1 | 2 | 2 |
| 2 | 2 | 2 | 1 |
| 0 | 2 | 2 | 1 |
| 9 | 3 | 3 | 1 |
| 6 | 3 | 3 | 1 |
| 8 | 4 | 4 | 1 |
| 5 | 4 | 5 | 2 |

## Bottleneck count

The same puzzles. The columns from count 1 to 5 or more count puzzles; the widths and
cascades are those of all their rounds.

| n | Difficulty | puzzles | count 1 | 2 | 3 | 4 | 5 or more | median, max | width: quartiles | width 1, % | cascade: quartiles | cascade 0, % |
|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 6 | medium | 12 | 11 | 1 | 0 | 0 | 0 | 1, 2 | 1 1 2 | 61.5 | 18 25 32 | 7.7 |
| 6 | hard | 12 | 9 | 3 | 0 | 0 | 0 | 1, 2 | 1 2 3 | 40.0 | 12 21 29 | 0.0 |
| 6 | expert | 12 | 9 | 1 | 2 | 0 | 0 | 1, 3 | 2 3 5 | 23.5 | 6 14 20 | 0.0 |
| 6 | master | 12 | 7 | 3 | 2 | 0 | 0 | 1, 3 | 3 4 8 | 10.5 | 2 12 23 | 10.5 |
| 8 | medium | 12 | 8 | 3 | 1 | 0 | 0 | 1, 3 | 1 1 2 | 52.9 | 18 28 51 | 0.0 |
| 8 | hard | 12 | 7 | 3 | 2 | 0 | 0 | 1, 3 | 1 2 3 | 26.3 | 21 34 58 | 0.0 |
| 8 | expert | 12 | 4 | 4 | 2 | 2 | 0 | 2, 4 | 1 3 6 | 30.8 | 2 14 33 | 7.7 |
| 8 | master | 12 | 6 | 1 | 1 | 4 | 0 | 2, 4 | 1 3 5 | 25.9 | 2 7 33 | 14.8 |

## Puzzles with a single bottleneck

The same puzzles again, by the top-tier steps of the trace and by the bottleneck count, its
rounds. A puzzle never has more rounds than steps. The columns from `1 step: 1 round` to
`3 or more` count puzzles. The last four are percentages of the puzzles, the third of them of
those with 2 or more steps.

| n | Difficulty | puzzles | 1 step: 1 round | 2 steps: 1 round | 2 rounds | 3 or more steps: 1 round | 2 rounds | 3 or more | 1 step, % | 1 round, % | 1 round among 2 or more steps, % | 1 exhaustive round, % |
|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 6 | medium | 12 | 9 | 2 | 0 | 0 | 1 | 0 | 75.0 | 91.7 | 66.7 | 91.7 |
| 6 | hard | 12 | 3 | 3 | 1 | 3 | 2 | 0 | 25.0 | 75.0 | 66.7 | 75.0 |
| 6 | expert | 12 | 4 | 4 | 0 | 1 | 1 | 2 | 33.3 | 75.0 | 62.5 | 100.0 |
| 6 | master | 12 | 5 | 2 | 0 | 0 | 3 | 2 | 41.7 | 58.3 | 28.6 | 100.0 |
| 8 | medium | 12 | 5 | 2 | 2 | 1 | 1 | 1 | 41.7 | 66.7 | 42.9 | 66.7 |
| 8 | hard | 12 | 2 | 3 | 1 | 2 | 2 | 2 | 16.7 | 58.3 | 50.0 | 58.3 |
| 8 | expert | 12 | 4 | 0 | 1 | 0 | 3 | 4 | 33.3 | 33.3 | 0.0 | 83.3 |
| 8 | master | 12 | 3 | 2 | 1 | 1 | 0 | 5 | 25.0 | 50.0 | 33.3 | 66.7 |

## What expert and master puzzles are made of

The puzzles of the tables of target yield that reached the difficulty, on the open and on
the automatic terrain. Expert puzzles by the techniques of that difficulty in their trace:

| n | Terrain | puzzles | only `area-colours`, % | both, % | only `what-if`, % | `area-colours` steps: mean | `what-if` steps: mean |
|---:|---|---:|---:|---:|---:|---:|---:|
| 6 | open | 12 | 33.3 | 58.3 | 8.3 | 1.2 | 0.8 |
| 6 | auto | 12 | 33.3 | 25.0 | 41.7 | 0.8 | 1.3 |
| 8 | open | 12 | 16.7 | 66.7 | 16.7 | 2.0 | 1.8 |
| 8 | auto | 12 | 33.3 | 66.7 | 0.0 | 1.8 | 1.2 |

Master puzzles by the number of `deep-what-if` steps in their trace, and how many rounds
these steps take:

| n | Terrain | puzzles | 1 step, % | 2 | 3 | 4 | 5 or more | steps: mean, max | steps of 3 rounds, % | of 4 rounds, % | puzzles with one of 4 rounds, % |
|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 6 | open | 12 | 16.7 | 50.0 | 25.0 | 8.3 | 0.0 | 2.2, 4 | 70.4 | 29.6 | 50.0 |
| 6 | auto | 12 | 41.7 | 16.7 | 33.3 | 0.0 | 8.3 | 2.2, 5 | 61.5 | 38.5 | 41.7 |
| 8 | open | 12 | 16.7 | 25.0 | 16.7 | 0.0 | 41.7 | 3.8, 8 | 62.2 | 37.8 | 41.7 |
| 8 | auto | 12 | 25.0 | 25.0 | 16.7 | 8.3 | 25.0 | 2.9, 6 | 45.7 | 54.3 | 50.0 |
