import type { Board, Puzzle } from "../types";
import { encodePuzzle } from "./encoding";

/**
 * Where `<PuzzleApp>` keeps the game on the screen. `window.sessionStorage` and
 * `window.localStorage` are such places. Each method may throw.
 */
export type GameStorage = Pick<Storage, "getItem" | "setItem" | "removeItem">;

const PREFIX = "zebra-loop:";
const AUTO_CROSSES_KEY = `${PREFIX}auto-crosses`;

/** The key of a puzzle, made from what it is and not from where it came from. */
function boardKey(puzzle: Puzzle): string {
  return `${PREFIX}board:${encodePuzzle(puzzle)}`;
}

/**
 * The marks that are kept for a puzzle. What is there may be anything that is
 * JSON: `initialBoard` of `<Player>` takes what it can from it.
 */
export function keptBoard(
  storage: GameStorage | undefined,
  puzzle: Puzzle,
): Board | undefined {
  return attempt(() => {
    const text = storage?.getItem(boardKey(puzzle));
    return text ? (JSON.parse(text) as Board) : undefined;
  });
}

/**
 * Keeps the marks of a puzzle. For a board without marks nothing is kept, and
 * neither is anything if the storage refuses the marks: what it has from before
 * would bring an older board back.
 */
export function keepBoard(
  storage: GameStorage | undefined,
  puzzle: Puzzle,
  board: Board,
): void {
  if (board.lines.length + board.crosses.length === 0) {
    forgetBoard(storage, puzzle);
  } else {
    try {
      storage?.setItem(boardKey(puzzle), JSON.stringify(board));
    } catch {
      forgetBoard(storage, puzzle);
    }
  }
}

export function forgetBoard(
  storage: GameStorage | undefined,
  puzzle: Puzzle,
): void {
  attempt(() => storage?.removeItem(boardKey(puzzle)));
}

/** Whether the automatic crosses are on, which they are unless "off" is kept. */
export function keptAutoCrosses(storage: GameStorage | undefined): boolean {
  return attempt(() => storage?.getItem(AUTO_CROSSES_KEY)) !== "off";
}

export function keepAutoCrosses(
  storage: GameStorage | undefined,
  on: boolean,
): void {
  attempt(() => {
    if (on) storage?.removeItem(AUTO_CROSSES_KEY);
    else storage?.setItem(AUTO_CROSSES_KEY, "off");
  });
}

/**
 * What `access` gives; `undefined` if it throws. A storage can refuse at any time,
 * in a private window or when it is full, and the game goes on without it.
 */
function attempt<T>(access: () => T): T | undefined {
  try {
    return access();
  } catch {
    return undefined;
  }
}
