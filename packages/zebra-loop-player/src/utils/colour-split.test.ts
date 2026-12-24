import { describe, expect, it } from "vitest";
import { WIRE_HINTS } from "../engine/wire.generated";
import * as fixtures from "../fixtures";
import { Grid, type Line } from "../grid";
import { EXAMPLES } from "../hints/examples";
import golden from "../state/golden-plays.json";
import {
  comb4,
  marksOn,
  otherLoop4,
  puzzleOf,
  walled4,
  wireSteps,
} from "../test-boards";
import { countOf, type Puzzle, type Solution } from "../types";
import { crossingsByKind, splitByColour } from "./colour-split";
// What the Rust side generates.
import wire from "../../../../crates/zebra-loop-wasm/tests/data/wire.json";

const down = (index: number): Line => ({ vertical: true, index });
const across = (index: number): Line => ({ vertical: false, index });

describe("the crossings of a grid line by the colour of the cell before it", () => {
  it("are as many of both where there are as many cells of both before it", () => {
    for (const count of [2, 4, 6]) {
      const puzzle = puzzleOf(6, {
        vertical: Array<number>(5).fill(count),
        horizontal: Array<number>(5).fill(count),
      });
      for (const line of new Grid(6).lines()) {
        const half = count / 2;
        expect(crossingsByKind(puzzle, line)).toEqual({
          dark: half,
          light: half,
        });
      }
    }
  });

  it("differ by twice the surplus where the cells before it are odd", () => {
    // The corner cell is dark, and so is every other one.
    const puzzle = puzzleOf(5, {
      vertical: [4, 4, 4, 4],
      horizontal: [2, 2, 2, 2],
    });
    const lines = [1, 2, 3, 4];
    expect(lines.map((k) => crossingsByKind(puzzle, down(k)))).toEqual([
      { dark: 3, light: 1 },
      { dark: 2, light: 2 },
      { dark: 3, light: 1 },
      { dark: 2, light: 2 },
    ]);
    expect(lines.map((k) => crossingsByKind(puzzle, across(k)))).toEqual([
      { dark: 2, light: 0 },
      { dark: 1, light: 1 },
      { dark: 2, light: 0 },
      { dark: 1, light: 1 },
    ]);
  });

  it("leave out the black cells before it, and those only", () => {
    // Row 0 has the dark cell 0 and the light cell 1; cell 15 is dark.
    const split = (black: number[], line: Line) =>
      crossingsByKind(
        puzzleOf(4, { black, vertical: [4, 4, 4], horizontal: [4, 4, 4] }),
        line,
      );
    expect(split([0], down(2))).toEqual({ dark: 1, light: 3 });
    expect(split([1], down(2))).toEqual({ dark: 3, light: 1 });
    expect(split([0, 1], down(2))).toEqual({ dark: 2, light: 2 });
    expect(split([1, 4], down(2))).toEqual({ dark: 4, light: 0 });
    expect(split([15], down(2))).toEqual({ dark: 2, light: 2 });
    expect(split([15], across(3))).toEqual({ dark: 2, light: 2 });
    // Column 1 lies behind the grid line 1.
    expect(split([1], down(1))).toEqual({ dark: 2, light: 2 });
    expect(split([1], across(1))).toEqual({ dark: 3, light: 1 });
  });

  it("are not there without a count, nor for one that no loop can meet", () => {
    const puzzle = puzzleOf(4, {
      black: [1, 4],
      vertical: [null, 2, 3],
      horizontal: [0, 2, 0],
    });
    expect(crossingsByKind(puzzle, down(1))).toBeNull();
    // Two dark cells too many before it, which takes 4.
    expect(crossingsByKind(puzzle, down(2))).toBeNull();
    expect(crossingsByKind(puzzle, across(2))).toBeNull();
    expect(crossingsByKind(puzzle, down(3))).toBeNull();
    expect(crossingsByKind(puzzle, across(1))).toBeNull();
    expect(splitByColour(puzzle, marksOn(4, {}), [], down(2))).toBeNull();
    // A 0 is a count like any other.
    expect(
      crossingsByKind(puzzleOf(4, { vertical: [null, 0, null] }), down(2)),
    ).toEqual({ dark: 0, light: 0 });
  });

  interface Solved {
    puzzle: Puzzle;
    solution: Solution;
  }
  const generated = wire.calls.filter(
    (call) => call.function === "generate_puzzle",
  );
  const solved = Object.entries<unknown>({
    ...fixtures,
    comb4,
    "comb4 with its other loop": { ...comb4, solution: otherLoop4 },
    walled4,
    "the stored plays": golden,
    ...Object.fromEntries([
      ...WIRE_HINTS.map((call, i) => [`hint ${i} on the wire`, call.arguments]),
      ...generated.map((call, i) => [`puzzle ${i} on the wire`, call.result]),
    ]),
  }) as [name: string, solved: Solved][];

  it.each(solved)(
    "are those of the solution of %s",
    (_, { puzzle, solution }) => {
      const grid = new Grid(puzzle.n);
      const loop = new Set(solution.lines);
      const crossed = (line: Line) =>
        grid.lineSides(line).filter((side) => loop.has(side));
      // With the numbers that the puzzle leaves out as well.
      const every = {
        ...puzzle,
        vertical: puzzle.vertical.map((_, i) => crossed(down(i + 1)).length),
        horizontal: puzzle.horizontal.map(
          (_, i) => crossed(across(i + 1)).length,
        ),
      };
      for (const line of grid.lines()) {
        const dark = crossed(line).filter((side) =>
          grid.isDark(grid.sideCells(side)[0]),
        ).length;
        const light = crossed(line).length - dark;
        expect(crossingsByKind(every, line)).toEqual({ dark, light });
        if (countOf(puzzle, line) !== null) {
          expect(crossingsByKind(puzzle, line)).toEqual({ dark, light });
        }
      }
    },
  );

  it("are what the technique of the colours at a grid line counts", () => {
    const steps = [
      ...wireSteps("line-colours").map(({ hint, puzzle }) => ({
        puzzle,
        reason: hint.reason,
      })),
      {
        ...EXAMPLES["line-colours"],
        reason: EXAMPLES["line-colours"].step.reason,
      },
    ];
    let compared = 0;
    for (const { puzzle, reason } of steps) {
      if (reason.kind !== "line-colours") throw new Error(reason.kind);
      const { line, half, colour, need } = reason;
      // A further step of the golden file is on a puzzle that is not its own.
      if (countOf(puzzle, line) !== reason.count) continue;
      const before =
        half === "before" ? colour : colour === "dark" ? "light" : "dark";
      expect(crossingsByKind(puzzle, line)?.[before]).toBe(need);
      compared++;
    }
    expect(compared).toBeGreaterThan(1);
  });
});

