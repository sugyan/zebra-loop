# zebra-loop-web

The demo app of Zebra Loop, built with React, TypeScript, Vite and Tailwind CSS v4 on top of [`zebra-loop-player`](../zebra-loop-player/README.md).

**It does not generate puzzles yet.** Until the Rust crates run in the browser as WebAssembly, a stand-in engine ([`src/engine/fixture-engine.ts`](src/engine/fixture-engine.ts)) gives one fixed puzzle per size, whatever the seed and the difficulty, and no hints.

## Parameters in the URL

| Parameter    | Values                                                             |
| ------------ | ------------------------------------------------------------------ |
| `n`          | The size: `6`, `8` or `10`.                                        |
| `seed`       | A whole number below 2^64.                                         |
| `difficulty` | `easy`, `medium`, `hard`, `expert` or `master`. It may be missing. |
| `lang`       | `en` or `ja`. Without it the language of the browser decides.      |

A URL with `n` and `seed` opens that puzzle. One that has only a part of this, or a value that there is not, opens the form with what is valid and says that it leads to no puzzle; what is not valid leaves the URL. The app writes the three parameters of the puzzle when it generates one and takes them away when the player leaves it. The switch in the header writes `lang`.

## Light and dark

The page and the player on it are dark where the operating system is.

## A game over a reload

The app keeps the marks of the puzzle on the screen in `window.sessionStorage`, and with the parameters in the URL a reload, Back and Forward bring the game back as it was. Undo has nothing to take back then. A puzzle that is left with "New puzzle" starts clean when it comes again. The storage belongs to the tab: a new tab starts the same puzzle fresh, while one that the browser duplicates begins with a copy.

## Development

The player is linked as `file:../zebra-loop-player` and compiled from its source, so its dependencies have to be installed as well:

```bash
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
