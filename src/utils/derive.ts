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
  /**
   * The sides whose lines break the rule of the loop as they stand: those of the
   * crowded cells, and those of a loop that is closed too early.
   */
  broken: ReadonlySet<number>;
  /** The cells with more than two lines, ascending. */
  crowdedCells: readonly number[];
  /** Whether a cell has more than two lines. */
  crowded: boolean;
  /**
   * Whether a loop is closed that does not pass through every open cell. A
   * closed path through a crowded cell is no such loop: the fault is that cell.
   */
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
): Pick<Derived, "broken" | "crowdedCells" | "crowded" | "early" | "closed"> {
  const crowdedCells = degree.flatMap((lines, cell) =>
    lines > 2 ? [cell] : [],
  );
  const loops = closedLoops(grid, marks, degree);
  const nOpen = grid.nCells - puzzle.black.length;
  const closed = loops.some((loop) => loop.length === nOpen);
  const early = !closed && loops.length > 0;
  return {
    broken: new Set(
      [...crowdedCells, ...(early ? loops.flat() : [])].flatMap((cell) =>
        linesAt(grid, marks, cell),
      ),
    ),
    crowdedCells,
    crowded: crowdedCells.length > 0,
    early,
    closed,
  };
}

/** The sides of a cell that have a line. */
function linesAt(grid: Grid, marks: Marks, cell: number): number[] {
  return DIRS.flatMap((d) => {
    const side = grid.cellSide(cell, d);
    return side !== null && marks[side] === "line" ? [side] : [];
  });
}

/**
 * The closed loops among the lines, each as its cells: the pieces in which every
 * cell has exactly two lines.
 */
function closedLoops(
  grid: Grid,
  marks: Marks,
  degree: readonly number[],
): number[][] {
  const seen = new Set<number>();
  return degree.flatMap((_, start) => {
    if (degree[start] !== 2 || seen.has(start)) return [];
    const piece = [start];
    seen.add(start);
    // The list grows while it is read.
    for (const cell of piece) {
      for (const side of linesAt(grid, marks, cell)) {
        for (const next of grid.sideCells(side)) {
          if (seen.has(next)) continue;
          seen.add(next);
          piece.push(next);
        }
      }
    }
    return piece.every((cell) => degree[cell] === 2) ? [piece] : [];
  });
}
