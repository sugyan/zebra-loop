// @vitest-environment happy-dom
import { act } from "react";
import { createRoot } from "react-dom/client";
import { describe, expect, it, onTestFinished, vi } from "vitest";
import type { Line } from "../grid";
import { marksOn, puzzleOf } from "../test-boards";
import type { KeyOutcome } from "../utils/speech";
import { useBoardKeys, type BoardKeysOptions } from "./useBoardKeys";

/*
 * The waits for an arrow key, without the player around them: what C asks for,
 * and how it and X take turns. The tests of the player press the other keys.
 */

// Lets React know that the updates below are wrapped in act().
(
  globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }
).IS_REACT_ACT_ENVIRONMENT = true;

const [UP, RIGHT, DOWN, LEFT] = [
  "ArrowUp",
  "ArrowRight",
  "ArrowDown",
  "ArrowLeft",
];

function Board(options: BoardKeysOptions) {
  const { cell, waiting, onKeyDown } = useBoardKeys(options);
  return (
    <svg
      data-cell={cell}
      data-waiting={waiting || undefined}
      onKeyDown={onKeyDown}
    />
  );
}

/** A 4×4 board by key. What it was told to do is in `calls`. */
function open(splits = true) {
  const calls: [what: string, on: unknown][] = [];
  const said: (string | null)[] = [];
  const onSplit = vi.fn<(line: Line) => "split" | "ended" | "refused">(
    () => "split",
  );
  const container = document.createElement("div");
  document.body.append(container);
  const root = createRoot(container);
  onTestFinished(() => {
    act(() => root.unmount());
    container.remove();
  });
  const show = (splits: boolean) =>
    act(() =>
      root.render(
        <Board
          puzzle={puzzleOf(4)}
          marks={marksOn(4, {})}
          drawing={[]}
          disabled={false}
          onStroke={(cells) => calls.push(["stroke", cells])}
          onToggleCross={(side) => calls.push(["cross", side])}
          onRefused={(refusal) => calls.push(["refused", refusal])}
          onSplit={splits ? onSplit : null}
          onKey={(outcome: KeyOutcome | null) =>
            said.push(outcome && outcome.kind)
          }
        />,
      ),
    );
  show(splits);
  const svg = container.querySelector("svg")!;
  /** Presses a key; says whether the board took it. */
  const press = (key: string, init: KeyboardEventInit = {}) => {
    const event = new KeyboardEvent("keydown", {
      key,
      bubbles: true,
      cancelable: true,
      ...init,
    });
    act(() => {
      svg.dispatchEvent(event);
    });
    return event.defaultPrevented;
  };
  return {
    calls,
    said,
    onSplit,
    show,
    press,
    keys: (...names: string[]) => names.map((name) => press(name)),
    last: () => said.at(-1),
    cell: () => Number(svg.dataset.cell),
    waits: () => svg.dataset.waiting !== undefined,
    /** What the board waits for: `"cross"`, `"split"` or nothing. */
    waitsFor: () => svg.dataset.waiting,
  };
}

