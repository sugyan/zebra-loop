import { describe, expect, it } from "vitest";
import { Grid } from "../grid";
// From the entry of the package, as a host draws a stored board.
import { boardOf, createInitialState, derive, marksOf } from "../index";
import { comb4, walled4 } from "../test-boards";

const grid = new Grid(4);
const v = (r: number, c: number) => grid.vSide(r, c);
const h = (r: number, c: number) => grid.hSide(r, c);

describe("marksOf", () => {
  it("is the reverse of boardOf", () => {
    const { puzzle, solution } = comb4;
    const board = { lines: [v(0, 0), h(0, 1)], crosses: [v(2, 1), h(2, 3)] };
    const marks = marksOf(puzzle, board);
    expect(marks).toHaveLength(grid.nSides);
    expect([marks[v(0, 0)], marks[v(2, 1)], marks[v(0, 1)]]).toEqual([
      "line",
      "cross",
      "unknown",
    ]);
    expect(boardOf(marks)).toEqual(board);
    expect(marksOf(puzzle, { lines: [], crosses: [] })).toEqual(
      createInitialState(puzzle, solution).marks,
    );
  });

  it("gives what derive needs", () => {
    const marks = marksOf(comb4.puzzle, {
      lines: [v(0, 0), h(0, 1)],
      crosses: [],
    });
    expect(
      derive(comb4.puzzle, marks, { autoCrosses: true }).autoCrosses,
    ).toEqual([v(0, 1)]);
  });

  it("leaves out the sides that take no mark", () => {
    const { puzzle } = walled4;
    const marks = marksOf(puzzle, {
      lines: [puzzle.walls[0], v(0, 0), grid.nSides, -1],
      crosses: [puzzle.walls[1], h(0, 1), 1000],
    });
    expect(marks).toHaveLength(grid.nSides);
    expect(boardOf(marks)).toEqual({ lines: [v(0, 0)], crosses: [] });
  });
});
