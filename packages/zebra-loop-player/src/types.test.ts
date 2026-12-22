import { describe, expect, it } from "vitest";
import {
  countOf,
  hasWall,
  isBlack,
  normalizeDifficultyParam,
  type Puzzle,
} from "./types";

const PUZZLE: Puzzle = {
  n: 4,
  black: [3],
  walls: [4, 20],
  vertical: [2, null, 4],
  horizontal: [null, 0, null],
};

describe("the parts of a puzzle", () => {
  it("tells the black cells and the walls", () => {
    expect([2, 3, 4].map((cell) => isBlack(PUZZLE, cell))).toEqual([
      false,
      true,
      false,
    ]);
    expect([3, 4, 20].map((side) => hasWall(PUZZLE, side))).toEqual([
      false,
      true,
      true,
    ]);
  });

  it("gives the count of a grid line by its index, which starts at 1", () => {
    const counts = (vertical: boolean) =>
      [1, 2, 3].map((index) => countOf(PUZZLE, { vertical, index }));
    expect(counts(true)).toEqual([2, null, 4]);
    expect(counts(false)).toEqual([null, 0, null]);
  });
});

describe("normalizeDifficultyParam", () => {
  it("takes a difficulty in any case", () => {
    expect(normalizeDifficultyParam("easy")).toBe("easy");
    expect(normalizeDifficultyParam("Expert")).toBe("expert");
    expect(normalizeDifficultyParam("master")).toBe("master");
  });

  it("gives undefined for anything else", () => {
    for (const raw of [undefined, null, "", "extreme", " easy"]) {
      expect(normalizeDifficultyParam(raw)).toBeUndefined();
    }
  });
});