describe("the places of a grid line", () => {
  const grid = new Grid(4);
  /** The side right of column 1 in each row. The cells before are L, D, L, D. */
  const [a, b, c, d] = [0, 1, 2, 3].map((r) => grid.vSide(r, 1));
  const puzzle = (parts: Partial<Puzzle> = {}) =>
    puzzleOf(4, { vertical: [null, 4, null], ...parts });

  it("are of the kind of the cell before them, and drawn with a line", () => {
    expect(
      splitByColour(puzzle(), marksOn(4, { lines: [b, c] }), [], down(2)),
    ).toEqual({
      line: down(2),
      count: 4,
      dark: { need: 2, drawn: 1 },
      light: { need: 2, drawn: 1 },
      places: [
        { side: a, kind: "light", drawn: false },
        { side: b, kind: "dark", drawn: true },
        { side: c, kind: "light", drawn: true },
        { side: d, kind: "dark", drawn: false },
      ],
    });
    const row = splitByColour(
      puzzleOf(4, { horizontal: [2, null, null] }),
      marksOn(4, {}),
      [],
      across(1),
    )!;
    expect(row.places.map(({ side, kind }) => [side, kind])).toEqual([
      [grid.hSide(0, 0), "dark"],
      [grid.hSide(0, 1), "light"],
      [grid.hSide(0, 2), "dark"],
      [grid.hSide(0, 3), "light"],
    ]);
  });

  it("are none with a cross, a wall or a black cell on either side", () => {
    const sides = (parts: Partial<Puzzle>, crosses: number[], auto: number[]) =>
      splitByColour(
        puzzle(parts),
        marksOn(4, { crosses }),
        auto,
        down(2),
      )!.places.map(({ side }) => side);
    expect(sides({}, [], [])).toEqual([a, b, c, d]);
    expect(sides({}, [a], [])).toEqual([b, c, d]);
    // An automatic cross is as good as one of the player.
    expect(sides({}, [a], [d])).toEqual([b, c]);
    expect(sides({ walls: [c] }, [], [])).toEqual([a, b, d]);
    // Cell 5 lies before the grid line, and cell 14 behind it.
    expect(sides({ black: [5] }, [], [])).toEqual([a, c, d]);
    expect(sides({ black: [14] }, [], [])).toEqual([a, b, c]);
  });
});
