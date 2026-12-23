import type { Hint } from "../engine/hint";
import { Grid } from "../grid";
import type { Board, Puzzle } from "../types";
import { hintPicture } from "./picture";
import { hintWords } from "./words";

/**
 * Whether an answer of the engine is a hint that the player can show for this
 * board. An engine may have none, or be of a later version with a technique that
 * the player does not know. So the answer is tried out: its words and its
 * picture have to come out whole, and its marks have to be on the board.
 */
export function isHint(
  answer: unknown,
  puzzle: Puzzle,
  board: Board,
): answer is Hint {
  try {
    const hint = answer as Hint;
    const { name, sentence } = hintWords(hint, puzzle, board, "en");
    hintPicture(hint, puzzle, board);
    if (/undefined|NaN/.test(`${name} ${sentence}`)) return false;
    const { nSides } = new Grid(puzzle.n);
    const sides = sidesOf(hint);
    return (
      sides.every((side) => Number.isInteger(side) && side < nSides) &&
      (sides.length > 0 || hint.kind === "solved")
    );
  } catch {
    return false;
  }
}

/** The sides that a hint has a mark for, or something to say of their marks. */
function sidesOf(hint: Hint): readonly number[] {
  switch (hint.kind) {
    case "step":
      return hint.marks.map(([side]) => side);
    case "mistakes":
      return hint.sides;
    case "reveal":
      return [hint.side];
    case "solved":
      return [];
  }
}
