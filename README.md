# zebra-loop

A generator, solver and web player for Zebra Loop, a single-loop logic puzzle:
draw one closed loop that passes through every open cell of a square grid exactly
once. A number outside the grid tells how many times the loop crosses that grid
line; the loop cannot cross a wall or enter a black cell.

The rules were chosen by a study of five clue systems on top of the base rule. The
[`lab/`](lab/README.md) workspace holds the code of that study, and
[`docs/rule-lab.md`](docs/rule-lab.md) reports what was measured and why the rule
was chosen. The engine and the player are being built on it.

## Development

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all --check
```

## License

MIT. See [LICENSE](LICENSE).
