# zebra-loop

A generator, solver and web player for Zebra Loop, a single-loop logic puzzle:
draw one closed loop that passes through every open cell of a square grid exactly
once. A number outside the grid tells how many times the loop crosses that grid
line; the loop cannot cross a wall or enter a black cell.

**Demo:** <https://sugyan.com/zebra-loop/>

The rules were chosen by a study of five clue systems on top of the base rule. The
[`lab/`](lab/README.md) workspace holds the code of that study, and
[`docs/rule-lab.md`](docs/rule-lab.md) reports what was measured and why the rule
was chosen. The crates and packages below are the puzzle that came out of it.

## Workspace layout

| Crate / package / directory | Description |
|---|---|
| [zebra-loop-core](crates/zebra-loop-core/README.md) | Shared types: the ids of a board, puzzles, solutions, a player's marks, their text and serde forms, and a seedable random number generator. |
| [zebra-loop-sampler](crates/zebra-loop-sampler/README.md) | The loops of a board: counting them exactly, listing them in a fixed order, drawing them uniformly, and random solved boards. |
| [zebra-loop-solver](crates/zebra-loop-solver/README.md) | What can be derived about a puzzle: the state of a board with switchable propagation rules, an exact solver that finds its solutions, and a logic solver that goes step by step with named techniques and rates the puzzle. |
| [zebra-loop-generator](crates/zebra-loop-generator/README.md) | Puzzles of a chosen difficulty from a seed, with exactly one solution and no clue to spare. |
| [zebra-loop-wasm](crates/zebra-loop-wasm/README.md) | The generator, the solvers and the hint for JavaScript, as WebAssembly. |
| [zebra-loop-cli](crates/zebra-loop-cli/README.md) | The `zebra-loop` command: generates, solves and rates puzzles and gives hints in a terminal. |
| [zebra-loop-analysis](crates/zebra-loop-analysis/README.md) | For development only: measurements of the generator and the logic solver, which write the tables of [`docs/logic-solver-analysis.md`](docs/logic-solver-analysis.md). |
| [zebra-loop-player](packages/zebra-loop-player/README.md) | npm package: React components for playing a puzzle, with a pluggable engine for generating puzzles and giving hints. Other projects install it from the `player-dist` branch. |
| [zebra-loop-web](packages/zebra-loop-web/README.md) | npm package: the demo app, a web page that generates puzzles in the browser and plays them. |
| [lab/](lab/README.md) | The research code behind the choice of the rules. The product does not depend on it. |

The crates are not on crates.io. Another project takes them from this
repository, at a commit of its choice:

```toml
zebra-loop-core = { git = "https://github.com/sugyan/zebra-loop", rev = "<commit>", features = ["serde"] }
zebra-loop-generator = { git = "https://github.com/sugyan/zebra-loop", rev = "<commit>", features = ["serde"] }
```

`zebra-loop-core` has the types of a puzzle, a solution and a difficulty, and
the feature `serde` gives them their JSON forms. A site that also uses the
[WebAssembly package](crates/zebra-loop-wasm/README.md#building) builds it from
a checkout of the same commit, so that a seed gives the same puzzle on both
sides: `GENERATOR_VERSION` and `generator_version()` tell whether they agree.

There is no release yet, and nothing is frozen: the JSON forms, the compact
form of a puzzle and what the WebAssembly functions return may still change
from one commit to another, and so may the puzzles that the seeds give. A
project that keeps what the crates wrote looks at what has changed before it
takes a later commit. Tests pin the forms, so a change of one shows in their
files: [`serde.rs`](crates/zebra-loop-core/tests/serde.rs) and
[`compact.json`](crates/zebra-loop-core/tests/data/compact.json) of
`zebra-loop-core` for a puzzle, a solution, a board and a difficulty,
[`serde.rs`](crates/zebra-loop-generator/tests/serde.rs) of
`zebra-loop-generator` for the result and the parameters of the generator, and
[`wire.json`](crates/zebra-loop-wasm/tests/data/wire.json) of
`zebra-loop-wasm` for the shape of what its functions return. What
`zebra-loop` prints as JSON is pinned by the
[tests of `zebra-loop-cli`](crates/zebra-loop-cli/README.md#tests). Other
puzzles for the seeds show in a higher
[`GENERATOR_VERSION`](crates/zebra-loop-generator/README.md#versions).

## Development

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo clippy -p zebra-loop-core -p zebra-loop-sampler \
  -p zebra-loop-solver -p zebra-loop-generator --all-targets -- -D warnings
cargo test --workspace --all-features
```

The second run of clippy is for the libraries without their features: in a build of
the whole workspace the crates built on them turn the features on. Without
`--workspace`, cargo works on the crates of the product only and leaves the lab out.

In the browser the crates run as 32-bit WebAssembly. `wasm-pack` 0.14 makes the package,
and a script runs it in Node and compares it with the native code:

```bash
rustup target add wasm32-unknown-unknown
wasm-pack build --target web crates/zebra-loop-wasm
node crates/zebra-loop-wasm/tests/node/wire.mjs
```

The tests of the crates themselves run as 32-bit WebAssembly too, with Node (22 or later)
as the runner of the test binaries. Tests that expect a panic are skipped there, since the
target cannot unwind:

```bash
rustup target add wasm32-wasip1
CARGO_TARGET_WASM32_WASIP1_RUNNER="node --no-warnings $PWD/scripts/wasi-test-runner.mjs" \
  cargo test --target wasm32-wasip1 -p zebra-loop-core -p zebra-loop-sampler \
  -p zebra-loop-solver -p zebra-loop-generator -p zebra-loop-wasm
```

The npm packages have their own checks, to be run in `packages/zebra-loop-player`
and in `packages/zebra-loop-web`. The web package compiles the player from its
source, so `npm ci` comes first in both. It also depends on the WebAssembly package,
which has to be built before that, as above:

```bash
npm ci
npm run lint
npm run format:check
npm run typecheck
npm test
```

In `packages/zebra-loop-web`, `npm run e2e` builds the demo and tests it in Chromium,
which [Playwright](packages/zebra-loop-web/README.md#browser-tests) needs to be
installed once.

The player for other projects, which they install from the `player-dist` branch, is put
together by `scripts/build-player-dist.sh` and pushed by `scripts/publish-player-dist.sh`.
A script tests the two in a temporary directory, once `npm ci` has run in
`packages/zebra-loop-player`:

```bash
scripts/test-player-dist.sh
```

There are three workflows. [`Rust`](.github/workflows/rust.yml) runs the checks of the
crates, also as WebAssembly, and builds and tests the WebAssembly package.
[`Web`](.github/workflows/web.yml) runs the checks of the npm packages, the browser tests
and the test of the scripts. When all of the latter have passed on `main`, `Web` puts the
demo on GitHub Pages. [`Publish player-dist`](.github/workflows/player-dist.yml) builds
the player after a change of it on `main` and publishes the branch and a tag for the
build. It only moves the branch forward and never moves a tag.

## License

MIT. See [LICENSE](LICENSE).
