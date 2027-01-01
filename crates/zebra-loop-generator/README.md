# zebra-loop-generator

Zebra Loop puzzles of a chosen difficulty from a seed. Every puzzle has exactly one
solution, a person can reach it with the techniques of the difficulty, and no wall or
count is there to spare.

```rust
use zebra_loop_core::Difficulty;
use zebra_loop_generator::{Params, generate};
use zebra_loop_solver::exact::unique_solution;

let found = generate(8, 42, Some(Difficulty::Hard), &Params::default()).unwrap();

assert_eq!(found.difficulty, Difficulty::Hard);
assert!(found.exact);
assert_eq!(unique_solution(&found.puzzle), Ok(found.solution));
println!("{}", found.puzzle);
```

| Item | Description |
|---|---|
| `generate(n, seed, difficulty, &params)` | A puzzle of size `n` in `SIZES` (4 to 12). Without a difficulty, whatever the first board gives under the whole ladder. |
| `Generated` | The puzzle, its solution, its difficulty, whether that is the one asked for (`exact`), and how many attempts were made. |
| `Params` | The terrain (`Auto`), the most attempts (100) and a [band](#how-even-a-difficulty-is) (none), with their defaults. |
| `Terrain` | Which cells are black: `Auto`, `Open`, `Scattered(k)` or `Rocks(k)`. `FromStr` reads what `Display` writes and nothing else: `auto`, `open`, `scattered-4`, `rocks-6`. |
| `GenerateError` | A size, a number of attempts or a terrain that gives no puzzle. |
| `full_clues`, `thin` | Two steps of the method, for programs that measure it. |
| `bottlenecks`, `proposed_band` | How hard a puzzle is inside its difficulty, in [steps, not in rounds](#how-even-a-difficulty-is). |
| `GENERATOR_VERSION` | Goes up whenever a seed would give another puzzle. |

A difficulty that no attempt gives is not an error: the hardest puzzle found comes back
with `exact` false. If the terrain is so crowded that an attempt finds no board with a
loop, the call ends there and returns the hardest puzzle found before; only if the first
attempt does, there is none to return, and the error is `NoLoop`. `exact` speaks of the
difficulty only: with a [band](#how-even-a-difficulty-is) it can be true in both cases, for
a puzzle outside the band.

A program that hands out puzzles by their seeds should know [what seeds
share](#what-seeds-share), and what a [version](#versions) is before it stores one.

## Method

Each attempt has a random number generator of its own, `Rng64::new(sub_seed(seed,
attempt))` with attempts from 0, and does this:

1. **Terrain.** Black cells are drawn until they leave a loop. An attempt that gives up on
   that, after 10,000 sets or because the sampler has none, is the last one of the call:
   the others would [cost](#crowded-terrain) as much again. It is counted in `attempts`.
2. **Solution.** One loop is drawn uniformly from all loops of that board, with the
   `LoopTable` of [`zebra-loop-sampler`](../zebra-loop-sampler/README.md).
3. **All clues.** The count of every grid line, and a wall on every side between two open
   cells that the loop does not cross.
4. **Thinning.** Each clue is tried once and left out if the techniques up to the *cap*
   still solve the puzzle: the walls in a random order, then the counts in a random
   order. The walls go first so that the numbers carry the puzzle. The cap is the
   difficulty asked for, or the top of the ladder.
5. **Rating.** If the puzzle turns out to be easier than asked for, the next attempt
   starts, with a new board. After the last attempt the hardest puzzle is returned, the
   first one among equals.

Why the result is what it is said to be:

- **Solvable and unique.** With all clues in place every side that the loop does not
  cross is known, and the easy techniques solve the puzzle. A clue only goes if the
  puzzle stays solvable. The techniques of
  [`zebra-loop-solver`](../zebra-loop-solver/README.md) are sound, so a puzzle that they
  solve has one solution. No search is needed for that, and none is run.
- **Minimal.** The techniques are monotone: with fewer clues they never reach more. A clue
  that could not go when it was tried could not go later either, when there were fewer
  clues around it. So one try for each is enough, and no single wall or count of the
  result can be left out at the cap.

A call is a pure function of its arguments. Everything random comes from `Rng64`, the
arithmetic is integer arithmetic, and no hash table is involved, so a seed gives the same
puzzle on every platform. The order of the random draws is documented at
`Terrain::choose`, `Terrain::candidate` and `thin`.

## Terrain

A loop visits as many dark as light cells, so the number of black cells is even on a
board of even size and odd on one of odd size. A number that does not fit is an error;
it is not rounded.

| Terrain | Black cells |
|---|---|
| `Open` | None; one on a board of odd size, as `Scattered(1)`. |
| `Scattered(k)` | `k` cells, every set that leaves a loop equally likely (`sample_black`). |
| `Rocks(k)` | `k` cells grown as clusters. The first is drawn from the whole board. Each further one is too, 15 times in 100; otherwise it is a random neighbour of a random black cell. |
| `Auto` | One of a list for the size, by the first draw of each attempt. |

The lists of `Auto`, with weights:

| n | Terrains |
|---:|---|
| 4 | 3 open, 1 scattered-2 |
| 5 | 2 open, 1 scattered-3, 1 rocks-5 |
| 6 | 2 open, 2 scattered-2, 1 scattered-4, 1 rocks-4 |
| 7 | 2 open, 2 scattered-3, 1 scattered-5, 1 rocks-3, 1 rocks-5 |
| 8 | 2 open, 2 scattered-2, 1 scattered-4, 2 rocks-4, 1 rocks-6 |
| 9 | 1 open, 2 scattered-3, 1 scattered-7, 2 rocks-5, 1 rocks-9 |
| 10 | 1 open, 2 scattered-4, 1 scattered-8, 1 scattered-12, 2 rocks-6, 1 rocks-12 |
| 11 | 1 open, 2 scattered-5, 1 scattered-9, 1 scattered-13, 2 rocks-7, 1 rocks-13 |
| 12 | 1 open, 2 scattered-6, 1 scattered-12, 1 scattered-16, 2 rocks-8, 1 rocks-16 |

They were chosen from the tables below: as many kinds of board as possible, as long as
the difficulties easy, medium and hard come up within 5 attempts for 95 of 100 seeds. Of
these, medium is the one that is hard to get: a puzzle that is thinned under the cap
medium often turns out easy. Expert is harder to get, for the same reason: under its cap
many puzzles turn out hard. With the same lists it meets the aim from size 10 up, and has
82.5% at size 8 and 92.5% at size 9. Master meets it from size 8 up.

- Black cells cost yield, and scattered ones cost more than rocks. On 8×8 boards 57% of
  the first attempts are medium without black cells, 28% with 8 scattered ones and 37%
  with rocks of 8. From size 9 up there is room for everything on the lists.
- They also take the place of clues. 16 scattered cells on a 10×10 board leave a third of
  the grid lines with a number and no walls; rocks of 16 leave half of the numbers, an
  open board two thirds of them and 11 walls.
- **On 6×6 and 7×7 boards the aim cannot be met for medium by any terrain**: open 6×6
  boards are the best of all with 19% of the attempts, which makes 56% within 5. An
  attempt takes a fraction of a millisecond there, so the lists go for variety and
  `max_attempts` is 100. For hard puzzles an open 6×6 board alone would meet the aim
  (98%); the list gives 91%.
- 4×4 boards gave no medium puzzle in 25 000 attempts and few hard ones, and in 20 000
  attempts each no expert and no master puzzle. One call in 50 for a hard 4×4 puzzle ends
  without one. On 5×5 boards 4 attempts in 100 give a master puzzle, and fewer than one in
  100 an expert puzzle: more than half of the calls for an expert puzzle end without one,
  one in 100 of those for a master puzzle and one in 700 of those for a medium one.
- **On 6×6 and 7×7 boards expert and master puzzles miss the aim** too. No terrain meets it
  on 6×6 boards: open ones are the best again, with 52% and 91% within 5. None meets it for
  expert puzzles on 8×8 boards either, where open ones have 92%. `max_attempts` makes up for
  it: every call for the table of the [cost](#cost) gave the difficulty that was asked for,
  from size 6 up. Only expert puzzles of size 6 are so rare that a call can still end
  without one: 8 of the seeds 0 to 23 999 do, and give a hard puzzle.
- For expert and master puzzles black cells cost more yield than for the others, most of
  all scattered ones.

The last point in numbers. Each entry has the percentages of 200 seeds that gave an exact
puzzle at once and within 5 attempts. They come from the command `terrains` of
[`zebra-loop-analysis`](../zebra-loop-analysis/README.md), as the tables below, run for these
sizes and difficulties:

| Terrain | 6 expert | 6 master | 8 expert | 8 master | 10 expert | 10 master |
|---|---:|---:|---:|---:|---:|---:|
| open | 16.0, 51.5 | 36.0, 90.5 | 44.0, 92.0 | 78.0, 100.0 | 72.5, 100.0 | 92.0, 100.0 |
| scattered-2 | 7.0, 27.5 | 17.0, 57.0 | 25.5, 80.5 | 52.0, 98.5 | 66.5, 98.5 | 90.5, 100.0 |
| scattered-4 | 2.0, 17.5 | 4.5, 25.5 | 18.5, 70.5 | 36.0, 93.0 | 47.5, 97.5 | 73.5, 100.0 |
| scattered-6 | 0.5, 6.0 | 2.0, 10.0 | 12.0, 54.5 | 21.5, 75.5 | 50.0, 94.5 | 61.5, 100.0 |
| scattered-8 |  |  | 16.0, 54.5 | 17.5, 55.5 | 34.5, 90.5 | 55.5, 99.0 |
| scattered-10 |  |  | 6.5, 33.5 | 13.5, 44.0 | 31.0, 85.0 | 48.5, 96.0 |
| scattered-12 |  |  |  |  | 31.0, 82.0 | 36.0, 89.0 |
| scattered-14 |  |  |  |  | 23.5, 77.0 | 24.0, 77.5 |
| scattered-16 |  |  |  |  | 21.0, 63.5 | 25.0, 66.5 |
| rocks-2 | 6.5, 30.5 | 19.5, 67.0 | 32.0, 90.0 | 63.0, 100.0 | 62.5, 99.0 | 90.5, 100.0 |
| rocks-4 | 3.5, 16.0 | 12.5, 41.5 | 19.5, 77.5 | 55.0, 98.0 | 60.5, 100.0 | 87.5, 100.0 |
| rocks-6 | 2.5, 13.5 | 4.0, 31.0 | 22.0, 67.0 | 39.0, 90.5 | 55.0, 99.5 | 81.0, 100.0 |
| rocks-8 |  |  | 16.0, 63.5 | 32.5, 84.5 | 51.5, 98.5 | 72.0, 99.5 |
| rocks-10 |  |  | 12.0, 52.0 | 21.0, 83.5 | 44.5, 95.5 | 69.5, 99.5 |
| rocks-12 |  |  |  |  | 38.0, 90.5 | 59.0, 98.5 |
| rocks-14 |  |  |  |  | 41.5, 90.0 | 53.0, 98.5 |
| rocks-16 |  |  |  |  | 29.0, 85.5 | 50.5, 96.0 |

In full for medium, one row per terrain; *tries* are the sets of black cells it took to
find one with a loop. `exact at once`, `within 5` and `within 20` are percentages of the seeds.

`cargo run --release -p zebra-loop-analysis -- terrains -n 6 -d medium --seeds 200`

| Terrain | tries: median, 95%, max | exact at once | within 5 | within 20 | attempts | ms: median, 95% | terrain, table, thinning |
|---|---:|---:|---:|---:|---:|---:|---:|
| open | 1, 1, 1 | 18.5 | 55.5 | 97.0 | 6.08 | 2.5, 11.2 | 0.0, 0.2, 2.2 |
| scattered-2 | 1, 1, 1 | 16.5 | 57.0 | 98.0 | 5.78 | 1.6, 7.0 | 0.0, 0.1, 1.5 |
| scattered-4 | 1, 3, 8 | 6.5 | 35.5 | 88.5 | 9.16 | 2.3, 9.2 | 0.1, 0.1, 2.1 |
| scattered-6 | 2, 7, 16 | 5.5 | 31.0 | 76.0 | 10.85 | 2.6, 8.8 | 0.2, 0.1, 2.2 |
| rocks-2 | 1, 3, 8 | 8.5 | 42.0 | 88.5 | 8.43 | 2.7, 10.6 | 0.0, 0.2, 2.5 |
| rocks-4 | 3, 9, 19 | 9.0 | 43.5 | 91.0 | 8.16 | 2.3, 9.6 | 0.0, 0.1, 2.1 |
| rocks-6 | 6, 24, 64 | 4.0 | 30.0 | 75.5 | 11.20 | 3.7, 9.7 | 0.1, 0.2, 3.2 |

`cargo run --release -p zebra-loop-analysis -- terrains -n 8 -d medium --seeds 200`

| Terrain | tries: median, 95%, max | exact at once | within 5 | within 20 | attempts | ms: median, 95% | terrain, table, thinning |
|---|---:|---:|---:|---:|---:|---:|---:|
| open | 1, 1, 1 | 56.5 | 97.5 | 100.0 | 1.85 | 1.5, 8.2 | 0.0, 0.3, 1.2 |
| scattered-2 | 1, 1, 1 | 57.5 | 95.0 | 100.0 | 1.94 | 1.3, 9.9 | 0.0, 0.2, 1.1 |
| scattered-4 | 1, 2, 3 | 38.5 | 92.5 | 100.0 | 2.47 | 1.9, 7.6 | 0.0, 0.2, 1.7 |
| scattered-6 | 2, 5, 8 | 32.5 | 85.0 | 100.0 | 3.00 | 1.8, 9.3 | 0.1, 0.1, 1.6 |
| scattered-8 | 2, 9, 18 | 27.5 | 82.0 | 100.0 | 3.46 | 2.3, 8.9 | 0.1, 0.1, 2.0 |
| scattered-10 | 4, 17, 43 | 25.0 | 72.5 | 99.5 | 4.29 | 3.4, 12.8 | 0.4, 0.1, 2.8 |
| rocks-2 | 1, 3, 5 | 47.0 | 98.5 | 100.0 | 1.97 | 2.4, 8.4 | 0.0, 0.4, 1.9 |
| rocks-4 | 2, 6, 11 | 43.0 | 93.5 | 100.0 | 2.27 | 2.8, 10.4 | 0.0, 0.4, 2.2 |
| rocks-6 | 3, 12, 26 | 32.5 | 87.0 | 100.0 | 2.85 | 2.8, 10.1 | 0.0, 0.3, 2.4 |
| rocks-8 | 6, 24, 45 | 36.5 | 89.5 | 100.0 | 2.81 | 2.5, 9.6 | 0.0, 0.2, 2.1 |
| rocks-10 | 12, 44, 119 | 25.5 | 81.5 | 100.0 | 3.60 | 2.3, 9.9 | 0.1, 0.2, 2.0 |

The exact ones of these puzzles, with medians, the steps in the order of the ladder, and
the [bottlenecks](#how-even-a-difficulty-is) with their quartiles:

| Terrain | walls | counts | lines with a count, % | steps | bottlenecks | places |
|---|---:|---:|---:|---|---|---:|
| open | 5 | 9 | 63 | 20 35 7 7 1 1 0 0 0 0 0 | 1 1 2 2 7 | 1 |
| scattered-2 | 2 | 8 | 59 | 19 35 5 7 1 1 0 0 0 0 0 | 1 1 2 3 6 | 1 |
| scattered-4 | 1 | 7 | 48 | 18 35 5 6 1 1 0 0 0 0 0 | 1 1 1 2 8 | 1 |
| scattered-6 | 0 | 6 | 41 | 17 34 5 5 0 1 0 0 0 0 0 | 1 1 2 2 5 | 1 |
| scattered-8 | 0 | 4 | 31 | 16 34 4 4 0 1 0 0 0 0 0 | 1 1 1 2 6 | 1 |
| scattered-10 | 0 | 4 | 26 | 16 34 4 3 0 1 0 0 0 0 0 | 1 1 1 2 5 | 1 |
| rocks-2 | 3 | 9 | 60 | 18 35 6 7 1 1 0 0 0 0 0 | 1 1 1 2 7 | 1 |
| rocks-4 | 2 | 8 | 56 | 18 34 6 6 1 1 0 0 0 0 0 | 1 1 2 2 6 | 1 |
| rocks-6 | 2 | 7 | 50 | 17 33 6 6 1 1 0 0 0 0 0 | 1 1 2 3 7 | 1 |
| rocks-8 | 1 | 7 | 46 | 16 33 5 5 1 1 0 0 0 0 0 | 1 1 1 2 9 | 1 |
| rocks-10 | 1 | 6 | 41 | 16 32 5 5 1 1 0 0 0 0 0 | 1 1 2 2 7 | 1 |

`cargo run --release -p zebra-loop-analysis -- terrains -n 10 -d medium --seeds 200`

| Terrain | tries: median, 95%, max | exact at once | within 5 | within 20 | attempts | ms: median, 95% | terrain, table, thinning |
|---|---:|---:|---:|---:|---:|---:|---:|
| open | 1, 1, 1 | 81.5 | 100.0 | 100.0 | 1.25 | 10.1, 25.5 | 0.0, 6.5, 3.0 |
| scattered-2 | 1, 1, 1 | 74.5 | 100.0 | 100.0 | 1.33 | 8.6, 24.1 | 0.0, 2.7, 5.0 |
| scattered-4 | 1, 2, 2 | 76.5 | 100.0 | 100.0 | 1.30 | 7.4, 16.2 | 0.0, 1.3, 4.6 |
| scattered-6 | 1, 3, 5 | 76.5 | 100.0 | 100.0 | 1.33 | 6.7, 16.1 | 0.0, 0.8, 5.4 |
| scattered-8 | 1, 5, 11 | 59.0 | 100.0 | 100.0 | 1.65 | 6.4, 17.2 | 0.1, 0.6, 5.9 |
| scattered-10 | 2, 9, 18 | 59.5 | 97.5 | 100.0 | 1.75 | 6.0, 16.6 | 0.2, 0.3, 3.6 |
| scattered-12 | 4, 19, 39 | 55.0 | 98.0 | 100.0 | 1.80 | 5.7, 16.7 | 0.3, 0.3, 3.1 |
| scattered-14 | 8, 27, 59 | 51.0 | 99.5 | 100.0 | 1.82 | 5.1, 16.0 | 0.5, 0.2, 2.9 |
| scattered-16 | 14, 64, 144 | 42.5 | 93.5 | 100.0 | 2.28 | 7.3, 22.5 | 2.1, 0.2, 3.8 |
| rocks-2 | 1, 2, 4 | 79.5 | 100.0 | 100.0 | 1.25 | 9.4, 22.0 | 0.0, 5.3, 4.8 |
| rocks-4 | 2, 5, 10 | 75.0 | 100.0 | 100.0 | 1.36 | 10.2, 27.1 | 0.0, 3.1, 7.3 |
| rocks-6 | 2, 8, 15 | 71.5 | 100.0 | 100.0 | 1.38 | 7.0, 18.1 | 0.0, 1.5, 3.8 |
| rocks-8 | 4, 13, 18 | 66.5 | 100.0 | 100.0 | 1.50 | 6.9, 17.8 | 0.0, 1.2, 4.0 |
| rocks-10 | 6, 24, 46 | 65.5 | 100.0 | 100.0 | 1.49 | 6.7, 16.6 | 0.0, 1.1, 4.0 |
| rocks-12 | 11, 37, 82 | 70.0 | 98.5 | 100.0 | 1.49 | 4.5, 14.5 | 0.0, 0.7, 2.0 |
| rocks-14 | 18, 71, 211 | 57.5 | 98.5 | 100.0 | 1.72 | 6.9, 16.8 | 0.1, 0.7, 5.8 |
| rocks-16 | 31, 146, 310 | 56.0 | 97.5 | 100.0 | 1.83 | 9.5, 28.2 | 0.3, 1.1, 7.1 |

| Terrain | walls | counts | lines with a count, % | steps | bottlenecks | places |
|---|---:|---:|---:|---|---|---:|
| open | 11 | 12 | 68 | 31 55 10 10 1 1 0 0 0 0 0 | 1 1 3 3 10 | 1 |
| scattered-2 | 8 | 12 | 66 | 31 54 9 10 1 1 0 0 0 0 0 | 1 1 2 4 9 | 1 |
| scattered-4 | 5 | 11 | 60 | 31 54 9 9 1 1 0 0 0 0 0 | 1 1 2 3 7 | 1 |
| scattered-6 | 4 | 10 | 57 | 29 53 8 9 1 1 0 0 0 0 0 | 1 1 2 3 10 | 1 |
| scattered-8 | 2 | 10 | 52 | 29 52 8 8 1 1 0 0 0 0 0 | 1 1 2 3 8 | 1 |
| scattered-10 | 2 | 9 | 48 | 28 52 6 8 1 1 0 0 0 0 0 | 1 1 2 3 10 | 1 |
| scattered-12 | 1 | 8 | 43 | 28 51 7 7 1 1 0 0 0 0 0 | 1 1 2 3 10 | 1 |
| scattered-14 | 0 | 7 | 39 | 26 51 7 6 0 1 0 0 0 0 0 | 1 1 2 3 7 | 1 |
| scattered-16 | 0 | 6 | 34 | 25 51 6 5 0 1 0 0 0 0 0 | 1 1 2 3 7 | 1 |
| rocks-2 | 8 | 12 | 66 | 31 54 10 10 1 1 0 0 0 0 0 | 1 1 2 3 10 | 1 |
| rocks-4 | 7 | 11 | 64 | 29 54 10 10 1 1 0 0 0 0 0 | 1 1 2 3 10 | 1 |
| rocks-6 | 6 | 11 | 62 | 30 52 9 10 1 1 0 0 0 0 0 | 1 1 2 3 12 | 1 |
| rocks-8 | 5 | 11 | 59 | 29 52 9 9 1 1 0 0 0 0 0 | 1 1 2 3 9 | 1 |
| rocks-10 | 4 | 10 | 57 | 27 52 9 9 1 1 0 0 0 0 0 | 1 1 2 3 7 | 1 |
| rocks-12 | 3 | 10 | 56 | 26 50 8 9 1 1 0 0 0 0 0 | 1 1 2 3 8 | 1 |
| rocks-14 | 3 | 9 | 52 | 26 49 8 8 1 1 0 0 0 0 0 | 1 1 2 3 9 | 1 |
| rocks-16 | 2 | 9 | 50 | 25 49 8 8 1 1 0 0 0 0 0 | 1 1 2 3 11 | 1 |

`cargo run --release -p zebra-loop-analysis -- terrains -n 12 -d medium --seeds 100`
(the first of its two tables)

| Terrain | tries: median, 95%, max | exact at once | within 5 | within 20 | attempts | ms: median, 95% | terrain, table, thinning |
|---|---:|---:|---:|---:|---:|---:|---:|
| open | 1, 1, 1 | 96.0 | 100.0 | 100.0 | 1.04 | 89.7, 113.9 | 0.0, 79.0, 9.8 |
| scattered-2 | 1, 1, 1 | 89.0 | 100.0 | 100.0 | 1.13 | 44.5, 91.3 | 0.0, 34.9, 9.1 |
| scattered-4 | 1, 2, 3 | 91.0 | 100.0 | 100.0 | 1.13 | 25.2, 55.8 | 0.0, 17.8, 8.5 |
| scattered-6 | 1, 2, 3 | 90.0 | 100.0 | 100.0 | 1.12 | 19.9, 39.8 | 0.0, 11.7, 8.4 |
| scattered-8 | 1, 4, 5 | 87.0 | 100.0 | 100.0 | 1.17 | 15.3, 36.8 | 0.0, 7.8, 8.1 |
| scattered-10 | 2, 5, 6 | 86.0 | 100.0 | 100.0 | 1.18 | 11.6, 25.8 | 0.1, 4.2, 7.7 |
| scattered-12 | 2, 8, 12 | 82.0 | 100.0 | 100.0 | 1.22 | 10.5, 29.7 | 0.4, 2.4, 7.2 |
| scattered-14 | 4, 12, 24 | 75.0 | 99.0 | 100.0 | 1.33 | 9.4, 27.8 | 0.9, 1.6, 6.1 |
| scattered-16 | 5, 22, 32 | 76.0 | 100.0 | 100.0 | 1.36 | 9.8, 29.5 | 1.2, 1.1, 7.2 |
| scattered-18 | 12, 46, 79 | 77.0 | 100.0 | 100.0 | 1.29 | 9.5, 39.5 | 2.2, 0.6, 6.8 |
| scattered-20 | 20, 75, 90 | 75.0 | 100.0 | 100.0 | 1.35 | 13.7, 37.1 | 4.1, 0.5, 7.0 |
| scattered-22 | 35, 174, 260 | 69.0 | 100.0 | 100.0 | 1.45 | 17.4, 52.0 | 10.4, 0.4, 6.8 |
| scattered-24 | 75, 339, 539 | 59.0 | 100.0 | 100.0 | 1.72 | 30.7, 140.1 | 24.0, 0.4, 6.7 |
| rocks-2 | 1, 2, 3 | 88.0 | 100.0 | 100.0 | 1.13 | 52.6, 120.2 | 0.0, 45.8, 9.2 |
| rocks-4 | 2, 4, 8 | 92.0 | 100.0 | 100.0 | 1.08 | 45.8, 89.6 | 0.0, 38.5, 8.8 |
| rocks-6 | 2, 7, 13 | 92.0 | 100.0 | 100.0 | 1.08 | 36.2, 71.2 | 0.0, 27.4, 8.7 |
| rocks-8 | 3, 12, 16 | 88.0 | 100.0 | 100.0 | 1.14 | 32.7, 75.1 | 0.0, 23.7, 9.1 |
| rocks-10 | 5, 17, 25 | 93.0 | 100.0 | 100.0 | 1.08 | 25.5, 52.8 | 0.0, 15.0, 8.3 |
| rocks-12 | 8, 27, 43 | 84.0 | 100.0 | 100.0 | 1.19 | 23.2, 65.6 | 0.0, 13.6, 8.3 |
| rocks-14 | 9, 37, 62 | 90.0 | 100.0 | 100.0 | 1.12 | 23.7, 58.4 | 0.0, 10.4, 8.1 |
| rocks-16 | 16, 52, 109 | 83.0 | 100.0 | 100.0 | 1.20 | 17.5, 45.8 | 0.1, 8.0, 7.9 |
| rocks-18 | 24, 110, 136 | 85.0 | 100.0 | 100.0 | 1.19 | 17.2, 47.7 | 0.1, 6.8, 7.8 |
| rocks-20 | 32, 170, 515 | 80.0 | 100.0 | 100.0 | 1.26 | 13.3, 40.9 | 0.2, 5.1, 7.5 |
| rocks-22 | 73, 291, 474 | 78.0 | 100.0 | 100.0 | 1.24 | 13.5, 39.0 | 0.5, 5.1, 7.4 |
| rocks-24 | 107, 558, 802 | 70.0 | 100.0 | 100.0 | 1.36 | 12.5, 37.7 | 1.4, 2.7, 7.2 |

## Cost

Release build, one thread of a 4-core x86-64 machine that had other work to do at the
time. `MB` is the largest loop table on boards with no more black cells than the size
needs; building it takes about a tenth more. The table is what makes large boards
expensive, and black cells make it smaller. A call needs little memory beyond it.

`cargo run --release -p zebra-loop-analysis -- cost -n 4,5,6,7,8,9,10,11,12 --seeds 200`

| n | Difficulty | exact at once | within 5 | within 20 | within 100 | attempts: mean, max | ms: median, 95%, max | MB |
|---:|---|---:|---:|---:|---:|---:|---:|---:|
| 4 | easy | 100.0 | 100.0 | 100.0 | 100.0 | 1.00, 1 | 0.1, 0.1, 0.1 | 0.0 |
| 4 | medium | 0.0 | 0.0 | 0.0 | 0.0 | 100.00, 100 | 7.4, 7.7, 7.9 | 0.0 |
| 4 | hard | 2.0 | 17.5 | 53.0 | 97.0 | 27.17, 100 | 1.4, 6.3, 7.4 | 0.0 |
| 4 | expert | 0.0 | 0.0 | 0.0 | 0.0 | 100.00, 100 | 10.0, 10.4, 10.6 | 0.0 |
| 4 | master | 0.0 | 0.0 | 0.0 | 0.0 | 100.00, 100 | 13.7, 14.6, 15.1 | 0.0 |
| 5 | easy | 100.0 | 100.0 | 100.0 | 100.0 | 1.00, 1 | 0.1, 0.2, 0.2 | 0.0 |
| 5 | medium | 6.0 | 29.5 | 74.0 | 100.0 | 15.74, 68 | 1.8, 8.0, 10.6 | 0.0 |
| 5 | hard | 13.5 | 54.5 | 95.0 | 100.0 | 7.07, 45 | 0.8, 3.4, 6.8 | 0.0 |
| 5 | expert | 0.5 | 2.5 | 13.0 | 49.0 | 73.92, 100 | 21.7, 23.6, 24.8 | 0.0 |
| 5 | master | 4.5 | 20.0 | 55.0 | 99.5 | 23.18, 100 | 5.2, 20.8, 28.2 | 0.0 |
| 6 | easy | 100.0 | 100.0 | 100.0 | 100.0 | 1.00, 1 | 0.2, 0.3, 0.3 | 0.0 |
| 6 | medium | 13.0 | 59.5 | 96.5 | 100.0 | 6.37, 32 | 1.4, 6.6, 10.9 | 0.0 |
| 6 | hard | 35.0 | 91.0 | 100.0 | 100.0 | 2.67, 12 | 0.8, 2.5, 4.8 | 0.0 |
| 6 | expert | 9.5 | 38.5 | 79.5 | 100.0 | 12.16, 63 | 5.2, 20.5, 39.9 | 0.0 |
| 6 | master | 24.0 | 73.5 | 99.5 | 100.0 | 4.27, 25 | 3.5, 12.1, 20.6 | 0.0 |
| 7 | easy | 100.0 | 100.0 | 100.0 | 100.0 | 1.00, 1 | 0.4, 0.5, 0.5 | 0.0 |
| 7 | medium | 25.0 | 78.5 | 100.0 | 100.0 | 3.73, 18 | 1.8, 5.8, 10.3 | 0.0 |
| 7 | hard | 58.5 | 98.5 | 100.0 | 100.0 | 1.74, 8 | 0.8, 2.6, 5.2 | 0.0 |
| 7 | expert | 17.5 | 50.5 | 91.5 | 100.0 | 7.88, 43 | 6.7, 35.9, 55.3 | 0.0 |
| 7 | master | 34.0 | 84.5 | 100.0 | 100.0 | 3.06, 14 | 5.7, 16.1, 26.6 | 0.0 |
| 8 | easy | 100.0 | 100.0 | 100.0 | 100.0 | 1.00, 1 | 0.7, 1.0, 1.0 | 0.2 |
| 8 | medium | 53.0 | 95.5 | 100.0 | 100.0 | 1.99, 8 | 1.4, 5.9, 8.6 | 0.2 |
| 8 | hard | 83.0 | 100.0 | 100.0 | 100.0 | 1.21, 4 | 1.4, 3.0, 4.6 | 0.2 |
| 8 | expert | 30.5 | 82.5 | 99.0 | 100.0 | 3.29, 25 | 7.1, 21.6, 68.9 | 0.2 |
| 8 | master | 58.5 | 97.5 | 100.0 | 100.0 | 1.69, 7 | 8.8, 20.2, 34.0 | 0.2 |
| 9 | easy | 100.0 | 100.0 | 100.0 | 100.0 | 1.00, 1 | 1.2, 1.6, 1.8 | 0.5 |
| 9 | medium | 59.0 | 97.5 | 100.0 | 100.0 | 1.76, 8 | 2.2, 7.0, 16.1 | 0.5 |
| 9 | hard | 93.0 | 100.0 | 100.0 | 100.0 | 1.08, 3 | 2.2, 3.6, 6.6 | 0.5 |
| 9 | expert | 37.5 | 92.5 | 100.0 | 100.0 | 2.60, 16 | 11.2, 30.2, 80.2 | 0.5 |
| 9 | master | 67.0 | 100.0 | 100.0 | 100.0 | 1.47, 5 | 14.2, 30.6, 42.6 | 0.5 |
| 10 | easy | 100.0 | 100.0 | 100.0 | 100.0 | 1.00, 1 | 2.1, 4.7, 5.1 | 2.4 |
| 10 | medium | 67.5 | 100.0 | 100.0 | 100.0 | 1.43, 5 | 3.4, 9.3, 14.6 | 2.4 |
| 10 | hard | 96.5 | 100.0 | 100.0 | 100.0 | 1.03, 2 | 3.7, 7.6, 9.6 | 2.4 |
| 10 | expert | 50.5 | 99.0 | 100.0 | 100.0 | 1.96, 8 | 16.2, 39.2, 66.2 | 2.4 |
| 10 | master | 73.5 | 100.0 | 100.0 | 100.0 | 1.36, 4 | 24.7, 49.3, 81.5 | 2.4 |
| 11 | easy | 100.0 | 100.0 | 100.0 | 100.0 | 1.00, 1 | 3.9, 10.4, 11.4 | 6.0 |
| 11 | medium | 85.0 | 100.0 | 100.0 | 100.0 | 1.17, 3 | 5.8, 15.4, 19.6 | 6.0 |
| 11 | hard | 98.5 | 100.0 | 100.0 | 100.0 | 1.01, 2 | 6.6, 14.3, 17.5 | 6.0 |
| 11 | expert | 58.0 | 100.0 | 100.0 | 100.0 | 1.61, 5 | 26.3, 65.9, 93.0 | 6.0 |
| 11 | master | 79.5 | 100.0 | 100.0 | 100.0 | 1.25, 4 | 42.6, 86.6, 119.3 | 6.0 |
| 12 | easy | 100.0 | 100.0 | 100.0 | 100.0 | 1.00, 1 | 9.6, 42.4, 43.7 | 24.4 |
| 12 | medium | 84.0 | 100.0 | 100.0 | 100.0 | 1.21, 4 | 13.0, 49.0, 87.5 | 24.4 |
| 12 | hard | 100.0 | 100.0 | 100.0 | 100.0 | 1.00, 1 | 13.7, 48.3, 52.1 | 24.4 |
| 12 | expert | 73.0 | 100.0 | 100.0 | 100.0 | 1.34, 4 | 41.3, 104.2, 177.9 | 24.4 |
| 12 | master | 85.0 | 100.0 | 100.0 | 100.0 | 1.18, 3 | 74.3, 170.7, 202.6 | 24.4 |

Expert and master puzzles cost more than the others, since `solvable` takes longer at
these caps and expert puzzles take more attempts: 16 and 25 ms on 10×10 boards (medians),
and up to 0.08 s; on 12×12 boards 41 and 74 ms, and up to 0.2 s.

A difficulty that never comes up costs all attempts. For expert and master on 4×4 boards
that is 10 to 15 ms. No other size but 5×5 had such a call, which takes 20 to 30 ms there,
and more than half of the calls for an expert puzzle of that size are such. If a
[band](#how-even-a-difficulty-is) rules out every puzzle, 100 attempts at the cap master
take about 0.1 s on 6×6 boards, 1 s on 8×8, 3 s on 10×10 and 10 s on 12×12 boards, with
the terrains of `Auto`. Give fewer `max_attempts` where that matters.

### Crowded terrain

The more cells are black, the fewer sets of black cells leave a loop, and each attempt
draws sets until one does. On a crowded board nearly all the time goes into that, and not
into the puzzle. `Auto` never draws such a terrain: in 1000 boards for each entry of its
lists it never took more than 166 sets of black cells to find a loop, and 21 on average
where it takes the most, with `rocks-16` at size 12.

It is the scattered cells that cost. `sample_black` draws random cells until each open
cell has two open neighbours and the open cells hang together, up to 100,000 times for one
set, and `generate` looks at up to 10,000 of these sets for one that leaves a loop. The
table has the number of *random* sets in an attempt, the number of those that were *tried*
for a loop, the time that this took, and the time of the whole attempt at the cap master.
It is the CPU time of a release build, on a machine with other work to do.

| n | Terrain | attempts | random: mean, max | tried: mean, max | black cells, ms: mean, max | whole attempt, ms: mean, max |
|---:|---|---:|---:|---:|---:|---:|
| 12 | scattered-16 (`Auto`) | 100 | 71, 296 | 8, 32 | 3, 12 | 45, 140 |
| 12 | scattered-24 | 100 | 13 000, 64 000 | 112, 539 | 22, 100 | 42, 150 |
| 12 | scattered-30 | 20 | 890 000, 2.9 million | 520, 1800 | 1100, 3600 | 1100, 3600 |
| 12 | scattered-32 | 12 | 6.2 million, 18 million | 1300, 3900 | 7500, 21 000 | 7800, 22 000 |
| 12 | scattered-34 | 8 | 11 million, 24 million | 840, 1800 | 14 000, 30 000 | 14 000, 30 000 |
| 12 | rocks-16 (`Auto`) | 50 | | 21, 109 | 9, 36 | 84, 180 |
| 12 | rocks-32 | 40 | | 1460, 8300 | 8, 42 | 42, 110 |
| 6 | scattered-18 | 200 | 72 000, 350 000 | 3, 12 | 41, 240 | 42, 230 |

So a call for a 12×12 puzzle on `scattered-32` that uses up the default 100 attempts takes
more than ten minutes, and it may well use them up: black cells make the higher
difficulties [rare](#terrain). With a crowded terrain, lower `max_attempts`: the call then
returns the hardest puzzle of fewer boards.

On the most crowded of these terrains some attempts give up without a loop, which
[ends the call](#method): 15 of the 200 at size 6, 3 of the 8 on `scattered-34`. With still
more black cells more of them do, 47 of 100 on `scattered-20` at size 6 and all of 6 on
`scattered-36` at size 12, and sooner: there the sampler soon has 100,000 failures in a
row. Rocks give up after 10,000 sets, in some 50 ms: none of 400 attempts did on
`rocks-30`, 1 of 400 on `rocks-32`, 20 of 300 on `rocks-34`, 7 of 40 on `rocks-36`, and 16
of 20 on `rocks-44`.

## How even a difficulty is

A trace of the logic solver always takes the easiest technique that has a step. So a step
of the puzzle's own difficulty is a *bottleneck*: nothing easier was left anywhere.
`bottlenecks` counts them, and the table also has how many *places* on the board had a
step of that technique at that moment. (For an easy puzzle every step is one.)

The solver has another function of that name, `BottleneckProfile::bottlenecks`, with its
feature `analysis-hooks`. It counts *rounds*: all steps that are there at the same time
are one. So its number is never more than that of the generator and often less: the hard
7×7 puzzle of seed 613 has 4 bottlenecks here and 1 there. The band of `Params`, the bands
of `proposed_band` and everything below are about steps.

`cargo run --release -p zebra-loop-analysis -- spread -n 6,8,10,12 --seeds 300`

| n | Difficulty | bottlenecks: min, quartiles, max | places: quartiles | one place, % | steps: min, quartiles, max | same transposed, % | mean difference |
|---:|---|---|---|---:|---|---:|---:|
| 6 | easy | 31 34 37 39 46 | 1 2 3 | 43.4 | 31 34 37 39 46 | 74.7 | 0.3 |
| 6 | medium | 1 1 1 2 6 | 1 1 2 | 70.2 | 30 35 38 40 45 | 84.3 | 0.2 |
| 6 | hard | 1 1 2 2 6 | 1 1 2 | 53.7 | 33 38 40 42 47 | 72.3 | 0.3 |
| 6 | expert | 1 1 1 2 6 | 2 3 4 | 14.4 | 35 40 42 44 47 | 97.7 | 0.0 |
| 6 | master | 1 1 2 3 8 | 2 3 6 | 22.0 | 33 40 43 45 51 | 75.3 | 0.4 |
| 8 | easy | 59 64 66 69 79 | 1 2 3 | 45.8 | 59 64 66 69 79 | 53.7 | 0.7 |
| 8 | medium | 1 1 2 2 9 | 1 1 1 | 80.0 | 58 65 68 70 76 | 91.7 | 0.1 |
| 8 | hard | 1 2 3 4 8 | 1 2 3 | 40.2 | 62 68 71 74 85 | 57.0 | 0.5 |
| 8 | expert | 1 1 1 2 10 | 2 3 9 | 17.9 | 62 70 73 77 86 | 97.7 | 0.0 |
| 8 | master | 1 2 3 5 15 | 1 3 5 | 26.4 | 62 72 75 79 90 | 66.7 | 0.4 |
| 10 | easy | 87 96 100 104 118 | 1 2 3 | 45.2 | 87 96 100 104 118 | 43.0 | 0.9 |
| 10 | medium | 1 1 2 3 9 | 1 1 1 | 76.2 | 86 98 102 106 116 | 85.7 | 0.1 |
| 10 | hard | 1 3 4 6 12 | 1 2 3 | 33.3 | 90 102 107 112 126 | 45.3 | 0.8 |
| 10 | expert | 1 1 2 3 8 | 2 8 25 | 14.6 | 89 105 110 114 125 | 96.0 | 0.0 |
| 10 | master | 1 3 5 7 18 | 1 3 5 | 27.1 | 92 108 114 120 141 | 61.7 | 0.6 |
| 12 | easy | 124 138 144 149 166 | 1 2 3 | 46.0 | 124 138 144 149 166 | 41.3 | 0.9 |
| 12 | medium | 1 1 3 5 12 | 1 1 2 | 69.9 | 127 141 146 151 168 | 83.3 | 0.2 |
| 12 | hard | 1 5 7 8 13 | 1 2 3 | 32.1 | 134 148 154 160 178 | 43.3 | 0.8 |
| 12 | expert | 1 1 2 4 11 | 3 15 38 | 10.3 | 133 151 157 162 180 | 95.3 | 0.1 |
| 12 | master | 1 3 6 10 23 | 1 3 5 | 28.5 | 136 155 163 171 192 | 49.0 | 0.8 |

| n | Difficulty | full-cell | two-open-sides | no-early-loop | line-count | row-count | ways-through | two-ways-in | line-colours | area-colours | what-if | deep-what-if |
|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 6 | easy | 9.5 | 19.1 | 4.4 | 3.9 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| 6 | medium | 9.7 | 19.8 | 3.2 | 3.5 | 0.4 | 1.0 | 0.1 | 0.0 | 0.0 | 0.0 | 0.0 |
| 6 | hard | 10.8 | 19.6 | 3.7 | 2.6 | 0.2 | 1.0 | 0.2 | 1.8 | 0.0 | 0.0 | 0.0 |
| 6 | expert | 11.6 | 19.2 | 3.0 | 2.4 | 0.2 | 1.5 | 0.3 | 2.4 | 1.6 | 0.0 | 0.0 |
| 6 | master | 10.5 | 19.8 | 3.1 | 2.9 | 0.1 | 0.9 | 0.1 | 2.1 | 0.9 | 0.9 | 1.2 |
| 8 | easy | 17.5 | 33.9 | 7.5 | 7.8 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| 8 | medium | 18.4 | 34.6 | 6.1 | 6.7 | 0.8 | 0.9 | 0.1 | 0.0 | 0.0 | 0.0 | 0.0 |
| 8 | hard | 19.9 | 34.6 | 6.6 | 4.9 | 0.4 | 1.3 | 0.2 | 3.0 | 0.0 | 0.0 | 0.0 |
| 8 | expert | 20.9 | 33.9 | 5.8 | 4.4 | 0.4 | 1.7 | 0.3 | 3.9 | 1.8 | 0.0 | 0.0 |
| 8 | master | 20.5 | 33.9 | 5.1 | 4.7 | 0.3 | 1.5 | 0.2 | 3.9 | 1.7 | 1.3 | 2.3 |
| 10 | easy | 27.9 | 51.7 | 10.2 | 10.5 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| 10 | medium | 29.4 | 52.2 | 8.4 | 8.9 | 1.0 | 1.1 | 0.2 | 0.0 | 0.0 | 0.0 | 0.0 |
| 10 | hard | 32.2 | 51.7 | 8.6 | 6.5 | 0.6 | 2.2 | 0.6 | 4.4 | 0.0 | 0.0 | 0.0 |
| 10 | expert | 33.2 | 51.2 | 8.0 | 5.9 | 0.6 | 2.6 | 0.6 | 5.2 | 2.2 | 0.0 | 0.0 |
| 10 | master | 33.5 | 50.8 | 7.5 | 6.0 | 0.5 | 2.1 | 0.5 | 5.7 | 2.4 | 1.9 | 3.4 |
| 12 | easy | 41.6 | 74.8 | 13.6 | 13.4 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| 12 | medium | 43.6 | 75.2 | 12.2 | 12.0 | 1.3 | 1.6 | 0.4 | 0.0 | 0.0 | 0.0 | 0.0 |
| 12 | hard | 48.6 | 74.1 | 11.5 | 8.0 | 1.0 | 3.3 | 0.8 | 6.8 | 0.0 | 0.0 | 0.0 |
| 12 | expert | 49.4 | 72.8 | 11.0 | 7.4 | 0.9 | 3.5 | 0.9 | 7.4 | 2.9 | 0.0 | 0.0 |
| 12 | master | 49.7 | 72.7 | 9.9 | 7.5 | 0.7 | 3.1 | 0.6 | 7.8 | 3.7 | 2.6 | 4.4 |

- The total number of steps differs little inside a difficulty: the quartiles are within a
  tenth of the median. Easy puzzles are even.
- Medium puzzles have few bottlenecks, and at least a quarter of them have a single one:
  they are easy puzzles with one trick. The upper quartile is 2 to 5 times the lower one,
  and single puzzles have up to 12. In seven of ten cases or more there is only one place
  on the whole board to go on.
- Hard puzzles have more of them from size 8 up, with quartiles up to a factor of 2 apart,
  and there mostly two places or more to go on.
- The bottlenecks of expert puzzles are colour counts of areas. There are no more of them
  than in medium puzzles, and often there is a single one: in three of five of these puzzles
  at size 6, more than half at size 8, two of five at size 10 and a quarter at size 12. The
  upper quartile is 2 to 4 times the lower one. There is seldom only one place to go on, in
  10 to 18% of the cases; in half of them there are three or more, and many more on large
  boards.
- The bottlenecks of master puzzles are the what-ifs, the short ones of `what-if` and the
  long ones of `deep-what-if`. The upper quartile is 2.3 to 3.3 times the lower one, and the
  tail is long, with up to 23 in a single puzzle. In a quarter of the cases there is only
  one place to go on; in half of them there are three or more.
- The count depends a little on the order in which the solver looks at the board. The last
  two columns compare it with that of the same puzzle with rows and columns exchanged: the
  mean difference is below 1. So a band should not be narrow.

`Params::band` keeps a call to puzzles whose bottlenecks are in a range; a puzzle outside
counts as a failed attempt. If no attempt gives one inside, the call returns a puzzle
outside the band. `Generated` does not say so, since `exact` still speaks of the difficulty
only: a caller who has to know whether the band was met counts the `bottlenecks` of the
result.

The bands of `proposed_band` have an upper end of twice the lower one: 2 to 4 for medium
and expert; for hard and master 2 to 4 up to size 8, 3 to 6 for 9 and 10, 4 to 8 above. This
is what they cost; `within` counts exact puzzles in the band.

`cargo run --release -p zebra-loop-analysis -- bands -n 6,8,10,12 --seeds 300`

| n | Difficulty | band | in it without | within 5 | within 20 | within 100 | attempts: without, with | ms: median, 95%, without | with |
|---:|---|---|---:|---:|---:|---:|---:|---:|---:|
| 6 | medium | 2 to 4 | 35.3 | 24.3 | 66.0 | 100.0 | 6.65, 18.30 | 2.4, 10.0 | 4.8, 19.6 |
| 6 | hard | 2 to 4 | 52.7 | 65.0 | 98.3 | 100.0 | 2.77, 5.26 | 0.8, 2.6 | 1.7, 5.3 |
| 6 | expert | 2 to 4 | 39.0 | 14.3 | 46.3 | 96.7 | 13.45, 30.55 | 5.8, 24.5 | 14.7, 56.8 |
| 6 | master | 2 to 4 | 50.3 | 42.0 | 87.3 | 100.0 | 4.75, 10.05 | 3.9, 12.7 | 9.1, 34.7 |
| 8 | medium | 2 to 4 | 46.3 | 73.7 | 99.3 | 100.0 | 1.97, 4.37 | 1.4, 5.5 | 3.8, 14.7 |
| 8 | hard | 2 to 4 | 66.0 | 96.7 | 100.0 | 100.0 | 1.25, 1.92 | 1.4, 3.0 | 2.0, 6.9 |
| 8 | expert | 2 to 4 | 45.0 | 49.3 | 93.7 | 100.0 | 3.35, 7.81 | 7.1, 26.2 | 18.8, 66.2 |
| 8 | master | 2 to 4 | 48.3 | 79.7 | 100.0 | 100.0 | 1.70, 3.71 | 8.9, 20.4 | 21.8, 80.9 |
| 10 | medium | 2 to 4 | 62.3 | 93.7 | 100.0 | 100.0 | 1.45, 2.49 | 3.6, 9.8 | 6.7, 22.5 |
| 10 | hard | 3 to 6 | 61.0 | 99.3 | 100.0 | 100.0 | 1.04, 1.64 | 3.8, 7.5 | 5.9, 16.2 |
| 10 | expert | 2 to 4 | 51.0 | 79.3 | 99.7 | 100.0 | 1.97, 3.75 | 16.9, 39.1 | 30.7, 94.4 |
| 10 | master | 3 to 6 | 45.7 | 82.0 | 100.0 | 100.0 | 1.35, 3.33 | 25.4, 55.7 | 58.5, 254.9 |
| 12 | medium | 2 to 4 | 46.7 | 93.0 | 100.0 | 100.0 | 1.18, 2.39 | 13.6, 49.1 | 29.3, 111.5 |
| 12 | hard | 4 to 8 | 66.7 | 99.7 | 100.0 | 100.0 | 1.00, 1.47 | 14.1, 47.6 | 19.5, 73.9 |
| 12 | expert | 2 to 4 | 57.3 | 93.7 | 100.0 | 100.0 | 1.33, 2.35 | 41.3, 104.2 | 70.0, 214.1 |
| 12 | master | 4 to 8 | 39.7 | 89.0 | 100.0 | 100.0 | 1.17, 2.83 | 73.3, 164.5 | 189.1, 668.4 |

A band takes about twice the attempts, for medium 6×6 boards three times. Of the calls for
an expert puzzle of that size, 3 in 100 find none in the band with the 300 seeds of the
table. With 5000 seeds it is 5 in 100, and 1 in 200 of the calls for a medium puzzle. On 7×7
boards, which the table leaves out, about 1 in 100 of the calls for an expert puzzle finds
none, and the band takes nearly three times the attempts for them
(`bands -n 6,7 --seeds 5000`). **It is off by default.** It would be cheap to turn on, but
that the count says how long a person takes is an assumption that nobody has checked with
players.

## Looking at puzzles

```bash
cargo run --release -p zebra-loop-generator --example gallery -- 8 hard rocks-4 0 6
```

prints puzzles beside their solutions, with their compact form, their steps and their
bottlenecks. The arguments are the size, the difficulty, the terrain (`auto`, `open`,
`scattered-4`, `rocks-6`), the first seed and the number of puzzles.

## What seeds share

A seed names one puzzle for each size and difficulty. Its puzzles at several difficulties,
and the puzzles of different seeds, are not always strangers to each other. A program that
hands out puzzles by their seeds should know three things about that. The numbers are for
the seeds 0 to 999 with the default parameters:

`cargo run --release -p zebra-loop-analysis -- variety -n 6,7,8,9,10 --seeds 1000`

**One seed often has the same solution at several difficulties.** An attempt draws its
black cells and its loop before the difficulty plays a part, see [Method](#method). So
calls that differ in the difficulty alone try the same boards with the same loops in the
same order, and those that find their difficulty at the same attempt return the same board
and loop. Seeds with the same solution, in percent:

| n | easy and hard | two or more of the five | all five |
|---:|---:|---:|---:|
| 6 | 33.2 | 81.8 | 0.3 |
| 7 | 58.7 | 95.2 | 1.7 |
| 8 | 82.1 | 99.4 | 10.2 |
| 9 | 90.7 | 99.9 | 15.1 |
| 10 | 95.7 | 100.0 | 29.2 |

Such puzzles still differ in their walls and counts, as their difficulties ask. But who
has solved one of them knows the loop of the other. Puzzles of one size that go to the
same people, on one day for example, need a seed each. A page that has one number in its
address for all difficulties makes a seed for each from it: five times the number plus
the place of the difficulty, say. A call without a difficulty returns the puzzle of its
first attempt, which has the loop of every difficulty that the seed finds at its first
attempt.

**Small boards repeat.** Different seeds can give the very same puzzle: `zebra-loop
generate -n 6 --difficulty hard` prints one puzzle for `--seed 16` and for `--seed 89`.
Others give one puzzle turned or mirrored, and others again different puzzles with one
solution, as `--seed 22` and `--seed 56` do with `-n 6 --difficulty easy`. The table has
how many different puzzles the 1000 seeds give, how many are left when the eight images of
a puzzle count as one, how many different solutions the puzzles have, a turned or mirrored
one counting as another, and how many of the 1000 puzzles have no clue, or two at most:

| n | Difficulty | different puzzles | up to turning and mirroring | different solutions | no clue | two clues at most |
|---:|---|---:|---:|---:|---:|---:|
| 6 | easy | 990 | 948 | 931 | 8 | 151 |
| 6 | medium | 971 | 830 | 859 | 1 | 101 |
| 6 | hard | 989 | 916 | 887 | 0 | 66 |
| 6 | expert | 939 | 729 | 731 | 13 | 85 |
| 6 | master | 980 | 876 | 814 | 0 | 8 |
| 7 | easy | 1000 | 1000 | 997 | 0 | 27 |
| 7 | medium | 1000 | 1000 | 999 | 3 | 28 |
| 7 | hard | 1000 | 1000 | 999 | 0 | 17 |
| 7 | expert | 1000 | 999 | 998 | 4 | 36 |
| 7 | master | 999 | 999 | 998 | 0 | 1 |
| 8 | easy | 1000 | 1000 | 1000 | 0 | 1 |
| 8 | medium | 1000 | 1000 | 1000 | 0 | 0 |
| 8 | hard | 1000 | 1000 | 1000 | 0 | 1 |
| 8 | expert | 1000 | 1000 | 1000 | 0 | 4 |
| 8 | master | 1000 | 1000 | 1000 | 0 | 0 |
| 9 | easy | 1000 | 1000 | 1000 | 0 | 1 |
| 9 | medium | 1000 | 1000 | 1000 | 0 | 0 |
| 9 | hard | 1000 | 1000 | 1000 | 0 | 1 |
| 9 | expert | 1000 | 1000 | 1000 | 0 | 3 |
| 9 | master | 1000 | 1000 | 1000 | 0 | 0 |
| 10 | easy | 1000 | 1000 | 1000 | 0 | 0 |
| 10 | medium | 1000 | 1000 | 1000 | 0 | 1 |
| 10 | hard | 1000 | 1000 | 1000 | 0 | 0 |
| 10 | expert | 1000 | 1000 | 1000 | 0 | 2 |
| 10 | master | 1000 | 1000 | 1000 | 0 | 0 |

From size 7 on, nearly every seed has a puzzle of its own, but not every one: 10,000 seeds
give 9977 different medium 7×7 puzzles (`variety -n 7 --seeds 10000`). A program that must
not show a puzzle twice compares the
[compact forms](../zebra-loop-core/README.md#compact-form) or the JSON texts of the
puzzles, whatever the size. That finds the very same puzzle only: a turned or mirrored one
has another text, and one with the same loop and other clues is found by comparing the
solutions. The boards of size 4
and 5 have far fewer puzzles: the 1000 seeds give 76 different easy 4×4 puzzles, 15
without the turned and mirrored ones (`variety -n 4 --seeds 1000`).

**A few puzzles show no clue.** Where the techniques find the loop from the black cells
alone, every wall and every count goes, and the puzzle is a board with black cells and
nothing else, like that of `zebra-loop generate -n 6 --seed 0 --difficulty expert`. It has
one solution and its difficulty, as every puzzle has, but nothing on it says what the
numbers are for. Such puzzles are rare from size 6 on: none is among these seeds from
size 8 on, and one among the 20,000 puzzles of the seeds 0 to 3999 of size 8 (`variety
-n 8 --seeds 4000`). Of the 1000 easy 4×4 puzzles, 161 are such, by the run of size 4
above. A program that wants none counts the walls and counts of a puzzle and takes
another seed for one without.

## Versions

`GENERATOR_VERSION` goes up whenever any seed would give another puzzle: after a change of
the method, of the lists of `Auto`, or of what the techniques of the solver reach or how
difficult they are. A call without a difficulty uses the whole ladder, so it changes with
every technique that is added. [`tests/data/auto.txt`](tests/data/auto.txt) pins what the
default parameters give for 48 seeds of every size,
[`tests/data/golden.txt`](tests/data/golden.txt) the puzzles of some seeds on given
terrains, with their solutions. The header of the latter says how to write both again. That
command refuses as long as a record that the files have before and after gives another
puzzle, difficulty or number of attempts and the constant has not gone up. It does not
compare a record that is taken out in the same step, or whose size, seed, difficulty or
terrain is written in another way, and none that the files never had.

The crate makes the puzzles of its own version only; there is no way to ask it for those
of an earlier one. So a seed stands for a puzzle only as long as the version stays, and a
program that has to show a puzzle again later stores the puzzle and not its seed alone: as
the JSON of the `Puzzle`, or in the
[compact form](../zebra-loop-core/README.md#compact-form), which has 73 characters for a
10×10 puzzle and which `Puzzle::to_compact` and `zebra-loop generate --format compact`
write. Both hold the puzzle and nothing else, and neither is frozen yet:
[`zebra-loop-core`](../zebra-loop-core/README.md) names the tests that pin them, where a
change of them shows. A program that checks finished boards or asks for hints stores the
solution with it, and one that shows the difficulty stores that too: a later version of
the techniques can rate the same puzzle otherwise. Who keeps the seed as well keeps the
version with it: only the two together say which puzzle the seed stood for.
`generate_puzzle` of [`zebra-loop-wasm`](../zebra-loop-wasm/README.md) and
`zebra-loop generate --format json` give the version with every puzzle, and
`zebra-loop --version` prints it. A Rust program takes the constant: the JSON of
`Generated` does not have it.

What the versions changed:

- **2**: a what-if makes a puzzle master, also a short one, which left it expert before.
  With the default parameters the seeds of easy, medium and hard give the puzzles of version
  1, and so does a call without a difficulty, which can name master where it named expert.
  At sizes 6 to 10 two of three expert seeds give another puzzle, and of the master seeds
  two of five on 6×6 boards and one of six on 10×10 boards. A puzzle of version 1 has the
  difficulty that it had, unless it was expert and takes a what-if: then it is master now.
  `bottlenecks` counts the short what-ifs of a master puzzle too, and no longer the areas of
  one that was expert before. `proposed_band` has other bands for expert from size 11 up and
  for master from size 9 up. So a call with a band can give another puzzle unless it asks
  for easy, medium or hard.
- **1**: the first version.

Files of other crates hold puzzles of seeds too, and their tests fail after a change of
the generator until they are written again:
[`wire.json`](../zebra-loop-wasm/tests/data/wire.json) of
[`zebra-loop-wasm`](../zebra-loop-wasm/README.md#when-the-format-changes) with the
example of `generate_puzzle` in its README,
[`session.txt`](../zebra-loop-cli/tests/data/session.txt) of
[`zebra-loop-cli`](../zebra-loop-cli/README.md#tests) with the examples of its README, and
of [`zebra-loop-analysis`](../zebra-loop-analysis/README.md#regenerating-the-document) the
small runs in its `tests/data` and the lists of puzzles in
[docs/logic-solver-analysis.md](../../docs/logic-solver-analysis.md). Each README says
how, and for the small runs the comments above their tests. Some tests name a seed for
what its puzzle is like and may need another one then, among them a test of
`zebra-loop-wasm` that wants a puzzle on which the search is long, and one of
`zebra-loop-analysis` that takes a technique away from a puzzle.
`zebra-loop-analysis` also goes through the steps of an attempt in code of its own
(`src/puzzles.rs`, `src/terrains.rs`), which has to be changed with the method.

No test reads the tables of this file or the numbers in its text. A table with a command
beside it is made again with that command; the table of
[crowded terrain](#crowded-terrain) has none. Only the seeds that the text names are held
by a test, in `tests/promises.rs`.

## Tests

- `tests/method.rs`: the generator against a second implementation, written from the
  documentation with every random draw, that solves by `trace` where the crate asks
  `solvable`.
- `tests/promises.rs`: some 1200 puzzles of all sizes, terrains and difficulties. The exact
  solver finds the solution and no other, the rating is right, no clue can be spared, the
  black cells are those of the terrain, no wall touches a black cell. Results repeat,
  seeds differ, attempts are counted and limited, and one without a loop keeps the puzzle
  that was found before it. The proposed bands are written down once more, and the seeds
  that this file names give what it says.
- `tests/golden.rs`: the pinned puzzles. Every entry of every list of `Auto` is the terrain
  of one of them at least. And the check of the command that writes them: what it refuses
  and what it lets through, on files made by hand and on copies of the pinned ones.
- `tests/terrain.rs`: numbers and shapes of black cells, the lists of `Auto` written down
  once more, and its weights; the names of the terrains.
- `tests/errors.rs`: every error.
- `tests/serde.rs`: the serde forms, with the feature.

`cargo test -p zebra-loop-generator` takes about a minute. A larger sample of the
promises takes some minutes:

```bash
cargo test -p zebra-loop-generator --release --test promises -- --ignored
```

## Features

- `serde`: turns on the feature of the same name of `zebra-loop-core` and
  `zebra-loop-solver`, and `Serialize` and `Deserialize` for `Generated`, `Params` and
  `Terrain`. A terrain is `"auto"`, `"open"`, `{ "scattered": 4 }` or `{ "rocks": 6 }`,
  a band `{ "start": 2, "end": 4 }`, and what is missing in the parameters has its
  default.
