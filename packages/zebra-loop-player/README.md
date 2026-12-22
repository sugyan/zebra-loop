# zebra-loop-player

React components for playing Zebra Loop puzzles, with a pluggable engine for generating puzzles and giving hints.

`<Player>` lets one play a puzzle: draw the loop, set crosses, undo, and check the marks against the solution. `<PuzzleApp>` is the whole app around it, with a form that asks for a puzzle and a window that explains how to play. Both speak English and Japanese. Hints are still to come.

The package does not depend on how its engine works: it has the `ZebraLoopEngine` interface but no implementation, which each host provides.

## Status

Not published to npm. Inside this repository it is used as `"zebra-loop-player": "file:../zebra-loop-player"`, which is what [`zebra-loop-web`](../zebra-loop-web/README.md) does. The entry points are TypeScript sources, so the bundler of the host has to compile `.ts` and `.tsx` files from `node_modules`, and has to use one copy of React (`resolve.dedupe` in Vite).

The types are these sources too, and `skipLibCheck` does not pass over them: the compiler options of the host apply. The package compiles under `strict`; with stricter options, such as `noUncheckedIndexedAccess` or `exactOptionalPropertyTypes`, a host gets errors inside of it. A built distribution with declaration files, which ends both limits, is still to come.

## Usage

```tsx
import { Player, type Puzzle, type Solution } from "zebra-loop-player";
import "zebra-loop-player/styles.css";
import { MyEngine } from "./my-engine"; // your ZebraLoopEngine

const engine = new MyEngine();

function App({ puzzle, solution }: { puzzle: Puzzle; solution: Solution }) {
  return <Player puzzle={puzzle} solution={solution} engine={engine} />;
}
```

### The whole app

`<PuzzleApp>` needs only an engine. It has the form (size, difficulty and seed), the player, the seed under it, and How to play:

```tsx
import { PuzzleApp } from "zebra-loop-player";

<PuzzleApp engine={engine} />;
```

| Prop                               | Purpose                                                                                                                                                                                                    |
| ---------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `engine`                           | The engine that generates the puzzles. Pass the same one on every render.                                                                                                                                  |
| `initialRequest`                   | A `{ n, seed, difficulty? }` to generate right away. Only that of the first render counts.                                                                                                                 |
| `initialForm`                      | What the form holds at first: any of `n`, `seed` and `difficulty`, for a host that knows only a part of a puzzle. Only that of the first render counts.                                                    |
| `lang`                             | `"en"` or `"ja"`. By default Japanese in a Japanese browser and English in any other. It can change during a game.                                                                                         |
| `onGenerated(n, seed, difficulty)` | Called with what the player asked for in the form once the puzzle is there, the seed as a decimal string. The puzzle itself may have another difficulty, which the player shows. Not for `initialRequest`. |
| `onCleared()`                      | Called when the player leaves the puzzle.                                                                                                                                                                  |

The form offers the sizes in `PUZZLE_SIZES` and the difficulties in `DIFFICULTIES`. Without a typed seed it takes one from `engine.randomSeed()`; `parseSeed` reads a seed as the form does. If the engine fails, also in `randomSeed()`, the form says so in the language of the player and shows the message of the error under that. The focus goes to the board when a puzzle appears, so that Undo and Redo work by key at once, and back to the form when the puzzle is left.

`<HowToPlayModal lang? onClose>` is the window with the rules and the controls, for a host that shows it on its own. It is open for as long as it is rendered.

### The player

`<Player>` is purely the surface that a puzzle is played on: the board, a line that says what is going on, and the controls. Where the puzzle comes from is up to the host.

