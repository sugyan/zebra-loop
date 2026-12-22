# zebra-loop-player

React component for playing Zebra Loop puzzles, with a pluggable engine for generating puzzles and giving hints.

So far the package draws: a puzzle, the marks of a player and a finished loop. Playing (drawing the loop, checking it, hints, the rules, Japanese texts) and the ready-made app around the player are still to come.

The package does not depend on how its engine works: it has the `ZebraLoopEngine` interface but no implementation, which each host provides.

## Status

Not published to npm. Inside this repository it is used as `"zebra-loop-player": "file:../zebra-loop-player"`, which is what [`zebra-loop-web`](../zebra-loop-web/README.md) does. The entry points are TypeScript sources, so the bundler of the host has to compile `.ts` and `.tsx` files from `node_modules`, and has to use one copy of React (`resolve.dedupe` in Vite).

## Usage

```tsx
import { BoardView } from "zebra-loop-player";
import { easy8 } from "zebra-loop-player/fixtures";
import "zebra-loop-player/styles.css";

function App() {
  return <BoardView puzzle={easy8.puzzle} />;
}
```

| Prop of `BoardView` | Purpose                                                                       |
| ------------------- | ----------------------------------------------------------------------------- |
| `puzzle`            | The puzzle to draw.                                                           |
| `board`             | The marks of a player: `lines` and `crosses`.                                 |
| `loop`              | A finished loop, drawn in place of the marks and in the colour of a solution. |

`<Player puzzle solution engine />` is the surface that a puzzle will be played on. Today it is only a frame around the board: its other props are typed, and have no effect yet.

`zebra-loop-player/fixtures` has three puzzles with their solutions, for tests and demos.

## Data

Puzzles, solutions and boards are plain objects in the JSON shape that the Rust crates read and write:

```ts
interface Puzzle {
  n: number; // board size, 2 to 16
  black: number[]; // cell ids
  walls: number[]; // side ids
  vertical: (number | null)[]; // counts of the vertical grid lines 1 to n - 1
  horizontal: (number | null)[]; // counts of the horizontal grid lines 1 to n - 1
}

interface Solution {
  n: number;
  lines: number[]; // ids of the sides that the loop crosses
}

interface Board {
  lines: number[]; // side ids
  crosses: number[]; // side ids
}
```

The class `Grid` has the arithmetic of the ids. The cell in row `r` and column `c`, both counted from 0, is `r * n + c`. A side is the border between two neighbouring cells: `r * (n - 1) + c` between `(r, c)` and `(r, c + 1)`, and `n * (n - 1) + r * n + c` between `(r, c)` and `(r + 1, c)`.

## Styling

`./styles.css` is a Tailwind CSS v4 source file. The host runs Tailwind on it, for example with `@tailwindcss/vite`; the file itself tells Tailwind where the classes of this package are. `npm run build:css` writes a plain stylesheet to `dist/styles.css`.

The board fills the width it is given, up to a maximum. That maximum and all colours of the board are CSS variables, listed in [`src/styles/app.css`](src/styles/app.css). Set them on `:root` or on an element around the board:

```css
.my-board {
  --zebra-board-max-width: 480px;
  --zebra-line: #b4236a;
}
```

The board has a light look only.

## Development

```bash
cd packages/zebra-loop-player
npm ci
npm run lint
npm run format:check
npm run typecheck
npm test
```
