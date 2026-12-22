import type { Puzzle, Solution } from "../types";

/**
 * Puzzles with their solutions, as plain data for tests and demos. Each has
 * exactly one solution.
 */
export interface Fixture {
  puzzle: Puzzle;
  solution: Solution;
}

/** 6×6, easy: one wall and five line counts. */
export const tutorial6: Fixture = {
  puzzle: {
    n: 6,
    black: [],
    walls: [39],
    vertical: [null, null, null, null, 2],
    horizontal: [2, null, 4, 6, 2],
  },
  solution: {
    n: 6,
    lines: [
      0, 1, 2, 3, 4, 6, 7, 8, 10, 12, 15, 21, 23, 25, 26, 27, 28, 29, 30, 35,
      36, 37, 40, 41, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 59,
    ],
  },
};

/** 8×8, easy: three walls and ten line counts. */
export const easy8: Fixture = {
  puzzle: {
    n: 8,
    black: [],
    walls: [41, 52, 73],
    vertical: [null, 4, null, 4, 4, null, 4],
    horizontal: [2, 8, 6, 6, 4, null, 6],
  },
  solution: {
    n: 8,
    lines: [
      0, 1, 2, 3, 4, 5, 6, 8, 10, 12, 14, 21, 27, 29, 32, 34, 36, 38, 39, 45,
      47, 49, 51, 53, 54, 55, 56, 63, 64, 65, 66, 67, 68, 69, 70, 71, 74, 75,
      76, 77, 78, 79, 80, 81, 82, 83, 84, 85, 88, 91, 94, 95, 96, 97, 98, 101,
      102, 103, 104, 105, 106, 107, 108, 111,
    ],
  },
};

/** 8×8, harder: two black cells and seven line counts, no wall. */
export const black8: Fixture = {
  puzzle: {
    n: 8,
    black: [3, 50],
    walls: [],
    vertical: [null, 2, null, 4, null, 2, 4],
    horizontal: [4, null, null, 6, null, 6, null],
  },
  solution: {
    n: 8,
    lines: [
      0, 1, 4, 5, 6, 7, 9, 11, 13, 14, 16, 18, 20, 21, 24, 26, 28, 31, 35, 37,
      42, 45, 49, 50, 51, 52, 53, 55, 56, 58, 60, 63, 65, 67, 69, 70, 72, 74,
      76, 79, 81, 82, 83, 85, 86, 87, 88, 90, 92, 93, 94, 95, 97, 99, 100, 101,
      102, 103, 104, 109, 110, 111,
    ],
  },
};
