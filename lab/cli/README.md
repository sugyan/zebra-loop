# lab-cli

The `lab` binary of the rule lab: the measurement study and its tables, the
puzzles of the sample page and their check from scratch. `lab` without
arguments prints the usage of each command.

```text
cargo run --release -p lab-cli -- samples --out samples.json
cargo run --release -p lab-cli -- verify samples.json
cargo run --release -p lab-cli -- study --scale named --out rows.jsonl
cargo run --release -p lab-cli -- report rows.jsonl --out tables.md
```

## Samples

`lab samples` writes the puzzles of the sample page (`lab/player/README.md`
describes the file): 44 samples with the default options.

- Eight for every variant, from one plan: a 6×6 tutorial; an easy, a
  medium, a medium one with two black cells, a hard and an expert 8×8
  puzzle; a medium and a hard 10×10 one. The file has them in this order,
  by size and within a size by level. The tier of each level is a
  rung of the study (`basic`, `local`, `regions`, `what-if-1`), and the
  sample is the typical one of the first puzzles of exactly that tier.
- Four more for line counts, of the level "Fairly hard" (「ややむずかしい」)
  between medium and hard: `fords-8-fairly-hard-1` to `-3` (the third with
  two black cells) and `fords-10-fairly-hard`. Their tier `lines` is no rung
  of the study: the local techniques, "two-ways-in" and "colour-count" on
  all the cells on one side of a grid line with a line count (the mode
  `Areas::Lines` of `lab-rate`). Such a puzzle is solved there and not at
  `basic` or `local`. Each is the first puzzle of its own boards whose trace
  has the colour counts its entry asks for, and the file has the three 8×8
  ones after the medium 8×8 sample of line counts with black cells and the
  10×10 one after the medium 10×10 sample, each before the hard sample of
  its size.

The steps of a sample are the trace of the whole ladder, with "colour-count"
on the regions of the sample's tier: on every region but for a fairly hard
puzzle, where every count of colours is on one side of one numbered grid
line. A count of colours on all the cells on one side of a grid line that
rests on the number of that line goes by the name "Colours along a line"
(「格子線の色分け」) and is told in the words of the tips of one grid line,
in the samples of every level.

`lab verify` measures the tier of every sample again, `lines` included, and
derives its steps, small print and label in the mode of that tier; a file
in which any of them differ is wrong.

## Examples

```text
cargo run --release -p lab-cli --example band_tier -- 200 100 3
cargo run --release -p lab-cli --example band_identity -- 60
```

`band_tier` measures tiers of colour counts on bands for line counts: on
every band, on the bands between numbered grid lines, and on one side of a
numbered grid line (`lines`), how many of the puzzles thinned for the last
two each of them solves, and what is left of the tier `lines` for a solver
who also counts the lines along a row. `band_identity` measures how much of the
rated difficulty of line counts a count of the lines inside a band
explains.
