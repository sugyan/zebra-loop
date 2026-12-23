import { describe, expect, it } from "vitest";
import { black8, easy8, medium10, tutorial6 } from "../fixtures";
import { Grid } from "../grid";
import {
  comb4,
  loopThrough,
  marksOn,
  otherLoop4,
  puzzleOf,
  sidesAlong,
  tour,
  walled4,
} from "../test-boards";
import type { Board, Puzzle } from "../types";
import { derive, isComplete } from "./derive";

const grid = new Grid(4);
const at = (r: number, c: number) => grid.cell(r, c);
const v = (r: number, c: number) => grid.vSide(r, c);
const h = (r: number, c: number) => grid.hSide(r, c);
const sorted = (sides: Iterable<number>) => [...sides].sort((a, b) => a - b);

const look = (puzzle: Puzzle, board: Partial<Board>, autoCrosses = true) =>
  derive(puzzle, marksOn(puzzle.n, board), { autoCrosses });

const fixtures = [
  ["tutorial6", tutorial6],
  ["easy8", easy8],
  ["black8", black8],
  ["medium10", medium10],
  ["walled4", walled4],
] as const;

describe("automatic crosses", () => {
  it("go on the other sides of a cell with two lines", () => {
    const lines = [v(1, 0), h(1, 1)];
    expect(look(comb4.puzzle, { lines }).autoCrosses).toEqual(
      sorted([v(1, 1), h(0, 1)]),
    );
    expect(look(comb4.puzzle, { lines: [v(1, 0)] }).autoCrosses).toEqual([]);
  });

  it("leave out the sides that have a mark, a wall or a black cell", () => {
    const lines = [v(1, 0), h(1, 1)];
    expect(
      look(comb4.puzzle, { lines, crosses: [v(1, 1)] }).autoCrosses,
    ).toEqual([h(0, 1)]);
    // The corner and its neighbour in the row above the black cells.
    expect(
      look(walled4.puzzle, { lines: [v(0, 0), v(0, 1)] }).autoCrosses,
    ).toEqual([]);
    // Cell (2, 1) between a wall and a black cell.
    expect(
      look(walled4.puzzle, { lines: [v(2, 1), h(2, 2)] }).autoCrosses,
    ).toEqual([v(2, 2)]);
  });

  it("are none when they are switched off", () => {
    const lines = [v(1, 0), h(1, 1)];
    expect(look(comb4.puzzle, { lines }, false).autoCrosses).toEqual([]);
  });

  it.each(fixtures)(
    "fill every other side around the loop of %s",
    (_, { puzzle, solution }) => {
      const { autoCrosses } = look(puzzle, { lines: solution.lines });
      const g = new Grid(puzzle.n);
      const rest = Array.from({ length: g.nSides }, (_, side) => side).filter(
        (side) =>
          !solution.lines.includes(side) &&
          !puzzle.walls.includes(side) &&
          !g.sideCells(side).some((cell) => puzzle.black.includes(cell)),
      );
      expect(autoCrosses).toEqual(rest);
    },
  );
});

