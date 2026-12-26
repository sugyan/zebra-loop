import { describe, expect, it } from "vitest";
import { easy8, medium10 } from "../fixtures";
import { Grid } from "../grid";
import { puzzleOf } from "../test-boards";
import { PUZZLE_SIZES } from "../types";
import { countAt, countBox, layOut, sideAt } from "./geometry";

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

describe("layOut", () => {
  /** A board whose grid lines all have the count. */
  const full = (n: number, count: number) => {
    const counts = Array<number>(n - 1).fill(count);
    return puzzleOf(n, { vertical: counts, horizontal: counts });
  };

  it("has room for a count and its tally only where there are counts", () => {
    const bare = layOut(puzzleOf(8));
    expect([bare.left, bare.top]).toEqual([18, 18]);
    expect([bare.width, bare.height]).toEqual([836, 836]);
    const counted = layOut(easy8.puzzle);
    expect(counted.left).toBeGreaterThan(80);
    expect(counted.width - counted.left).toBe(818);
    // The tally of a 10×10 board can have two digits.
    expect(layOut(medium10.puzzle).left).toBeGreaterThan(counted.left);
  });

  it("has numbers of at least 13 px and tallies of 10.5 px on a small phone", () => {
    // What a screen of 360 px leaves for the board: its whole width, or less
    // where the height of the window limits it.
    for (const width of [344, 336]) {
      for (const [n, count] of [
        [2, 2],
        [6, 6],
        [7, 6],
        [8, 8],
        [9, 8],
        [10, 8],
        [10, 10],
      ]) {
        const drawing = layOut(full(n, count));
        const px = width / drawing.width;
        expect(drawing.countFont * px).toBeGreaterThanOrEqual(13);
        expect(drawing.tallyFont * px).toBeGreaterThanOrEqual(10.5);
      }
    }
  });

  it("leaves a 6×6 board as it is, with every number in one line", () => {
    const { countFont, tallyFont, tallyRise, top } = layOut(full(6, 6));
    expect([countFont, tallyFont, tallyRise, top]).toEqual([36, 27, null, 71]);
  });

  it("puts a tally over its count where they could run into the next ones", () => {
    const { tallyRise, countFont, tallyFont, top } = layOut(full(10, 10));
    expect(tallyRise).toBeGreaterThan(countFont * 0.8);
    expect(top).toBeGreaterThan(30 + tallyRise! + tallyFont * 0.8);
    expect(layOut(full(10, 8)).tallyRise).toBeNull();
    expect(layOut(full(8, 8)).tallyRise).toBeNull();
  });
});

describe("the box round a count", () => {
  const box = (n: number, vertical: boolean, count: number, drawn: number) => {
    const line = { vertical, index: 2 };
    const counts = Array.from({ length: n - 1 }, () => count);
    const puzzle = puzzleOf(
      n,
      vertical ? { vertical: counts } : { horizontal: counts },
    );
    const drawing = layOut(puzzle);
    const { x, y, width, height } = countBox(drawing, line, count, drawn);
    return { drawing, left: x, top: y, right: x + width, bottom: y + height };
  };

  it("stands at its grid line, inside the drawing", () => {
    for (const n of PUZZLE_SIZES) {
      const most = n - (n % 2);
      for (const count of [2, most]) {
        for (const drawn of [0, 2, most]) {
          const above = box(n, true, count, drawn);
          expect((above.left + above.right) / 2).toBeCloseTo(200);
          expect(above.top).toBeGreaterThan(-above.drawing.top - 1);
          expect(above.bottom).toBeLessThan(0);
          const beside = box(n, false, count, drawn);
          expect((beside.top + beside.bottom) / 2).toBeCloseTo(200);
          expect(beside.left).toBeGreaterThan(-beside.drawing.left);
          expect(beside.right).toBeLessThan(0);
        }
      }
    }
  });

  it("has room for the tally, beside the count or over it", () => {
    const alone = box(6, true, 4, 0);
    const beside = box(6, true, 4, 2);
    expect(beside.drawing.tallyRise).toBeNull();
    expect(beside.right - beside.left).toBeGreaterThan(
      alone.right - alone.left,
    );
    expect(beside.top).toBe(alone.top);
    const over = box(10, true, 10, 10);
    expect(over.drawing.tallyRise).not.toBeNull();
    expect(over.top).toBeLessThan(box(10, true, 10, 0).top);
  });
});

describe("countAt", () => {
  // Counts on the vertical lines 1 and 3 and on the horizontal line 2.
  const puzzle = puzzleOf(4, {
    vertical: [2, null, 4],
    horizontal: [null, 0, null],
  });
  const { left, top } = layOut(puzzle);
  const at = (x: number, y: number) => {
    const line = countAt(puzzle, x, y);
    return line && `${line.vertical ? "v" : "h"}${line.index}`;
  };

  it("is a cell wide above the board, from the edge of the drawing to the frame", () => {
    for (const y of [-0.01, -0.4, -top / 100 + 0.01]) {
      expect([0.49, 0.51, 1, 1.49].map((x) => at(x, y))).toEqual([
        null,
        "v1",
        "v1",
        "v1",
      ]);
      // The grid line 2 has no count, and the frame none on the right.
      expect([1.51, 2.49, 2.51, 3.49, 3.51, 4.2].map((x) => at(x, y))).toEqual([
        null,
        null,
        "v3",
        "v3",
        null,
        null,
      ]);
    }
    expect(at(1, 0.01)).toBeNull();
    expect(at(1, -top / 100 - 0.01)).toBeNull();
  });

  it("is a cell high left of the board", () => {
    for (const x of [-0.01, -0.4, -left / 100 + 0.01]) {
      expect([1.49, 1.51, 2, 2.49, 2.51].map((y) => at(x, y))).toEqual([
        null,
        "h2",
        "h2",
        "h2",
        null,
      ]);
    }
    expect(at(0.01, 2)).toBeNull();
    expect(at(-left / 100 - 0.01, 2)).toBeNull();
    // Neither in the corner nor on the other side.
    expect(at(-0.2, -0.2)).toBeNull();
    expect(at(4.1, 2)).toBeNull();
    expect(at(1, 4.1)).toBeNull();
  });
});
