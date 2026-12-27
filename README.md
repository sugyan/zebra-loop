# zebra-loop-player

React components for playing Zebra Loop puzzles, with a pluggable engine for generating puzzles and giving hints.

`<Player>` lets one play a puzzle: draw the loop, set crosses, undo, check the marks against the solution, and ask for a hint. `<PuzzleApp>` is the whole app around it, with a form that asks for a puzzle and a window that explains how to play. Their texts are in English; a host that wants another language passes its own.

The package does not depend on how its engine works: it has the `ZebraLoopEngine` interface but no implementation, which each host provides.

## Status

Not published to npm. Another project installs it from the `player-dist` branch of this repository, which has the package at its root:

```bash
npm install github:sugyan/zebra-loop#player-dist
```

A push to `main` that changes the package makes a new build. When pushes come quickly, only the newest one that waits is built, so not every commit has a build. The branch is replaced with each build and only moves forward, to the build of a later commit. So pin a build by its tag instead, `player-dist-` and the first 8 characters of the commit of `main` that it was built from. A tag is never moved:

```bash
npm install github:sugyan/zebra-loop#player-dist-0123abcd
```

Inside this repository the package is used as `"zebra-loop-player": "file:../zebra-loop-player"`, which is what [`zebra-loop-web`](https://github.com/sugyan/zebra-loop/blob/43d5512284119790855f81db6fa5b301d8f46935/packages/zebra-loop-web/README.md) does.

Either way the entry points are TypeScript sources, so the bundler of the host has to compile `.ts` and `.tsx` files from `node_modules`, and has to use one copy of React (`resolve.dedupe` in Vite).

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

`<PuzzleApp>` needs only an engine. It has the form (size, difficulty and seed), the player with the seed under it, and How to play:

```tsx
import { PuzzleApp } from "zebra-loop-player";

<PuzzleApp engine={engine} />;
```

| Prop                               | Purpose                                                                                                                                                                                                                           |
| ---------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `engine`                           | The engine that generates the puzzles. Pass the same one on every render.                                                                                                                                                         |
| `initialRequest`                   | A `{ n, seed, difficulty? }` to generate right away. Only that of the first render counts.                                                                                                                                        |
| `initialForm`                      | What the form holds at first: any of `n`, `seed` and `difficulty`, for a host that knows only a part of a puzzle. Only that of the first render counts.                                                                           |
| `storage`                          | Where to keep the marks on the board, such as `window.sessionStorage`. By default nothing is kept.                                                                                                                                |
| `messages`                         | Every text of the form, the player and How to play, for a host that has its own. By default `defaultMessages`, see [Texts and languages](#texts-and-languages). They can change during a game.                                    |
| `showTitle`                        | Whether the form and the player have the name of the puzzle as their heading, an `<h1>`. By default they do.                                                                                                                      |
| `onGenerated(n, seed, difficulty)` | Called with what the player asked for once the puzzle is there, in the form or with "Next puzzle", the seed as a decimal string. The puzzle itself may have another difficulty, which the player shows. Not for `initialRequest`. |
| `onCleared()`                      | Called when the player leaves the puzzle for the form.                                                                                                                                                                            |
| `onComplete()`                     | Called when the puzzle on the screen is solved, as `onComplete` of `<Player>` is.                                                                                                                                                 |

The form offers the sizes in `PUZZLE_SIZES` and the difficulties in `DIFFICULTIES`. Without a typed seed it takes one from `engine.randomSeed()`; `parseSeed` reads a seed as the form does. If the engine fails, also in `randomSeed()`, the form says so and shows the message of the error under that. When a puzzle has been in the making for a second, the button gives way to Cancel, which gives the form back as it was: the signal that the engine got aborts, its answer is dropped if it still comes, and the host hears nothing. The same happens when the app is taken off the page. The focus goes to the board when a puzzle appears, so that the keys work at once, and back to the form when the puzzle is left.

A solved puzzle has a button "Next puzzle" beside "Solved!". It asks for one of the same size, of the difficulty that was asked for before, with a seed from `engine.randomSeed()`, and the solved one stays on the screen until that is there. When it takes longer than a second, or fails, the form takes over as if the player had left the puzzle, with Cancel or with what went wrong.

With a `storage`, which is anything with `getItem`, `setItem` and `removeItem`, a game survives a reload: the marks are written after every change, under a key made from `encodePuzzle(puzzle)`, and are on the board again when the same puzzle comes back. The entry goes away when the board is empty, when the storage refuses a change because it is full, and when the player leaves the puzzle with "New puzzle", so that the same puzzle then starts clean. The history of Undo and the uses of Check and Hint are not kept; the switch for the automatic crosses is. A storage that throws, or that holds something else under the key, is one that keeps nothing: no older board comes back in place of one that could not be written, as long as the storage lets the entry be removed. To read `window.sessionStorage` can throw as well, where the browser blocks it: that is for the host to catch.

`<HowToPlayModal messages? technique? assist? onClose>` is the window with the rules, the controls and the techniques that the hints name, for a host that shows it on its own. It is open for as long as it is rendered. Links to its three sections stay at its top while it scrolls. The section on the techniques begins with a list of their names by difficulty; a name leads to its lesson, unfolds it and gives it the focus. The part about the keyboard is folded where the main pointer is a finger, and on a phone the techniques after the easy ones are folded too. With a `technique`, which is one of the [ladder](https://github.com/sugyan/zebra-loop/blob/43d5512284119790855f81db6fa5b301d8f46935/packages/zebra-loop-player/src/engine/hint.ts), the window opens at the lesson of that technique, unfolded. `assist` is the help that the host allows, as for `<Player>`, and `"hint"` by default. What is not there is left out of the window: Check with `"none"`, and Hint, the split of a number, its key and what the lesson of the colour count says of it unless it is `"hint"`.

### The player

`<Player>` is purely the surface that a puzzle is played on: the board, a line that says what is going on, and the controls. Where the puzzle comes from is up to the host.

| Prop                          | Purpose                                                                                                                                                                                                                                                              |
| ----------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `puzzle`                      | The puzzle to play. A different puzzle or solution starts from scratch; an equal one that is passed again as a new object keeps the progress.                                                                                                                        |
| `solution`                    | Its solution, which tells when the puzzle is completed and what Check marks.                                                                                                                                                                                         |
| `initialBoard`                | The marks that the game starts with, a `Board` that `onBoardChange` gave. Read once per puzzle. Marks that do not fit the puzzle are left out. There is nothing to undo at first, and a board that is complete is shown as completed without a call of `onComplete`. |
| `engine`                      | The engine that gives the hints, see [Hints](#hints).                                                                                                                                                                                                                |
| `difficulty`                  | The difficulty of the puzzle, to show in the header.                                                                                                                                                                                                                 |
| `assist`                      | The help the player may ask for: `"hint"`, the default, for Check and Hint, `"check"` for Check only, `"none"` for neither. What is left out has no button. Only with `"hint"` a number can be [split by colour](#a-number-split-by-colour).                         |
| `autoCrosses`                 | Whether the switch for the automatic crosses is on, for a host that keeps it. By default the player keeps it, on at first and the same from puzzle to puzzle while the player is mounted.                                                                            |
| `onAutoCrossesChange(on)`     | Called when the player turns that switch.                                                                                                                                                                                                                            |
| `messages`                    | Every text of the player, for a host that has its own. By default `defaultMessages`, see [Texts and languages](#texts-and-languages). They can change during a game.                                                                                                 |
| `showTitle`                   | Whether the header has the name of the puzzle as its heading, an `<h1>`. By default it does. `false` is for a page that has a heading of its own; the rest of the header stays.                                                                                      |
| `onShowHowToPlay(technique?)` | Shows a "?" button in the header that calls it, and makes the name of the technique in a hint a button that calls it too. While a hint of a technique is open, both give that `Technique`, which `<HowToPlayModal>` takes; else there is none.                       |
| `onNewPuzzle()`               | Shows a "New puzzle" link in the header that calls it. The player is asked first while the board has marks and is not completed.                                                                                                                                     |
| `onNextPuzzle()`              | Shows a "Next puzzle" button beside "Solved!" that calls it. The host then passes another puzzle.                                                                                                                                                                    |
| `nextPuzzlePending`           | Whether that puzzle is still in the making: the button says so and takes no press.                                                                                                                                                                                   |
| `notice`                      | A line of the host about the puzzle, above the header. The board makes room for it.                                                                                                                                                                                  |
| `footer`                      | A line of the host under everything else, such as where the puzzle comes from. Under the board it may be below the window.                                                                                                                                           |
| `onComplete()`                | Called when the lines are the loop of the solution. Called again if the player undoes a step and completes the loop again.                                                                                                                                           |
| `onAction(action)`            | Called with every `GameAction` just before the reducer applies it, also with those that change nothing.                                                                                                                                                              |
| `onBoardChange(board)`        | Called with the marks, as a `Board`, after every action that changes them, and before `onComplete`.                                                                                                                                                                  |
| `onHintRequest()`             | Called each time the player asks for a hint, before the engine answers.                                                                                                                                                                                              |

An error that `onComplete`, `onAction`, `onBoardChange`, `onHintRequest` or `onAutoCrossesChange` throws goes to `reportError` instead of stopping the game.

### Input

A puzzle can be played with a pointer, which is a mouse, a finger or a pen, with the keyboard alone, or with both in turn.

| Input                                          | Effect                                                                                                                                                                                                                                                                                                                                                                                                                                       |
| ---------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Drag through cells                             | Draws lines along the way, also in place of a cross. A stroke that only runs along lines erases them; as soon as it steps over a side without a line it draws, and what it erased comes back. Going back into the cell before the last one takes the last step back, and the stroke can go on from there; one that is back where it began does nothing. A wall or a black cell takes no line and lights up; the stroke carries on behind it. |
| Two fingers                                    | Zoom the page. They mark nothing, and a stroke that one of them had begun ends as it is.                                                                                                                                                                                                                                                                                                                                                     |
| Tap or click the middle of a side              | Sets a cross or takes it away. On a side with a line it takes the line away.                                                                                                                                                                                                                                                                                                                                                                 |
| Tap or click a number outside the grid         | Shows how its crossings [split by colour](#a-number-split-by-colour), and ends that again. It marks nothing.                                                                                                                                                                                                                                                                                                                                 |
| Right-click a side, or click it with Ctrl held | Sets a cross or takes it away, also in place of a line.                                                                                                                                                                                                                                                                                                                                                                                      |
| Arrow key                                      | Moves the cursor to the next cell, also over a wall and into a black cell. It stops at the frame.                                                                                                                                                                                                                                                                                                                                            |
| Shift+arrow key                                | Draws a line into the next cell, also in place of a cross, or erases the one that is there, and moves the cursor along. It is a stroke of two cells and a step of its own. If a wall or a black cell refuses the line, that lights up and the cursor stays.                                                                                                                                                                                  |
| Escape                                         | Closes an open hint, while the focus is in the player. After X or C it ends the wait first.                                                                                                                                                                                                                                                                                                                                                  |
| X, then an arrow key                           | Does what a tap on the side in that direction does; the cursor stays. While X waits, the cursor shows an arrow to each side. Any other key ends the wait without a change.                                                                                                                                                                                                                                                                   |
| C, then an arrow key                           | Does what a tap on the number of the grid line in that direction does, the one that the side of the cell lies on: it [splits by colour](#a-number-split-by-colour), or that ends. The cursor stays, and waits as after X, with its arrows in the colour of the split. C is a key only while a number can be split.                                                                                                                           |
| Ctrl/Cmd+Z, Shift+Ctrl/Cmd+Z or Ctrl+Y         | Undo and redo, while the focus is in the player.                                                                                                                                                                                                                                                                                                                                                                                             |

The arrow keys, X and C work while the board has the focus. They are left to the browser with Ctrl, Alt or Cmd held, and in every control and window. The cursor begins in the first open cell and follows the pointer: it is where the last stroke or tap ended. Like the ring of the focus, it shows only to somebody who plays with the keys, from the first key until a pointer is used.

Undo, Redo and Reset change the board only. Reset asks first, although Undo can take it back. Every action is one step of the history, a whole stroke and Reset included. Check puts a dashed ring round each mark that the solution does not have, a line or a cross, and says how many lines and how many crosses these are. Where there is none it says so in green, with a check mark, in the place of the help. Check and Hint show how many times they were used in the current play, which Undo and Reset do not take back. A completed board takes no input until Undo or Reset opens it.

The board itself shows, without looking at the solution: how many of the lines that a count asks for are drawn (`2/4`), what breaks a rule in red (a cell with more than two lines, which gets a red tint, and its lines; the lines of a loop that closes too early; a count that can no longer be met, and its grid line), and fainter crosses on the remaining sides of a cell that has its two lines. These automatic crosses are no marks of the player and can be switched off.

Two notes explain what is on the board, each only while there is something to explain: how to read a tally such as `2/4`, while a count that is not met shows one or a number is split by colour, and what the faint crosses are, while there is one. A solved board has neither.

The board and the buttons do not move while one plays, and do not change their size: under them, the line that says what is going on and the notes keep room for what they can show. Only an open hint, and what Check or the split of a number says over something red, can need more room than that. They then move what is under them, which is the switch for the automatic crosses, and not the board.

### Hints

Hint asks the engine for the cheapest next step from the board as it is, and shows it in two stages. First it names the technique and says where to look, and the board lights the place up. "Show why" then gives the reason with its numbers, and the board shows what it rests on and the marks that follow, as ghosts. A ghost is yellow with an edge, and nothing else in the picture is: what a hint only points at has a tint or a glow. Cells are tinted; whole grid lines, a chain of lines, a single side and the frame round an area glow. In the two colour counts, a line that the player drew and that is counted gets a halo, where it crosses the grid line or the edge of the area. "Apply" sets these marks in one step of the history. A player who only wants to know where to look closes the hint after the first stage, with its × or with Escape.

In the picture of "What if?" and "What if? (deep)" the ghosts are something else, and look different: they are trials, thin and in the colour of the edge alone, a line dashed. They are the mark that is supposed, with a "?" on it, and the marks that would follow from it, with the numbers of their rounds. The first one is there from the first stage on, over a round glow on its side; if it is a cross, its arms reach out of that glow. "Apply" sets none of them. What it sets is the opposite of the mark with the "?".

What the picture lights up besides is where these marks break a rule in the end, and that is red, in the colour that the board has for a broken rule: a grid line with its number, a cell with a frame, or a band under a loop that closes too early. The lines that were drawn across that grid line before have a halo, since they count with the trials. The lessons of the two techniques have the same pictures.

The reason of a what-if has a line for the assumption, one for each round, which says what each technique gives there, one for the rule that is broken and one for the result. The lines of the rounds hang on their numbers, the ones that their marks carry in the picture. All of it is one `<p>`, whose `textContent` is the sentence with its line breaks.

The name of the technique leads to its lesson in How to play, where the host shows that (`onShowHowToPlay`). The hint stays open behind the window, at the stage that it is at, and has the focus again when the window closes.

Another press of Hint while a hint is open does the same as "Show why", and counts as no new use. On Hint and Check, neither the second click of a double click nor a key that is held down is another press, so that no hint opens further than it was asked for; a third click in a row is a press again. The button of the panel takes no press at all for 0.4 s after it has turned from "Show why" into "Apply" or "Remove", however a browser counts the clicks: no mark is set before the reason is on the screen. Escape gives the focus back to what had it before the hint; if the board had it, it stays there.

- If marks on the board contradict the solution, the hint says how many, shows them as Check does, and offers to take them off, also in one step. It gives nothing else away.
- If no technique has a step, which happens only in puzzles that the techniques do not solve, it says so and offers one mark of the solution.
- If the engine answers with `null`, or fails, one line says that there is no hint.

An answer is checked before it is shown, and one that does not pass is no hint either. It has to be complete, with a technique of the [ladder](https://github.com/sugyan/zebra-loop/blob/43d5512284119790855f81db6fa5b301d8f46935/packages/zebra-loop-player/src/engine/hint.ts), with places that are on the board, and with the numbers that the puzzle has at its grid lines. The marks that it offers have to be those of the solution, each on a side of its own without a mark, and where the reason names the one side that it decides (a what-if, an early loop, the ways through a cell), the mark is for that side and no other. A count of colours has to decide something. The marks that it calls mistakes have to contradict the solution, and a board that it calls solved has to be so. The player does not follow the deduction, nor count again what its reason says of the board.

The hint stands where the notes are, half a rem under the buttons, and grows down from there: neither the board nor a button moves when it opens, gives its reason or closes. In the column beside the board it has the rest of the height, and its text scrolls where that is not enough. Under the board it is as high as its text, and the page scrolls to what the window does not show. Its own buttons are at its top. It goes away when the board changes, when Check is pressed, and when the switch for the automatic crosses is turned. An answer that comes for a board that has changed meanwhile is dropped.

The board that the engine gets is what the player sees: it has the automatic crosses among its `crosses` while they are on. Otherwise the first hints would only repeat them, and the numbers of a hint would not fit the board. An automatic cross that the solution contradicts stands beside a wrong line, and is left out; the wrong line is what the hint is about then.

The names and sentences are made from the `reason` of a hint, in [`src/hints/words.ts`](https://github.com/sugyan/zebra-loop/blob/43d5512284119790855f81db6fa5b301d8f46935/packages/zebra-loop-player/src/hints/words.ts), out of the [texts of the player](#texts-and-languages), and the pictures in [`src/hints/picture.ts`](https://github.com/sugyan/zebra-loop/blob/43d5512284119790855f81db6fa5b301d8f46935/packages/zebra-loop-player/src/hints/picture.ts).

### A number split by colour

The cells before a grid line, which are those to its left or above it, decide how often the loop crosses it after a dark cell and how often after a light one. The technique "Colour count at a grid line" rests on that. A click or a tap on a number does the counting for the player, and leaves the conclusions to them. The place that takes it is as wide as a cell, or as high, with the grid line in its middle, and reaches from the edge of the drawing to the frame.

The board then has a band along the grid line, and a marker on each side of it that has a line or can still take one: a disc where the cell before it is dark, a ring where it is light. The line of text under the buttons has a tally for each kind, after its disc or ring in the same colour, and written like the one beside the board: `1/3` where one of its three crossings is drawn. The note about tallies stands under it. All of it follows the board. What is red stays under the tallies. The answer of Check takes their place, as it takes that of the help, while the band and the markers stay. It is there until the next action, and the same number brings the tallies back.

The same number again ends it, unless an answer covers its tallies, and another one moves it there. It also ends when the puzzle is solved, with Reset, with another puzzle and when a hint is asked for. A number that is split while a hint is open closes the hint, and one that is split while the engine still works on a hint drops it. A number that no loop can meet does nothing.

By key it is C and then an arrow key: the grid line is the one that the side of the cursor's cell in that direction lies on, also where that side has a wall or the cell is black. These keys and a tap on the number do the same, whichever of the two began the split. While `assist` is not `"hint"`, and on a solved puzzle, the board does not take C.

It is help, and there only while `assist` is `"hint"` and the puzzle is not solved. A host that limits `assist` passes the same value to `<HowToPlayModal>`, which then does not promise it. It uses the puzzle alone and not its solution. It is no action and no part of the game: no callback tells of it, the counters on Check and Hint stay as they are, and a play that is replayed knows nothing of it.

On the board, the group `data-layer="inspected"` under the marks has the band, and `data-layer="places"` over them the markers. Each marker is a `.zebra-place` with the `data-side` that it is on, with `data-kind`, which is `dark` or `light`, and with `data-drawn` where there is a line. The `<text>` of the number has `data-inspected`. In the line of text the disc and the ring are characters, each in a `.zebra-kind`. All of it has the colour `--zebra-inspect`, but for a number that breaks a rule, which stays red.

A screen reader hears the split from the line of text, which is a status: the name of the grid line and the two tallies, without the disc and the ring, when it comes and when a line changes them. What the keys do besides is in the live region of the keys: that a direction is awaited or no longer, that there is no cell there or no number that can be split, and that the split is closed. When the split comes, that region is empty, so that nothing is said twice. The description of the keys names C while the board takes it.

### With a screen reader

The board has a name and a description of its keys. After each key a live region says what the key did and what the cell of the cursor holds, but for the split of a number, which [the line of text says](#a-number-split-by-colour): "Line drawn right. Row 3, column 5. Lines up and left. Cross right." It names walls, black cells and the edge of the board in the same way, but not the automatic crosses. The numbers outside the grid stand in a text after the board, each with the rows or columns that it is between.

This makes the puzzle operable without sight, and claims no more: it does not make it comfortable. Nothing gives an overview of the lines, and Check says how many marks are wrong but not where. What the browser hands to a screen reader is checked in Chromium only, and not yet with a screen reader itself.

### Texts and languages

Every text that the player shows comes from the prop `messages`: the form, the controls, the hints, How to play, and what a screen reader hears. The package has them in English only, as `defaultMessages`. For another language, or for other words, a host passes all of them itself, in the same shape, which the type `Messages` describes.

```tsx
import { defaultMessages, type Messages } from "zebra-loop-player";

const french: Messages = {
  ...defaultMessages, // English wherever there is no translation
  newPuzzle: "Nouvelle grille",
  used: (times) => `Utilisé ${times} fois`,
};

<Player
  puzzle={puzzle}
  solution={solution}
  engine={engine}
  messages={french}
/>;
```

A text that depends on something is a function, which takes the facts and gives the whole sentence. Under `hints` are the texts of the hints: the names of the techniques and of the places on the board, the sentences of the steps, and the lessons in How to play. The messages can change during a game, also with a hint open.

The English texts are in one file, [`src/messages/en.ts`](https://github.com/sugyan/zebra-loop/blob/43d5512284119790855f81db6fa5b301d8f46935/packages/zebra-loop-player/src/messages/en.ts), which stands alone: it imports nothing but types, and the package exports all of them under the same names. So a copy of it, to be translated, compiles in a host, under `strict`, once its imports name `zebra-loop-player`.

The functions under `hints` get their facts as words, as numbers and in these types, which the package exports for whoever writes such a file, beside the `Case`, `Colour`, `StepMark` and `Technique` of the engine:

| Type        | What it is                                                             |
| ----------- | ---------------------------------------------------------------------- |
| `Beside`    | A side of a grid line, or of a row or a column.                        |
| `Blocker`   | What keeps the loop from leaving a cell on one of its sides.           |
| `SideCount` | How many of some sides have a line or are open, and what that decides. |
| `Leaving`   | The same for the lines that leave an area at the cells of one colour.  |
| `Gain`      | What one technique gives in one round of a what-if.                    |
| `Broken`    | The rule that a what-if breaks in the end, and where.                  |

`Messages` follows what the player says. A new build can have a text more, or give one of the functions other facts, and the type then shows a host what to change.

The language of the page is the host's to set, as the attribute `lang` of `<html>` or of an element around the player: screen readers and the choice of glyphs go by it. The player sets none, also not for its own texts, so a page in another language that shows them puts the player into an element with `lang="en"`. The windows open inside the same element. Where the host sets `lang="ja"`, the style sheet breaks the lines between phrases, in the browsers that can tell them.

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

A game that began with an `initialBoard` is rebuilt from `createInitialState(puzzle, solution, initialBoard)`.

`game` also has `completed`, and in `wrong` what the last Check found. A stored play leads to the same game for as long as the host stays at one build of the package, see [What a host can rely on](#what-a-host-can-rely-on).

### The board alone

`<BoardView>` draws a board that takes no input:

| Prop        | Purpose                                                                                                                                                                         |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `puzzle`    | The puzzle to draw.                                                                                                                                                             |
| `board`     | The marks of a player: `lines` and `crosses`.                                                                                                                                   |
| `loop`      | A finished loop, drawn in place of the marks and in the colour of a solution.                                                                                                   |
| `derived`   | What `derive(puzzle, marks, { autoCrosses })` gives: automatic crosses, tallies, and what is red: `broken` lines and `crowdedCells`.                                            |
| `wrong`     | The sides whose marks get a dashed ring.                                                                                                                                        |
| `highlight` | What a hint points at, and the marks that it shows, as a `Highlight`: tinted cells, whole grid lines, a chain of cells, single sides, crossings that count, ghosts (see below). |
| `label`     | The accessible name of the board.                                                                                                                                               |

The fields of a `Highlight` are all optional:

| Field       | What it lights up                                                                                                                                           |
| ----------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `cells`     | Cells with a tint; with `byColour`, one tint for the dark cells and another for the light ones.                                                             |
| `framed`    | Cells with one frame round all of them, which is open at the sides in `gaps`.                                                                               |
| `lines`     | Whole grid lines, with their numbers.                                                                                                                       |
| `sides`     | Sides with a glow along them: places on a grid line.                                                                                                        |
| `spots`     | Sides with a round glow at their middle.                                                                                                                    |
| `crossings` | Sides with a halo round the line that crosses them.                                                                                                         |
| `chain`     | A path of cells with a band under its lines, and a disc at each end.                                                                                        |
| `ghosts`    | Marks that are not on the board, each a `GhostMark`: its `side`, its `mark`, a `label` of one character, and `trial` for a mark that is only tried.         |
| `broken`    | Whether the `cells`, `framed`, `lines` and `chain` are where a rule breaks. They are red then, whatever `byColour` says, and the others keep their colours. |

For styles that the [variables](#light-and-dark) do not reach, the parts have classes: `.zebra-crowded` is the tint of a cell with too many lines, `.zebra-ring` the ring round a wrong mark, `.zebra-lit-spot` the round glow, and `.zebra-lit-crossing` the halo of a line that counts. A line that breaks a rule has the attribute `data-broken`, and so has what a `broken` highlight paints red; a wrong mark has `data-wrong`, and a ghost that is a trial `data-trial`.

A board in the wire format holds all that this needs. `marksOf` turns it into the marks that `derive` takes, and `boardOf` turns marks into a board again:

```tsx
import { BoardView, derive, marksOf } from "zebra-loop-player";

const derived = derive(puzzle, marksOf(puzzle, board), { autoCrosses: true });

<BoardView puzzle={puzzle} board={board} derived={derived} />;
```

Every board, that of `<Player>` too, has the [compact form](#the-compact-form) of its puzzle in the attribute `data-puzzle` of its `<svg>`, so that a puzzle can be taken out of a page.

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

A puzzle also has a form of one line that is safe in a URL, the same that the Rust crates read and write ([its description](https://github.com/sugyan/zebra-loop/blob/43d5512284119790855f81db6fa5b301d8f46935/crates/zebra-loop-core/README.md#compact-form)):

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

### What a host can rely on

A host may store solutions, boards and the actions of a play, and compare them. For as long as it stays at one build of the package, it can rely on this:

- **A solution has one JSON text.** It is `{"n":…,"lines":[…]}`, without spaces, with the ids of `lines` ascending and each there once. So two solutions are the same loop exactly when their texts are equal. The Rust crates write it so, which `a_solution_has_the_documented_json` in [`crates/zebra-loop-core/tests/serde.rs`](https://github.com/sugyan/zebra-loop/blob/43d5512284119790855f81db6fa5b301d8f46935/crates/zebra-loop-core/tests/serde.rs) pins. The player makes no solutions: what it hands on is the object that the host gave it. A completed board has the lines of the solution, so that `JSON.stringify({ n: puzzle.n, lines: board.lines })` is that text again.
- **A board has one text as well.** `boardOf`, `onBoardChange` and what `requestHint` of the engine gets have the ids of `lines` and `crosses` ascending, and `decodePuzzle` has those of `black` and `walls` so. [`src/canonical.test.tsx`](https://github.com/sugyan/zebra-loop/blob/43d5512284119790855f81db6fa5b301d8f46935/packages/zebra-loop-player/src/canonical.test.tsx) pins it. A board in another order is read all the same.
- **A stored play leads to the same game.** The actions that `onAction` reported, reduced with `gameReducer` from `createInitialState(puzzle, solution, initialBoard)`, give the same marks, the same `wrong` and the same `completed` after each of them. [`src/state/golden-plays.json`](https://github.com/sugyan/zebra-loop/blob/43d5512284119790855f81db6fa5b301d8f46935/packages/zebra-loop-player/src/state/golden-plays.json) has stored plays that use every action, with the game after each step, and [`golden-plays.test.ts`](https://github.com/sugyan/zebra-loop/blob/43d5512284119790855f81db6fa5b301d8f46935/packages/zebra-loop-player/src/state/golden-plays.test.ts) replays them. So a change of what an action means shows in that file, as far as one of its plays meets it.
- **The forms of puzzle, solution and board are those of the Rust crates.** They are pinned there in `crates/zebra-loop-core/tests/serde.rs`, and the compact form in [`tests/data/compact.json`](https://github.com/sugyan/zebra-loop/blob/43d5512284119790855f81db6fa5b301d8f46935/crates/zebra-loop-core/tests/data/compact.json), which [`src/utils/encoding.test.ts`](https://github.com/sugyan/zebra-loop/blob/43d5512284119790855f81db6fa5b301d8f46935/packages/zebra-loop-player/src/utils/encoding.test.ts) reads too.

Of `GameState`, only `puzzle`, `solution`, `marks`, `wrong` and `completed` are meant for a host, so store the actions or the board and not the state. The order in which a play reports what it does, such as the cells of a stroke, is part of the play and is not sorted.

None of this is frozen. The package has no release yet, and a later build may change a form or what an action means. A change of a form shows in the tests and data files named above, and so does nearly every change of what an action means. So a host that has stored something keeps the tag of its build until it has compared these files with those of the later one.

## Engine

```ts
interface ZebraLoopEngine {
  generatePuzzle(
    n: number,
    seed: bigint,
    difficulty?: Difficulty,
    options?: { signal?: AbortSignal },
  ): Promise<GenerateResult>; // { puzzle, solution, difficulty, exact? }
  requestHint(
    puzzle: Puzzle,
    solution: Solution,
    board: Board,
  ): Promise<Hint | null>;
  randomSeed(): bigint;
}
```

`difficulty` in the result is the one that the puzzle has. `exact` says whether that is the one that was asked for; missing means yes. With `false`, `<PuzzleApp>` tells the player so in a line above the puzzle. `randomSeed` gives any seed that `generatePuzzle` takes. It is shown under the puzzle, and players tell it to others and write it down, so a short one is kinder to them: that of `zebra-loop-web` has at most nine digits. A seed is any 64-bit number, which a `number` cannot hold and `JSON.stringify` does not take: an engine that sends JSON should send it as a decimal string. `signal` aborts when nobody waits for the puzzle any more, for an engine that can stop its work; it then rejects with an `AbortError`, as `fetch` does. An engine that cannot stop may ignore it. `requestHint` gets the solution with the board, so that an engine can tell a wrong mark without solving the puzzle again. Its answer is a `Hint` as [`next_hint` of `zebra-loop-wasm`](https://github.com/sugyan/zebra-loop/blob/43d5512284119790855f81db6fa5b301d8f46935/crates/zebra-loop-wasm/README.md#next_hint) gives it, or `null` from an engine that has no hints.

The types of a hint are written by hand, in [`src/engine/hint.ts`](https://github.com/sugyan/zebra-loop/blob/43d5512284119790855f81db6fa5b301d8f46935/packages/zebra-loop-player/src/engine/hint.ts). `npm run typecheck` and `npm test` first turn the golden file of the Rust side, `crates/zebra-loop-wasm/tests/data/wire.json`, into a TypeScript module that has to satisfy them. So a field or a value that is renamed, missing or new in the golden file does not pass the type check, and neither does one that only the types have. The exception is a field that the types have as an optional one: its absence from the golden file goes unnoticed. The ladder of the techniques, its order and whether one is missing, is compared by `npm test`.

## Styling

`./styles.css` is a Tailwind CSS v4 source file. The host runs Tailwind on it, for example with `@tailwindcss/vite`; the file itself tells Tailwind where the classes of this package are.

A host without Tailwind imports the plain stylesheet in its place, `zebra-loop-player/plain.css`. The package of the `player-dist` branch has it; in this repository `npm run build:css` writes it to `dist/styles.css`. It holds the base styles of Tailwind as well, which reset the look of headings, buttons and lists on the whole page.

The board fills the width it is given, up to a maximum. In `<Player>` it is also limited by the height of the window, so that the board and its controls are on the screen together, but it does not get narrower than 280 px for that. An open hint has no part in this.

Where the player is at least 56rem wide, the board stands on the left, and everything else in a column of 22 to 28rem beside it: the header, the buttons, the notes or the hint, and the switch. In a low window, such as a phone on its side, 34rem are enough for that, and the column can be narrower. Everywhere else the same parts stand under each other, with the board under the header. With the board at its largest the two columns take about 70rem, so a host that wants them gives the player that much.

A host that has something above the player sets `--zebra-player-max-height` to what is left of the window, for example `calc(100svh - 60px)`.

`--zebra-player-max-height` and the limits of the board are CSS variables, listed in [`src/styles/app.css`](https://github.com/sugyan/zebra-loop/blob/43d5512284119790855f81db6fa5b301d8f46935/packages/zebra-loop-player/src/styles/app.css). Set them on `:root` or on an element around the player:

```css
.my-player {
  --zebra-board-max-width: 480px;
}
```

### Light and dark

The player has a light look and a dark one: the board, the controls, the form and the windows. It is dark wherever the `dark` variant of Tailwind is on. That is where the operating system is dark, unless the CSS of the host says otherwise.

A host that switches by a class says so once, next to the import of the styles. The player is then dark inside an element with the class `dark`, which can be `<html>` or any other element around the player, whatever the operating system says:

```css
@import "zebra-loop-player/styles.css";
@custom-variant dark (&:where(.dark, .dark *));
```

A host that is always light says that the variant is never on:

```css
@import "zebra-loop-player/styles.css";
@custom-variant dark (@media not all);
```

Such a line is for the whole style sheet, the `dark:` utilities of the host included. The plain stylesheet is built without one: it is dark where the operating system is, and no class switches it.

The player paints a background for the board, the fields and the windows, but none for itself, and its texts are light in the dark look. So the page around it has to be dark when the player is, and a host with a page that is always light needs the line for that.

Each colour of the board is a CSS variable as well:

| Variable               | Light                     | Dark                      | What it paints                                                                            |
| ---------------------- | ------------------------- | ------------------------- | ----------------------------------------------------------------------------------------- |
| `--zebra-background`   | `#ffffff`                 | `#1d293d`                 | The board under its cells, and the number of a grid line on the red of a "What if?"       |
| `--zebra-dark`         | `rgb(90 99 120 / 0.18)`   | `rgb(148 163 184 / 0.06)` | The dark cells of the checkerboard, over the background                                   |
| `--zebra-light`        | `rgb(90 99 120 / 0.03)`   | `rgb(148 163 184 / 0.27)` | The light cells                                                                           |
| `--zebra-black`        | `#252a34`                 | `#04060b`                 | The black cells                                                                           |
| `--zebra-black-edge`   | `transparent`             | `#3a475d`                 | A line inside the border of a black cell                                                  |
| `--zebra-grid`         | `#d6d9e0`                 | `#4b5870`                 | The grid lines                                                                            |
| `--zebra-grid-counted` | `#a4abb8`                 | `#7a889f`                 | The grid lines with a number                                                              |
| `--zebra-frame`        | `#252a34`                 | `#dbe3ee`                 | The frame, the walls, and the ticks at the numbers                                        |
| `--zebra-count`        | `#20242c`                 | `#e8edf5`                 | The numbers with their tallies, and the dashed ring round a wrong mark                    |
| `--zebra-count-met`    | `#858d9b`                 | `#68778f`                 | A number that is met, with its tally                                                      |
| `--zebra-line`         | `#2160d4`                 | `#5ea2ff`                 | The lines, and the ring of the focus                                                      |
| `--zebra-line-solved`  | `#16864a`                 | `#3ecf7a`                 | The loop of a solved puzzle                                                               |
| `--zebra-cross`        | `#4a5361`                 | `#c3ccd9`                 | The crosses of the player                                                                 |
| `--zebra-cross-auto`   | `#858d9b`                 | `#8f9cb1`                 | The automatic crosses                                                                     |
| `--zebra-warning`      | `#d42f1e`                 | `#ff645a`                 | What breaks a rule, on the board and in a "What if?", and what refuses a stroke           |
| `--zebra-cursor`       | `#a3189b`                 | `#ee82f5`                 | The cursor of the keys                                                                    |
| `--zebra-hint`         | `#856100`                 | `#ffd24a`                 | The edge of the marks that a hint proposes, and the marks that a "What if?" tries         |
| `--zebra-hint-fill`    | `#ffd84d`                 | `#8a6b00`                 | Their filling, and the grid lines, chains and numbers that a hint lights up               |
| `--zebra-hint-glow`    | `#ffbb0a`                 | `#bd9000`                 | A side that a hint lights up, a crossing that it counts, a frame, and the ends of a chain |
| `--zebra-hint-cell`    | `rgb(255 206 40 / 0.42)`  | `rgb(128 100 10 / 0.6)`   | The cells of a hint, over their own colour                                                |
| `--zebra-hint-dark`    | `rgb(226 160 0 / 0.56)`   | `rgb(74 54 0 / 0.7)`      | The dark ones of them where the hint counts by colour                                     |
| `--zebra-hint-light`   | `rgb(255 226 110 / 0.42)` | `rgb(124 97 10 / 0.8)`    | The light ones                                                                            |
| `--zebra-inspect`      | `#0f766e`                 | `#2dd4bf`                 | A number that is split by colour, its band and its markers, on the board and in the text  |
| `--zebra-casing`       | `rgb(255 255 255 / 0.85)` | `rgb(15 23 43 / 0.85)`    | The rim round lines and crosses                                                           |

A host changes one by setting it on `:root` or on any element around the board. That is for both looks. For another value in the dark look, it sets the variable again under the condition that it switches by:

```css
.my-board {
  --zebra-line: #b4236a;
}

/* Or in @media (prefers-color-scheme: dark), for a host that follows the
   operating system. */
.dark .my-board {
  --zebra-line: #ff8fc0;
}
```

## Development

```bash
cd packages/zebra-loop-player
npm ci
npm run lint
npm run format:check
npm run typecheck
npm test
```
