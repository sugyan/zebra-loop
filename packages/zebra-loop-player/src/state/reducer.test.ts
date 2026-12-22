import { describe, expect, it } from "vitest";
import * as fixtures from "../fixtures";
import { Grid } from "../grid";
import { comb4, otherLoop4, tour, walled4 } from "../test-boards";
import { boardOf } from "../utils/marks";
import { createInitialState, gameReducer } from "./reducer";
import type { GameAction, GameState } from "./types";

const grid = new Grid(4);
const at = (r: number, c: number) => grid.cell(r, c);
const v = (r: number, c: number) => grid.vSide(r, c);
const h = (r: number, c: number) => grid.hSide(r, c);

const stroke = (...cells: number[]): GameAction => ({ type: "STROKE", cells });
const tap = (side: number): GameAction => ({ type: "TOGGLE_CROSS", side });
const rightClick = (side: number): GameAction => ({
  type: "TOGGLE_CROSS",
  side,
  overLine: true,
});
const undo: GameAction = { type: "UNDO" };
const redo: GameAction = { type: "REDO" };
const reset: GameAction = { type: "RESET" };
const check: GameAction = { type: "CHECK" };

/** The game after some actions, from the start of a puzzle or from `state`. */
function play(
  from: fixtures.Fixture | GameState,
  ...actions: GameAction[]
): GameState {
  const start =
    "marks" in from ? from : createInitialState(from.puzzle, from.solution);
  return actions.reduce(gameReducer, start);
}

const board = (state: GameState) => boardOf(state.marks);

it("starts a puzzle with nothing marked, not even its givens", () => {
  const state = play(walled4);
  expect(state.marks).toHaveLength(24);
  expect(board(state)).toEqual({ lines: [], crosses: [] });
  expect([state.history, state.undone, state.wrong.size]).toEqual([[], [], 0]);
  expect(state.completed).toBe(false);
});

describe("a puzzle that starts with a board", () => {
  const { puzzle, solution } = walled4;

  it("has its marks as far as they fit, and nothing to undo", () => {
    const state = createInitialState(puzzle, solution, {
      lines: [v(0, 0), puzzle.walls[0], 99],
      crosses: [h(0, 0), h(0, 1)],
    });
    expect(board(state)).toEqual({ lines: [v(0, 0)], crosses: [h(0, 0)] });
    expect([state.history, state.undone, state.completed]).toEqual([
      [],
      [],
      false,
    ]);
    expect(play(state, undo)).toBe(state);
    expect(board(play(state, reset))).toEqual({ lines: [], crosses: [] });
    expect(board(play(state, reset, undo))).toEqual(board(state));
  });

  it("is completed if the board is, until Reset opens it", () => {
    const { lines } = solution;
    const state = createInitialState(puzzle, solution, { lines, crosses: [] });
    expect(state.completed).toBe(true);
    expect(play(state, tap(v(0, 0)))).toBe(state);
    expect(play(state, reset).completed).toBe(false);
  });
});

describe("TOGGLE_CROSS", () => {
  const side = v(0, 0);
  const lineOn = play(comb4, stroke(at(0, 0), at(0, 1)));

  it("sets a cross and takes it away", () => {
    expect(board(play(comb4, tap(side))).crosses).toEqual([side]);
    expect(board(play(comb4, tap(side), tap(side))).crosses).toEqual([]);
    expect(board(play(comb4, rightClick(side))).crosses).toEqual([side]);
    expect(
      board(play(comb4, rightClick(side), rightClick(side))).crosses,
    ).toEqual([]);
  });

  it("takes a line away, or puts the cross in its place with overLine", () => {
    expect(board(play(lineOn, tap(side)))).toEqual({ lines: [], crosses: [] });
    expect(board(play(lineOn, rightClick(side)))).toEqual({
      lines: [],
      crosses: [side],
    });
  });

  it("marks no wall and no side of a black cell", () => {
    const start = play(walled4);
    // Two walls, sides of black cells, one between two of them, and no side.
    for (const given of [v(2, 0), v(3, 1), h(0, 1), v(1, 0), v(1, 1), 24, -1]) {
      expect(play(start, tap(given))).toBe(start);
      expect(play(start, rightClick(given))).toBe(start);
    }
  });
});

