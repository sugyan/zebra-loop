import type { Puzzle, Solution } from "../types";

/** What a player has marked a side with. */
export type Mark = "unknown" | "line" | "cross";

/**
 * One mark per side of a board, by its id. The sides that the puzzle itself
 * closes, those of walls and black cells, take no mark and stay `"unknown"`.
 */
export type Marks = readonly Mark[];

/** A mark that a hint puts on the board. */
export interface HintMark {
  side: number;
  mark: "line" | "cross";
}

/** The game on one puzzle. Nothing in it is ever changed in place. */
export interface GameState {
  puzzle: Puzzle;
  solution: Solution;
  marks: Marks;
  /** The marks before each step that can be undone, the latest last. */
  history: readonly Marks[];
  /** The marks after each step that was undone, the next to redo last. */
  undone: readonly Marks[];
  /**
   * The sides whose marks the last Check found to contradict the solution. A
   * mark that is put right leaves it; a mark that is set later joins it with
   * the next Check.
   */
  wrong: ReadonlySet<number>;
  /** Whether the lines are the loop of the solution. */
  completed: boolean;
}

/**
 * What a player did. Each action that changes the marks is one step of the
 * history, however many marks it changes.
 */
export type GameAction =
  /**
   * A stroke through the centres of `cells`, each a neighbour of the one
   * before. It erases or draws lines, see `strokeMarks`.
   */
  | { type: "STROKE"; cells: readonly number[] }
  /**
   * Sets a cross on a side, or takes it away. On a side with a line it takes
   * the line away; with `overLine` the cross takes the place of the line.
   */
  | { type: "TOGGLE_CROSS"; side: number; overLine?: boolean }
  | { type: "UNDO" }
  | { type: "REDO" }
  /** Takes all marks away. It can be undone. */
  | { type: "RESET" }
  /** Looks for the marks that contradict the solution. It is no step. */
  | { type: "CHECK" }
  /** Puts the marks of a hint on the board. */
  | { type: "APPLY_HINT"; marks: readonly HintMark[] }
  /** Takes the marks off some sides, lines and crosses alike. */
  | { type: "ERASE_MARKS"; sides: readonly number[] };