describe("tallies", () => {
  /** Two crossings of the middle vertical line, four of the horizontal one. */
  const counted = puzzleOf(4, {
    vertical: [null, 2, null],
    horizontal: [null, 4, null],
  });
  const tallies = (board: Partial<Board>, autoCrosses = false) =>
    look(counted, board, autoCrosses).tallies.map(({ drawn, state }) => [
      drawn,
      state,
    ]);

  it("belong to the grid lines with a count, in their order", () => {
    expect(
      look(easy8.puzzle, {}).tallies.map((t) => [t.line, t.count]),
    ).toEqual([
      [{ vertical: true, index: 2 }, 4],
      [{ vertical: true, index: 4 }, 4],
      [{ vertical: true, index: 5 }, 4],
      [{ vertical: true, index: 7 }, 4],
      [{ vertical: false, index: 1 }, 2],
      [{ vertical: false, index: 2 }, 8],
      [{ vertical: false, index: 3 }, 6],
      [{ vertical: false, index: 4 }, 6],
      [{ vertical: false, index: 5 }, 4],
      [{ vertical: false, index: 7 }, 6],
    ]);
  });

  it("start with the first line and are met with the last", () => {
    expect(tallies({})).toEqual([
      [0, "untouched"],
      [0, "untouched"],
    ]);
    expect(tallies({ lines: [v(2, 1)] })).toEqual([
      [1, "started"],
      [0, "untouched"],
    ]);
    expect(tallies({ lines: [v(2, 1), v(3, 1), h(1, 0)] })).toEqual([
      [2, "met"],
      [1, "started"],
    ]);
  });

  it("break with a line too many", () => {
    expect(tallies({ lines: [v(1, 1), v(2, 1), v(3, 1)] })[0]).toEqual([
      3,
      "broken",
    ]);
  });

  it("break when crosses leave too few sides", () => {
    const crosses = [v(0, 1), v(1, 1)];
    expect(tallies({ crosses })[0]).toEqual([0, "untouched"]);
    expect(tallies({ crosses: [...crosses, v(2, 1)] })[0]).toEqual([
      0,
      "broken",
    ]);
    expect(tallies({ crosses: [h(1, 3)] })[1]).toEqual([0, "broken"]);
  });

  it("take walls and black cells for sides that are gone", () => {
    const states = (puzzle: Puzzle) =>
      look(puzzle, {}).tallies.map(({ state }) => state);
    const horizontal = [null, 4, null];
    expect(states(puzzleOf(4, { horizontal, walls: [h(1, 0)] }))).toEqual([
      "broken",
    ]);
    expect(states(puzzleOf(4, { horizontal, black: [at(2, 3)] }))).toEqual([
      "broken",
    ]);
    expect(states(puzzleOf(4, { horizontal, black: [at(3, 3)] }))).toEqual([
      "untouched",
    ]);
  });

  it("count the automatic crosses while these are on the board", () => {
    // Cell (1, 1) has its two lines, which leaves its side to the south.
    const lines = [v(1, 0), h(0, 1)];
    expect(tallies({ lines }, false)[1]).toEqual([0, "untouched"]);
    expect(tallies({ lines }, true)[1]).toEqual([0, "broken"]);
  });

  it("say of a count of nought that it is met", () => {
    const puzzle = puzzleOf(4, { vertical: [0, null, null] });
    const state = (lines: number[]) => look(puzzle, { lines }).tallies[0].state;
    expect(state([])).toBe("met");
    expect(state([v(0, 0)])).toBe("broken");
  });

  it("are all final once the loop is closed", () => {
    // Without a cross on the board, only the loop itself says that nothing
    // more can come.
    const puzzle = puzzleOf(4, { vertical: [2, null, null] });
    const cells = tour(otherLoop4);
    const state = (path: number[]) =>
      look(puzzle, { lines: sidesAlong(4, path) }, false).tallies[0];
    expect(state(cells.slice(0, 4))).toMatchObject({ state: "started" });
    expect(state(cells)).toMatchObject({ drawn: 4, state: "broken" });
    const wantsMore = puzzleOf(4, { horizontal: [4, null, null] });
    const lines = sidesAlong(4, cells);
    expect(look(wantsMore, { lines }, false).tallies[0]).toMatchObject({
      drawn: 2,
      state: "broken",
    });
  });

  it.each(fixtures)("are met by the loop of %s", (_, fixture) => {
    const { puzzle, solution } = fixture;
    const { tallies } = look(puzzle, { lines: solution.lines });
    for (const { count, drawn, state } of tallies) {
      expect([drawn, state]).toEqual([count, "met"]);
    }
  });
});

