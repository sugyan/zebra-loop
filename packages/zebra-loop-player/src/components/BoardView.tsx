import type { CSSProperties } from "react";
import { Grid, type Line } from "../grid";
import {
  countOf,
  isBlack,
  type Board,
  type Puzzle,
  type Solution,
} from "../types";

/*
 * The measures of the drawing, in units of the viewBox: a cell is 100 wide.
 * Everything but the thin lines of the grid scales with the cell.
 */
const CELL = 100;
const FRAME_W = 6;
const WALL_W = 12;
const LOOP_W = 19;
/** What a light casing adds to the width of the stroke it lies under. */
const CASING = 5;
/** Half the width of a cross, and the width of its strokes. */
const CROSS_R = 11;
const CROSS_W = 4.5;
const COUNT_FONT = 36;
/** The tick that joins a count to its grid line, and the gap behind it. */
const TICK = 25;
const TICK_GAP = 5;
/** The room around the frame where no counts stand. */
const GUTTER = 18;

/** The room for the counts above the frame: the tick and one row of them. */
const TOP_MARGIN = TICK + TICK_GAP + COUNT_FONT + 5;

/** The room for the counts left of the frame: the tick and the widest one. */
function leftMargin(counts: number[]): number {
  const digits = Math.max(...counts.map((count) => String(count).length));
  return TICK + TICK_GAP + digits * COUNT_FONT * 0.62 + 10;
}

export interface BoardViewProps {
  puzzle: Puzzle;
  /** The marks of a player: lines and crosses. */
  board?: Board;
  /**
   * The finished loop. It is drawn alone, in the colour of a solved puzzle, in
   * place of the marks of `board`.
   */
  loop?: Solution;
}

/**
 * Draws a puzzle, and what is marked on it, as an SVG that fills the width it
 * is given up to a maximum (see `.zebra-board` in `styles/app.css`, which also
 * has the colours).
 *
 * The top left corner of the board is the origin of the drawing, and a cell is
 * 100 units wide. The layers are groups with a `data-layer`, from the bottom:
 * `background`, `shading`, `grid`, `black`, `walls`, `marks`, `labels`. Cells
 * have a `data-cell`, walls, lines and crosses a `data-side`, grid lines and
 * their counts a `data-line` (`v1` for the vertical line 1, `h1` for the
 * horizontal one).
 */
