import { DIRS, Grid } from "../grid";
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
