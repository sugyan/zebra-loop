// The surface a puzzle is played on, and the drawing of a board alone.
export { Player } from "./components/Player";
export type { PlayerProps } from "./components/Player";
export { BoardView } from "./components/BoardView";
export type { BoardViewProps } from "./components/BoardView";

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

// The ids of the cells, sides, points and grid lines of a board.
export { DIRS, Grid, MAX_N, MIN_N } from "./grid";
export type { Dir, Line } from "./grid";
