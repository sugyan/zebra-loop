import { useEffect, useRef, useState, type PointerEvent } from "react";
import type { BoardHandlers, Refusal } from "../components/BoardView";
import { Grid, type Dir, type Line } from "../grid";
import { hasWall, isBlack, type Puzzle } from "../types";
import { CELL, countAt, layOut, sideAt } from "../utils/geometry";
import { closedSides } from "../utils/marks";

/** How far a pointer moves before it is a drag: a share of a cell, in px. */
const DRAG_SHARE = 0.25;
const DRAG_MIN = 5;
const DRAG_MAX = 10;

/** How far outside the frame a stroke may start, in cells. */
const OUTSIDE = 0.4;

/**
 * How far from the centre of its cell the pointer has to be for a step into
 * the next one, in cells. It is more than half a cell, so that a wobble along
 * the border of two cells does not leave the row or the column.
 */
const REACH = 0.6;

/** How long a wall or a black cell stays lit after it refused a stroke, in ms. */
const REFUSED_MS = 600;

/** The pointer that is down on the board. */
interface Stroke {
  id: number;
  /** Where it went down, in cells. */
  x: number;
  y: number;
  dragging: boolean;
  /**
   * The path that it has drawn and that is not reported yet: the cells it
   * passed through, without the steps that it took back.
   */
  cells: readonly number[];
}

/** A pointer that went down on a count and is not up yet. */
interface CountPress {
  id: number;
  line: Line;
}

export interface BoardInputOptions {
  puzzle: Puzzle;
  /** Whether the board takes no input. */
  disabled: boolean;
  /** Called with the cells of a stroke when it ends. */
  onStroke: (cells: readonly number[]) => void;
  /** Called for a tap on a side, and with `overLine` for a right-click. */
  onToggleCross: (side: number, overLine: boolean) => void;
  /** Called for a tap on a count, with its grid line. It marks nothing. */
  onTapCount: (line: Line) => void;
  /** Called with the cell in which a stroke, a tap or a right-click ended. */
  onEnd: (cell: number) => void;
  /**
   * Whether a stroke through `cells` would complete the loop. It then ends on
   * the spot, so that nothing the pointer does after that can spoil the loop.
   */
  completes: (cells: readonly number[]) => boolean;
}

export interface BoardInput {
  /** What the board has to listen to. */
  handlers: BoardHandlers;
  /** The cells of the stroke that is being drawn; empty while there is none. */
  cells: readonly number[];
  /** What is lit because it refused the stroke. */
  refused: readonly Refusal[];
  /** Lights up what refused a step, for a moment. */
  refuse: (refusal: Refusal) => void;
  /**
   * Reports what the stroke in progress has done so far as a stroke of its
   * own. The stroke goes on from where it is. To be called before anything
   * else changes the marks.
   */
  settle: () => void;
}

const NO_CELLS: readonly number[] = [];

/**
 * Turns what a pointer does on a board into strokes and taps. One pointer
 * draws at a time, and any other is ignored until it is up. Two fingers do not
 * draw: the browser zooms the page with them, so the second one ends the stroke
 * of the first as it is, and nothing starts until one finger is alone again.
 *
 * A stroke can be taken back as it is drawn: a step back into the cell before
 * the last one takes the last step off its path. A step into an earlier cell
 * of the path is a step like any other, so that one stroke can close a loop.
 *
 * The counts stand around the board, where a stroke may start as well. A press
 * on one is a tap on it if it ends there too and has stepped into no other cell.
 */
