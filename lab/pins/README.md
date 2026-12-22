# lab-pins

The writers of the pinned test data of the product. The sampler and the solver of the
product were ported from the lab, and tests compare them with values that the lab
computed. The product does not depend on the lab, so these values are kept in data
files; this crate has one binary for each file, named after the product crate that
reads it.

| Binary | Writes | From | Read by |
|---|---|---|---|
| `sampler` | [`pinned.txt`](../../crates/zebra-loop-sampler/tests/data/pinned.txt): loop counts, loops by index and the draws of fixed seeds | `lab-frontier` | `tests/pinned.rs` of `zebra-loop-sampler` |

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
```

Afterwards `git diff` shows no change.

## Checking the files

`tests/committed.rs` compares what the writers write with the files in the repository:

```bash
cargo test -p lab-pins
```