describe("C", () => {
  it("waits for an arrow key, which names the grid line on that side", () => {
    const { calls, onSplit, keys, last, cell, waits, waitsFor } = open();
    keys(RIGHT, DOWN, DOWN);
    expect(cell()).toBe(9);
    for (const [arrow, line] of [
      [UP, { vertical: false, index: 2 }],
      [RIGHT, { vertical: true, index: 2 }],
      [DOWN, { vertical: false, index: 3 }],
      [LEFT, { vertical: true, index: 1 }],
    ] as const) {
      onSplit.mockClear();
      expect(keys("c")).toEqual([true]);
      expect([waits(), last()]).toEqual([true, "splitWaits"]);
      expect(waitsFor()).toBe("split");
      expect(onSplit).not.toHaveBeenCalled();
      expect(keys(arrow)).toEqual([true]);
      expect(onSplit.mock.calls).toEqual([[line]]);
      // The status line says the rest.
      expect([waits(), last(), cell()]).toEqual([false, null, 9]);
    }
    expect(calls).toEqual([]);
    // The next arrow key moves again.
    keys(UP);
    expect(cell()).toBe(5);
  });

  it("says what the keys have ended, and what cannot be split", () => {
    const { onSplit, keys, last } = open();
    onSplit.mockReturnValueOnce("ended");
    keys("c", RIGHT);
    expect(last()).toBe("splitEnded");
    onSplit.mockReturnValueOnce("refused");
    keys("c", RIGHT);
    expect(last()).toBe("noSplit");
  });

  it("finds no grid line at the edge of the board, and ends", () => {
    const { onSplit, keys, last, waits, cell } = open();
    for (const arrow of [UP, LEFT]) {
      keys("c", arrow);
      expect([last(), waits(), cell()]).toEqual(["noCell", false, 0]);
    }
    expect(onSplit).not.toHaveBeenCalled();
  });

  it("goes with Shift and Caps Lock, also held on to the arrow key", () => {
    const { calls, onSplit, press, cell } = open();
    press("C", { shiftKey: true });
    press(RIGHT, { shiftKey: true });
    expect(onSplit.mock.calls).toEqual([[{ vertical: true, index: 1 }]]);
    expect([calls, cell()]).toEqual([[], 0]);
  });

  it.each<[string, KeyboardEventInit, boolean]>([
    ["c", {}, true],
    ["Escape", {}, true],
    ["a", {}, false],
    ["Tab", {}, false],
    ["Control", { ctrlKey: true }, false],
    ["c", { ctrlKey: true }, false],
  ])("stops waiting for any other key: %j %j", (name, init, taken) => {
    const { onSplit, press, keys, last, waits, cell } = open();
    keys("c");
    expect(press(name, init)).toBe(taken);
    expect([waits(), last()]).toEqual([false, "splitCancelled"]);
    keys(RIGHT);
    expect(cell()).toBe(1);
    expect(onSplit).not.toHaveBeenCalled();
  });

  it("takes over from X, and X from it", () => {
    const { calls, said, onSplit, keys, waits } = open();
    keys("c", "x");
    expect([waits(), said]).toEqual([true, ["splitWaits", "crossWaits"]]);
    keys(RIGHT);
    expect(calls).toEqual([["cross", 0]]);
    expect(onSplit).not.toHaveBeenCalled();
    said.length = 0;
    keys("x", "c");
    expect([waits(), said]).toEqual([true, ["crossWaits", "splitWaits"]]);
    keys(RIGHT);
    expect(calls).toHaveLength(1);
    expect(onSplit).toHaveBeenCalledTimes(1);
  });

  it("is one key for as long as it is down, and so is the arrow key", () => {
    const { said, onSplit, press, keys, waits, cell } = open();
    keys("c");
    expect(press("c", { repeat: true })).toBe(true);
    expect([waits(), said]).toEqual([true, ["splitWaits"]]);
    keys(RIGHT);
    expect(press(RIGHT, { repeat: true })).toBe(true);
    expect([onSplit.mock.calls.length, cell()]).toEqual([1, 0]);
    keys(RIGHT);
    expect(cell()).toBe(1);
  });

  it("is left to the browser with Ctrl, Alt or Cmd", () => {
    const { said, press, waits } = open();
    for (const held of ["ctrlKey", "altKey", "metaKey"]) {
      expect(press("c", { [held]: true })).toBe(false);
    }
    expect([waits(), said]).toEqual([false, []]);
  });

  it("is no key of the board where nothing is split", () => {
    const { calls, said, press, keys, last, waits, show } = open(false);
    expect(keys("c", "C")).toEqual([false, false]);
    expect(press("c", { repeat: true })).toBe(false);
    expect([waits(), said]).toEqual([false, []]);
    // To X it is any other key.
    expect(keys("x", "c")).toEqual([true, false]);
    expect([waits(), last()]).toEqual([false, "crossCancelled"]);
    // A wait does not outlast the split that it is for.
    show(true);
    keys("c");
    expect(waits()).toBe(true);
    show(false);
    expect(waits()).toBe(false);
    show(true);
    expect(waits()).toBe(false);
    expect(calls).toEqual([]);
  });
});