export function useBoardInput({
  puzzle,
  disabled,
  onStroke,
  onToggleCross,
  onTapCount,
  onEnd,
  completes,
}: BoardInputOptions): BoardInput {
  const grid = new Grid(puzzle.n);
  const strokeRef = useRef<Stroke | null>(null);
  const countRef = useRef<CountPress | null>(null);
  // The fingers on the board, by their pointer ids.
  const fingersRef = useRef(new Set<number>());
  const [cells, setCells] = useState(NO_CELLS);
  const { refused, refuse } = useRefusals();

  /** Reports the stroke so far; what follows starts from its last cell. */
  const report = (stroke: Stroke) => {
    const done = stroke.cells;
    stroke.cells = done.slice(-1);
    setCells(NO_CELLS);
    // A path that is back in its first cell is no stroke.
    if (done.length > 1) onStroke(done);
  };

  /** Lets go of a stroke, which ends as it is. */
  const finish = (stroke: Stroke) => {
    strokeRef.current = null;
    report(stroke);
    if (stroke.dragging) onEnd(stroke.cells[stroke.cells.length - 1]);
  };

  const settle = () => {
    if (strokeRef.current) report(strokeRef.current);
  };

  const onPointerDown = (event: PointerEvent<SVGSVGElement>) => {
    const before = strokeRef.current;
    if (event.pointerType === "touch") {
      const fingers = fingersRef.current;
      // It is the only finger on the screen: the end of any other was missed.
      if (event.isPrimary) fingers.clear();
      fingers.add(event.pointerId);
      if (fingers.size > 1) {
        countRef.current = null;
        if (before && fingers.has(before.id)) finish(before);
        return;
      }
    }
    if (before && before.id !== event.pointerId) return;
    // The same pointer goes down again: its last stroke ended unnoticed.
    if (before) finish(before);
    if (disabled) return;

    const at = positionOf(event, event.currentTarget, puzzle);
    if (!at) return;
    const { x, y } = at;
    const main = event.button === 0 && !event.ctrlKey;
    const line = main ? countAt(puzzle, x, y) : null;
    countRef.current = line && { id: event.pointerId, line };
    // It may be too far out for a stroke, but is followed like one.
    if (line) capture(event);
    const far = grid.n + OUTSIDE;
    if (Math.min(x, y) < -OUTSIDE || Math.max(x, y) > far) return;
    const start = grid.cell(within(grid, y), within(grid, x));
    // On a Mac a click with the Ctrl key held is the right-click of a trackpad
    // with one button, and some browsers report it as one of the main button.
    if (event.button === 2 || (event.button === 0 && event.ctrlKey)) {
      const side = sideAt(grid, x, y, { strict: false });
      if (side !== null && !closedSides(puzzle)[side]) {
        onToggleCross(side, true);
      }
      onEnd(start);
      return;
    }
    if (event.button !== 0) return;
    if (!line) capture(event);
    strokeRef.current = {
      id: event.pointerId,
      x,
      y,
      dragging: false,
      cells: [start],
    };
  };

  const onPointerMove = (event: PointerEvent<SVGSVGElement>) => {
    const stroke = strokeRef.current;
    if (!stroke || stroke.id !== event.pointerId || disabled) return;
    const before = stroke.cells;
    // A browser may put several moves into one event. The path between them
    // counts, also where the stroke turns.
    const moves = event.nativeEvent.getCoalescedEvents?.() ?? [];
    for (const move of moves.length > 0 ? moves : [event]) {
      const at = positionOf(move, event.currentTarget, puzzle);
      if (at && advance(stroke, at)) {
        finish(stroke);
        return;
      }
    }
    if (stroke.cells !== before) setCells(stroke.cells);
  };

  /** Moves a stroke towards a position; says whether that completes the loop. */
  const advance = (
    stroke: Stroke,
    { x, y, slop }: { x: number; y: number; slop: number },
  ): boolean => {
    if (!stroke.dragging) {
      if (Math.hypot(x - stroke.x, y - stroke.y) < slop) return false;
      stroke.dragging = true;
    }
    for (;;) {
      const cell = stroke.cells[stroke.cells.length - 1];
      const d = stepTowards(grid, cell, x, y);
      const next = d && grid.neighbor(cell, d);
      if (d === null || next === null) return false;
      if (next === stroke.cells[stroke.cells.length - 2]) {
        stroke.cells = stroke.cells.slice(0, -1);
        continue;
      }
      // Walls and black cells refuse the step, and show that they do. The
      // stroke carries on behind them.
      const refusal = refusalOf(puzzle, cell, next);
      if (refusal) refuse(refusal);
      stroke.cells = [...stroke.cells, next];
      countRef.current = null;
      if (completes(stroke.cells)) return true;
    }
  };

  const end = (event: PointerEvent<SVGSVGElement>, cancelled: boolean) => {
    fingersRef.current.delete(event.pointerId);
    endStroke(event, cancelled);
    const press = countRef.current;
    if (press?.id !== event.pointerId) return;
    countRef.current = null;
    if (cancelled || disabled) return;
    const at = positionOf(event, event.currentTarget, puzzle);
    const line = at && countAt(puzzle, at.x, at.y);
    if (
      line?.vertical === press.line.vertical &&
      line.index === press.line.index
    ) {
      onTapCount(line);
    }
  };

  const endStroke = (
    event: PointerEvent<SVGSVGElement>,
    cancelled: boolean,
  ) => {
    const stroke = strokeRef.current;
    if (!stroke || stroke.id !== event.pointerId) return;
    if (disabled) {
      strokeRef.current = null;
    } else if (stroke.dragging) {
      finish(stroke);
    } else {
      strokeRef.current = null;
      if (cancelled) return;
      const side = sideAt(grid, stroke.x, stroke.y, { strict: true });
      if (side !== null && !closedSides(puzzle)[side]) {
        onToggleCross(side, false);
      }
      onEnd(stroke.cells[0]);
    }
  };

  return {
    handlers: {
      onPointerDown,
      onPointerMove,
      onPointerUp: (event) => end(event, false),
      onPointerCancel: (event) => end(event, true),
    },
    cells,
    refused,
    refuse,
    settle,
  };
}