describe("broken lines", () => {
  const ring = [v(0, 0), h(0, 1), v(1, 0), h(0, 0)];

  it("are all lines of a cell where three or more meet", () => {
    const { broken, crowdedCells, crowded, early } = look(comb4.puzzle, {
      lines: [h(0, 1), v(1, 1), h(1, 1), v(1, 2)],
    });
    expect(sorted(broken)).toEqual(sorted([h(0, 1), v(1, 1), h(1, 1)]));
    expect(crowdedCells).toEqual([at(1, 1)]);
    expect([crowded, early]).toEqual([true, false]);
  });

  it("are, across the complete loop, only those at the two cells that a line joins", () => {
    // ┌┐┌┐
    // ││││
    // │└┘│
    // └──┘, and one more line between the second and the third row.
    const { solution, puzzle } = comb4;
    const chord = h(2, 1);
    const { broken, crowdedCells, crowded, early, closed } = look(puzzle, {
      lines: [...solution.lines, chord],
    });
    expect(crowdedCells).toEqual([at(2, 1), at(3, 1)]);
    expect(sorted(broken)).toEqual(
      sorted([chord, h(1, 1), v(2, 1), v(3, 0), v(3, 1)]),
    );
    expect([crowded, early, closed]).toEqual([true, false, false]);
  });

  it("are those at the cell where a tail leaves a loop, until the tail is gone", () => {
    const tail = [h(1, 1), h(2, 1)];
    const { broken, crowdedCells, crowded, early } = look(comb4.puzzle, {
      lines: [...ring, ...tail],
    });
    expect(crowdedCells).toEqual([at(1, 1)]);
    expect(sorted(broken)).toEqual(sorted([h(0, 1), v(1, 0), h(1, 1)]));
    expect([crowded, early]).toEqual([true, false]);

    const without = look(comb4.puzzle, { lines: [...ring, h(2, 1)] });
    expect(without.crowdedCells).toEqual([]);
    expect(sorted(without.broken)).toEqual(sorted(ring));
    expect([without.crowded, without.early]).toEqual([false, true]);
  });

  it("are those of a small loop, but not the unfinished lines beside it", () => {
    const { broken, crowdedCells, crowded, early, closed } = look(
      comb4.puzzle,
      { lines: [...ring, v(3, 0), v(3, 1), h(2, 2)] },
    );
    expect(sorted(broken)).toEqual(sorted(ring));
    expect(crowdedCells).toEqual([]);
    expect([crowded, early, closed]).toEqual([false, true, false]);
  });

  it("are those of a loop that closes before every cell is in it", () => {
    const open = look(comb4.puzzle, { lines: ring.slice(1) });
    expect([sorted(open.broken), open.early]).toEqual([[], false]);
    const { broken, crowded, early, closed } = look(comb4.puzzle, {
      lines: ring,
    });
    expect(sorted(broken)).toEqual(sorted(ring));
    expect([crowded, early, closed]).toEqual([false, true, false]);
  });

  it("are those of two loops that share the cells between them", () => {
    const upper = [0, 1, 2, 3, 7, 6, 5, 4, 0];
    const lines = [
      ...sidesAlong(4, upper),
      ...sidesAlong(
        4,
        upper.map((cell) => cell + 8),
      ),
    ];
    const { broken, early, closed } = look(comb4.puzzle, { lines });
    expect(lines).toHaveLength(16);
    expect(sorted(broken)).toEqual(sorted(lines));
    expect([early, closed]).toEqual([true, false]);
  });

  it("are those at both ends of a line between two loops, and of a loop apart", () => {
    const second = [v(3, 2), h(2, 3), v(2, 2), h(2, 2)];
    const joined = [...ring, h(1, 1), h(2, 1), v(3, 1), ...second];
    const both = look(comb4.puzzle, { lines: joined });
    expect(both.crowdedCells).toEqual([at(1, 1), at(3, 2)]);
    expect(sorted(both.broken)).toEqual(
      sorted([h(0, 1), v(1, 0), h(1, 1), v(3, 1), v(3, 2), h(2, 2)]),
    );
    expect([both.crowded, both.early]).toEqual([true, false]);

    // A line gone between them, and the first is a loop on its own.
    const apart = look(comb4.puzzle, {
      lines: joined.filter((side) => side !== h(1, 1)),
    });
    expect(apart.crowdedCells).toEqual([at(3, 2)]);
    expect(sorted(apart.broken)).toEqual(
      sorted([...ring, v(3, 1), v(3, 2), h(2, 2)]),
    );
    expect([apart.crowded, apart.early]).toEqual([true, true]);
  });

  it.each(fixtures)("are none along the loop of %s", (_, fixture) => {
    const { puzzle, solution } = fixture;
    const path = tour(solution);
    for (const cells of [path.slice(0, -1), path]) {
      const lines = sidesAlong(puzzle.n, cells);
      const derived = look(puzzle, { lines });
      const { broken, crowdedCells, crowded, early, closed } = derived;
      expect([broken.size, crowded, early]).toEqual([0, false, false]);
      expect(crowdedCells).toEqual([]);
      expect(closed).toBe(cells === path);
    }
  });

  it("are the lines of a loop that leaves out an open cell but no black one", () => {
    // Around the two black cells, and past the bottom row.
    const small = loopThrough(4, [0, 1, 2, 3, 7, 11, 10, 9, 8, 4]);
    const puzzle = puzzleOf(4, { black: [5, 6] });
    expect(look(puzzle, small).early).toBe(true);
    const rest = puzzleOf(4, { black: [5, 6, 12, 13, 14, 15] });
    expect(look(rest, small)).toMatchObject({ early: false, closed: true });
  });
});

describe("isComplete", () => {
  it.each(fixtures)("holds for the loop of %s alone", (_, { solution }) => {
    const { n, lines } = solution;
    expect(isComplete(marksOn(n, { lines }), solution)).toBe(true);
    expect(isComplete(marksOn(n, { lines: lines.slice(1) }), solution)).toBe(
      false,
    );
    const extra = marksOn(n, {}).findIndex((_, side) => !lines.includes(side));
    expect(isComplete(marksOn(n, { lines: [...lines, extra] }), solution)).toBe(
      false,
    );
  });

  it("does not mind the crosses, and does mind which loop it is", () => {
    const { solution } = comb4;
    const { lines } = solution;
    expect(
      isComplete(marksOn(4, { lines, crosses: [v(0, 1)] }), solution),
    ).toBe(true);
    expect(isComplete(marksOn(4, otherLoop4), solution)).toBe(false);
  });
});
