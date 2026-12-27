import type { Area, Hint, Reason, Step } from "../engine/hint";
import { DIRS, Grid, type Line } from "../grid";
import { isBlack, type Board, type Puzzle } from "../types";

/** A mark that is not on the board, drawn in the colour of a hint. */
export interface GhostMark {
  side: number;
  mark: "line" | "cross";
  /** One character that stands on it. */
  label?: string;
  /**
   * Whether it only follows from an assumption, or is one, and is not proposed.
   * It is thin then, and a line is dashed.
   */
  trial?: boolean;
}

/** What a board lights up to point at something. */
export interface Highlight {
  /** Cells with a tint. */
  cells?: readonly number[];
  /** Whether the tint tells the dark cells from the light ones. */
  byColour?: boolean;
  /** Cells with one frame round all of them. */
  framed?: readonly number[];
  /** Sides at which the frame is open. */
  gaps?: readonly number[];
  /** Whole grid lines, with their numbers. */
  lines?: readonly Line[];
  /** Single sides, with a glow along them: places on a grid line. */
  sides?: readonly number[];
  /** Single sides, with a round glow at their middle. */
  spots?: readonly number[];
  /** Sides with a line that counts, which has a halo where it crosses them. */
  crossings?: readonly number[];
  /**
   * A path from cell to cell under the lines. Each of its two ends has a disc
   * behind it; a path that ends where it began has none.
   */
  chain?: readonly number[];
  ghosts?: readonly GhostMark[];
  /**
   * Whether the cells, the frame, the grid lines with their numbers and the chain
   * are where a rule breaks, and not where to look. They are red then.
   */
  broken?: boolean;
}

/**
 * The full picture of a hint: what it rests on, and the marks that it offers as
 * ghosts. The ghosts of a what-if are trials: the mark of the assumption, `?`, and
 * those that follow from it, by the number of the round. What it lights besides is
 * where they break a rule in the end. `board` holds the marks that the hint was
 * given for.
 */
export function hintPicture(
  hint: Hint,
  puzzle: Puzzle,
  board: Board,
): Highlight {
  switch (hint.kind) {
    case "step":
      return stepPicture(hint, puzzle, board);
    case "reveal":
      return { ghosts: [{ side: hint.side, mark: hint.mark }] };
    case "mistakes":
    case "solved":
      return {};
  }
}

/**
 * The place that a step is at, without what follows there. Only a what-if has a
 * ghost already: what it assumes is no secret, and shows which way the line goes
 * that is tried.
 */
export function stepPlace(reason: Reason, puzzle: Puzzle): Highlight {
  const grid = new Grid(puzzle.n);
  switch (reason.kind) {
    case "full-cell":
    case "two-open-sides":
    case "ways-through":
      return { cells: [reason.cell] };
    case "no-early-loop":
      return { chain: reason.chain };
    case "line-count":
      return { lines: [reason.line] };
    case "row-count": {
      const { column, index, before, after } = reason;
      const cells = openCells(puzzle, (r, c) => (column ? c : r) === index);
      const lines = [
        ...(before === "frame" ? [] : [{ vertical: column, index }]),
        ...(after === "frame" ? [] : [{ vertical: column, index: index + 1 }]),
      ];
      return { cells, lines };
    }
    case "two-ways-in":
      return { cells: reason.part };
    case "line-colours": {
      const { line, half } = reason;
      const cells = openCells(puzzle, (r, c) => {
        const before = (line.vertical ? c : r) < line.index;
        return before === (half === "before");
      });
      return { cells, byColour: true, lines: [line] };
    }
    case "area-colours": {
      const cells = cellsOf(reason.area, grid);
      return {
        cells: cells.filter((cell) => !isBlack(puzzle, cell)),
        byColour: true,
        framed: cells,
      };
    }
    case "what-if":
      return {
        spots: [reason.side],
        ghosts: [
          { side: reason.side, mark: reason.assumed, label: "?", trial: true },
        ],
      };
  }
}

