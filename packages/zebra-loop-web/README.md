# zebra-loop-web

The demo app of Zebra Loop, built with React, TypeScript, Vite and Tailwind CSS v4 on top of [`zebra-loop-player`](../zebra-loop-player/README.md).

For now it shows three fixed puzzles, with and without their solutions, so that the drawing of the board can be looked at. Generating puzzles in the browser, with the Rust crates as WebAssembly in a Web Worker and the parameters of the puzzle in the URL, is still to come.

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
npm test               # Vitest (there are no tests here yet)
```

`BASE_PATH` sets the path that the site is served under:

```bash
BASE_PATH=/zebra-loop/ npm run build
```
