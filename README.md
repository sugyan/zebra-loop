# loop-puzzle (working title)

A generator, solver and web player for a single-loop logic puzzle: draw one closed
loop that passes through every open cell of a square grid exactly once.

The project is at the rule-research stage. The [`lab/`](lab/README.md) workspace
compares several clue systems on top of that base rule before the engine and the
player are built.

## Development

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all --check
```
