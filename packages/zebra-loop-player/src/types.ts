import type { Line } from "./grid";

/*
 * The wire format: the values in the JSON shape that the Rust crates read and
 * write. The ids are those of `Grid`.
 */

/** A puzzle: the black cells, the walls and the line counts of a board. */
export interface Puzzle {
  n: number;
  /** The ids of the black cells, ascending. */
  black: number[];
  /** The ids of the sides that carry a wall, ascending. */
  walls: number[];
  /**
   * Per vertical grid line, from index 1 to `n - 1`, how many times the loop
   * crosses it; `null` where the puzzle does not tell.
   */
  vertical: (number | null)[];
  /** The same per horizontal grid line. */
  horizontal: (number | null)[];
}

/** A closed loop on a board of size `n`. */
export interface Solution {
  n: number;
  /** The ids of the sides that the loop crosses, ascending. */
  lines: number[];
}

/**
 * What a player has marked. The sides that the puzzle itself closes, those of
 * walls and black cells, are not listed.
 */
export interface Board {
  /** The ids of the sides that a line crosses. */
  lines: number[];
  /** The ids of the sides that are crossed out. */
  crosses: number[];
}

/** The difficulties, from the lowest to the highest. */
export const DIFFICULTIES = [
  "easy",
  "medium",
  "hard",
  "expert",
  "master",
] as const;

export type Difficulty = (typeof DIFFICULTIES)[number];

/**
 * The help that a host allows: Check and Hint, only Check, or none. A number is
 * split by colour only with `"hint"`.
 */
export type Assist = "none" | "check" | "hint";

/** The board sizes that `<PuzzleApp>` offers. */
export const PUZZLE_SIZES = [6, 7, 8, 9, 10] as const;

/**
 * The difficulty that a URL or a stored setting names, in any case;
 * `undefined` if it is missing or names none.
 */
export function normalizeDifficultyParam(
  raw: string | undefined | null,
): Difficulty | undefined {
  const lower = raw?.toLowerCase();
  return DIFFICULTIES.find((difficulty) => difficulty === lower);
}

export function isBlack(puzzle: Puzzle, cell: number): boolean {
  return puzzle.black.includes(cell);
}

/** Whether a side carries a wall. The sides of a black cell need not. */
export function hasWall(puzzle: Puzzle, side: number): boolean {
  return puzzle.walls.includes(side);
}

/** The count of a grid line; `null` if it has none. */
export function countOf(
  puzzle: Puzzle,
  { vertical, index }: Line,
): number | null {
  return (vertical ? puzzle.vertical : puzzle.horizontal)[index - 1] ?? null;
}
