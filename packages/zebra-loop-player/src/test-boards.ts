import type { Fixture } from "./fixtures";
import { Grid } from "./grid";
import type { Mark, Marks } from "./state/types";
import type { Board, Puzzle, Solution } from "./types";

/*
 * Small boards for the tests, and what the tests need to play on a board.
 */

/** A puzzle without clues, but for the parts that are given. */
export function puzzleOf(n: number, parts: Partial<Puzzle> = {}): Puzzle {
  return {
    n,
    black: [],
    walls: [],
    vertical: Array<null>(n - 1).fill(null),
    horizontal: Array<null>(n - 1).fill(null),
    ...parts,
  };
}

/** The sides that a path of neighbouring cells steps over, in its order. */
export function sidesAlong(n: number, path: readonly number[]): number[] {
  const grid = new Grid(n);
  return path.slice(1).map((cell, i) => grid.sideBetween(path[i], cell)!);
}

/** The loop through `cells`, back to the first of them. */
export function loopThrough(n: number, cells: readonly number[]): Solution {
  const lines = sidesAlong(n, [...cells, cells[0]]);
  return { n, lines: lines.sort((a, b) => a - b) };
}

/** The cells of a loop in the order it visits them, back to the start. */
export function tour({ n, lines }: Solution): number[] {
  const grid = new Grid(n);
  const rest = new Set(lines);
  const path = [grid.sideCells(lines[0])[0]];
  while (rest.size > 0) {
    const at = path[path.length - 1];
    const side = [...rest].find((s) => grid.sideCells(s).includes(at))!;
    rest.delete(side);
    path.push(grid.sideCells(side).find((cell) => cell !== at)!);
  }
  return path;
}

/** The marks that a board in the wire format holds. */
export function marksOf(n: number, { lines, crosses }: Partial<Board>): Marks {
  const marks = Array<Mark>(new Grid(n).nSides).fill("unknown");
  for (const side of lines ?? []) marks[side] = "line";
  for (const side of crosses ?? []) marks[side] = "cross";
  return marks;
}

/**
 * 4×4 without clues. Its loop:
 *
 * ```text
 * ┌┐┌┐
 * ││││
 * │└┘│
 * └──┘
 * ```
 */
export const comb4: Fixture = {
  puzzle: puzzleOf(4),
  solution: loopThrough(
    4,
    [0, 1, 5, 9, 10, 6, 2, 3, 7, 11, 15, 14, 13, 12, 8, 4],
  ),
};

/** Another loop through every cell of `comb4`. */
export const otherLoop4: Solution = loopThrough(
  4,
  [0, 4, 5, 6, 10, 9, 8, 12, 13, 14, 15, 11, 7, 3, 2, 1],
);

/**
 * 4×4 with two black cells, a wall left of cell (2, 1) and one right of cell
 * (3, 1). Its loop:
 *
 * ```text
 * ┌──┐
 * │##│
 * │┌┐│
 * └┘└┘
 * ```
 */
export const walled4: Fixture = {
  puzzle: puzzleOf(4, { black: [5, 6], walls: [6, 10] }),
  solution: loopThrough(4, [0, 1, 2, 3, 7, 11, 15, 14, 10, 9, 13, 12, 8, 4]),
};
