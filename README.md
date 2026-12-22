# zebra-loop

A generator, solver and web player for Zebra Loop, a single-loop logic puzzle:
draw one closed loop that passes through every open cell of a square grid exactly
once. A number outside the grid tells how many times the loop crosses that grid
line; the loop cannot cross a wall or enter a black cell.

The rules were chosen by a study of five clue systems on top of the base rule. The
[`lab/`](lab/README.md) workspace holds the code of that study, and
[`docs/rule-lab.md`](docs/rule-lab.md) reports what was measured and why the rule
was chosen. The engine and the player are being built on it.

## Workspace layout

| Crate / directory | Description |
|---|---|
| [zebra-loop-core](crates/zebra-loop-core/README.md) | Shared types: the ids of a board, puzzles, solutions, a player's marks, their text and serde forms, and a seedable random number generator. |
| [zebra-loop-sampler](crates/zebra-loop-sampler/README.md) | The loops of a board: counting them exactly, listing them in a fixed order, drawing them uniformly, and random solved boards. |
| [zebra-loop-solver](crates/zebra-loop-solver/README.md) | What can be derived about a puzzle: the state of a board with switchable propagation rules, an exact solver that finds its solutions, and a logic solver that goes step by step with named techniques and rates the puzzle. |
| [lab/](lab/README.md) | The research code behind the choice of the rules. The product does not depend on it. |

## Development

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace
cargo test --workspace --all-features
```

The second run of clippy and of the tests covers the code behind the `serde`
features. Without `--workspace`, cargo works on the crates of the product only and
leaves the lab out.

## License

MIT. See [LICENSE](LICENSE).
