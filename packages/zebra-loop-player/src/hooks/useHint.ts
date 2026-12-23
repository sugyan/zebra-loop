import { useState } from "react";
import type { Hint } from "../engine/hint";
import type { ZebraLoopEngine } from "../engine/types";
import { isHint } from "../hints/check";
import type { Marks } from "../state/types";
import type { Board, Puzzle, Solution } from "../types";
import { boardOf } from "../utils/marks";

/** What the engine was asked about. A hint is worth nothing for another board. */
interface Asked {
  marks: Marks;
  autoCrosses: boolean;
  /** The marks as the engine got them. */
  board: Board;
}

/** How far the player has come with a hint. */
export type HintStage =
  /** The engine is working. */
  | { stage: "asking" }
  /** It has no hint, or failed. */
  | { stage: "none" }
  /** A step, of which only the place is shown, and then all of it. */
  | { stage: "place" | "whole"; hint: Hint };

export interface HintOptions {
  engine: ZebraLoopEngine;
  puzzle: Puzzle;
  solution: Solution;
  /** The marks on the board, with the stroke that a pointer is drawing. */
  marks: Marks;
  /** Whether the automatic crosses are shown, and the sides they are on. */
  autoCrosses: boolean;
  crossedOut: readonly number[];
}

export interface HintHelp {
  /** `null` while there is no hint for the board as it is. */
  current: (HintStage & { board: Board }) | null;
  ask: () => void;
  /** Goes on from the place of a step to all of it. */
  showWhole: () => void;
  close: () => void;
}

/**
 * Asks the engine for a hint and keeps it for as long as the board stays as it
 * was. An answer for a board that has changed meanwhile is dropped, and so is
 * one that comes after the player is gone.
 */
export function useHint({
  engine,
  puzzle,
  solution,
  marks,
  autoCrosses,
  crossedOut,
}: HintOptions): HintHelp {
  const [current, setCurrent] = useState<(HintStage & Asked) | null>(null);
  if (
    current &&
    (current.autoCrosses !== autoCrosses || !sameMarks(current.marks, marks))
  ) {
    setCurrent(null);
  }

  const ask = () => {
    const board = boardForHint(marks, crossedOut, solution);
    const asking = { stage: "asking", marks, autoCrosses, board } as const;
    setCurrent(asking);
    const show = async () => {
      let answer: unknown = null;
      try {
        answer = await engine.requestHint(puzzle, solution, board);
      } catch {
        // To the player that is the same as no hint.
      }
      const shown: HintStage & Asked = isHint(answer, puzzle, solution, board)
        ? {
            ...asking,
            stage: answer.kind === "step" ? "place" : "whole",
            hint: answer,
          }
        : { ...asking, stage: "none" };
      // Only the question that is still open takes an answer.
      setCurrent((now) => (now === asking ? shown : now));
    };
    void show();
  };

  return {
    current,
    ask,
    showWhole: () =>
      setCurrent((now) =>
        now?.stage === "place" ? { ...now, stage: "whole" } : now,
      ),
    close: () => setCurrent(null),
  };
}

/** Whether two lists have the same marks. A stroke that ends makes a new list. */
function sameMarks(a: Marks, b: Marks): boolean {
  return a === b || a.every((mark, side) => mark === b[side]);
}

/**
 * The board as the player sees it: with the automatic crosses, which would
 * otherwise come back as hints, and which the numbers of a hint would not
 * count. Such a cross can only contradict the solution beside a wrong line. It is
 * left out then: the line is the mistake, and the cross is no mark of the player.
 */
function boardForHint(
  marks: Marks,
  crossedOut: readonly number[],
  solution: Solution,
): Board {
  const board = boardOf(marks);
  const loop = new Set(solution.lines);
  const more = crossedOut.filter((side) => !loop.has(side));
  if (more.length === 0) return board;
  const crosses = [...board.crosses, ...more].sort((a, b) => a - b);
  return { ...board, crosses };
}
