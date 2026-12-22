// The surface a puzzle is played on, and the drawing of a board alone.
export { Player } from "./components/Player";
export type { PlayerProps } from "./components/Player";
export { BoardView } from "./components/BoardView";
export type {
  BoardHandlers,
  BoardViewProps,
  Refusal,
} from "./components/BoardView";
export { HowToPlayModal } from "./components/HowToPlayModal";
export type { HowToPlayModalProps } from "./components/HowToPlayModal";
export type { Lang } from "./i18n";

// The game's state and reducer, for replaying a play that `<Player>` reported
// through `onAction`: reducing its actions, in order, from
// `createInitialState(puzzle, solution)` rebuilds the game. `boardOf` and
// `derive` give what `<BoardView>` needs to draw it.
export type {
  GameAction,
  GameState,
  HintMark,
  Mark,
  Marks,
} from "./state/types";
export { createInitialState, gameReducer } from "./state/reducer";
export { boardOf } from "./utils/marks";
export { derive } from "./utils/derive";
export type { Derived, Tally, TallyState } from "./utils/derive";

// The interface of the engine that a host provides. This package ships no
// implementation.
export type { GenerateResult, ZebraLoopEngine } from "./engine/types";

// The wire format of puzzles, solutions and boards.
export type { Board, Difficulty, Puzzle, Solution } from "./types";
export {
  DIFFICULTIES,
  countOf,
  hasWall,
  isBlack,
  normalizeDifficultyParam,
} from "./types";

// The compact form of a puzzle, one line that is safe in a URL. The Rust crates
// read and write the same.
export { PuzzleTextError, decodePuzzle, encodePuzzle } from "./utils/encoding";
export type { PuzzleTextErrorKind } from "./utils/encoding";

// The ids of the cells, sides, points and grid lines of a board.
export { DIRS, Grid, MAX_N, MIN_N } from "./grid";
export type { Dir, Line } from "./grid";