/**
 * What refuses a step between two neighbouring cells: the wall between them,
 * or the black one of the two; `null` if the step can have a line.
 */
export function refusalOf(
  puzzle: Puzzle,
  from: number,
  to: number,
): Refusal | null {
  const side = new Grid(puzzle.n).sideBetween(from, to);
  if (side !== null && hasWall(puzzle, side)) return { kind: "wall", side };
  const black = [to, from].find((cell) => isBlack(puzzle, cell));
  return black === undefined ? null : { kind: "cell", cell: black };
}

/** Keeps a pointer with the board until it is up, wherever it goes. */
function capture(event: PointerEvent<SVGSVGElement>) {
  try {
    event.currentTarget.setPointerCapture(event.pointerId);
  } catch {
    // The pointer is up already. A stroke works without the capture.
  }
}

/** What is lit at the moment, and how to light something up. */
function useRefusals() {
  const [refused, setRefused] = useState<readonly Refusal[]>([]);
  // The timers that put the lights out, by what they are for.
  const timersRef = useRef(new Map<string, ReturnType<typeof setTimeout>>());

  useEffect(() => {
    const timers = timersRef.current;
    return () => {
      timers.forEach((timer) => clearTimeout(timer));
      timers.clear();
      setRefused([]);
    };
  }, []);

  const refuse = (refusal: Refusal) => {
    const key = JSON.stringify(refusal);
    // Still lit from a moment ago: once is enough.
    if (timersRef.current.has(key)) return;
    const timer = setTimeout(() => {
      timersRef.current.delete(key);
      setRefused((lit) => lit.filter((one) => one !== refusal));
    }, REFUSED_MS);
    timersRef.current.set(key, timer);
    setRefused((lit) => [...lit, refusal]);
  };

  return { refused, refuse };
}

/**
 * Where a pointer is, in cells from the top left corner of the board, and how
 * far it has to move there for a drag. `null` while the board has no size.
 */
function positionOf(
  { clientX, clientY }: { clientX: number; clientY: number },
  board: SVGSVGElement,
  puzzle: Puzzle,
): { x: number; y: number; slop: number } | null {
  const rect = board.getBoundingClientRect();
  if (rect.width === 0) return null;
  const { left, top, width } = layOut(puzzle);
  const cell = (rect.width * CELL) / width;
  return {
    x: (clientX - rect.left) / cell - left / CELL,
    y: (clientY - rect.top) / cell - top / CELL,
    slop: Math.min(DRAG_MAX, Math.max(DRAG_MIN, cell * DRAG_SHARE)) / cell,
  };
}

/** The row or column of a position, or the nearest one of the board. */
function within(grid: Grid, position: number): number {
  return Math.min(grid.n - 1, Math.max(0, Math.floor(position)));
}

/**
 * The direction of the next step from `cell` towards a position; `null` when
 * the position is not clearly outside the cell. A position beyond the frame
 * counts as the nearest one on the board.
 */
function stepTowards(
  grid: Grid,
  cell: number,
  x: number,
  y: number,
): Dir | null {
  const [r, c] = grid.cellRC(cell);
  const onBoard = (position: number) => Math.min(grid.n, Math.max(0, position));
  const dx = onBoard(x) - (c + 0.5);
  const dy = onBoard(y) - (r + 0.5);
  if (Math.max(Math.abs(dx), Math.abs(dy)) <= REACH) return null;
  if (Math.abs(dx) >= Math.abs(dy)) return dx > 0 ? "E" : "W";
  return dy > 0 ? "S" : "N";
}
