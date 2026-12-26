# zebra-loop-web

The demo app of Zebra Loop, built with React, TypeScript, Vite and Tailwind CSS v4 on top of [`zebra-loop-player`](../zebra-loop-player/README.md).

It generates its puzzles in the browser: the Rust crates run there as WebAssembly, from the package [`zebra-loop-wasm`](../../crates/zebra-loop-wasm/README.md). There is no server behind it.

The workflow [`Web`](../../.github/workflows/web.yml) runs for pushes and pull requests that change the packages, the crates or the scripts, one run at a time on a branch; of pushes that come faster than the runs, only the newest gets one. On `main` it then deploys the demo to GitHub Pages, under the name of the repository, after its checks and the browser tests have passed. The deployed demo is at <https://sugyan.com/zebra-loop/>.

## Parameters in the URL

| Parameter    | Values                                                                          |
| ------------ | ------------------------------------------------------------------------------- |
| `n`          | The size: `6`, `7`, `8`, `9` or `10`.                                           |
| `seed`       | A whole number below 2^64.                                                      |
| `difficulty` | `easy`, `medium`, `hard`, `expert` or `master`. It may be missing.              |
| `v`          | The version of the generator that made the puzzle, a number. It may be missing. |

A URL with `n` and `seed` opens that puzzle. One that has only a part of this, or a value that there is not, opens the form with what is valid and says that it leads to no puzzle; what is not valid leaves the URL. The app writes the four parameters of the puzzle when it generates one and takes them away when the player leaves it. All other parameters stay as they are.

