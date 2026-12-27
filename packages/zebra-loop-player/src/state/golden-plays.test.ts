import { describe, expect, it } from "vitest";
// From the entry of the package, as a host replays a play.
import {
  boardOf,
  createInitialState,
  gameReducer,
  type Board,
  type GameAction,
  type GameState,
} from "../index";
import golden from "./golden-plays.json";

/*
 * Plays as a host has stored them, with what the board showed after each
 * action. A stored play has to lead to the same game, so a step of the file
 * changes only when what an action means is changed on purpose: a play that a
 * host stored before may lead to another game then. A new kind of action, or a
 * new variant of one, gets steps of its own.
 */

interface Play {
  name: string;
  /** The `initialBoard`, where the play had one. */
  board?: Board;
  start: Seen;
  steps: { what: string; action: GameAction; after: Seen }[];
}

interface Seen extends Board {
  wrong: number[];
  completed: boolean;
}

const { puzzle, solution } = golden;
const plays = golden.plays as Play[];

const seen = (state: GameState): Seen => ({
  ...boardOf(state.marks),
  wrong: [...state.wrong].sort((a, b) => a - b),
  completed: state.completed,
});

describe("a stored play", () => {
  it.each(plays)("leads to the same game: $name", ({ board, start, steps }) => {
    let state = createInitialState(puzzle, solution, board);
    expect(seen(state)).toEqual(start);
    steps.forEach(({ what, action, after }, i) => {
      state = gameReducer(state, action);
      expect(seen(state), `step ${i + 1}: ${what}`).toEqual(after);
    });
  });

  it("is there with every kind of action", () => {
    // A kind that is missing here does not pass the type check.
    const kinds: Record<GameAction["type"], true> = {
      STROKE: true,
      TOGGLE_CROSS: true,
      UNDO: true,
      REDO: true,
      RESET: true,
      CHECK: true,
      APPLY_HINT: true,
      ERASE_MARKS: true,
    };
    const played = plays.flatMap(({ steps }) =>
      steps.map(({ action }) => action.type),
    );
    expect([...new Set(played)].sort()).toEqual(Object.keys(kinds).sort());
  });
});