function stepPicture(
  { reason, marks }: Step,
  puzzle: Puzzle,
  board: Board,
): Highlight {
  const grid = new Grid(puzzle.n);
  const place = stepPlace(reason, puzzle);
  const picture: Highlight = {
    ...place,
    ghosts: marks.map(([side, mark]) => ({ side, mark })),
  };
  switch (reason.kind) {
    case "ways-through":
      return { ...picture, chain: reason.chain };
    case "two-ways-in":
      return { ...picture, framed: reason.part, gaps: reason.sides };
    case "line-colours": {
      const { line, half, colour } = reason;
      // The places of the colour: where the loop crosses the grid line at such
      // a cell, or still can. A ghost is enough to show one.
      const offered = new Set(marks.map(([side]) => side));
      const places = grid.lineSides(line).filter((side) => {
        const [first, second] = grid.sideCells(side);
        const cell = half === "before" ? first : second;
        return (
          grid.isDark(cell) === (colour === "dark") &&
          !offered.has(side) &&
          isPassable(puzzle, board, grid, side)
        );
      });
      const isDrawn = (side: number) => board.lines.includes(side);
      return {
        ...picture,
        crossings: places.filter(isDrawn),
        sides: places.filter((side) => !isDrawn(side)),
      };
    }
    case "area-colours": {
      // The lines that leave the area, at cells of either colour.
      const inside = new Set(place.framed);
      return {
        ...picture,
        crossings: board.lines.filter((side) => {
          const [first, second] = grid.sideCells(side);
          return (
            inside.has(first) !== inside.has(second) &&
            isPassable(puzzle, board, grid, side)
          );
        }),
      };
    }
    case "what-if": {
      const { rounds, conflict } = reason;
      // The side stays lit under its mark, so that it is seen to be the place
      // of the first stage.
      const { spots, ghosts: assumed = [] } = place;
      const ghosts = [
        ...assumed,
        ...rounds.flatMap((round, i) =>
          round.map(({ side, mark }) => ({
            side,
            mark,
            label: `${i + 1}`,
            trial: true,
          })),
        ),
      ];
      const trial = { ghosts, spots, broken: true };
      switch (conflict.kind) {
        case "too-many-lines":
        case "too-few-sides": {
          const cells = [conflict.cell];
          return { ...trial, cells, framed: cells };
        }
        case "count-exceeded":
        case "count-out-of-reach": {
          // The lines that the board has there count with those of the trial.
          const across = new Set(grid.lineSides(conflict.line));
          return {
            ...trial,
            lines: [conflict.line],
            crossings: board.lines.filter((side) => across.has(side)),
          };
        }
        case "early-loop":
          return {
            ...trial,
            chain: [...conflict.cells, conflict.cells[0]],
          };
      }
    }
  }
  return picture;
}

function openCells(
  puzzle: Puzzle,
  isIn: (r: number, c: number) => boolean,
): number[] {
  const grid = new Grid(puzzle.n);
  return Array.from({ length: grid.nCells }, (_, cell) => cell).filter(
    (cell) => isIn(...grid.cellRC(cell)) && !isBlack(puzzle, cell),
  );
}

/** The cells of an area, with the black ones in a rectangle. */
function cellsOf(area: Area, grid: Grid): readonly number[] {
  if (area.cells) return area.cells;
  const { top, left, bottom, right } = area.rectangle;
  return Array.from({ length: grid.nCells }, (_, cell) => cell).filter(
    (cell) => {
      const [r, c] = grid.cellRC(cell);
      return r >= top && r <= bottom && c >= left && c <= right;
    },
  );
}

/** Whether the loop crosses a side on this board, or still can. */
function isPassable(
  puzzle: Puzzle,
  board: Board,
  grid: Grid,
  side: number,
): boolean {
  return !(
    board.crosses.includes(side) ||
    puzzle.walls.includes(side) ||
    grid.sideCells(side).some((cell) => isBlack(puzzle, cell))
  );
}

/**
 * The outline of some cells: the pieces of their borders that no two of them
 * share, each as the points at its ends. The sides in `gaps` are left out.
 */
export function outlineOf(
  grid: Grid,
  cells: readonly number[],
  gaps: readonly number[] = [],
): [from: number, to: number][] {
  const inside = new Set(cells);
  return cells.flatMap((cell) => {
    const corners = grid.cellPoints(cell);
    return DIRS.flatMap((d, i): [number, number][] => {
      const next = grid.neighbor(cell, d);
      const side = grid.cellSide(cell, d);
      return (next !== null && inside.has(next)) ||
        (side !== null && gaps.includes(side))
        ? []
        : [[corners[i], corners[(i + 1) % 4]]];
    });
  });
}
