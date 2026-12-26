// The whole app for one puzzle at a time: the form that asks for a puzzle, the
// player, and How to play. A host that brings its own puzzles takes `<Player>`.
export { PuzzleApp } from "./components/PuzzleApp";
export type { PuzzleAppProps, PuzzleRequest } from "./components/PuzzleApp";
export type { GameStorage } from "./utils/storage";

// The surface a puzzle is played on, and the drawing of a board alone.
export { Player } from "./components/Player";
export type { PlayerProps } from "./components/Player";
export { BoardView } from "./components/BoardView";
export type { BoardViewProps } from "./components/BoardView";
export type { GhostMark, Highlight } from "./hints/picture";
export { HowToPlayModal } from "./components/HowToPlayModal";
export type { HowToPlayModalProps } from "./components/HowToPlayModal";

// What the player says: its languages, and its texts for a host that wants
// another language or other words. The other types are those of the facts that
// the functions among the texts get.
export { MESSAGES, browserLang } from "./messages";
export type { Lang } from "./messages";
export type {
  Beside,
  Blocker,
  Broken,
  Gain,
  Leaving,
  Messages,
  SideCount,
} from "./messages/types";

// The game's state and reducer, for replaying a play that `<Player>` reported
// through `onAction`: reducing its actions, in order, from
// `createInitialState(puzzle, solution, initialBoard)` rebuilds the game.
// `boardOf` and `derive` give what `<BoardView>` needs to draw it, and `marksOf`
// leads there from a stored `Board`.
export type {
  GameAction,
  GameState,
  HintMark,
  Mark,
  Marks,
} from "./state/types";
export { createInitialState, gameReducer } from "./state/reducer";
export { boardOf, marksOf } from "./utils/marks";
export { derive } from "./utils/derive";
export type { Derived, Tally, TallyState } from "./utils/derive";

// The interface of the engine that a host provides. This package ships no
// implementation.
export type {
  GenerateOptions,
  GenerateResult,
  ZebraLoopEngine,
} from "./engine/types";

// What an engine answers when it is asked for a hint, in the wire format of the
// logic solver, and the techniques of that solver in their order.
export type {
  Area,
  Boundary,
  Case,
  Colour,
  Conflict,
  Consequence,
  Crossings,
  Half,
  Hint,
  Reason,
  Step,
  StepMark,
  Technique,
} from "./engine/hint";
export { LADDER } from "./engine/hint";

// The wire format of puzzles, solutions and boards.
export type { Board, Difficulty, Puzzle, Solution } from "./types";
export {
  DIFFICULTIES,
  PUZZLE_SIZES,
  countOf,
  hasWall,
  isBlack,
  normalizeDifficultyParam,
} from "./types";
export { parseSeed } from "./utils/seed";

// The compact form of a puzzle, one line that is safe in a URL. The Rust crates
// read and write the same.
export { PuzzleTextError, decodePuzzle, encodePuzzle } from "./utils/encoding";
export type { PuzzleTextErrorKind } from "./utils/encoding";

// The ids of the cells, sides, points and grid lines of a board.
export { DIRS, Grid, MAX_N, MIN_N } from "./grid";
export type { Dir, Line } from "./grid";
