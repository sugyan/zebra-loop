import { DIRS, Grid, type Line } from "../grid";
import type { Marks } from "../state/types";
import { countOf, type Puzzle, type Solution } from "../types";
import { closedSides } from "./marks";

/**
 * How far a counted grid line has come:
 *
 * - `untouched`: no line crosses it yet, and enough can;
 * - `started`: some lines cross it, fewer than its count, and enough can;
 * - `met`: as many lines cross it as its count says;
 * - `broken`: more lines cross it, or too few sides are left for its count.
 */
export type TallyState = "untouched" | "started" | "met" | "broken";

export interface Tally {
  line: Line;
  /** How many times the loop crosses the grid line. */
  count: number;
  /** How many lines cross it now. */
  drawn: number;
  state: TallyState;
}

/** What follows from the marks on a board without knowing its solution. */
export interface Derived {
  /**
   * The sides that get an automatic cross: those without a mark of a cell that
   * has two lines. Empty where the automatic crosses are switched off.
   */
  autoCrosses: readonly number[];
  /** The sides whose lines break the rule of the loop as they stand. */
  broken: ReadonlySet<number>;
  /** Whether a cell has more than two lines. */
  crowded: boolean;
  /** Whether a loop is closed that does not pass through every open cell. */
  early: boolean;
  /** Whether the lines are one closed loop through every open cell. */
  closed: boolean;
  /** The grid lines with a count, in the order of `Grid.lines`. */
  tallies: readonly Tally[];
}

/** Whether the lines among `marks` are the loop of `solution`. */
export function isComplete(marks: Marks, solution: Solution): boolean {
  const loop = new Set(solution.lines);
  return marks.every((mark, side) => (mark === "line") === loop.has(side));
}

/**
 * Works out what the board shows besides the marks themselves. With
 * `autoCrosses` the automatic crosses are on the board, and a grid line counts
 * them, like every cross, as places that the loop can no longer pass.
 */
export function derive(
  puzzle: Puzzle,
  marks: Marks,
  { autoCrosses: withAutoCrosses }: { autoCrosses: boolean },
): Derived {
  const grid = new Grid(puzzle.n);
  const given = closedSides(puzzle);
  const degree = Array<number>(grid.nCells).fill(0);
  marks.forEach((mark, side) => {
    if (mark !== "line") return;
    for (const cell of grid.sideCells(side)) degree[cell]++;
  });

  const auto = marks.map(
    (mark, side) =>
      withAutoCrosses &&
      mark === "unknown" &&
      !given[side] &&
      grid.sideCells(side).some((cell) => degree[cell] >= 2),
  );
  const loops = judgeLoops(puzzle, grid, marks, degree);

  const tallies = grid.lines().flatMap((line): Tally[] => {
    const count = countOf(puzzle, line);
    if (count === null) return [];
    const sides = grid.lineSides(line);
    const drawn = sides.filter((side) => marks[side] === "line").length;
    // Around the finished loop no side can take another line.
    const left = loops.closed
      ? 0
      : sides.filter(
          (side) => marks[side] === "unknown" && !given[side] && !auto[side],
        ).length;
    return [{ line, count, drawn, state: tallyState(count, drawn, left) }];
  });

  return {
    autoCrosses: auto.flatMap((on, side) => (on ? [side] : [])),
    ...loops,
    tallies,
  };
}

/** `left` is how many more lines can still cross the grid line. */
function tallyState(count: number, drawn: number, left: number): TallyState {
  if (drawn > count || drawn + left < count) return "broken";
  if (drawn === count) return "met";
  return drawn > 0 ? "started" : "untouched";
}

/** What the lines say about the rule of the one loop. */
function judgeLoops(
  puzzle: Puzzle,
  grid: Grid,
  marks: Marks,
  degree: readonly number[],
): Pick<Derived, "broken" | "crowded" | "early" | "closed"> {
  const { pieces, onLoop } = walkLines(grid, marks, degree);
  const lines = marks.flatMap((mark, side) => (mark === "line" ? [side] : []));
  const atCrowdedCell = lines.filter((side) =>
    grid.sideCells(side).some((cell) => degree[cell] > 2),
  );

  // One piece that has a line for every open cell and no crowded cell is the
  // loop through all of them, which is the one loop that breaks nothing.
  const closed =
    pieces === 1 &&
    atCrowdedCell.length === 0 &&
    lines.length === grid.nCells - puzzle.black.length;
  return {
    broken: new Set(closed ? [] : [...atCrowdedCell, ...onLoop]),
    crowded: atCrowdedCell.length > 0,
    early: !closed && onLoop.length > 0,
    closed,
  };
}

/**
 * How many pieces the lines form, and which of them lie on a closed loop: a
 * line does when its two cells stay joined without it. A walk through each
 * piece finds these. `low` is the earliest cell of the walk that a cell, or
 * what was reached through it, joins back to.
 */
function walkLines(
  grid: Grid,
  marks: Marks,
  degree: readonly number[],
): { pieces: number; onLoop: number[] } {
  const order = Array<number>(grid.nCells).fill(-1);
  const low = Array<number>(grid.nCells).fill(-1);
  const onLoop: number[] = [];
  let reached = 0;
  let pieces = 0;

  const walk = (cell: number, from: number | null) => {
    order[cell] = low[cell] = reached++;
    for (const d of DIRS) {
      const side = grid.cellSide(cell, d);
      const next = grid.neighbor(cell, d);
      if (side === null || next === null) continue;
      if (side === from || marks[side] !== "line") continue;
      if (order[next] < 0) {
        walk(next, side);
        low[cell] = Math.min(low[cell], low[next]);
        if (low[next] <= order[cell]) onLoop.push(side);
      } else if (order[next] < order[cell]) {
        low[cell] = Math.min(low[cell], order[next]);
        onLoop.push(side);
      }
    }
  };
  degree.forEach((lines, cell) => {
    if (lines === 0 || order[cell] >= 0) return;
    pieces++;
    walk(cell, null);
  });
  return { pieces, onLoop };
}