export function BoardView({ puzzle, board, loop }: BoardViewProps) {
  const grid = new Grid(puzzle.n);
  const size = puzzle.n * CELL;
  const cells = Array.from({ length: grid.nCells }, (_, cell) => cell);
  const counted = grid.lines().flatMap((line) => {
    const count = countOf(puzzle, line);
    return count === null ? [] : [{ line, count }];
  });

  const above = counted.filter(({ line }) => line.vertical);
  const beside = counted.filter(({ line }) => !line.vertical);
  const top = above.length > 0 ? TOP_MARGIN : GUTTER;
  const left =
    beside.length > 0 ? leftMargin(beside.map(({ count }) => count)) : GUTTER;
  const width = left + size + GUTTER;
  const height = top + size + GUTTER;

  const lines = loop?.lines ?? board?.lines ?? [];
  const crosses = loop ? [] : (board?.crosses ?? []);
  const linePath = lines
    .map((side) => {
      const { x1, y1, x2, y2 } = lineEnds(grid, side);
      return `M${x1} ${y1}L${x2} ${y2}`;
    })
    .join("");

  return (
    <svg
      className="zebra-board"
      data-solved={loop ? "" : undefined}
      viewBox={`${-left} ${-top} ${width} ${height}`}
      style={{ "--zebra-board-cells": width / CELL } as CSSProperties}
    >
      <g data-layer="background">
        <rect className="zebra-background" width={size} height={size} />
      </g>
      <g data-layer="shading">
        {cells
          .filter((cell) => !isBlack(puzzle, cell))
          .map((cell) => (
            <rect
              key={cell}
              data-cell={cell}
              className={grid.isDark(cell) ? "zebra-dark" : "zebra-light"}
              {...cellBox(grid, cell)}
            />
          ))}
      </g>
      <g data-layer="grid">
        {grid.lines().map((line) => (
          <line
            key={lineId(line)}
            data-line={lineId(line)}
            className={
              countOf(puzzle, line) === null
                ? "zebra-grid"
                : "zebra-grid zebra-counted"
            }
            {...along(line, 0, size)}
          />
        ))}
      </g>
      <g data-layer="black">
        {puzzle.black.map((cell) => (
          <rect
            key={cell}
            data-cell={cell}
            className="zebra-black"
            {...cellBox(grid, cell)}
          />
        ))}
      </g>
      <g data-layer="walls">
        {puzzle.walls.map((side) => (
          <line
            key={side}
            data-side={side}
            className="zebra-wall"
            strokeWidth={WALL_W}
            {...wallEnds(grid, side)}
          />
        ))}
        <rect
          className="zebra-frame"
          width={size}
          height={size}
          strokeWidth={FRAME_W}
        />
        {counted.map(({ line }) => (
          <line
            key={lineId(line)}
            className="zebra-tick"
            {...along(line, -TICK, 0)}
          />
        ))}
      </g>
      <g data-layer="marks">
        {crosses.map((side) => {
          const [x, y] = sideCentre(grid, side);
          const d =
            `M${x - CROSS_R} ${y - CROSS_R}L${x + CROSS_R} ${y + CROSS_R}` +
            `M${x - CROSS_R} ${y + CROSS_R}L${x + CROSS_R} ${y - CROSS_R}`;
          return (
            <g key={side} data-side={side} className="zebra-cross">
              <path
                className="zebra-casing"
                strokeWidth={CROSS_W + CASING}
                d={d}
              />
              <path strokeWidth={CROSS_W} d={d} />
            </g>
          );
        })}
        {/* All lines are painted as one path: strokes that overlap at the
            cell centres would show their ends there. The elements per line
            paint nothing themselves; they are there to be addressed. */}
        <path
          className="zebra-casing"
          strokeWidth={LOOP_W + CASING}
          d={linePath}
        />
        <path className="zebra-line" strokeWidth={LOOP_W} d={linePath} />
        {lines.map((side) => (
          <line
            key={side}
            data-side={side}
            className="zebra-segment"
            strokeWidth={LOOP_W}
            {...lineEnds(grid, side)}
          />
        ))}
      </g>
      <g data-layer="labels">
        {counted.map(({ line, count }) => {
          const at = line.index * CELL;
          const off = -TICK - TICK_GAP;
          return (
            <text
              key={lineId(line)}
              data-line={lineId(line)}
              className="zebra-count"
              fontSize={COUNT_FONT}
              {...(line.vertical
                ? { x: at, y: off, textAnchor: "middle" }
                : { x: off, y: at, dy: "0.36em", textAnchor: "end" })}
            >
              {count}
            </text>
          );
        })}
      </g>
    </svg>
  );
}

/** The value of `data-line` for a grid line. */
function lineId({ vertical, index }: Line): string {
  return `${vertical ? "v" : "h"}${index}`;
}

function cellBox(grid: Grid, cell: number) {
  const [r, c] = grid.cellRC(cell);
  return { x: c * CELL, y: r * CELL, width: CELL, height: CELL };
}

/** The part of a grid line from `from` to `to`, measured from the frame. */
function along({ vertical, index }: Line, from: number, to: number) {
  const at = index * CELL;
  return vertical
    ? { x1: at, y1: from, x2: at, y2: to }
    : { x1: from, y1: at, x2: to, y2: at };
}

/**
 * The ends of the bar of a wall. It reaches past the ends of its side by half
 * its width, which closes the corner with a wall that meets it there, but not
 * beyond the outer edge of the frame.
 */
function wallEnds(grid: Grid, side: number) {
  const [r, c] = grid.sideRC(side);
  const vertical = grid.isVSide(side);
  const start = (vertical ? r : c) * CELL;
  const edge = FRAME_W / 2;
  return along(
    { vertical, index: (vertical ? c : r) + 1 },
    Math.max(start - WALL_W / 2, -edge),
    Math.min(start + CELL + WALL_W / 2, grid.n * CELL + edge),
  );
}

function cellCentre(grid: Grid, cell: number): [number, number] {
  const [r, c] = grid.cellRC(cell);
  return [(c + 0.5) * CELL, (r + 0.5) * CELL];
}

/** The ends of the line across a side: the centres of its two cells. */
function lineEnds(grid: Grid, side: number) {
  const [a, b] = grid.sideCells(side);
  const [x1, y1] = cellCentre(grid, a);
  const [x2, y2] = cellCentre(grid, b);
  return { x1, y1, x2, y2 };
}

function sideCentre(grid: Grid, side: number): [number, number] {
  const { x1, y1, x2, y2 } = lineEnds(grid, side);
  return [(x1 + x2) / 2, (y1 + y2) / 2];
}
