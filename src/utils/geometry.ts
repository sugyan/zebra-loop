import { DIRS, Grid, type Line } from "../grid";
import { countOf, type Puzzle } from "../types";

/*
 * Where things are on the drawing of a board, in units of its viewBox: a cell
 * is 100 wide, and the top left corner of the board is the origin.
 */
export const CELL = 100;

/** The tick that joins a count to its grid line, and the gap behind it. */
export const TICK = 25;
export const TICK_GAP = 5;

/** The room around the frame where no counts stand. */
const GUTTER = 18;

/** How wide a digit and a slash get, in font sizes. */
const DIGIT = 0.62;
const SLASH = 0.42;

/**
 * How the counts are written. The larger a board is, the smaller its cells are
 * on the screen, and the larger the share of a cell that the counts take: they
 * are the clues, and have to be readable on a phone.
 */
export interface Labels {
  /** The font size of a count, and of the tally that joins it. */
  countFont: number;
  tallyFont: number;
  /**
   * Whether the tallies above the board stand over their counts, at this
   * height, and not beside them. They do where a count with its tally beside
   * it could run into the next one. `null` if they do not.
   */
  tallyRise: number | null;
}

/** The drawing of a board: its box, and its counts. */
export interface Drawing extends Labels {
  /** The room left of the board and above it. */
  left: number;
  top: number;
  /** The size of the whole drawing. */
  width: number;
  height: number;
}

/**
 * Lays out the drawing of a puzzle. It has the room for the widest that the
 * tallies can get from the start, so that the board does not move when they
 * come.
 */
export function layOut(puzzle: Puzzle): Drawing {
  const { n } = puzzle;
  const more = Math.max(0, n - 6);
  const countFont = 36 + 2.5 * more;
  const tallyFont = 27 + 2.5 * more;

  // The most digits that a count has above the board, or left of it.
  const digits = (vertical: boolean) =>
    Math.max(
      0,
      ...new Grid(n).lines().map((line) => {
        const count = countOf(puzzle, line);
        return count === null || line.vertical !== vertical
          ? 0
          : String(count).length;
      }),
    );
  const [above, beside] = [digits(true), digits(false)];
  const tallyWidth = (String(n).length * DIGIT + SLASH) * tallyFont;
  const besideWidth = beside * DIGIT * countFont + tallyWidth;
  // Something of the cell is left between two numbers.
  const stacked = above * DIGIT * countFont + tallyWidth > 0.92 * CELL;
  const tallyRise = stacked ? 0.92 * countFont : null;

  const top =
    above === 0
      ? GUTTER
      : TICK +
        TICK_GAP +
        (tallyRise === null ? countFont : tallyRise + tallyFont) +
        5;
  const left = beside === 0 ? GUTTER : TICK + TICK_GAP + besideWidth + 8;
  const size = n * CELL;
  return {
    countFont,
    tallyFont,
    tallyRise,
    left,
    top,
    width: left + size + GUTTER,
    height: top + size + GUTTER,
  };
}

/**
 * A box round a count, with the tally that joins it if there is one: `drawn` is
 * what stands before its slash.
 */
export function countBox(
  { countFont, tallyFont, tallyRise }: Labels,
  { vertical, index }: Line,
  count: number,
  drawn: number,
) {
  const digits = (value: number) => String(value).length * DIGIT;
  const at = index * CELL;
  const edge = -TICK - TICK_GAP;
  const pad = 0.17 * countFont;
  const padOver = 0.1 * countFont;
  const countWidth = digits(count) * countFont;
  const tallyWidth = drawn > 0 ? (digits(drawn) + SLASH) * tallyFont : 0;
  const high = 0.72 * countFont;
  if (!vertical) {
    const width = tallyWidth + countWidth + 2 * pad;
    return {
      x: edge + pad - width,
      y: at - high / 2 - padOver,
      width,
      height: high + 2 * padOver,
    };
  }
  // The digits stand on their line above the board. A tally is beside its count,
  // or on a line of its own over it.
  const stacked = tallyRise !== null && drawn > 0;
  const width =
    (stacked ? Math.max(countWidth, tallyWidth) : tallyWidth + countWidth) +
    2 * pad;
  const rise = stacked ? tallyRise + 0.72 * tallyFont : high;
  return {
    x: at - width / 2,
    y: edge - rise - padOver,
    width,
    height: rise + 2 * padOver,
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

/**
 * The grid line whose count a position is at, in cells from the top left corner
 * of the board; `null` where there is none. The room of a count reaches from
 * the edge of the drawing to the frame, and is a cell wide, or high, with the
 * grid line in its middle.
 */
export function countAt(puzzle: Puzzle, x: number, y: number): Line | null {
  const { left, top } = layOut(puzzle);
  const vertical = y < 0;
  if (vertical === x < 0) return null;
  if (vertical ? y < -top / CELL : x < -left / CELL) return null;
  const line = { vertical, index: Math.round(vertical ? x : y) };
  return countOf(puzzle, line) === null ? null : line;
}

/** The square of a cell, or one inside of it that is `inset` away from it. */
export function cellBox(grid: Grid, cell: number, inset = 0) {
  const [r, c] = grid.cellRC(cell);
  const size = CELL - 2 * inset;
  return {
    x: c * CELL + inset,
    y: r * CELL + inset,
    width: size,
    height: size,
  };
}

/** The part of a grid line from `from` to `to`, measured from the frame. */
export function along({ vertical, index }: Line, from: number, to: number) {
  const at = index * CELL;
  return vertical
    ? { x1: at, y1: from, x2: at, y2: to }
    : { x1: from, y1: at, x2: to, y2: at };
}

/** The centre of a cell. */
export function cellCentre(grid: Grid, cell: number): [number, number] {
  const [r, c] = grid.cellRC(cell);
  return [(c + 0.5) * CELL, (r + 0.5) * CELL];
}

/** The ends of the line across a side: the centres of its two cells. */
export function lineEnds(grid: Grid, side: number) {
  const [a, b] = grid.sideCells(side);
  const [x1, y1] = cellCentre(grid, a);
  const [x2, y2] = cellCentre(grid, b);
  return { x1, y1, x2, y2 };
}

/** The middle of a side. */
export function sideCentre(grid: Grid, side: number): [number, number] {
  const { x1, y1, x2, y2 } = lineEnds(grid, side);
  return [(x1 + x2) / 2, (y1 + y2) / 2];
}
