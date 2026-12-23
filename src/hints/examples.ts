import type { Reason, Step, StepMark, Technique } from "../engine/hint";
import type { Board, Puzzle } from "../types";

/** A position in which a technique has a step, for How to play. */
export interface Example {
  puzzle: Puzzle;
  board: Board;
  step: Step;
}

/** An empty 4×4 board, on which most of the examples are. */
const SMALL: Puzzle = {
  n: 4,
  black: [],
  walls: [],
  vertical: [null, null, null],
  horizontal: [null, null, null],
};

/** The first horizontal side of a 4×4 board; the vertical ones come before. */
const H = 12;

function example(
  technique: Technique,
  reason: Reason,
  marks: readonly (readonly [number, StepMark])[],
  { lines = [], crosses = [] }: Partial<Board>,
  puzzle: Partial<Puzzle> = {},
): Example {
  return {
    puzzle: { ...SMALL, ...puzzle },
    board: { lines, crosses },
    step: { technique, reason, marks },
  };
}

/**
 * One example per technique, with as few marks as show the point. The pictures
 * and the sentences are made from the reasons as those of a hint are.
 */
export const EXAMPLES: Record<Technique, Example> = {
  // The loop runs straight through the second cell of the second row.
  "full-cell": example(
    "full-cell",
    { kind: "full-cell", cell: 5 },
    [
      [H + 1, "cross"],
      [H + 5, "cross"],
    ],
    { lines: [3, 4] },
  ),
  // A corner.
  "two-open-sides": example(
    "two-open-sides",
    { kind: "two-open-sides", cell: 0 },
    [
      [0, "line"],
      [H, "line"],
    ],
    {},
  ),
  // The four cells in the upper left.
  "no-early-loop": example(
    "no-early-loop",
    { kind: "no-early-loop", side: 3, ends: [4, 5], chain: [4, 0, 1, 5] },
    [[3, "cross"]],
    { lines: [0, H, H + 1], crosses: [1] },
  ),
  // The two corners on the left take both crossings.
  "line-count": example(
    "line-count",
    {
      kind: "line-count",
      line: { vertical: true, index: 1 },
      count: 2,
      drawn: 2,
      open: 2,
      case: "reached",
    },
    [
      [3, "cross"],
      [6, "cross"],
    ],
    { lines: [0, 9, H, H + 8] },
    { vertical: [2, null, null] },
  ),
  // The first row, beside a 2.
  "row-count": example(
    "row-count",
    {
      kind: "row-count",
      column: false,
      index: 0,
      cells: 4,
      before: "frame",
      after: 2,
      joins: 3,
      drawn: 0,
      open: 3,
      case: "needs-all",
    },
    [
      [0, "line"],
      [1, "line"],
      [2, "line"],
    ],
    {},
    { horizontal: [2, null, null] },
  ),
  // The cell inside the corner in the lower left, with a wall on its right.
  "ways-through": example(
    "ways-through",
    {
      kind: "ways-through",
      cell: 9,
      side: H + 5,
      ends: [8, 13],
      chain: [8, 12, 13],
    },
    [[H + 5, "line"]],
    { lines: [9, H + 8] },
    { walls: [7] },
  ),
  // Two walls leave two ways between the halves.
  "two-ways-in": example(
    "two-ways-in",
    { kind: "two-ways-in", sides: [1, 10], part: [0, 1, 4, 5, 8, 9, 12, 13] },
    [
      [1, "line"],
      [10, "line"],
    ],
    {},
    { walls: [4, 7] },
  ),
  // Of the two crossings one is at a light cell, and a wall leaves one place.
  "line-colours": example(
    "line-colours",
    {
      kind: "line-colours",
      line: { vertical: true, index: 2 },
      count: 2,
      half: "before",
      dark: 4,
      light: 4,
      colour: "light",
      need: 1,
      drawn: 0,
      open: 1,
      case: "needs-all",
    },
    [[1, "line"]],
    {},
    { walls: [7], vertical: [null, 2, null] },
  ),
  // The outline of four cells in the first two rows is almost decided.
  "area-colours": example(
    "area-colours",
    {
      kind: "area-colours",
      area: { rectangle: { top: 0, left: 1, bottom: 1, right: 2 } },
      dark: 2,
      light: 2,
      at_dark: { need: 2, drawn: 1, open: 1, case: "needs-all" },
      at_light: { need: 2, drawn: 2, open: 1, case: "reached" },
    },
    [
      [2, "line"],
      [5, "cross"],
    ],
    { lines: [0, H, H + 5, H + 6], crosses: [3] },
  ),
  // These two are among the hints of the golden file of the wire format.
  "what-if": example(
    "what-if",
    {
      kind: "what-if",
      side: 9,
      assumed: "line",
      rounds: [
        [
          { side: 31, mark: "cross", technique: "full-cell" },
          { side: 32, mark: "cross", technique: "full-cell" },
        ],
        [
          { side: 12, mark: "line", technique: "two-open-sides" },
          { side: 30, mark: "line", technique: "line-count" },
        ],
      ],
      conflict: { kind: "too-many-lines", cell: 15, lines: 3 },
    },
    [[9, "cross"]],
    {
      lines: [0, 2, 8, 10, 16, 17, 18, 20, 23, 35, 38],
      crosses: [36, 37],
    },
    {
      n: 5,
      black: [4, 9, 14, 19, 24],
      vertical: [4, null, 4, null],
      horizontal: [null, null, 2, 2],
    },
  ),
  "deep-what-if": example(
    "deep-what-if",
    {
      kind: "what-if",
      side: 46,
      assumed: "line",
      rounds: [
        [{ side: 34, mark: "cross", technique: "no-early-loop" }],
        [
          { side: 3, mark: "line", technique: "two-open-sides" },
          { side: 8, mark: "line", technique: "two-open-sides" },
        ],
        [
          { side: 32, mark: "cross", technique: "no-early-loop" },
          { side: 33, mark: "cross", technique: "full-cell" },
        ],
      ],
      conflict: {
        kind: "count-out-of-reach",
        line: { vertical: false, index: 1 },
        count: 4,
        drawn: 2,
        open: 1,
      },
    },
    [[46, "cross"]],
    {
      lines: [
        0, 2, 4, 7, 12, 17, 19, 22, 24, 25, 27, 28, 29, 30, 35, 40, 41, 47, 54,
        59,
      ],
      crosses: [9, 14, 39, 57, 58],
    },
    {
      n: 6,
      walls: [53],
      vertical: [null, 2, 6, null, 4],
      horizontal: [4, null, 4, null, null],
    },
  ),
};
