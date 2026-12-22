// The ids of the cells, sides, points and grid lines of a board.
export { DIRS, Grid, MAX_N, MIN_N } from "./grid";
export type { Dir, Line } from "./grid";

// The wire format of puzzles, solutions and boards.
export type { Board, Difficulty, Puzzle, Solution } from "./types";
export {
  DIFFICULTIES,
  countOf,
  hasWall,
  isBlack,
  normalizeDifficultyParam,
} from "./types";
