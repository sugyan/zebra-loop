# lab-pins

The writers of the pinned test data of the product. The sampler and the solver of the
product were ported from the lab, and tests compare them with values that the lab
computed. The product does not depend on the lab, so these values are kept in data
files; this crate has one binary for each file, named after the crate or the module of
the product that is tested with it.

| Binary | Writes | From | Read by |
|---|---|---|---|
| `sampler` | [`pinned.txt`](../../crates/zebra-loop-sampler/tests/data/pinned.txt): loop counts, loops by index and the draws of fixed seeds | `lab-frontier` | `tests/pinned.rs` of `zebra-loop-sampler` |
| `solver` | [`lab.txt`](../../crates/zebra-loop-solver/tests/data/lab.txt): solutions, node counts and propagated marks of 396 puzzles | `lab-engine` | `tests/lab.rs` of `zebra-loop-solver` |
| `logic` | [`logic.txt`](../../crates/zebra-loop-solver/tests/data/logic.txt): the marks that four sets of techniques reach on 320 puzzles | `lab-rate` | `tests/logic/lab.rs` of `zebra-loop-solver` |
| `areas` | [`areas.txt`](../../crates/zebra-loop-solver/tests/data/areas.txt): what the colour count on all regions marks on 320 puzzles, alone and with other techniques | `lab-rate` | `tests/logic/lab.rs` of `zebra-loop-solver` |

**The values must never change.** Stored seeds and indices depend on those of the
sampler. When a test finds a difference, the code is wrong and not the file.

The crate depends on lab crates only. What it needs of the product's formats, such as
the compact form of a puzzle, it writes with code of its own, so that the values stay
independent of the code they check.

## Writing the files

Each binary prints its complete file, header included. From the root of the
repository:

```bash
cargo run --release -p lab-pins --bin sampler > crates/zebra-loop-sampler/tests/data/pinned.txt
cargo run --release -p lab-pins --bin solver > crates/zebra-loop-solver/tests/data/lab.txt
cargo run --release -p lab-pins --bin logic > crates/zebra-loop-solver/tests/data/logic.txt
cargo run --release -p lab-pins --bin areas > crates/zebra-loop-solver/tests/data/areas.txt
```

Afterwards `git diff` shows no change. The second takes about half a minute, the others
a moment.

## Checking the files

`tests/committed.rs` compares what the writers write with the files in the repository:

```bash
cargo test -p lab-pins
cargo test --release -p lab-pins -- --ignored
```

The first command checks `pinned.txt`, `logic.txt` and `areas.txt` whole and `lab.txt`
up to its last twelve puzzles. Those need searches of up to 63 000 nodes, most of them
for puzzles that are then left out, so the test of the whole file runs on request.
