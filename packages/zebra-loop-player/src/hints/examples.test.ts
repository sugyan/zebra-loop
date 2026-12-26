import { describe, expect, it } from "vitest";
import { LADDER, type Technique } from "../engine/hint";
import { DIRS, Grid } from "../grid";
import { WIRE } from "../test-boards";
import type { Puzzle } from "../types";
import { countOf } from "../types";
import { closedSides } from "../utils/marks";
import { EXAMPLES, type Example } from "./examples";
import { isHint } from "./check";
import { MESSAGES } from "../messages";
import type { HintTexts } from "../messages/types";
import { hintWords } from "./words";

/** Calls `found` with the sides of every loop through all open cells. */
function eachLoop(
  { puzzle, board }: Example,
  found: (loop: ReadonlySet<number>) => void,
) {
  const grid = new Grid(puzzle.n);
  const closed = closedSides(puzzle);
  const crosses = new Set(board.crosses);
  const nOpen = grid.nCells - puzzle.black.length;
  const start = Array.from({ length: grid.nCells }, (_, cell) => cell).find(
    (cell) => !puzzle.black.includes(cell),
  )!;
  // The lines of the board at each cell.
  const drawn = Array.from({ length: grid.nCells }, (): number[] => []);
  for (const side of board.lines) {
    for (const cell of grid.sideCells(side)) drawn[cell].push(side);
  }
  const visited = new Set([start]);
  const loop = new Set<number>();
  const walk = (cell: number, from: number | null) => {
    // A line of the board that was not taken into this cell is the way out.
    const due = drawn[cell].filter((side) => side !== from && !loop.has(side));
    for (const d of DIRS) {
      const side = grid.cellSide(cell, d);
      const next = grid.neighbor(cell, d);
      if (side === null || next === null || side === from) continue;
      if (closed[side] || crosses.has(side)) continue;
      if (due.length > 0 && cell !== start && !due.includes(side)) continue;
      loop.add(side);
      if (next === start && visited.size === nOpen) {
        if (board.lines.every((line) => loop.has(line))) found(loop);
      } else if (!visited.has(next)) {
        visited.add(next);
        walk(next, side);
        visited.delete(next);
      }
      loop.delete(side);
    }
  };
  walk(start, null);
}

function meetsCounts(puzzle: Puzzle, loop: ReadonlySet<number>): boolean {
  const grid = new Grid(puzzle.n);
  return grid.lines().every((line) => {
    const count = countOf(puzzle, line);
    const crossed = grid.lineSides(line).filter((side) => loop.has(side));
    return count === null || crossed.length === count;
  });
}

describe.each(LADDER.map(({ technique }) => technique))(
  "the example of %s",
  (technique) => {
    const example = EXAMPLES[technique];
    const { puzzle, board, step } = example;

    it("is a step of that technique", () => {
      expect(step.technique).toBe(technique);
      const { n } = puzzle;
      eachLoop(example, (loop) => {
        if (!meetsCounts(puzzle, loop)) return;
        const solution = { n, lines: [...loop] };
        expect(isHint({ kind: "step", ...step }, puzzle, solution, board)).toBe(
          true,
        );
      });
    });

    it("can be solved, and its marks hold in every solution", () => {
      let solutions = 0;
      eachLoop(example, (loop) => {
        if (!meetsCounts(puzzle, loop)) return;
        solutions++;
        for (const [side, mark] of step.marks) {
          expect(loop.has(side), `side ${side}`).toBe(mark === "line");
        }
      });
      expect(solutions).toBeGreaterThan(0);
    });

    it("has the numbers that are on the board", () => {
      const numbers = countAgain(example);
      expect(step.reason).toMatchObject(numbers);
    });
  },
);

/** The numbers of a reason, counted on the board without its help. */
function countAgain({ puzzle, board, step }: Example): object {
  const grid = new Grid(puzzle.n);
  const closed = closedSides(puzzle);
  const { reason } = step;
  const tally = (sides: number[]) => ({
    drawn: sides.filter((side) => board.lines.includes(side)).length,
    open: sides.filter(
      (side) =>
        !closed[side] &&
        !board.lines.includes(side) &&
        !board.crosses.includes(side),
    ).length,
  });
  const cells = Array.from({ length: grid.nCells }, (_, cell) => cell).filter(
    (cell) => !puzzle.black.includes(cell),
  );
  const colours = (part: number[]) => {
    const dark = part.filter((cell) => grid.isDark(cell)).length;
    return { dark, light: part.length - dark };
  };
  switch (reason.kind) {
    case "line-count":
      return {
        count: countOf(puzzle, reason.line),
        ...tally(grid.lineSides(reason.line)),
      };
    case "row-count": {
      const row = [0, 1, 2].map((c) => grid.vSide(reason.index, c));
      const after = countOf(puzzle, { vertical: false, index: 1 })!;
      return { cells: 4, after, joins: 4 - after / 2, ...tally(row) };
    }
    case "line-colours": {
      const { line, colour } = reason;
      const half = cells.filter((cell) => grid.cellRC(cell)[1] < line.index);
      const { dark, light } = colours(half);
      const places = grid
        .lineSides(line)
        .filter(
          (side) =>
            grid.isDark(grid.sideCells(side)[0]) === (colour === "dark"),
        );
      const count = countOf(puzzle, line)!;
      const more = colour === "dark" ? dark - light : light - dark;
      return { count, dark, light, need: count / 2 + more, ...tally(places) };
    }
    case "area-colours": {
      const inside = new Set([1, 2, 5, 6]);
      const at = (dark: boolean) =>
        tally(
          Array.from({ length: grid.nSides }, (_, side) => side).filter(
            (side) => {
              const [a, b] = grid.sideCells(side);
              if (inside.has(a) === inside.has(b)) return false;
              return grid.isDark(inside.has(a) ? a : b) === dark;
            },
          ),
        );
      return {
        area: { rectangle: { top: 0, left: 1, bottom: 1, right: 2 } },
        ...colours([...inside]),
        at_dark: at(true),
        at_light: at(false),
      };
    }
    default:
      return {};
  }
}

describe("the examples", () => {
  it("of the what-ifs are hints of the golden file", () => {
    for (const technique of ["what-if", "deep-what-if"] satisfies Technique[]) {
      const { puzzle, board, step } = EXAMPLES[technique];
      const hint = { kind: "step", ...step };
      const found = WIRE.filter(
        (one) => JSON.stringify(one.puzzle) === JSON.stringify(puzzle),
      );
      expect(found).toContainEqual({ hint, puzzle, board });
    }
  });

  it("have a sentence in both languages", () => {
    for (const { puzzle, board, step } of Object.values(EXAMPLES)) {
      const hint = { kind: "step", ...step } as const;
      const sentence = (texts: HintTexts) =>
        hintWords(hint, puzzle, board, texts).sentence;
      expect(sentence(MESSAGES.en.hints)).toMatch(/\.$/);
      expect(sentence(MESSAGES.ja.hints)).toMatch(/。$/);
    }
  });
});