The page passes no texts to the player, so that it shows those that the player has. How a host shows others is in the [README of the player](../zebra-loop-player/README.md#texts-and-languages).

A seed that the app chooses itself, for the form without one and for "Next puzzle", has at most nine digits, so that it can be read out and written down. That is a thousand million puzzles for each size and difficulty. The form and the links take every seed below 2^64.

A seed gives another puzzle once the generator has changed, and its version changes with that. A link with a `v` that is not the present version opens the puzzle that this version makes, and with it comes a line that says that it may not be the one that was shared. The line belongs to that puzzle: it is there while the puzzle with the size, the seed and the difficulty of the link is on the screen, also when that was generated only at a second try, and it goes with the puzzle or when it is closed. `v` becomes the present version as soon as that puzzle is there, since the URL of a puzzle on the screen is that of this puzzle; so a reload no longer shows the line. (While the form stands in for a puzzle of a link that was cancelled or could not be made, the URL still names that puzzle, for a reload.) A link without `v` is taken as it is.

Where the page may not write its URL or has no storage, as in a sandboxed frame, a link or a reload does not bring the puzzle back, and everything else works.

## The engine

[`src/engine/wasm-engine.ts`](src/engine/wasm-engine.ts) is the `ZebraLoopEngine` of the player. It runs the package in a Web Worker ([`engine.worker.ts`](src/engine/engine.worker.ts)), since a large puzzle can take half a second, and starts it with the page, so that it is there when somebody presses Generate.

- **Messages.** The page sends a call with an id, and the worker answers with the id and the JSON text that the package returned, or the message of its error. [`protocol.ts`](src/engine/protocol.ts) has the types.
- **Cancel.** A computation in WebAssembly stops only with its worker. When the signal of a call aborts, the engine ends the worker and starts another one, which gets the calls that are still waiting.
- **What Cancel costs.** The new worker loads its script and the package again. Mostly the browser still has both files. Where it does not, that fails without a connection, and also after the site was deployed anew while the page was open, since the files of the new version have other names. The worker that Cancel ended was the last to have the old ones, so the page can then make no puzzle and give no hint.
- **Failure.** If the worker or the package does not load, every call that waits is rejected with the reason, and the next call tries again with a new worker. The form says that the puzzle could not be generated, with the reason in small letters under it, and stays as it is. A page that was offline for a moment works again when the connection is back. One whose files are gone from the server does not, and only a reload helps, which loads the new version.
- **No answer.** The page does not wait for a hint for ever: after ten seconds the engine gives up on the worker as if it had failed. There is no such limit for a puzzle, which may take longer and which the player can cancel.
- **A trap.** Where the package does not return an error but breaks off in the middle of its work, that call is rejected, and a new worker takes over as after Cancel. The memory of the old one may be in any state.

A document without an origin of its own, which is what `sandbox` without `allow-same-origin` makes of a frame, may not start a worker from a file. The engine then starts a stub in a `data:` URL that imports the file. For such a frame the server has to send `Access-Control-Allow-Origin: *` with the files, or the page itself does not load.

## Light and dark

The page and the player on it are dark where the operating system is.

## A game over a reload

The app keeps the marks of the puzzle on the screen in `window.sessionStorage`, and with the parameters in the URL a reload, Back and Forward bring the game back as it was. Undo has nothing to take back then. A puzzle that is left with "New puzzle" starts clean when it comes again. The storage belongs to the tab: a new tab starts the same puzzle fresh, while one that the browser duplicates begins with a copy.

## Development

The player is linked as `file:../zebra-loop-player` and compiled from its source, so its dependencies have to be installed as well. The WebAssembly package is linked as `file:../../crates/zebra-loop-wasm/pkg`, a directory that is not in the repository. It has to be built before `npm ci`, and again after every change in the crates ([how](../../crates/zebra-loop-wasm/README.md#building)):

```bash
wasm-pack build --target web crates/zebra-loop-wasm
(cd packages/zebra-loop-player && npm ci)

cd packages/zebra-loop-web
npm ci
npm run dev            # start the dev server
npm run build          # type-check and build for production
npm run preview        # serve the production build
npm run lint           # ESLint
npm run format:check   # Prettier
npm run typecheck      # tsc
npm test               # Vitest
npm run e2e            # Playwright, see below
```

`BASE_PATH` sets the path that the site is served under:

| `BASE_PATH`           | The build works                                 |
| --------------------- | ----------------------------------------------- |
| not set, which is `/` | at the root of a host.                          |
| `/zebra-loop/`        | under that path; it begins and ends with a `/`. |
| `./`                  | in any directory of a host.                     |

```bash
BASE_PATH=/zebra-loop/ npm run build
```

The files have to come from a server: a page that is opened as a `file:` can load neither the scripts nor the worker.

### Browser tests

The tests in [`e2e/`](e2e) open the production build in Chromium, with the real worker and the real WebAssembly package. `npm run e2e` makes the build and serves it on port 4173. There are two projects, a desktop window of 1280×800 with a mouse and a phone of 360×640 with a finger; `npm run e2e -- --project phone` runs one of them.

- `play.spec.ts`: the browser makes the puzzles that the native code makes, for those of the [golden file](../../crates/zebra-loop-wasm/README.md#wire-format) that have a size on offer; a game of each size from its link to the solved puzzle, a reload, and back to the form; from a solved puzzle to the next one; and that one line too many across the whole loop is red at its two cells only.
- `room.spec.ts`: an answer that is longer than the room under the buttons leaves the board as it is.
- `form.spec.ts`: seeds and difficulties in the form, and the length of a seed that the app chooses.
- `hint.spec.ts`: a hint from its place to its marks on the board, games that the hints alone solve, a mistake, hints after Cancel and after a reload, that a wrong line is whole inside its ring, the marks that alone have an edge in the picture of a hint, the red of a what-if where it breaks a rule, and the picture of a hint in the dark look.
- `split.spec.ts`: a tap on a number and the split of its crossings by colour, the same by key, that its tallies have the marks of the board and fit in the room of the help, with wider letters too, and that what Check and a split say over something red leaves the board as it is.
- `howto.spec.ts`: the contents of How to play and the list of its techniques, with wider letters too; its part about the keyboard, and the way from a hint to the lesson of its technique and back.
- `loading.spec.ts`: Cancel while the package loads and while a puzzle is being computed, and what happens when the package or the worker does not load.
- `link.spec.ts`: links of another version, with wrong values and with a language, How to play, and a sandboxed frame.
- `layout.spec.ts`: the form, How to play, and the board with its numbers, its controls and the longest hints, at fifteen window sizes, once more with wider letters; that the board and the buttons keep their places from the empty board to the solved one and while a hint is open; that a hint keeps a distance from the buttons, has its own at its right edge, and hangs the rounds of a what-if on their numbers; that a hint whose name is one long word is no wider than its place and keeps the name in its head, and that a name of several words breaks between them; that the "?" and "New puzzle" of the header stay apart where a phone, upright or on its side, has just enough room for both in one row; that the answer of Check does not look like the help; that the lines break between phrases where the page, or an element around the player, is in Japanese; and whether every text can be read in the dark look.
- `base.spec.ts`: a sub-path and a relative base path.

The texts of a host can be longer than those of the player, and break their lines elsewhere. The tests with wider letters are for that: they give every text on the page a letter spacing of a tenth of an em, which makes it about a fifth longer (`setLetters` in [`support.ts`](e2e/support.ts)). Five things are true of the texts that the player has and are tested with those alone: how large the numbers of the board are on a phone, that the whole player fits on a phone of 360×640 under a bar of 32 px (the wider letters have that phone without the bar), that the list of the techniques is short, that the tallies of a split fit in the room over something red, and that the longest seed fits in its field.

`@playwright/test` is pinned to one version, because each version wants its own build of Chromium. This installs it:

```bash
npx playwright install chromium
```
