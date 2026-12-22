import { Grid } from "../grid";
import type { Mark, Marks } from "../state/types";
import type { Board, Puzzle } from "../types";

/**
 * Per side, whether the puzzle itself closes it: it carries a wall, or belongs
 * to a black cell. Such a side takes no mark.
 */
export function closedSides(puzzle: Puzzle): boolean[] {
  const grid = new Grid(puzzle.n);
  const walls = new Set(puzzle.walls);
  const black = new Set(puzzle.black);
  return Array.from(
    { length: grid.nSides },
    (_, side) =>
      walls.has(side) || grid.sideCells(side).some((cell) => black.has(cell)),
  );
}

/**
 * The marks that a board in the wire format holds, the reverse of `boardOf`.
 * Sides that the puzzle closes or that it does not have are left out, as they
 * take no mark.
 */
export function marksOf(puzzle: Puzzle, { lines, crosses }: Board): Marks {
  const closed = closedSides(puzzle);
  const marks = closed.map((): Mark => "unknown");
  const put = (sides: readonly number[], mark: Mark) => {
    for (const side of sides) if (closed[side] === false) marks[side] = mark;
  };
  put(lines, "line");
  put(crosses, "cross");
  return marks;
}

/** The marks in the wire format. */
export function boardOf(marks: Marks): Board {
  const sidesWith = (wanted: Mark) =>
    marks.flatMap((mark, side) => (mark === wanted ? [side] : []));
  return { lines: sidesWith("line"), crosses: sidesWith("cross") };
}