| Prop                      | Purpose                                                                                                                                                                                   |
| ------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `puzzle`                  | The puzzle to play. A different puzzle or solution starts from scratch; an equal one that is passed again as a new object keeps the progress.                                             |
| `solution`                | Its solution, which tells when the puzzle is completed and what Check marks.                                                                                                              |
| `engine`                  | The engine that gives the hints. There are none yet: Hint asks the engine, and says that no hint is available.                                                                            |
| `difficulty`              | The difficulty of the puzzle, to show in the header.                                                                                                                                      |
| `assist`                  | The help the player may ask for: `"hint"`, the default, for Check and Hint, `"check"` for Check only, `"none"` for neither. What is left out has no button.                               |
| `autoCrosses`             | Whether the switch for the automatic crosses is on, for a host that keeps it. By default the player keeps it, on at first and the same from puzzle to puzzle while the player is mounted. |
| `onAutoCrossesChange(on)` | Called when the player turns that switch.                                                                                                                                                 |
| `lang`                    | `"en"` or `"ja"`. By default Japanese in a Japanese browser and English in any other.                                                                                                     |
| `onShowHowToPlay()`       | Shows a "?" button in the header that calls it.                                                                                                                                           |
| `onNewPuzzle()`           | Shows a "New puzzle" link in the header that calls it. The player is asked first while the board has marks and is not completed.                                                          |
| `onComplete()`            | Called when the lines are the loop of the solution. Called again if the player undoes a step and completes the loop again.                                                                |
| `onAction(action)`        | Called with every `GameAction` just before the reducer applies it, also with those that change nothing.                                                                                   |
| `onHintRequest()`         | Called each time the player asks for a hint, before the engine answers.                                                                                                                   |

An error that `onComplete`, `onAction`, `onHintRequest` or `onAutoCrossesChange` throws goes to `reportError` instead of stopping the game.

### Input

Playing takes a pointer for now: a mouse, a finger or a pen. The keyboard reaches the form, the windows and all controls, but it cannot draw a line or set a cross.

| Input                                          | Effect                                                                                                                                                                                                                                                                                                                                                                                                                                       |
| ---------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Drag through cells                             | Draws lines along the way, also in place of a cross. A stroke that only runs along lines erases them; as soon as it steps over a side without a line it draws, and what it erased comes back. Going back into the cell before the last one takes the last step back, and the stroke can go on from there; one that is back where it began does nothing. A wall or a black cell takes no line and lights up; the stroke carries on behind it. |
| Two fingers                                    | Zoom the page. They mark nothing, and a stroke that one of them had begun ends as it is.                                                                                                                                                                                                                                                                                                                                                     |
| Tap or click the middle of a side              | Sets a cross or takes it away. On a side with a line it takes the line away.                                                                                                                                                                                                                                                                                                                                                                 |
| Right-click a side, or click it with Ctrl held | Sets a cross or takes it away, also in place of a line.                                                                                                                                                                                                                                                                                                                                                                                      |
| Ctrl/Cmd+Z, Shift+Ctrl/Cmd+Z or Ctrl+Y         | Undo and redo, while the focus is in the player.                                                                                                                                                                                                                                                                                                                                                                                             |

Undo, Redo and Reset change the board only. Reset asks first, although Undo can take it back. Every action is one step of the history, a whole stroke and Reset included. Check draws the marks that the solution does not have dashed and says how many there are. Check and Hint show how many times they were used in the current play, which Undo and Reset do not take back. A completed board takes no input until Undo or Reset opens it.

The board itself shows, without looking at the solution: how many of the lines that a count asks for are drawn (`2/4`), what breaks a rule in red (a cell with more than two lines, a loop that closes too early, a count that can no longer be met), and lighter crosses on the remaining sides of a cell that has its two lines. These automatic crosses are no marks of the player and can be switched off.

Nothing moves while one plays: the board and the status line keep room for the most they can show.

### Recording and replaying a play

Reducing the actions that `onAction` reported, in order, from the initial state of the puzzle rebuilds the game:

```tsx
import {
  BoardView,
  boardOf,
  createInitialState,
  gameReducer,
  type GameAction,
} from "zebra-loop-player";

const actions: GameAction[] = []; // filled by onAction={(action) => actions.push(action)}
const game = actions.reduce(gameReducer, createInitialState(puzzle, solution));

<BoardView puzzle={puzzle} board={boardOf(game.marks)} />;
```

