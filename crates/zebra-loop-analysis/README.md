# zebra-loop-analysis

Development-only tools that measure what the [generator](../zebra-loop-generator/README.md)
and the logic solver of [`zebra-loop-solver`](../zebra-loop-solver/README.md) do. They are
there to answer questions like "how often do we get a master puzzle on a 6×6 board?" or
"what happens to expert puzzles without `area-colours`?", and to choose the numbers that
the generator works with.

The output of `report` is the generated part of
[docs/logic-solver-analysis.md](../../docs/logic-solver-analysis.md), which also says what
the numbers mean. The tables in the README of the generator that have a command beside
them come from `terrains`, `cost`, `spread`, `variety` and `bands`.

## Subcommands

```bash
cargo run --release -p zebra-loop-analysis -- <subcommand> [args]
```

About many puzzles of one size, for the seeds 0, 1, 2 and so on:

- `batch-difficulty -n <N> [--seeds <K>] [--terrain <T>]`: puzzles with no difficulty asked
  for: their ratings, what is left of their clues, the steps of each technique.
- `target-yield -n <N> --difficulty <LEVEL> [--samples <K>] [--max-attempts <M>] [--terrain <T>]`:
  how often the generator reaches the difficulty exactly, and in how many attempts.
- `technique-necessity -n <N> --difficulty <LEVEL> --disable <T1,T2,...> [--samples <K>] [--max-attempts <M>] [--terrain <T>]`:
  what becomes of puzzles of a difficulty when these techniques are switched off: how many
  used one of them, and how many take a harder technique then or are not solved at all.
- `texture-scan -n <N> --difficulty <LEVEL> [--samples <K>] [--top <K>] [--markdown] [--reference <SEED>] [--max-attempts <M>] [--terrain <T>]`:
  how the hardest steps are spread over each puzzle, with the grindiest and the smoothest
  puzzles.

About single puzzles, as `generate` makes them:

- `explain -n <N> --seed <SEED> [--difficulty <LEVEL>] [--disable <T1,T2,...>] [--terrain <T>]`:
  the puzzle, every step of its trace in a sentence, and its numbers.
- `texture -n <N> --seed <SEED> [--difficulty <LEVEL>] [--terrain <T>]`: its texture in full.
- `bottleneck -n <N> [--difficulty <LEVEL>] [--terrain <T>] <SEED>...`: its bottleneck
  count, round by round.

About the choices of the generator. `<SIZES>` is a list like `6,8,10`, and there is a row
for every difficulty:

- `terrains -n <N> --difficulty <LEVEL> [--seeds <K>]`: open boards, scattered cells and
  rocks of up to a sixth of the board next to each other.
- `cost -n <SIZES> [--seeds <K>]`: attempts, times and memory of a call.
- `spread -n <SIZES> [--seeds <K>]`: how much the puzzles of one difficulty differ.
- `variety -n <SIZES> [--seeds <K>]`: how many seeds have the same solution at several
  difficulties (one row for each size), and how many different puzzles and how many
  different solutions the seeds give; a turned or mirrored solution counts as another
  one. A puzzle that misses its difficulty, as happens at sizes 4 and 5, is counted
  under the one that was asked for.
- `bands -n <SIZES> [--seeds <K>] [--filter band,steps,rounds]`: what it costs to keep only
  puzzles with some number of bottlenecks.

And all of the document:

- `report [-n <SIZES>] [--samples <K>] [--large-samples <K>] [--max-attempts <M>]`: runs the
  suite and prints the tables in Markdown. Progress goes to standard error.

A technique is named by its id, as in `LADDER`. A terrain is `auto` (the default), `open`,
`scattered-4` or `rocks-6`. The same arguments print the same bytes, except for the times
that `terrains`, `cost` and `bands` measure. `--help` lists the options with their defaults.

## Example

What becomes of expert puzzles without the counts of areas? One line for each seed, and
then:

```bash
cargo run --release -p zebra-loop-analysis -- technique-necessity \
  -n 8 --difficulty expert --samples 200 --disable area-colours
```

```text
=== Summary (n=8, target=expert, terrain=auto, samples=200, disable=[area-colours]) ===
  missed the difficulty: 0
  puzzles tested:        200
  used a disabled one:   200
  still solved, same:    0
  still solved, easier:  0
  still solved, harder:  186
  became unsolvable:     14
```

Every one of them uses `area-colours`, the only technique of that difficulty. Without it
most turn into master puzzles, where a what-if stands in for it. The others are not solved
at all: the counts show things there that no what-if of four rounds does.

## Regenerating the document

After a change of what the techniques reach, of the ladder or of the generator:

```bash
cargo run --release -p zebra-loop-analysis -- report > /tmp/report.md
cargo run --release -p zebra-loop-analysis -- \
  bands -n 6,8,10 --seeds 300 --filter band,steps,rounds > /tmp/bands.md
```

takes about 15 to 25 minutes on one core. Each of the two goes between the `BEGIN GENERATED`
and `END GENERATED` lines that name its command. The prose around them is written by hand
and has to be read again: it quotes the tables.

`cargo test -p zebra-loop-analysis` holds a small report to a pinned one
([`tests/data/report.md`](tests/data/report.md)), and the lists of puzzles in the document to
what `texture-scan` prints. The full comparison repeats both runs:

```bash
cargo test --release -p zebra-loop-analysis --test document -- --ignored
```

## Tests

The metrics are tested on traces and counts made by hand, with one, several or no bursts of
hard steps; techniques switched off on puzzles of every difficulty. The rounds themselves
are tested in `zebra-loop-solver`, on boards of two independent halves and against a second
implementation. `tests/commands.rs` runs the program: every command twice, for the same
bytes, a small `spread` and a small `variety` against pinned ones
([`tests/data/spread.md`](tests/data/spread.md),
[`tests/data/variety.md`](tests/data/variety.md)), three numbers of `variety` against the
generator itself, and what it says to arguments that make no sense.
