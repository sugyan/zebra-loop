import { DIRS, Grid } from "../grid";
import { countOf, type Puzzle } from "../types";

/*
 * Where things are on the drawing of a board, in units of its viewBox: a cell
 * is 100 wide, and the top left corner of the board is the origin.
 */
export const CELL = 100;

/** The font sizes of a count, and of the tally that joins it. */
export const COUNT_FONT = 36;
export const TALLY_FONT = 27;

/** The tick that joins a count to its grid line, and the gap behind it. */
export const TICK = 25;
export const TICK_GAP = 5;

/** The room around the frame where no counts stand. */
const GUTTER = 18;

/** The room for the counts above the frame: the tick and one row of them. */
const TOP_MARGIN = TICK + TICK_GAP + COUNT_FONT + 5;

/**
 * The room for the counts left of the frame: the tick and the widest that one
 * of them can get, which is with its tally. The room is there from the start,
 * so that the board does not move when the tallies come.
 */
function leftMargin(n: number, counts: number[]): number {
  const digits = Math.max(...counts.map((count) => String(count).length));
  return (
    TICK +
    TICK_GAP +
    digits * COUNT_FONT * 0.62 +
    (String(n).length * 0.62 + 0.42) * TALLY_FONT +
    8
  );
}

/** The box of the drawing. */
export interface Box {
  /** The room left of the board and above it. */
  left: number;
  top: number;
  /** The size of the whole drawing. */
  width: number;
  height: number;
}

export function drawingBox(puzzle: Puzzle): Box {
  const grid = new Grid(puzzle.n);
  const counts = (vertical: boolean) =>
    grid.lines().flatMap((line) => {
      const count = countOf(puzzle, line);
      return count === null || line.vertical !== vertical ? [] : [count];
    });
  const beside = counts(false);
  const top = counts(true).length > 0 ? TOP_MARGIN : GUTTER;
  const left = beside.length > 0 ? leftMargin(puzzle.n, beside) : GUTTER;
  const size = puzzle.n * CELL;
  return {
    left,
    top,
    width: left + size + GUTTER,
    height: top + size + GUTTER,
  };
}

/** How far from its side a tap may be, across it and along it, in cells. */
const TAP_ACROSS = 0.4;
const TAP_ALONG = 0.38;

/**
 * The side nearest to a position, which is given in cells from the top left
 * corner of the board; `null` where there is none. The diagonals of a cell
 * split it into four triangles, and each belongs to the side it touches. With
 * `strict` the middle of a cell and the surroundings of the grid points belong
 * to no side.
 */
export function sideAt(
  grid: Grid,
  x: number,
  y: number,
  { strict }: { strict: boolean },
): number | null {
  if (x < 0 || y < 0 || x >= grid.n || y >= grid.n) return null;
  const [r, c] = [Math.floor(y), Math.floor(x)];
  const [u, v] = [x - c, y - r];
  const distances = { N: v, E: 1 - u, S: 1 - v, W: u };
  const d = DIRS.reduce((a, b) => (distances[b] < distances[a] ? b : a));
  const along = Math.abs((d === "N" || d === "S" ? u : v) - 0.5);
  if (strict && (distances[d] > TAP_ACROSS || along > TAP_ALONG)) return null;
  return grid.cellSide(grid.cell(r, c), d);
}
