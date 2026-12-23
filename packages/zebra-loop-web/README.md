# zebra-loop-web

The demo app of Zebra Loop, built with React, TypeScript, Vite and Tailwind CSS v4 on top of [`zebra-loop-player`](../zebra-loop-player/README.md).

It generates its puzzles in the browser: the Rust crates run there as WebAssembly, from the package [`zebra-loop-wasm`](../../crates/zebra-loop-wasm/README.md). There is no server behind it.

## Parameters in the URL

| Parameter    | Values                                                                          |
| ------------ | ------------------------------------------------------------------------------- |
| `n`          | The size: `6`, `8` or `10`.                                                     |
| `seed`       | A whole number below 2^64.                                                      |
| `difficulty` | `easy`, `medium`, `hard`, `expert` or `master`. It may be missing.              |
| `v`          | The version of the generator that made the puzzle, a number. It may be missing. |
| `lang`       | `en` or `ja`. Without it the language of the browser decides.                   |

A URL with `n` and `seed` opens that puzzle. One that has only a part of this, or a value that there is not, opens the form with what is valid and says that it leads to no puzzle; what is not valid leaves the URL. The app writes the four parameters of the puzzle when it generates one and takes them away when the player leaves it. The switch in the header writes `lang`.

A seed gives another puzzle once the generator has changed, and its version changes with that. A link with a `v` that is not the present version opens the puzzle that this version makes, and a line says that it may not be the one that was shared. When that line is closed, `v` becomes the present version. A link without `v` is taken as it is.

Where the page may not write its URL or has no storage, as in a sandboxed frame, a link or a reload does not bring the puzzle back, and everything else works.

## The engine

[`src/engine/wasm-engine.ts`](src/engine/wasm-engine.ts) is the `ZebraLoopEngine` of the player. It runs the package in a Web Worker ([`engine.worker.ts`](src/engine/engine.worker.ts)), since a large puzzle can take half a second, and starts it with the page, so that it is there when somebody presses Generate.

- **Messages.** The page sends a call with an id, and the worker answers with the id and the JSON text that the package returned, or the message of its error. [`protocol.ts`](src/engine/protocol.ts) has the types.
- **Cancel.** A computation in WebAssembly stops only with its worker. When the signal of a call aborts, the engine ends the worker and starts another one, which gets the calls that are still waiting.
- **Failure.** If the worker or the package does not load, every call that waits is rejected with the reason, and the next call tries again with a new worker. So a page that was offline for a moment needs no reload.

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
```

`BASE_PATH` sets the path that the site is served under:

```bash
BASE_PATH=/zebra-loop/ npm run build
```
