import { describe, expect, it } from "vitest";
import { easy8, medium10 } from "../fixtures";
import { Grid } from "../grid";
import { puzzleOf } from "../test-boards";
import { drawingBox, sideAt } from "./geometry";

describe("sideAt", () => {
  const grid = new Grid(4);
  const sides = Array.from({ length: grid.nSides }, (_, side) => side);
  /** The middle of a side, in cells. */
  const middle = (side: number): [number, number] => {
    const [r, c] = grid.sideRC(side);
    return grid.isVSide(side) ? [c + 1, r + 0.5] : [c + 0.5, r + 1];
  };

  it("finds every side at its middle and a third of a cell off in all directions", () => {
    for (const side of sides) {
      const [x, y] = middle(side);
      expect(sideAt(grid, x, y, { strict: true })).toBe(side);
      for (const [dx, dy] of [
        [1, 0],
        [-1, 0],
        [0, 1],
        [0, -1],
      ]) {
        const at = [x + dx * 0.33, y + dy * 0.33] as const;
        expect(sideAt(grid, ...at, { strict: true })).toBe(side);
      }
    }
  });

  it("leaves out the middle of a cell and the grid points when it is strict", () => {
    for (const [x, y] of [
      [1.5, 1.5],
      [1.55, 1.45],
      [2.03, 2.02],
      [2.08, 2],
    ]) {
      expect(sideAt(grid, x, y, { strict: true })).toBeNull();
      expect(sideAt(grid, x, y, { strict: false })).not.toBeNull();
    }
  });

  it("ends 0.4 cells across a side and 0.38 along it when it is strict", () => {
    const [x, y] = middle(grid.vSide(1, 1));
    const at = (dx: number, dy: number) =>
      sideAt(grid, x + dx, y + dy, { strict: true });
    for (const sign of [1, -1]) {
      expect(at(0.39 * sign, 0)).toBe(grid.vSide(1, 1));
      expect(at(0.41 * sign, 0)).toBeNull();
      expect(at(0, 0.37 * sign)).toBe(grid.vSide(1, 1));
      expect(at(0, 0.39 * sign)).toBeNull();
    }
  });

  it("finds none on the frame or outside of it", () => {
    for (const [x, y] of [
      [0.05, 1.5],
      [3.95, 1.5],
      [1.5, 0.05],
      [1.5, 3.95],
      [-0.05, 1.5],
      [4, 1.5],
      [1.5, 4],
    ]) {
      expect(sideAt(grid, x, y, { strict: false })).toBeNull();
    }
  });
});

describe("drawingBox", () => {
  it("has room for a count and its tally only where there are counts", () => {
    const bare = drawingBox(puzzleOf(8));
    expect([bare.left, bare.top]).toEqual([18, 18]);
    expect([bare.width, bare.height]).toEqual([836, 836]);
    const counted = drawingBox(easy8.puzzle);
    expect(counted.left).toBeGreaterThan(80);
    expect(counted.width - counted.left).toBe(818);
    // The tally of a 10×10 board can have two digits.
    expect(drawingBox(medium10.puzzle).left).toBeGreaterThan(counted.left);
  });
});