describe("the history", () => {
  const one = play(comb4, stroke(at(0, 0), at(0, 1), at(1, 1), at(2, 1)));
  const two = play(one, stroke(at(3, 0), at(3, 1), at(3, 2)));
  const three = play(two, tap(v(1, 1)));

  it("has one step for each action, a whole stroke included", () => {
    expect(board(three)).toEqual({
      lines: [v(0, 0), v(3, 0), v(3, 1), h(0, 1), h(1, 1)],
      crosses: [v(1, 1)],
    });
    expect(three.history).toHaveLength(3);
    expect(board(play(three, undo))).toEqual(board(two));
    expect(board(play(three, undo, undo))).toEqual(board(one));
    expect(board(play(three, undo, undo, undo)).lines).toEqual([]);
  });

  it("gives back with Redo what Undo took", () => {
    expect(board(play(three, undo, undo, redo))).toEqual(board(two));
    expect(play(three, undo, undo, undo, redo, redo, redo)).toEqual(three);
  });

  it("does nothing at either end", () => {
    const start = play(comb4);
    expect(play(start, undo)).toBe(start);
    expect(play(three, redo)).toBe(three);
  });

  it("forgets what was undone with the next change, and only then", () => {
    const undone = play(three, undo);
    expect(play(undone, tap(h(1, 2))).undone).toEqual([]);
    expect(play(undone, check).undone).toEqual(undone.undone);
    // A stroke along nothing is no change.
    expect(play(undone, stroke(at(0, 0)))).toBe(undone);
  });

  it("has no step for an action that changes nothing", () => {
    const start = play(walled4);
    for (const action of [
      stroke(at(2, 0), at(2, 1)), // into a wall
      reset,
      { type: "APPLY_HINT", marks: [] } as const,
    ]) {
      expect(play(start, action)).toBe(start);
    }
  });

  it("has no step and no mark for a stroke or a tap off the board", () => {
    const start = play(comb4);
    for (const action of [
      stroke(100, 101),
      stroke(-4, -3),
      stroke(at(3, 3), at(3, 3) + 1),
      tap(grid.nSides),
      { type: "APPLY_HINT", marks: [{ side: -1, mark: "line" }] } as const,
    ]) {
      expect(play(start, action)).toBe(start);
    }
    // What such a stroke does on the board counts.
    const [a, b] = [at(3, 2), at(3, 3)];
    const state = play(start, stroke(a, b, b + 4, b + 5));
    expect(state.marks).toHaveLength(grid.nSides);
    expect(board(state).lines).toEqual([v(3, 2)]);
  });

  it("holds more than a hundred steps", () => {
    const taps = Array.from({ length: 151 }, () => tap(v(0, 0)));
    const state = play(comb4, ...taps, ...taps.map(() => undo));
    expect(board(state).crosses).toEqual([]);
    expect(state.undone).toHaveLength(151);
  });

  it("has Reset as a step that can be undone", () => {
    const empty = play(three, reset);
    expect(board(empty)).toEqual({ lines: [], crosses: [] });
    expect(board(play(empty, undo))).toEqual(board(three));
    expect(board(play(empty, undo, redo))).toEqual(board(empty));
    expect(board(play(empty, undo, undo))).toEqual(board(two));
  });
});

