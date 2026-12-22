import { describe, expect, it } from "vitest";
import { Grid } from "../grid";
import { comb4, marksOn, walled4 } from "../test-boards";
import type { Board } from "../types";
import { boardOf } from "./marks";
import { strokeMarks } from "./stroke";

const grid = new Grid(4);
const at = (r: number, c: number) => grid.cell(r, c);
const v = (r: number, c: number) => grid.vSide(r, c);
const h = (r: number, c: number) => grid.hSide(r, c);
const sorted = (sides: number[]) => [...sides].sort((a, b) => a - b);

/** The board after a stroke through `cells` on a board with some marks. */
function after(
  before: Partial<Board>,
  cells: number[],
  { puzzle } = comb4,
): Board {
  return boardOf(strokeMarks(puzzle, marksOn(4, before), cells));
}

const row = [at(1, 0), at(1, 1), at(1, 2), at(1, 3)];

describe("a stroke", () => {
  it("draws a line over every side it steps over", () => {
    expect(after({}, row).lines).toEqual([v(1, 0), v(1, 1), v(1, 2)]);
    expect(after({}, [at(0, 0), at(0, 1), at(1, 1), at(2, 1)]).lines).toEqual(
      sorted([v(0, 0), h(0, 1), h(1, 1)]),
    );
  });

  it("erases while it only runs along lines, whichever way it runs", () => {
    const lines = [v(1, 0), v(1, 1), v(1, 2)];
    expect(after({ lines }, [at(1, 3), at(1, 2), at(1, 1)]).lines).toEqual([
      v(1, 0),
    ]);
    expect(after({ lines }, [at(1, 1), at(1, 2)]).lines).toEqual([
      v(1, 0),
      v(1, 2),
    ]);
    expect(after({ lines }, row).lines).toEqual([]);
  });

  it("draws once it steps over a side without a line, and what it erased comes back", () => {
    // A line is extended from one cell back, or from its other end.
    expect(after({ lines: [v(1, 0)] }, row).lines).toEqual([
      v(1, 0),
      v(1, 1),
      v(1, 2),
    ]);
    const lines = [v(1, 0), v(1, 1), v(1, 2)];
    expect(after({ lines }, [...row, at(2, 3)]).lines).toEqual(
      sorted([...lines, h(1, 3)]),
    );
  });

  it("keeps the lines it passes over once it draws", () => {
    const lines = [v(1, 0), v(1, 1)];
    expect(
      after({ lines }, [at(0, 1), at(1, 1), at(1, 0), at(2, 0)]).lines,
    ).toEqual(sorted([...lines, h(0, 1), h(1, 0)]));
    // Not even what it has just drawn is erased when it comes back over it.
    expect(
      after({ lines: [v(3, 0)] }, [
        at(3, 0),
        at(3, 1),
        at(2, 1),
        at(3, 1),
        at(3, 0),
      ]).lines,
    ).toEqual(sorted([v(3, 0), h(2, 1)]));
  });

  it("erases a line that it runs back and forth over", () => {
    const lines = [v(1, 0), v(1, 1), v(1, 2)];
    expect(after({ lines }, [at(1, 2), at(1, 3), at(1, 2)]).lines).toEqual([
      v(1, 0),
      v(1, 1),
    ]);
    // On to a side without a line, it draws and nothing is lost.
    expect(
      after({ lines: [v(1, 0), v(1, 1)] }, [
        at(1, 1),
        at(1, 2),
        at(1, 1),
        at(2, 1),
      ]).lines,
    ).toEqual(sorted([v(1, 0), v(1, 1), h(1, 1)]));
  });

  it("draws over a cross, which is a side without a line", () => {
    expect(
      after({ lines: [h(1, 0)], crosses: [v(2, 0), v(0, 0)] }, [
        at(1, 0),
        at(2, 0),
        at(2, 1),
      ]),
    ).toEqual({ lines: sorted([h(1, 0), v(2, 0)]), crosses: [v(0, 0)] });
  });

  it("draws nothing on a wall or beside a black cell, and carries on behind it", () => {
    expect(after({}, [at(2, 0), at(2, 1), at(2, 2)], walled4).lines).toEqual([
      v(2, 1),
    ]);
    expect(
      after({}, [at(0, 1), at(1, 1), at(1, 2), at(0, 2)], walled4).lines,
    ).toEqual([]);
  });

  it("is made neither to draw nor to erase by a wall on its way", () => {
    const bottom = [at(3, 0), at(3, 1), at(3, 2), at(3, 3)];
    const lines = [v(3, 0), v(3, 2)];
    expect(after({}, bottom, walled4).lines).toEqual(lines);
    expect(after({ lines }, bottom, walled4).lines).toEqual([]);
    expect(
      after({ lines: [v(3, 2)] }, bottom.toReversed(), walled4).lines,
    ).toEqual(lines);
  });

  it("that changes nothing gives the marks themselves", () => {
    const marks = marksOn(4, { lines: [v(0, 0)] });
    for (const cells of [[], [at(0, 0)], [at(2, 0), at(2, 1)]]) {
      expect(strokeMarks(walled4.puzzle, marks, cells)).toBe(marks);
    }
    // Cells that are no neighbours have no side between them.
    expect(strokeMarks(comb4.puzzle, marks, [at(0, 0), at(2, 2)])).toBe(marks);
  });

  it("leaves the marks before it as they are", () => {
    const marks = marksOn(4, { lines: [v(1, 0)] });
    strokeMarks(comb4.puzzle, marks, row);
    expect(boardOf(marks).lines).toEqual([v(1, 0)]);
  });
});
