import type { ZebraLoopEngine } from "../engine/types";
import type { Puzzle, Solution } from "../types";
import { BoardView } from "./BoardView";

/**
 * Only `puzzle` has an effect so far. The other props are the interface that
 * the controls, the hints and the callbacks will be built on.
 */
export interface PlayerProps {
  /** The puzzle to play, with its `solution`. */
  puzzle: Puzzle;
  solution: Solution;
  engine: ZebraLoopEngine;
  /**
   * The help the player may ask for: `"hint"`, the default, for Check and
   * Hint, `"check"` for Check only, `"none"` for neither.
   */
  assist?: "none" | "check" | "hint";
  /** Called when the player asks for another puzzle. */
  onNewPuzzle?: () => void;
  /** Called when the player asks for the rules. */
  onShowHowToPlay?: () => void;
  /** Called when the loop is complete. */
  onComplete?: () => void;
  /**
   * Called with every action that changes the game. The type of an action
   * comes with the reducer, which defines it.
   */
  onAction?: (action: unknown) => void;
  /** Called each time the player asks for a hint. */
  onHintRequest?: () => void;
}

/** The surface a puzzle is played on: a header, the board and its controls. */
export function Player({ puzzle }: PlayerProps) {
  return (
    <div className="flex w-full flex-col items-center gap-3">
      <header data-slot="header" className="w-full" />
      <BoardView puzzle={puzzle} />
      <div data-slot="controls" className="w-full" />
    </div>
  );
}