describe("CHECK", () => {
  // The loop of comb4 crosses v(0, 0) and h(1, 3), but neither v(0, 1) nor
  // h(2, 1).
  const state = play(
    comb4,
    stroke(at(0, 0), at(0, 1), at(0, 2)), // a right line and a wrong one
    tap(h(1, 3)), // a wrong cross
    tap(h(2, 1)), // a right one
  );
  const checked = play(state, check);

  it("finds the lines and crosses that contradict the solution", () => {
    expect(state.wrong.size).toBe(0);
    expect([...checked.wrong].sort((a, b) => a - b)).toEqual([
      v(0, 1),
      h(1, 3),
    ]);
    expect(play(comb4, stroke(at(0, 0), at(0, 1)), check).wrong.size).toBe(0);
  });

  it("changes no mark and is no step of the history", () => {
    expect(checked.marks).toBe(state.marks);
    expect(checked.history).toBe(state.history);
  });

  it("gives the game itself when it finds what the last one found", () => {
    const start = play(comb4);
    expect(play(start, check)).toBe(start);
    expect(play(checked, check)).toBe(checked);
  });

  it("lets a mark go once it is put right, and finds a new one only when asked", () => {
    const put = play(checked, tap(v(0, 1)));
    expect([...put.wrong]).toEqual([h(1, 3)]);
    // Set again it is a new mark, like any other wrong one.
    const again = play(put, stroke(at(0, 1), at(0, 2)));
    expect([...again.wrong]).toEqual([h(1, 3)]);
    expect(play(again, check).wrong.size).toBe(2);
    // A stroke that passes over a wrong line and draws leaves it as it was.
    const passed = play(checked, stroke(at(0, 1), at(0, 2), at(0, 3)));
    expect([...passed.wrong].sort((a, b) => a - b)).toEqual([v(0, 1), h(1, 3)]);
  });
});

describe("APPLY_HINT", () => {
  it("puts its marks on the board as one step", () => {
    const start = play(comb4, stroke(at(0, 1), at(0, 2)), tap(h(0, 1)));
    const hinted = play(start, {
      type: "APPLY_HINT",
      marks: [
        { side: v(0, 0), mark: "line" },
        { side: h(0, 1), mark: "line" },
        { side: v(0, 1), mark: "cross" },
      ],
    });
    expect(board(hinted)).toEqual({
      lines: [v(0, 0), h(0, 1)],
      crosses: [v(0, 1)],
    });
    expect(play(hinted, undo).marks).toBe(start.marks);
  });

  it("marks no given", () => {
    const start = play(walled4);
    const marks = [{ side: v(2, 0), mark: "cross" }] as const;
    expect(play(start, { type: "APPLY_HINT", marks })).toBe(start);
  });

  it("can complete the loop", () => {
    const cells = tour(comb4.solution);
    const [a, b] = cells;
    const side = grid.sideBetween(a, b)!;
    const state = play(comb4, stroke(...cells.slice(1)));
    expect(state.completed).toBe(false);
    const marks = [{ side, mark: "line" }] as const;
    expect(play(state, { type: "APPLY_HINT", marks }).completed).toBe(true);
  });
});

describe("completed", () => {
  it.each(Object.entries(fixtures))(
    "comes with the loop of %s",
    (_, fixture) => {
      const path = tour(fixture.solution);
      const open = play(fixture, stroke(...path.slice(0, -1)));
      expect(open.completed).toBe(false);
      const done = play(open, stroke(...path.slice(-2)));
      expect(done.completed).toBe(true);
      expect(board(done).lines).toEqual(fixture.solution.lines);
    },
  );

  it("comes in one stroke too, and with crosses on the board", () => {
    const state = play(comb4, tap(v(0, 1)), stroke(...tour(comb4.solution)));
    expect([state.completed, board(state).crosses]).toEqual([true, [v(0, 1)]]);
  });

  it("does not come with another loop", () => {
    expect(play(comb4, stroke(...tour(otherLoop4))).completed).toBe(false);
  });

  it("ends the input until Undo or Reset opens the board", () => {
    const done = play(comb4, stroke(...tour(comb4.solution)));
    expect(play(done, tap(v(0, 1)))).toBe(done);
    expect(play(done, stroke(at(0, 0), at(0, 1)))).toBe(done);
    const marks = [{ side: v(0, 1), mark: "cross" }] as const;
    expect(play(done, { type: "APPLY_HINT", marks })).toBe(done);

    expect(play(done, undo).completed).toBe(false);
    expect(play(done, undo, redo).completed).toBe(true);
    expect(play(done, reset).completed).toBe(false);
    expect(play(done, reset, undo).completed).toBe(true);
  });
});
