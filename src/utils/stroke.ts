import { Grid } from "../grid";
import type { Marks } from "../state/types";
import type { Puzzle } from "../types";
import { closedSides } from "./marks";

/**
 * The marks after a stroke through the centres of `cells`, from the `marks`
 * before it.
 *
 * A stroke that only runs along lines erases them. One that steps over any
 * side without a line draws: every side it steps over has a line in the end,
 * also in place of a cross, so that a line can be extended by starting
 * anywhere on it. Walls and the sides of black cells take no line and do not
 * count for either; the stroke carries on behind them. Cells that the board
 * does not have are passed over in the same way.
 *
 * Gives `marks` itself if the stroke changes nothing.
 */
export function strokeMarks(
  puzzle: Puzzle,
  marks: Marks,
  cells: readonly number[],
): Marks {
  const grid = new Grid(puzzle.n);
  const closed = closedSides(puzzle);
  const sides = cells.slice(1).flatMap((cell, i) => {
    const side = grid.sideBetween(cells[i], cell);
    // A side that the board does not have is neither open nor closed.
    return side !== null && closed[side] === false ? [side] : [];
  });
  if (sides.length === 0) return marks;

  const erases = sides.every((side) => marks[side] === "line");
  const after = [...marks];
  for (const side of sides) after[side] = erases ? "unknown" : "line";
  // A stroke that draws steps over a side without a line, and one that erases
  // over a side with one, so that something has changed.
  return after;
}
