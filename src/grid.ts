/**
 * Ids for the cells, sides, points and grid lines of an `n`×`n` board. They
 * are the ids of the Rust crates, on which the wire format rests: both sides
 * must agree on every one of them.
 *
 * - A cell is `r * n + c`.
 * - A side is the border between two neighbouring cells. Vertical sides come
 *   first, `r * (n - 1) + c` between `(r, c)` and `(r, c + 1)`, then the
 *   horizontal ones, `n * (n - 1) + r * n + c` between `(r, c)` and
 *   `(r + 1, c)`.
 * - A point is a corner of cells, `pr * (n + 1) + pc`; point `(pr, pc)` is the
 *   top left corner of cell `(pr, pc)`.
 */

/** The smallest and the largest board size. */
export const MIN_N = 2;
export const MAX_N = 16;

/** A compass direction; rows grow to the south, columns to the east. */
export type Dir = "N" | "E" | "S" | "W";

/** Every direction, in the order in which lists per direction are given. */
export const DIRS: readonly Dir[] = ["N", "E", "S", "W"];

/**
 * A full line of the grid, from frame to frame. `index` runs over `1..n-1`:
 * the vertical line `index` separates the columns `index - 1` and `index`, the
 * horizontal one the rows `index - 1` and `index`.
 */
export interface Line {
  vertical: boolean;
  index: number;
}

/**
 * The id arithmetic of an `n`×`n` board. It holds no tables. Rows, columns and
 * ids that are passed in must be on the board; only sizes and grid lines are
 * checked.
 */
export class Grid {
  readonly n: number;

  /** Throws a `RangeError` if `n` is not a whole number in `2..=16`. */
  constructor(n: number) {
    if (!Number.isInteger(n) || n < MIN_N || n > MAX_N) {
      throw new RangeError(`board size ${n} is not in ${MIN_N}..=${MAX_N}`);
    }
    this.n = n;
  }

  // ----- cells -----

  get nCells(): number {
    return this.n * this.n;
  }

  cell(r: number, c: number): number {
    return r * this.n + c;
  }

  /** `[row, column]` of a cell. */
  cellRC(cell: number): [number, number] {
    return [Math.floor(cell / this.n), cell % this.n];
  }

  /** The checkerboard: a cell is dark when `row + column` is even. */
  isDark(cell: number): boolean {
    const [r, c] = this.cellRC(cell);
    return (r + c) % 2 === 0;
  }

  /** The neighbouring cell in direction `d`; `null` beyond the frame. */
  neighbor(cell: number, d: Dir): number | null {
    const [r, c] = this.cellRC(cell);
    switch (d) {
      case "N":
        return r > 0 ? this.cell(r - 1, c) : null;
      case "E":
        return c + 1 < this.n ? this.cell(r, c + 1) : null;
      case "S":
        return r + 1 < this.n ? this.cell(r + 1, c) : null;
      case "W":
        return c > 0 ? this.cell(r, c - 1) : null;
    }
  }

  /** The side of `cell` in direction `d`; `null` on the frame. */
  cellSide(cell: number, d: Dir): number | null {
    const [r, c] = this.cellRC(cell);
    switch (d) {
      case "N":
        return r > 0 ? this.hSide(r - 1, c) : null;
      case "E":
        return c + 1 < this.n ? this.vSide(r, c) : null;
      case "S":
        return r + 1 < this.n ? this.hSide(r, c) : null;
      case "W":
        return c > 0 ? this.vSide(r, c - 1) : null;
    }
  }

  /** The corners of `cell`, clockwise: NW, NE, SE, SW. */
  cellPoints(cell: number): [number, number, number, number] {
    const [r, c] = this.cellRC(cell);
    return [
      this.point(r, c),
      this.point(r, c + 1),
      this.point(r + 1, c + 1),
      this.point(r + 1, c),
    ];
  }

  /** The side that two cells share; `null` if they are not neighbours. */
  sideBetween(a: number, b: number): number | null {
    const d = DIRS.find((d) => this.neighbor(a, d) === b);
    return d === undefined ? null : this.cellSide(a, d);
  }

  // ----- sides -----

  get nSides(): number {
    return 2 * this.nVSides;
  }

  /** The number of vertical sides, which is the id of the first horizontal one. */
  get nVSides(): number {
    return this.n * (this.n - 1);
  }

  /** The vertical side between the cells `(r, c)` and `(r, c + 1)`. */
  vSide(r: number, c: number): number {
    return r * (this.n - 1) + c;
  }

  /** The horizontal side between the cells `(r, c)` and `(r + 1, c)`. */
  hSide(r: number, c: number): number {
    return this.nVSides + r * this.n + c;
  }

  /** Whether a side is vertical: it separates two cells of one row. */
  isVSide(side: number): boolean {
    return side < this.nVSides;
  }

  /** `r` and `c` as they are passed to `vSide` or `hSide`. */
  sideRC(side: number): [number, number] {
    const [first, perRow] = this.isVSide(side)
      ? [0, this.n - 1]
      : [this.nVSides, this.n];
    const k = side - first;
    return [Math.floor(k / perRow), k % perRow];
  }

  /** The two cells that a side separates: `[west, east]` or `[north, south]`. */
  sideCells(side: number): [number, number] {
    const [r, c] = this.sideRC(side);
    return this.isVSide(side)
      ? [this.cell(r, c), this.cell(r, c + 1)]
      : [this.cell(r, c), this.cell(r + 1, c)];
  }

  /** The grid line that a side lies on. */
  sideLine(side: number): Line {
    const [r, c] = this.sideRC(side);
    return this.isVSide(side)
      ? { vertical: true, index: c + 1 }
      : { vertical: false, index: r + 1 };
  }

  /** The two ends of a side: `[top, bottom]` or `[left, right]`. */
  sidePoints(side: number): [number, number] {
    const [r, c] = this.sideRC(side);
    return this.isVSide(side)
      ? [this.point(r, c + 1), this.point(r + 1, c + 1)]
      : [this.point(r + 1, c), this.point(r + 1, c + 1)];
  }

  // ----- grid lines -----

  /** Every grid line: the vertical ones first, each kind by its index. */
  lines(): Line[] {
    return [true, false].flatMap((vertical) =>
      Array.from({ length: this.n - 1 }, (_, k) => ({
        vertical,
        index: k + 1,
      })),
    );
  }

  /**
   * The sides on a grid line, from the top or from the left. Throws a
   * `RangeError` if the board has no such line.
   */
  lineSides({ vertical, index }: Line): number[] {
    if (!Number.isInteger(index) || index < 1 || index >= this.n) {
      throw new RangeError(`grid line ${index} is not in 1..${this.n}`);
    }
    return Array.from({ length: this.n }, (_, k) =>
      vertical ? this.vSide(k, index - 1) : this.hSide(index - 1, k),
    );
  }

  // ----- points -----

  get nPoints(): number {
    return (this.n + 1) * (this.n + 1);
  }

  point(pr: number, pc: number): number {
    return pr * (this.n + 1) + pc;
  }

  /** `[row, column]` of a point, both in `0..=n`. */
  pointRC(point: number): [number, number] {
    return [Math.floor(point / (this.n + 1)), point % (this.n + 1)];
  }
}
