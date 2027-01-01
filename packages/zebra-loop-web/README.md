# Zebra Loop demo page

The page at <https://sugyan.com/zebra-loop/>. It makes a puzzle in the browser, from a size, a seed and a difficulty, and lets you play it, with hints from the logic solver.

The generator and the solver are the WebAssembly of [`zebra-loop-wasm`](../../crates/zebra-loop-wasm/README.md). The board and everything around it come from [`puzzle-players`](https://github.com/sugyan/rizume/tree/main/web/players), which `package.json` installs from a Git tag of that repository. The page itself is `src/App.tsx`: it puts the two together, keeps the marks on the board for a reload, and keeps the puzzle's parameters in the URL, so that a link leads to the same puzzle as long as the generator's version stays the same.

## Development

Build the WebAssembly before `npm ci`, which installs it (requires [wasm-pack](https://drager.github.io/wasm-pack/)):

```bash
wasm-pack build --target web crates/zebra-loop-wasm

cd packages/zebra-loop-web
npm ci
npm run dev            # start the dev server
npm run build          # type-check and build for production
npm run preview        # serve the production build
npm run lint           # ESLint
npm run format:check   # Prettier
npm run smoke          # open the production build in a browser
```

`npm run smoke` opens the build in a headless Chromium: it makes a puzzle with the form, opens the puzzle of a link and applies a hint to it. It needs a build, and the browser: `npx playwright install chromium` fetches it, once for each version of Playwright, which is pinned to one version for that reason.

To take a newer player, install it by the name of its tag, `npm install github:sugyan/rizume#<tag>` with a tag such as `players-6e6cee15`, and see that the commit at `resolved` in `package-lock.json` is another one: after a change of the tag in `package.json` alone, `npm install` can keep the old commit there. Then build and run `npm run smoke`. Both can need a change with the player: `src/App.tsx` where its types have changed, and `smoke.mjs`, which finds its way by the texts and the button names of the player.
