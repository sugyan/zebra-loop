import { useRef, useState, type KeyboardEvent } from "react";
import type { BoardCursor, Refusal } from "../components/BoardView";
import { Grid, type Dir, type Line } from "../grid";
import type { Marks } from "../state/types";
import { isBlack, type Puzzle } from "../types";
import type { KeyOutcome } from "../utils/speech";
import { refusalOf } from "./useBoardInput";

const ARROWS: Partial<Record<string, Dir>> = {
  ArrowUp: "N",
  ArrowRight: "E",
  ArrowDown: "S",
  ArrowLeft: "W",
};

/** What is said when a wait begins, and when it ends without an arrow key. */
const WAITS = { cross: "crossWaits", split: "splitWaits" } as const;
const CANCELLED = { cross: "crossCancelled", split: "splitCancelled" } as const;

export interface BoardKeysOptions {
  puzzle: Puzzle;
  /** The marks on the board, with the stroke that a pointer is drawing. */
  marks: Marks;
  /** The cells of that stroke, see `useBoardInput`. */
  drawing: readonly number[];
  /** Whether the board takes no marks. The cursor still moves on it. */
  disabled: boolean;
  onStroke: (cells: readonly number[]) => void;
  onToggleCross: (side: number) => void;
  /** Called with what refused a line. */
  onRefused: (refusal: Refusal) => void;
  /**
   * Splits the count of a grid line by colour, or ends that, and says which;
   * `"refused"` if there is no count that can be split. `null` while the board
   * splits none: C is then no key of the board.
   */
  onSplit: ((line: Line) => "split" | "ended" | "refused") | null;
  /**
   * Called after each key that the board took, with what it did; `null` if the
   * status line says that.
   */
  onKey: (outcome: KeyOutcome | null) => void;
}

export interface BoardKeys extends Omit<BoardCursor, "describedBy"> {
  /** Puts the cursor on another cell. */
  moveTo: (cell: number) => void;
}

/** What the next arrow key is for: the cross of a side, or its grid line. */
type Wait = "cross" | "split";

/**
 * Plays a board by key. The arrow keys move a cursor from cell to cell, also
 * over walls and black cells. With Shift the step is a stroke of two cells,
 * and the cursor stays where it is if a wall or a black cell refuses it. X
 * waits for an arrow key and toggles the cross on the side in that direction. C
 * waits for one as well, and splits the count of the grid line that the side in
 * that direction lies on, or ends that.
 *
 * Any other key ends the wait and then does what it always does. That goes for
 * Shift as well, which is pressed only for a line; an arrow key that finds the
 * board waiting is for the cross or the grid line, though Shift may still be
 * held from before.
 */
export function useBoardKeys({
  puzzle,
  marks,
  drawing,
  disabled,
  onStroke,
  onToggleCross,
  onRefused,
  onSplit,
  onKey,
}: BoardKeysOptions): BoardKeys {
  const grid = new Grid(puzzle.n);
  const [resting, moveTo] = useState(() => firstOpenCell(puzzle));
  const [wait, setWait] = useState<Wait | null>(null);
  if (wait === "split" && !onSplit) setWait(null);
  // The arrow key that a wait was for and that is still down. Its repeats would
  // move the cursor away.
  const heldRef = useRef<string | null>(null);

  // A key in the middle of a stroke acts where the stroke is.
  const cell = drawing.at(-1) ?? resting;

  const draw = (d: Dir, next: number, side: number): KeyOutcome => {
    if (disabled) return { kind: "solved" };
    const refusal = refusalOf(puzzle, cell, next);
    if (refusal) onRefused(refusal);
    else moveTo(next);
    onStroke([cell, next]);
    if (refusal) return refusedOutcome(refusal, cell, d);
    return { kind: marks[side] === "line" ? "lineErased" : "lineDrawn", d };
  };

  const cross = (d: Dir, next: number, side: number): KeyOutcome => {
    if (disabled) return { kind: "solved" };
    const refusal = refusalOf(puzzle, cell, next);
    if (refusal) return refusedOutcome(refusal, cell, d);
    onToggleCross(side);
    if (marks[side] === "line") return { kind: "lineErased", d };
    return { kind: marks[side] === "cross" ? "crossErased" : "crossSet", d };
  };

  const split = (side: number): KeyOutcome | null => {
    const done = onSplit?.(grid.sideLine(side));
    if (done === "split") return null;
    return { kind: done === "ended" ? "splitEnded" : "noSplit" };
  };

  const arrow = (d: Dir, withShift: boolean): KeyOutcome | null => {
    const next = grid.neighbor(cell, d);
    const side = grid.cellSide(cell, d);
    if (next === null || side === null) return { kind: "noCell", d };
    if (wait === "cross") return cross(d, next, side);
    if (wait === "split") return split(side);
    if (withShift) return draw(d, next, side);
    moveTo(next);
    return { kind: "none" };
  };

  const onKeyDown = (event: KeyboardEvent<SVGSVGElement>) => {
    const { key, repeat, currentTarget } = event;
    // With these the arrow keys, X and C belong to the browser or the system.
    const plain = !(event.ctrlKey || event.altKey || event.metaKey);
    const d = plain ? ARROWS[key] : undefined;
    const asks = plain ? waitOf(key, onSplit !== null) : null;
    if (!d && !asks) {
      // One that repeats was down before the wait.
      if (!wait || repeat) return;
      setWait(null);
      // In a dialog of the host, Escape would close that.
      if (key === "Escape") event.preventDefault();
      onKey({ kind: CANCELLED[wait] });
      return;
    }

    event.preventDefault();
    currentTarget.toggleAttribute("data-keys", true);
    currentTarget.removeAttribute("data-quiet");
    if (repeat && (asks || key === heldRef.current)) return;
    heldRef.current = null;
    if (d) {
      if (wait) heldRef.current = key;
      setWait(null);
      onKey(arrow(d, event.shiftKey));
    } else if (disabled) {
      onKey({ kind: "solved" });
    } else if (asks) {
      // The same key again ends its own wait, and takes over another one.
      setWait(wait === asks ? null : asks);
      onKey({ kind: (wait === asks ? CANCELLED : WAITS)[asks] });
    }
  };

  return {
    cell,
    waiting: wait ?? false,
    onKeyDown,
    onLeave: () => setWait(null),
    moveTo,
  };
}

/** What a letter waits for. C has something to wait for only with a split. */
function waitOf(key: string, splits: boolean): Wait | null {
  const letter = key.toLowerCase();
  if (letter === "x") return "cross";
  return letter === "c" && splits ? "split" : null;
}

function firstOpenCell(puzzle: Puzzle): number {
  const { nCells } = new Grid(puzzle.n);
  for (let cell = 0; cell < nCells; cell++) {
    if (!isBlack(puzzle, cell)) return cell;
  }
  return 0;
}

/** Why there is no mark in direction `d` of `cell`. */
function refusedOutcome(refusal: Refusal, cell: number, d: Dir): KeyOutcome {
  if (refusal.kind === "wall") return { kind: "wallInTheWay", d };
  if (refusal.cell === cell) return { kind: "inBlackCell" };
  return { kind: "blackInTheWay", d };
}