`game` also has `completed`, the history, and in `wrong` what the last Check found. Replay a play with the version of the package that recorded it: another one may apply the same actions differently.

### The board alone

`<BoardView>` draws a board that takes no input:

| Prop      | Purpose                                                                                           |
| --------- | ------------------------------------------------------------------------------------------------- |
| `puzzle`  | The puzzle to draw.                                                                               |
| `board`   | The marks of a player: `lines` and `crosses`.                                                     |
| `loop`    | A finished loop, drawn in place of the marks and in the colour of a solution.                     |
| `derived` | What `derive(puzzle, marks, { autoCrosses })` gives: automatic crosses, tallies, and what is red. |
| `wrong`   | The sides whose marks are drawn dashed.                                                           |
| `label`   | The accessible name of the board.                                                                 |

A board in the wire format holds all that this needs. `marksOf` turns it into the marks that `derive` takes, and `boardOf` turns marks into a board again:

```tsx
import { BoardView, derive, marksOf } from "zebra-loop-player";

const derived = derive(puzzle, marksOf(puzzle, board), { autoCrosses: true });

<BoardView puzzle={puzzle} board={board} derived={derived} />;
```

A board that one can play on is `<Player>`, with `assist="none"` where the host gives no help.

`zebra-loop-player/fixtures` has four puzzles with their solutions, for tests and demos.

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

### The compact form

A puzzle also has a form of one line that is safe in a URL, the same that the Rust crates read and write ([its description](../../crates/zebra-loop-core/README.md#compact-form)):

```ts
import { PuzzleTextError, decodePuzzle, encodePuzzle } from "zebra-loop-player";

encodePuzzle(puzzle); // "z1.4.EAA.CAAI.EAYBAA"
try {
  decodePuzzle(text);
} catch (error) {
  // error.message says in English what is wrong with the text, and error.kind
  // names it: "version", "parts", "size", "base64", "length", "unused-bits" or
  // "count-code".
  if (!(error instanceof PuzzleTextError)) throw error;
}
```

## Engine

```ts
interface ZebraLoopEngine {
  generatePuzzle(
    n: number,
    seed: bigint,
    difficulty?: Difficulty,
  ): Promise<GenerateResult>; // { puzzle, solution, difficulty }
  requestHint(puzzle: Puzzle, board: Board): Promise<unknown>;
  randomSeed(): bigint;
}
```

`difficulty` in the result is the one that the puzzle has. A seed is any 64-bit number, which a `number` cannot hold and `JSON.stringify` does not take: an engine that sends JSON should send it as a decimal string. The answer to `requestHint` is not read yet.

## Styling

`./styles.css` is a Tailwind CSS v4 source file. The host runs Tailwind on it, for example with `@tailwindcss/vite`; the file itself tells Tailwind where the classes of this package are.

A host without Tailwind needs the plain stylesheet, which is not in the repository and which the package does not export yet. For now, run `npm ci` and `npm run build:css` in this directory, copy the `dist/styles.css` that this writes into the host, import it there in place of `zebra-loop-player/styles.css`, and do so again after each update of the package. It holds the base styles of Tailwind as well, which reset the look of headings, buttons and lists on the whole page.

The board fills the width it is given, up to a maximum. In `<Player>` it is also limited by the height of the window, so that the board and its controls are on the screen together, but it does not get narrower than 280 px for that. In a low and wide window, such as a phone on its side, the board stands on the left and everything else in a column beside it. A host that has something above the player sets `--zebra-player-max-height` to what is left of the window, for example `calc(100svh - 60px)`.

These limits and all colours of the board are CSS variables, listed in [`src/styles/app.css`](src/styles/app.css). Set them on `:root` or on an element around the board:

```css
.my-board {
  --zebra-board-max-width: 480px;
  --zebra-line: #b4236a;
}
```

The player has a light look only.

## Development

```bash
cd packages/zebra-loop-player
npm ci
npm run lint
npm run format:check
npm run typecheck
npm test
```
