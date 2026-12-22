import { describe, expect, it } from "vitest";
import { Grid } from "../grid";
import { countOf } from "../types";
import * as fixtures from "./index";

describe.each(Object.entries(fixtures))("%s", (_, { puzzle, solution }) => {
  const grid = new Grid(puzzle.n);
  const crossed = new Set(solution.lines);

  it("has a solution that is one closed loop through every open cell", () => {
    const next = new Map<number, number[]>();
    for (const side of crossed) {
      const [a, b] = grid.sideCells(side);
      next.set(a, [...(next.get(a) ?? []), b]);
      next.set(b, [...(next.get(b) ?? []), a]);
    }
    const start = solution.lines[0];
    let [previous, cell] = grid.sideCells(start);
    const visited = [cell];
    while (visited.length <= grid.nCells) {
      const ways = next.get(cell)!;
      expect(ways).toHaveLength(2);
      [previous, cell] = [cell, ways.find((other) => other !== previous)!];
      if (cell === visited[0]) break;
      visited.push(cell);
    }
    const open = Array.from({ length: grid.nCells }, (_, cell) => cell).filter(
      (cell) => !puzzle.black.includes(cell),
    );
    expect(visited.sort((a, b) => a - b)).toEqual(open);
    expect(crossed.size).toBe(open.length);
  });

  it("has a solution that keeps to the walls and the counts", () => {
    expect(puzzle.walls.filter((side) => crossed.has(side))).toEqual([]);
    expect(puzzle.vertical).toHaveLength(puzzle.n - 1);
    expect(puzzle.horizontal).toHaveLength(puzzle.n - 1);
    for (const line of grid.lines()) {
      const count = countOf(puzzle, line);
      if (count === null) continue;
      const crossings = grid.lineSides(line).filter((s) => crossed.has(s));
      expect(crossings).toHaveLength(count);
    }
  });
});
