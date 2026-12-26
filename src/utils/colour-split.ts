import { Grid, type Line } from "../grid";
import type { Marks } from "../state/types";
import { countOf, isBlack, type Puzzle } from "../types";
import { closedSides } from "./marks";

/*
 * How the crossings of a counted grid line are shared between the two colours
 * of the checkerboard. A *place* of a grid line is a side that lies on it. Its
 * *kind* is the colour of the cell before it: the one to the left of a vertical
 * grid line, the one above a horizontal one. The cell after it has the other
 * colour.
 *
 * The cells before the grid line decide how many crossings each kind has. Every
 * open cell has two ends of lines. A line between two cells before the grid
 * line takes one end of a dark cell and one of a light cell, as neighbours have
 * different colours. So the lines that leave dark cells across the grid line
 * outnumber those that leave light cells by twice the surplus of dark cells
 * before it. Together they are its count `N`, which makes
 * `N / 2 + (dark - light)` crossings at places of the kind `dark`, and
 * `N / 2 - (dark - light)` at those of the kind `light`.
 */

/** The colour of the cell before a place. */
export type Kind = "dark" | "light";

/** A place that has a line, or that can still take one. */
export interface Place {
  side: number;
  kind: Kind;
  /** Whether it has a line. */
  drawn: boolean;
}

/** A counted grid line by the colours, with what the board has on it. */
export interface ColourSplit {
  line: Line;
  count: number;
  /** Per kind, how many crossings there are, and how many of them are drawn. */
  dark: { need: number; drawn: number };
  light: { need: number; drawn: number };
  /** Its places that are not closed, from the top or from the left. */
  places: readonly Place[];
}

/**
 * How many times the loop crosses a grid line at places of either kind. `null`
 * if the grid line has no count, or one that no loop can meet: an odd one, or
 * one that is smaller than the surplus of a colour asks for.
 */
export function crossingsByKind(
  puzzle: Puzzle,
  line: Line,
): Record<Kind, number> | null {
  const count = countOf(puzzle, line);
  if (count === null || count % 2 !== 0) return null;
  const grid = new Grid(puzzle.n);
  let surplus = 0;
  for (let cell = 0; cell < grid.nCells; cell++) {
    const [r, c] = grid.cellRC(cell);
    if ((line.vertical ? c : r) >= line.index || isBlack(puzzle, cell)) {
      continue;
    }
    surplus += grid.isDark(cell) ? 1 : -1;
  }
  const [dark, light] = [count / 2 + surplus, count / 2 - surplus];
  return dark < 0 || light < 0 ? null : { dark, light };
}

/**
 * The split of a grid line on a board. The sides with an automatic cross are
 * those of `autoCrosses`; like every cross they close their place. `null` where
 * `crossingsByKind` is.
 */
export function splitByColour(
  puzzle: Puzzle,
  marks: Marks,
  autoCrosses: readonly number[],
  line: Line,
): ColourSplit | null {
  const count = countOf(puzzle, line);
  const need = crossingsByKind(puzzle, line);
  if (count === null || need === null) return null;
  const grid = new Grid(puzzle.n);
  const closed = closedSides(puzzle);
  const places = grid.lineSides(line).flatMap((side): Place[] => {
    const drawn = marks[side] === "line";
    const free =
      marks[side] === "unknown" && !closed[side] && !autoCrosses.includes(side);
    if (!drawn && !free) return [];
    const [before] = grid.sideCells(side);
    return [{ side, kind: grid.isDark(before) ? "dark" : "light", drawn }];
  });
  const share = (kind: Kind) => ({
    need: need[kind],
    drawn: places.filter((place) => place.kind === kind && place.drawn).length,
  });
  return { line, count, dark: share("dark"), light: share("light"), places };
}
