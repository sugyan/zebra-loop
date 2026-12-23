// @vitest-environment happy-dom
import { act } from "react";
import { createRoot } from "react-dom/client";
import { describe, expect, it, onTestFinished, vi } from "vitest";
import * as fixtures from "./fixtures";
// From the entry of the package, as a host has them.
import {
  Player,
  boardOf,
  createInitialState,
  decodePuzzle,
  encodePuzzle,
  gameReducer,
  marksOf,
  type Board,
  type Puzzle,
  type ZebraLoopEngine,
} from "./index";
import { comb4, puzzleOf, tour } from "./test-boards";

/*
 * What the package hands out in the wire format has one text only: the ids are
 * ascending, each is there once, and the keys have their order. A host may
 * compare the texts.
 */

// Lets React know that the updates below are wrapped in act().
(
  globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }
).IS_REACT_ACT_ENVIRONMENT = true;

const ascending = (ids: readonly number[]) =>
  ids.every((id, i) => i === 0 || ids[i - 1] < id);

describe("the text of a board", () => {
  it("does not depend on the order in which its ids came", () => {
    const board = { crosses: [23, 8, 8, 10], lines: [12, 0, 3, 0] };
    expect(JSON.stringify(boardOf(marksOf(comb4.puzzle, board)))).toBe(
      '{"lines":[0,3,12],"crosses":[8,10,23]}',
    );
  });

  it.each(Object.entries(fixtures))(
    "has the lines of the solution once %s is completed, whichever way it was drawn",
    (_, { puzzle, solution }) => {
      const around = tour(solution);
      const start = createInitialState(puzzle, solution);
      for (const cells of [around, around.toReversed()]) {
        const { completed, marks } = gameReducer(start, {
          type: "STROKE",
          cells,
        });
        expect(completed).toBe(true);
        const { lines } = boardOf(marks);
        expect(JSON.stringify({ n: puzzle.n, lines })).toBe(
          JSON.stringify(solution),
        );
      }
    },
  );

  it("is the same in what the player hands to the host and to the engine", () => {
    const boards: Board[] = [];
    const requestHint = vi.fn<ZebraLoopEngine["requestHint"]>(() =>
      Promise.resolve(null),
    );
    const engine: ZebraLoopEngine = {
      generatePuzzle: () => Promise.reject(new Error("not used")),
      requestHint,
      randomSeed: () => 0n,
    };
    const container = document.createElement("div");
    const root = createRoot(container);
    onTestFinished(() => act(() => root.unmount()));
    act(() =>
      root.render(
        <Player
          {...comb4}
          engine={engine}
          lang="en"
          initialBoard={{ lines: [23, 5], crosses: [20, 7] }}
          onBoardChange={(board) => boards.push(board)}
        />,
      ),
    );
    const press = (key: string, shiftKey = false) =>
      act(() => {
        container
          .querySelector(".zebra-playable")!
          .dispatchEvent(
            new KeyboardEvent("keydown", { key, shiftKey, bubbles: true }),
          );
      });
    press("ArrowRight", true);
    press("x");
    press("ArrowDown");
    expect(boards.map((board) => JSON.stringify(board))).toEqual([
      '{"lines":[0,5,23],"crosses":[7,20]}',
      '{"lines":[0,5,23],"crosses":[7,13,20]}',
    ]);
    act(() =>
      [...container.querySelectorAll("button")]
        .find((button) => button.textContent === "Hint")!
        .click(),
    );
    expect(requestHint.mock.calls[0][2]).toEqual(boards[1]);
    expect(JSON.stringify(requestHint.mock.calls[0][2])).toBe(
      JSON.stringify(boards[1]),
    );
  });
});

describe("the ids of a puzzle and of a solution", () => {
  it.each(Object.entries(fixtures))(
    "are ascending in %s",
    (_, { puzzle, solution }) => {
      for (const ids of [puzzle.black, puzzle.walls, solution.lines]) {
        expect(ids).toSatisfy(ascending);
      }
      expect(JSON.stringify(decodePuzzle(encodePuzzle(puzzle)))).toBe(
        JSON.stringify(puzzle),
      );
    },
  );

  it("are ascending in a puzzle from the compact form", () => {
    const mixed: Puzzle = puzzleOf(4, { black: [9, 3], walls: [20, 4] });
    expect(JSON.stringify(decodePuzzle(encodePuzzle(mixed)))).toBe(
      '{"n":4,"black":[3,9],"walls":[4,20],"vertical":[null,null,null],"horizontal":[null,null,null]}',
    );
  });
});
