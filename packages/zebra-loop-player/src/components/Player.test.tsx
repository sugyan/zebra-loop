// @vitest-environment happy-dom
import { Activity, StrictMode, act, type ReactNode } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, describe, expect, it, onTestFinished, vi } from "vitest";
import type { Hint } from "../engine/hint";
import type { ZebraLoopEngine } from "../engine/types";
import { black8, easy8, tutorial6, type Fixture } from "../fixtures";
import { Grid } from "../grid";
// From the entry of the package, as a host replays a play.
import {
  boardOf,
  createInitialState,
  gameReducer,
  type GameAction,
} from "../index";
import { MESSAGES } from "../messages";
import type { Puzzle } from "../types";
import { comb4, otherLoop4, puzzleOf, tour, walled4 } from "../test-boards";
import { Player, type PlayerProps } from "./Player";

// Lets React know that the updates below are wrapped in act().
(
  globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }
).IS_REACT_ACT_ENVIRONMENT = true;

const engine: ZebraLoopEngine = {
  generatePuzzle: () => Promise.reject(new Error("not used")),
  requestHint: () => Promise.reject(new Error("not used")),
  randomSeed: () => 0n,
};

it("shows the puzzle between its header and its controls, not the solution", () => {
  const container = document.createElement("div");
  const root = createRoot(container);
  onTestFinished(() => act(() => root.unmount()));
  act(() => root.render(<Player {...easy8} engine={engine} />));

  const [header, board, controls] =
    container.querySelector(".zebra-layout")!.children;
  expect(header.getAttribute("data-slot")).toBe("header");
  expect(board.querySelectorAll("[data-cell]")).toHaveLength(64);
  expect(board.querySelectorAll("[data-layer=marks] [data-side]")).toHaveLength(
    0,
  );
  expect(controls.getAttribute("data-slot")).toBe("controls");
});

it("has the lines of the host at its top and at its end", () => {
  const slots = () =>
    [...find(".zebra-layout").children].map(
      (part) => part.getAttribute("data-slot") ?? "board",
    );
  open(comb4);
  expect(slots()).toEqual(["header", "board", "controls"]);
  open(comb4, { notice: <p>from a list</p>, footer: <p>no. 7</p> });
  expect(slots()).toEqual(["notice", "header", "board", "controls", "footer"]);
  expect(find("[data-slot=notice]").textContent).toBe("from a list");
  expect(find("[data-slot=footer]").textContent).toBe("no. 7");
});

let container: HTMLDivElement;
let root: Root | null = null;

function render(node: ReactNode) {
  if (!root) {
    container = document.createElement("div");
    document.body.appendChild(container);
    root = createRoot(container);
  }
  act(() => root!.render(node));
}

afterEach(() => {
  act(() => root?.unmount());
  root = null;
  container?.remove();
  vi.useRealTimers();
  cellPx = 40;
});

/** Shows a puzzle, in English unless the props say otherwise. */
function open(fixture: Fixture, props: Partial<PlayerProps> = {}) {
  render(<Player {...fixture} engine={engine} lang="en" {...props} />);
}

const find = <E extends Element>(selector: string) =>
  container.querySelector<E>(selector)!;
const sides = (selector: string) =>
  [...container.querySelectorAll(selector)]
    .map((element) => Number(element.getAttribute("data-side")))
    .sort((a, b) => a - b);
const lines = () => sides(".zebra-segment");
const crosses = () => sides(".zebra-cross:not(.zebra-auto)");
const solved = () => find(".zebra-board").hasAttribute("data-solved");
/** What the status line says, and the line about what is red. */
const status = () =>
  [...container.querySelectorAll("[role=status]")].map(
    (line) => line.textContent,
  );
const HELP =
  "Drag to draw, drag back to shorten. Click (tap) between two cells for an ×. Click a line or an × to erase it, or drag along the line again.";

const buttons = () =>
  [...container.querySelectorAll("button")].map(
    (button) => button.getAttribute("aria-label") ?? button.textContent,
  );
function button(name: string): HTMLButtonElement {
  const found = [...container.querySelectorAll("button")].find(
    (b) => (b.getAttribute("aria-label") ?? b.textContent) === name,
  );
  if (!found) throw new Error(`no "${name}" button`);
  return found;
}
const press = (name: string) => act(() => button(name).click());
/** The dialog that asks something; `null` while there is none. */
const question = () => find<HTMLDialogElement>("dialog[open]");
/** Presses a button of the dialog. */
function answer(name: string) {
  const found = [...question().querySelectorAll("button")].find(
    (b) => b.textContent === name,
  );
  if (!found) throw new Error(`no "${name}" in the dialog`);
  act(() => found.click());
}
function reset() {
  press("Reset");
  answer("Reset");
}
const disabled = (...names: string[]) =>
  names.map((name) => button(name).disabled);

type At = readonly [x: number, y: number];

/**
 * Sends a pointer event to the board. The place is given in cells from the top
 * left corner of the board, whose cells are `cellPx` wide on the screen.
 */
let cellPx = 40;
function pointer(
  type: "down" | "move" | "up" | "cancel",
  [x, y]: At,
  init: PointerEventInit = {},
  through: At[] = [],
) {
  const svg = find<SVGSVGElement>(".zebra-board");
  const [left, top, width, height] = svg
    .getAttribute("viewBox")!
    .split(" ")
    .map((value) => (Number(value) * cellPx) / 100);
  svg.getBoundingClientRect = () => new DOMRect(70, 30, width, height);
  const place = ([x, y]: At) => ({
    clientX: 70 - left + x * cellPx,
    clientY: 30 - top + y * cellPx,
  });
  const event = new PointerEvent(`pointer${type}`, {
    bubbles: true,
    pointerId: 1,
    pointerType: "touch",
    ...place([x, y]),
    ...init,
  });
  if (through.length > 0) {
    event.getCoalescedEvents = () =>
      through.map((at) => new PointerEvent("pointermove", place(at)));
  }
  act(() => {
    find(".zebra-touch").dispatchEvent(event);
  });
}

const centre = (n: number, cell: number): At => {
  const [r, c] = new Grid(n).cellRC(cell);
  return [c + 0.5, r + 0.5];
};
const middle = (n: number, side: number): At => {
  const [a, b] = new Grid(n).sideCells(side).map((cell) => centre(n, cell));
  return [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2];
};

/** A stroke through the centres of cells of the 4×4 board, or of another. */
function drag(cells: number[], n = 4) {
  pointer("down", centre(n, cells[0]));
  for (const cell of cells.slice(1)) pointer("move", centre(n, cell));
  pointer("up", centre(n, cells[cells.length - 1]));
}
function tapAt(at: At, init?: PointerEventInit) {
  pointer("down", at, init);
  pointer("up", at, init);
}
const tap = (side: number, n = 4) => tapAt(middle(n, side));
const rightClick = (side: number) =>
  tapAt(middle(4, side), { button: 2, pointerType: "mouse" });

const grid = new Grid(4);
const at = (r: number, c: number) => grid.cell(r, c);
const v = (r: number, c: number) => grid.vSide(r, c);
const h = (r: number, c: number) => grid.hSide(r, c);

describe("the pointer", () => {
  it("draws along the cells it passes, and shows the line while it is down", () => {
    const onAction = vi.fn();
    open(comb4, { onAction });
    pointer("down", centre(4, 0));
    pointer("move", centre(4, 1));
    expect(lines()).toEqual([v(0, 0)]);
    pointer("move", centre(4, 5));
    expect(lines()).toEqual([v(0, 0), h(0, 1)]);
    expect(onAction).not.toHaveBeenCalled();
    pointer("up", centre(4, 5));
    expect(lines()).toEqual([v(0, 0), h(0, 1)]);
    expect(onAction.mock.calls).toEqual([
      [{ type: "STROKE", cells: [0, 1, 5] }],
    ]);
  });

  it("erases back along a line, and gives the line back when it turns off it", () => {
    open(comb4);
    drag([4, 5, 6]);
    pointer("down", centre(4, 4));
    pointer("move", centre(4, 5));
    expect(lines()).toEqual([v(1, 1)]);
    pointer("move", centre(4, 6));
    expect(lines()).toEqual([]);
    pointer("move", centre(4, 7));
    expect(lines()).toEqual([v(1, 0), v(1, 1), v(1, 2)]);
    pointer("up", centre(4, 7));
    press("Undo");
    expect(lines()).toEqual([v(1, 0), v(1, 1)]);
  });

  it("takes back the last steps when it goes back, and may go on from there", () => {
    const onAction = vi.fn();
    open(comb4, { onAction });
    pointer("down", centre(4, 0));
    pointer("move", centre(4, 3));
    pointer("move", centre(4, 2));
    expect(lines()).toEqual([v(0, 0), v(0, 1)]);
    pointer("move", centre(4, 10));
    expect(lines()).toEqual([v(0, 0), v(0, 1), h(0, 2), h(1, 2)]);
    // Over several cells in one move.
    pointer("move", centre(4, 2));
    pointer("move", centre(4, 1));
    pointer("move", centre(4, 5));
    pointer("up", centre(4, 5));
    expect(lines()).toEqual([v(0, 0), h(0, 1)]);
    expect(onAction.mock.calls).toEqual([
      [{ type: "STROKE", cells: [0, 1, 5] }],
    ]);
    press("Undo");
    expect(lines()).toEqual([]);
  });

  it("takes back what it erases in the same way", () => {
    const onAction = vi.fn();
    open(comb4, { onAction });
    drag([4, 5, 6, 7]);
    pointer("down", centre(4, 4));
    pointer("move", centre(4, 7));
    expect(lines()).toEqual([]);
    pointer("move", centre(4, 5));
    expect(lines()).toEqual([v(1, 1), v(1, 2)]);
    pointer("up", centre(4, 5));
    expect(lines()).toEqual([v(1, 1), v(1, 2)]);
    expect(onAction).toHaveBeenLastCalledWith({
      type: "STROKE",
      cells: [4, 5],
    });
  });

  it("does nothing when it goes back to where it began", () => {
    const onAction = vi.fn();
    open(comb4, { onAction });
    // It begins on a side, where a tap would set a cross.
    const start: At = [0.95, 0.5];
    pointer("down", start);
    pointer("move", centre(4, 2));
    expect(lines()).toEqual([v(0, 0), v(0, 1)]);
    pointer("move", start);
    pointer("move", centre(4, 0));
    expect([lines(), disabled("Undo")]).toEqual([[], [true]]);
    pointer("up", start);
    expect([lines(), crosses(), disabled("Undo")]).toEqual([[], [], [true]]);
    expect(onAction).not.toHaveBeenCalled();
  });

  it("takes back only a step to the cell before, so that it can close a loop", () => {
    const onAction = vi.fn();
    open(comb4, { onAction });
    const square = [v(0, 0), v(1, 0), h(0, 0), h(0, 1)];
    pointer("down", centre(4, 0));
    for (const cell of [1, 5, 4, 0]) pointer("move", centre(4, cell));
    expect(lines()).toEqual(square);
    // Round again, over a side that the path has passed before.
    pointer("move", centre(4, 1));
    expect(lines()).toEqual(square);
    pointer("move", centre(4, 0));
    pointer("move", centre(4, 4));
    expect(lines()).toEqual([v(0, 0), v(1, 0), h(0, 1)]);
    pointer("move", centre(4, 0));
    pointer("up", centre(4, 0));
    expect(onAction.mock.calls).toEqual([
      [{ type: "STROKE", cells: [0, 1, 5, 4, 0] }],
    ]);
  });

  it("draws every side on its way when it jumps, along the way it was moved", () => {
    const onAction = vi.fn();
    open(comb4, { onAction });
    pointer("down", centre(4, 0));
    pointer("move", centre(4, 3));
    // One event for a way round the corner.
    pointer("move", centre(4, 14), {}, [centre(4, 15), centre(4, 14)]);
    pointer("up", centre(4, 14));
    expect(onAction.mock.calls[0][0].cells).toEqual([
      0, 1, 2, 3, 7, 11, 15, 14,
    ]);
  });

  it("does not leave its row for a wobble along the border", () => {
    open(comb4);
    pointer("down", centre(4, 4));
    pointer("move", [1.5, 1.95]);
    pointer("move", [2.5, 2.05]);
    pointer("up", [2.5, 2.05]);
    expect(lines()).toEqual([v(1, 0), v(1, 1)]);
  });

  it("stops at the frame when it leaves the board, and may start a little outside", () => {
    open(comb4);
    pointer("down", [-0.3, 0.5]);
    pointer("move", [1.5, -3]);
    pointer("move", [9, 0.5]);
    pointer("up", [9, 0.5]);
    expect(lines()).toEqual([v(0, 0), v(0, 1), v(0, 2)]);
    reset();
    pointer("down", [-0.41, 0.5]);
    pointer("move", centre(4, 1));
    pointer("up", centre(4, 1));
    expect(lines()).toEqual([]);
    pointer("down", [4.39, 0.5]);
    pointer("move", centre(4, 2));
    pointer("up", centre(4, 2));
    expect(lines()).toEqual([v(0, 2)]);
  });

  it("steps on once it is 0.6 cells from the centre of its cell", () => {
    open(comb4);
    pointer("down", centre(4, 5));
    for (const [x, y, side] of [
      [1, 0, v(1, 1)],
      [0, 1, h(1, 1)],
      [-1, 0, v(1, 0)],
      [0, -1, h(0, 1)],
    ]) {
      const off = (by: number): At => [1.5 + x * by, 1.5 + y * by];
      pointer("move", off(0.59));
      expect(lines()).toEqual([]);
      pointer("move", off(0.61));
      expect(lines()).toEqual([side]);
      // As far from the next centre before it goes back.
      pointer("move", off(0.41));
      expect(lines()).toEqual([side]);
      pointer("move", off(0.39));
      expect(lines()).toEqual([]);
    }
  });

  it.each([
    { cell: 12, slop: 5 },
    { cell: 30, slop: 7.5 },
    { cell: 80, slop: 10 },
  ])(
    "drags once it has moved $slop px where a cell is $cell px wide",
    ({ cell, slop }) => {
      cellPx = cell;
      open(comb4);
      const press = (px: number) => {
        const [x, y] = middle(4, v(1, 1));
        const slipped: At = [x, y + px / cell];
        pointer("down", [x, y]);
        pointer("move", slipped);
        pointer("up", slipped);
      };
      // A drag that does not leave its cell marks nothing.
      press(slop + 0.5);
      expect(crosses()).toEqual([]);
      press(slop - 0.5);
      expect(crosses()).toEqual([v(1, 1)]);
    },
  );

  it("is followed outside the board while it draws", () => {
    open(comb4);
    const capture = vi.fn();
    find(".zebra-board").setPointerCapture = capture;
    rightClick(v(0, 0));
    expect(capture).not.toHaveBeenCalled();
    pointer("down", centre(4, 0), { pointerId: 7 });
    expect(capture.mock.calls).toEqual([[7]]);
  });

  it("taps where it went down, though it slips to another side", () => {
    open(comb4);
    pointer("down", [2.08, 1.2]);
    pointer("move", [2.2, 1.08]);
    pointer("up", [2.2, 1.08]);
    expect(crosses()).toEqual([v(1, 1)]);
  });

  it("finds the nearest side with a right-click near the middle of a cell", () => {
    open(comb4);
    const nearMiddle: At = [1.5, 1.45];
    tapAt(nearMiddle);
    expect(crosses()).toEqual([]);
    tapAt(nearMiddle, { button: 2, pointerType: "mouse" });
    expect(crosses()).toEqual([h(0, 1)]);
  });

  it("sets a cross with a tap on a side and takes it away again", () => {
    const onAction = vi.fn();
    open(comb4, { onAction });
    tap(v(1, 1));
    expect(crosses()).toEqual([v(1, 1)]);
    // Off the middle by a quarter of a cell, and it slips a little.
    const [x, y] = middle(4, h(1, 2));
    pointer("down", [x + 0.2, y - 0.25]);
    pointer("move", [x + 0.2, y - 0.1]);
    pointer("up", [x + 0.2, y - 0.1]);
    expect(crosses()).toEqual([v(1, 1), h(1, 2)]);
    tap(v(1, 1));
    expect(crosses()).toEqual([h(1, 2)]);
    expect(onAction.mock.calls.map(([action]) => action)).toEqual([
      { type: "TOGGLE_CROSS", side: v(1, 1) },
      { type: "TOGGLE_CROSS", side: h(1, 2) },
      { type: "TOGGLE_CROSS", side: v(1, 1) },
    ]);
  });

  it("does nothing with a tap in a cell, on a grid point or on a given", () => {
    const onAction = vi.fn();
    open(walled4, { onAction });
    tapAt(centre(4, 9));
    tapAt([3.03, 3.02]);
    for (const side of walled4.puzzle.walls) tap(side);
    tap(h(0, 1));
    rightClick(v(2, 0));
    rightClick(h(0, 1));
    expect(crosses()).toEqual([]);
    expect(onAction).not.toHaveBeenCalled();
  });

  it("takes a line away with a tap, and puts a cross there with a right-click", () => {
    open(comb4);
    drag([0, 1]);
    tap(v(0, 0));
    expect([lines(), crosses()]).toEqual([[], []]);
    drag([0, 1]);
    rightClick(v(0, 0));
    expect([lines(), crosses()]).toEqual([[], [v(0, 0)]]);
    rightClick(v(0, 0));
    expect(crosses()).toEqual([]);
    // The middle button has no meaning.
    tapAt(middle(4, v(0, 0)), { button: 1, pointerType: "mouse" });
    expect(crosses()).toEqual([]);
  });

  it("is a right-click with the Ctrl key held", () => {
    const onAction = vi.fn();
    open(comb4, { onAction });
    drag([0, 1]);
    const ctrl = { ctrlKey: true, pointerType: "mouse" };
    tapAt(middle(4, v(0, 0)), ctrl);
    expect([lines(), crosses()]).toEqual([[], [v(0, 0)]]);
    expect(onAction).toHaveBeenLastCalledWith({
      type: "TOGGLE_CROSS",
      side: v(0, 0),
      overLine: true,
    });
    // It draws no more than the right button does.
    pointer("down", centre(4, 8), ctrl);
    pointer("move", centre(4, 10), ctrl);
    pointer("up", centre(4, 10), ctrl);
    expect(lines()).toEqual([]);
  });

  it("is one at a time: a hand beside the pen or the mouse is ignored", () => {
    for (const pointerType of ["pen", "mouse"]) {
      open(comb4);
      pointer("down", centre(4, 0), { pointerType });
      pointer("move", centre(4, 1), { pointerType });
      const other = { pointerId: 2 };
      pointer("down", middle(4, v(2, 1)), other);
      pointer("down", middle(4, v(3, 1)), { pointerId: 3 });
      pointer("move", centre(4, 8), other);
      pointer("up", middle(4, v(2, 1)), other);
      pointer("up", middle(4, v(3, 1)), { pointerId: 3 });
      pointer("move", centre(4, 2), { pointerType });
      pointer("up", centre(4, 2), { pointerType });
      expect([lines(), crosses()]).toEqual([[v(0, 0), v(0, 1)], []]);
      reset();
    }
  });

  it("ends its stroke for a second finger, and the two of them mark nothing", () => {
    const onAction = vi.fn();
    open(comb4, { onAction });
    const second = { pointerId: 2 };
    pointer("down", centre(4, 0));
    pointer("move", centre(4, 1));
    pointer("down", middle(4, v(2, 1)), second);
    expect(onAction.mock.calls).toEqual([[{ type: "STROKE", cells: [0, 1] }]]);
    pointer("move", centre(4, 2));
    pointer("move", centre(4, 8), second);
    pointer("up", centre(4, 8), second);
    // Neither does one that comes while the first is still there.
    pointer("down", middle(4, v(2, 1)), second);
    pointer("up", middle(4, v(2, 1)), second);
    pointer("up", centre(4, 2));
    // Two that come down together are no tap.
    pointer("down", middle(4, v(2, 1)));
    pointer("down", middle(4, v(2, 0)), second);
    pointer("up", middle(4, v(2, 1)));
    pointer("up", middle(4, v(2, 0)), second);
    expect([lines(), crosses()]).toEqual([[v(0, 0)], []]);
    expect(onAction).toHaveBeenCalledTimes(1);
    drag([12, 13]);
    expect(lines()).toEqual([v(0, 0), v(3, 0)]);
    press("Undo");
    press("Undo");
    expect([lines(), disabled("Undo")]).toEqual([[], [true]]);
  });

  it("draws again after the end of another finger was missed", () => {
    open(comb4);
    pointer("down", centre(4, 0));
    pointer("down", centre(4, 9), { pointerId: 2 });
    pointer("up", centre(4, 0));
    // The only finger on the screen, says the browser.
    const next = { pointerId: 3, isPrimary: true };
    pointer("down", centre(4, 12), next);
    pointer("move", centre(4, 13), next);
    pointer("up", centre(4, 13), next);
    expect(lines()).toEqual([v(3, 0)]);
  });

  it("that the browser takes away leaves its stroke, but is no tap", () => {
    const onAction = vi.fn();
    open(comb4, { onAction });
    pointer("down", centre(4, 0));
    pointer("move", centre(4, 1));
    pointer("cancel", [0, 0]);
    expect(lines()).toEqual([v(0, 0)]);
    expect(onAction.mock.calls).toEqual([[{ type: "STROKE", cells: [0, 1] }]]);
    pointer("down", middle(4, v(2, 1)));
    pointer("cancel", [0, 0]);
    expect(crosses()).toEqual([]);
  });

  it("that is taken away for a pinch leaves one step, and the next draws", () => {
    open(comb4);
    const second = { pointerId: 2 };
    pointer("down", centre(4, 0));
    pointer("move", centre(4, 1));
    pointer("down", middle(4, v(3, 2)), second);
    pointer("cancel", [0, 0]);
    pointer("cancel", [0, 0], second);
    expect([lines(), crosses()]).toEqual([[v(0, 0)], []]);
    drag([12, 13]);
    expect(lines()).toEqual([v(0, 0), v(3, 0)]);
    press("Undo");
    press("Undo");
    expect([lines(), disabled("Undo")]).toEqual([[], [true]]);
  });

  it("whose end the board did not hear of can draw again", () => {
    open(comb4);
    pointer("down", centre(4, 0));
    pointer("move", centre(4, 1));
    drag([12, 13]);
    expect(lines()).toEqual([v(0, 0), v(3, 0)]);
  });

  it("lights up the wall or the black cell that refuses its stroke, for a moment", () => {
    vi.useFakeTimers();
    open(walled4);
    const lit = () =>
      [...container.querySelectorAll(".zebra-refused")].map((node) =>
        node.hasAttribute("data-side")
          ? `side ${node.getAttribute("data-side")}`
          : `cell ${node.getAttribute("data-cell")}`,
      );
    drag([0, 1]);
    expect(lit()).toEqual([]);
    drag([at(2, 0), at(2, 1), at(2, 2)]);
    expect(lines()).toEqual([v(0, 0), v(2, 1)]);
    expect(lit()).toEqual([`side ${v(2, 0)}`]);
    act(() => vi.advanceTimersByTime(300));
    // Into a black cell, through the one beside it and out: each once.
    drag([at(0, 1), at(1, 1), at(1, 2), at(0, 2)]);
    drag([at(2, 1), at(2, 0)]);
    expect(lit()).toEqual([
      `side ${v(2, 0)}`,
      `cell ${at(1, 1)}`,
      `cell ${at(1, 2)}`,
    ]);
    act(() => vi.advanceTimersByTime(400));
    expect(lit()).toHaveLength(2);
    act(() => vi.advanceTimersByTime(300));
    expect(lit()).toEqual([]);
    // A step over a wall that is taken back is refused only once.
    pointer("down", centre(4, at(2, 0)));
    pointer("move", centre(4, at(2, 1)));
    act(() => vi.advanceTimersByTime(700));
    pointer("move", centre(4, at(2, 0)));
    pointer("up", centre(4, at(2, 0)));
    expect(lit()).toEqual([]);
    // Out of a black cell that the stroke began in.
    drag([at(1, 1), at(2, 1)]);
    expect(lit()).toEqual([`cell ${at(1, 1)}`]);
    expect(lines()).toEqual([v(0, 0), v(2, 1)]);
  });

  it("ends its stroke when the loop is complete, whatever it does after that", () => {
    const onComplete = vi.fn();
    open(comb4, { onComplete });
    const path = tour(comb4.solution);
    pointer("down", centre(4, path[0]));
    for (const cell of path.slice(1)) pointer("move", centre(4, cell));
    expect(solved()).toBe(true);
    pointer("move", centre(4, 2));
    pointer("up", centre(4, 2));
    expect(lines()).toEqual(comb4.solution.lines);
    expect(onComplete).toHaveBeenCalledTimes(1);
  });
});

describe("a completed puzzle", () => {
  const solve = (fixture: Fixture) =>
    drag(tour(fixture.solution), fixture.puzzle.n);

  it("shows the loop alone, says so and takes no input", () => {
    const onAction = vi.fn();
    open(tutorial6, { onAction });
    tap(5, 6);
    solve(tutorial6);
    expect(solved()).toBe(true);
    expect(container.querySelectorAll(".zebra-cross")).toHaveLength(0);
    expect(status()).toEqual(["Solved!", ""]);
    expect(disabled("Undo", "Reset", "Check", "Hint")).toEqual([
      false,
      false,
      true,
      true,
    ]);
    const actions = onAction.mock.calls.length;
    drag([0, 1], 6);
    tap(5, 6);
    rightClick(5);
    expect(onAction).toHaveBeenCalledTimes(actions);
    expect(lines()).toEqual(tutorial6.solution.lines);
  });

  it("opens with Undo, and is reported again when it is completed again", () => {
    const onComplete = vi.fn();
    open(comb4, { onComplete });
    expect(onComplete).not.toHaveBeenCalled();
    solve(comb4);
    expect(onComplete).toHaveBeenCalledTimes(1);
    press("Undo");
    expect([solved(), lines()]).toEqual([false, []]);
    press("Redo");
    expect(solved()).toBe(true);
    expect(onComplete).toHaveBeenCalledTimes(2);
  });

  it("is reported once under StrictMode, and not again by an <Activity>", () => {
    const onComplete = vi.fn();
    const tree = (mode: "visible" | "hidden") => (
      <StrictMode>
        <Activity mode={mode}>
          <Player {...comb4} engine={engine} onComplete={onComplete} />
        </Activity>
      </StrictMode>
    );
    render(tree("visible"));
    solve(comb4);
    expect(onComplete).toHaveBeenCalledTimes(1);
    render(tree("hidden"));
    render(tree("visible"));
    expect(solved()).toBe(true);
    expect(onComplete).toHaveBeenCalledTimes(1);
  });

  it("is not one with a loop that breaks a count, and the status says why", () => {
    const puzzle = puzzleOf(4, { horizontal: [4, null, null] });
    open({ puzzle, solution: comb4.solution });
    drag(tour(otherLoop4));
    expect(solved()).toBe(false);
    expect(status()).toEqual([
      "The loop is closed, but it breaks a rule (shown in red).",
      "A red grid line has too few places left for its number.",
    ]);
  });
});

describe("onAction", () => {
  it("reports what rebuilds the game when it is replayed", () => {
    const actions: GameAction[] = [];
    open(comb4, { onAction: (action) => actions.push(action) });
    drag([0, 1, 2]);
    tap(v(2, 1));
    drag([4, 5, 6]);
    press("Undo");
    press("Check");
    reset();
    press("Undo");
    press("Redo");
    press("Undo");
    rightClick(v(0, 1));
    drag([12, 13]);
    expect(actions.map(({ type }) => type)).toEqual([
      "STROKE",
      "TOGGLE_CROSS",
      "STROKE",
      "UNDO",
      "CHECK",
      "RESET",
      "UNDO",
      "REDO",
      "UNDO",
      "TOGGLE_CROSS",
      "STROKE",
    ]);
    const start = createInitialState(comb4.puzzle, comb4.solution);
    const game = actions.reduce(gameReducer, start);
    expect(boardOf(game.marks)).toEqual({ lines: lines(), crosses: crosses() });
    expect(lines()).toEqual([v(0, 0), v(3, 0)]);
    expect(crosses()).toEqual([v(0, 1), v(2, 1)]);
  });

  it("is the latest function, and one that throws does not stop the game", () => {
    const reported = vi.fn();
    vi.stubGlobal("reportError", reported);
    onTestFinished(() => {
      vi.unstubAllGlobals();
    });
    const fail = () => {
      throw new Error("host");
    };
    const first = vi.fn();
    open(comb4, { onAction: first });
    open(comb4, { onAction: fail, onComplete: fail, onHintRequest: fail });
    press("Hint");
    drag(tour(comb4.solution));
    expect(solved()).toBe(true);
    expect(first).not.toHaveBeenCalled();
    expect(reported).toHaveBeenCalledTimes(3);
  });

  it("applies an action before those that its report sets off", () => {
    let undoes = false;
    open(comb4, {
      onAction: ({ type }) => {
        if (undoes && type === "TOGGLE_CROSS") button("Undo").click();
      },
    });
    tap(v(0, 0));
    undoes = true;
    tap(v(2, 1));
    // Undo took back the cross that set it off, not the one before.
    expect(crosses()).toEqual([v(0, 0)]);
  });
});

describe("a game that starts with marks", () => {
  const { solution } = comb4;
  const { walls } = walled4.puzzle;

  it("has them, nothing to undo, and Reset empties the board", () => {
    open(comb4, { initialBoard: { lines: [v(0, 0)], crosses: [v(2, 1)] } });
    expect([lines(), crosses()]).toEqual([[v(0, 0)], [v(2, 1)]]);
    expect(disabled("Undo", "Redo", "Reset")).toEqual([true, true, false]);
    drag([1, 2]);
    press("Undo");
    expect(lines()).toEqual([v(0, 0)]);
    expect(disabled("Undo")).toEqual([true]);
    reset();
    expect([lines(), crosses()]).toEqual([[], []]);
  });

  it.each<[string, unknown, number[], number[]]>([
    [
      "marks that do not fit",
      { lines: [walls[0], v(0, 0), 24, -1], crosses: [h(0, 1), "x", h(0, 0)] },
      [v(0, 0)],
      [h(0, 0)],
    ],
    ["half a board", { crosses: [h(0, 0)] }, [], [h(0, 0)]],
    ["an object that is no board", { lines: 1, crosses: null }, [], []],
    ["a text", "board", [], []],
    ["null", null, [], []],
  ])("leaves out what is no mark: %s", (_, board, drawn, crossed) => {
    open(walled4, { initialBoard: board as PlayerProps["initialBoard"] });
    expect([lines(), crosses()]).toEqual([drawn, crossed]);
  });

  it("is completed if the board is, and that is no completion of now", () => {
    const [onComplete, onBoardChange] = [vi.fn(), vi.fn()];
    const initialBoard = { lines: solution.lines, crosses: [] };
    render(
      <StrictMode>
        <Player
          {...comb4}
          engine={engine}
          lang="en"
          {...{ initialBoard, onComplete, onBoardChange }}
        />
      </StrictMode>,
    );
    expect([solved(), status()[0]]).toEqual([true, "Solved!"]);
    expect(onComplete).not.toHaveBeenCalled();
    expect(onBoardChange).not.toHaveBeenCalled();
    reset();
    expect([solved(), lines()]).toEqual([false, []]);
    drag(tour(solution));
    expect(solved()).toBe(true);
    expect(onComplete).toHaveBeenCalledTimes(1);
  });

  it("reads them once per puzzle", () => {
    open(comb4, { initialBoard: { lines: [v(0, 0)], crosses: [] } });
    drag([1, 2]);
    open(comb4, { initialBoard: { lines: [], crosses: [v(2, 1)] } });
    expect([lines(), crosses()]).toEqual([[v(0, 0), v(0, 1)], []]);
    open(walled4, { initialBoard: { lines: [], crosses: [v(0, 1)] } });
    expect([lines(), crosses()]).toEqual([[], [v(0, 1)]]);
  });

  it("is rebuilt from them and the actions that were reported", () => {
    const actions: GameAction[] = [];
    const initialBoard = { lines: [v(0, 0), v(0, 1)], crosses: [v(2, 1)] };
    open(comb4, { initialBoard, onAction: (action) => actions.push(action) });
    drag([0, 1]);
    tap(v(2, 1));
    const start = createInitialState(comb4.puzzle, solution, initialBoard);
    const game = actions.reduce(gameReducer, start);
    expect(boardOf(game.marks)).toEqual({ lines: [v(0, 1)], crosses: [] });
    expect([lines(), crosses()]).toEqual([[v(0, 1)], []]);
  });
});

describe("onBoardChange", () => {
  it("tells the marks after each action that changes them", () => {
    const onBoardChange = vi.fn();
    open(comb4, { onBoardChange });
    const told = () => {
      const boards = onBoardChange.mock.calls.map(([board]) => board);
      onBoardChange.mockClear();
      return boards;
    };
    expect(told()).toEqual([]);
    pointer("down", centre(4, 0));
    pointer("move", centre(4, 2));
    expect(told()).toEqual([]);
    pointer("up", centre(4, 2));
    const drawn = { lines: [v(0, 0), v(0, 1)], crosses: [] };
    expect(told()).toEqual([drawn]);
    tap(v(2, 1));
    expect(told()).toEqual([{ ...drawn, crosses: [v(2, 1)] }]);
    press("Undo");
    press("Redo");
    press("Undo");
    expect(told()).toEqual([drawn, { ...drawn, crosses: [v(2, 1)] }, drawn]);
    reset();
    expect(told()).toEqual([{ lines: [], crosses: [] }]);
    // What changes nothing: Check, Hint, and an action without effect.
    press("Check");
    press("Hint");
    open(comb4, { onBoardChange, lang: "ja" });
    expect(told()).toEqual([]);
  });

  it("says nothing of a wall that refuses, nor of the start of a puzzle", () => {
    const onBoardChange = vi.fn();
    open(walled4, { onBoardChange });
    drag([at(2, 0), at(2, 1)]);
    open(comb4, {
      onBoardChange,
      initialBoard: { lines: [v(0, 0)], crosses: [] },
    });
    expect(onBoardChange).not.toHaveBeenCalled();
  });

  it("comes before onComplete, to the latest function, which may throw", () => {
    const reported = vi.fn();
    vi.stubGlobal("reportError", reported);
    onTestFinished(() => {
      vi.unstubAllGlobals();
    });
    const calls: string[] = [];
    const first = vi.fn();
    open(comb4, { onBoardChange: first });
    open(comb4, {
      onBoardChange: () => {
        calls.push("board");
        throw new Error("host");
      },
      onComplete: () => calls.push("complete"),
    });
    drag(tour(comb4.solution));
    expect(solved()).toBe(true);
    expect(calls).toEqual(["board", "complete"]);
    expect(first).not.toHaveBeenCalled();
    expect(reported).toHaveBeenCalledTimes(1);
  });
});

describe("the puzzle", () => {
  it("starts from scratch when it is another one", () => {
    open(tutorial6);
    drag([0, 1], 6);
    press("Check");
    open(easy8);
    expect([lines(), status()[0]]).toEqual([[], HELP]);
    expect(disabled("Undo", "Redo", "Reset")).toEqual([true, true, true]);
    // Another solution of an equal puzzle is another puzzle too.
    open(comb4);
    drag([0, 1]);
    open({ ...comb4, solution: otherLoop4 });
    expect(lines()).toEqual([]);
  });

  it.each<[string, Partial<Puzzle>]>([
    ["a black cell more", { black: [63] }],
    ["a wall more", { walls: [40, 41, 52, 73] }],
    ["a wall less", { walls: [41, 52] }],
    ["a vertical count less", { vertical: [null, null, null, 4, 4, null, 4] }],
    ["a horizontal count less", { horizontal: [2, 8, 6, 6, 4, null, null] }],
  ])("is another one with the same solution and %s", (_, parts) => {
    open(easy8);
    drag([0, 1], 8);
    expect(lines()).toEqual([0]);
    open({ ...easy8, puzzle: { ...easy8.puzzle, ...parts } });
    expect(lines()).toEqual([]);
    expect(disabled("Undo", "Reset")).toEqual([true, true]);
  });

  it("keeps the progress when an equal one is passed again", () => {
    open(black8);
    drag([0, 1], 8);
    open(structuredClone(black8));
    expect(lines()).toEqual([0]);
  });
});

describe("the controls", () => {
  it("follow what there is to undo, redo and reset", () => {
    open(comb4);
    const state = () => disabled("Undo", "Redo", "Reset", "Check", "Hint");
    expect(state()).toEqual([true, true, true, false, false]);
    tap(v(0, 0));
    expect(state()).toEqual([false, true, false, false, false]);
    press("Undo");
    expect(state()).toEqual([true, false, true, false, false]);
    press("Redo");
    reset();
    expect(crosses()).toEqual([]);
    expect(state()).toEqual([false, true, true, false, false]);
    expect(status()[0]).toBe(
      "Board reset. Undo brings the lines and × marks back.",
    );
    press("Undo");
    expect(crosses()).toEqual([v(0, 0)]);
    expect(status()[0]).toBe(HELP);
  });

  it("leave out what assist leaves out", () => {
    const rest = ["Undo", "Redo", "Reset"];
    open(comb4);
    expect(buttons()).toEqual([...rest, "Check", "Hint"]);
    open(comb4, { assist: "check" });
    expect(buttons()).toEqual([...rest, "Check"]);
    open(comb4, { assist: "none" });
    expect(buttons()).toEqual(rest);
  });

  it("mark with Check what the solution does not have, and say how many", () => {
    open(comb4);
    const wrongLines = () => sides(".zebra-segment[data-wrong]");
    const wrongCrosses = () => sides(".zebra-cross[data-wrong]");
    press("Check");
    expect(status()[0]).toBe("Nothing on the board is wrong so far.");
    // It is an answer, with a mark of its own, and does not look like the help.
    const answer = find("[role=status] > strong");
    expect(answer.textContent).toBe(status()[0]);
    expect(answer.querySelectorAll("svg[aria-hidden=true]")).toHaveLength(1);
    drag([0, 1, 2]); // v(0, 0) is right, v(0, 1) is not
    tap(h(1, 3)); // on a line of the loop
    tap(h(2, 1)); // beside the loop
    expect([wrongLines(), wrongCrosses()]).toEqual([[], []]);
    press("Check");
    expect(status()[0]).toBe(
      "1 line and 1 × on the board are wrong. Dashed rings mark them.",
    );
    expect([wrongLines(), wrongCrosses()]).toEqual([[v(0, 1)], [h(1, 3)]]);
    tap(v(0, 1));
    expect([wrongLines(), wrongCrosses()]).toEqual([[], [h(1, 3)]]);
    // A line drawn in place of the wrong cross is right from the start.
    pointer("down", centre(4, at(1, 3)));
    pointer("move", centre(4, at(2, 3)));
    expect(lines()).toContain(h(1, 3));
    expect([wrongLines(), wrongCrosses()]).toEqual([[], []]);
    pointer("up", centre(4, at(2, 3)));
    tap(v(0, 1));
    drag([1, 2]);
    press("Check");
    expect(status()[0]).toBe(
      "1 line on the board is wrong. A dashed ring marks it.",
    );
  });

  it("count the uses of Check and Hint, which Undo and Reset leave", () => {
    open(comb4);
    const used = (name: string) => {
      const id = button(name).getAttribute("aria-describedby");
      return id && document.getElementById(id)!.textContent;
    };
    expect([used("Check"), used("Hint")]).toEqual([null, null]);
    press("Check");
    expect([used("Check"), used("Hint")]).toEqual(["Used 1 time", null]);
    tap(v(0, 0));
    press("Check");
    press("Hint");
    press("Undo");
    press("Redo");
    reset();
    expect([used("Check"), used("Hint")]).toEqual([
      "Used 2 times",
      "Used 1 time",
    ]);
    open(easy8);
    expect([used("Check"), used("Hint")]).toEqual([null, null]);
  });

  it("keep the count of uses inside the width of the button", () => {
    // Beyond the last button is the edge of the page, if the host leaves no room.
    open(comb4);
    press("Check");
    const { classList } =
      button("Check").parentElement!.querySelector(".absolute")!;
    expect([...classList]).toContain("right-0");
    expect([...classList].filter((name) => /^-(?!top-)/.test(name))).toEqual(
      [],
    );
  });

  it("ask the host and the engine for a hint, and say that there is none", async () => {
    const onHintRequest = vi.fn();
    const requestHint = vi.fn(() => Promise.reject(new Error("no engine")));
    open(comb4, { onHintRequest, engine: { ...engine, requestHint } });
    drag([0, 1]);
    tap(v(2, 1));
    await act(async () => button("Hint").click());
    expect(onHintRequest).toHaveBeenCalledTimes(1);
    expect(requestHint.mock.calls).toEqual([
      [comb4.puzzle, comb4.solution, { lines: [v(0, 0)], crosses: [v(2, 1)] }],
    ]);
    expect(status()[0]).toBe("There is no hint for this board.");
    tap(v(2, 1));
    expect(status()[0]).toBe(HELP);
  });

  it("ask for a hint in the middle of a stroke, which is on the board then", async () => {
    const onAction = vi.fn();
    const requestHint = vi.fn(async () => {
      return { kind: "reveal", side: v(3, 0), mark: "line" } as const;
    });
    open(comb4, { onAction, engine: { ...engine, requestHint } });
    pointer("down", centre(4, 0));
    pointer("move", centre(4, 1));
    await act(async () => button("Hint").click());
    expect(onAction.mock.calls).toEqual([[{ type: "STROKE", cells: [0, 1] }]]);
    expect(requestHint.mock.calls).toEqual([
      [comb4.puzzle, comb4.solution, { lines: [v(0, 0)], crosses: [] }],
    ]);
    // The stroke that has ended is no change of the board.
    expect(find("[data-slot=hint]")).not.toBeNull();
    pointer("move", centre(4, 5));
    expect(find("[data-slot=hint]")).toBeNull();
  });

  it("have the links of the host in the header", () => {
    const [onNewPuzzle, onShowHowToPlay] = [vi.fn(), vi.fn()];
    open(comb4, { onNewPuzzle, onShowHowToPlay });
    press("New puzzle");
    press("How to play");
    expect(onNewPuzzle).toHaveBeenCalledTimes(1);
    // It is given no technique, nor the event of the button.
    expect(onShowHowToPlay.mock.calls).toEqual([[undefined]]);
  });
});

describe("the title in the header", () => {
  const props: Partial<PlayerProps> = {
    difficulty: "hard",
    onNewPuzzle: () => {},
    onShowHowToPlay: () => {},
  };
  const parts = () =>
    [...find("header").children].map((part) => part.outerHTML);

  it("is the name of the puzzle, the only heading", () => {
    open(comb4, props);
    expect(container.querySelectorAll("h1, h2, h3")).toHaveLength(1);
    expect(find("header > h1").textContent).toBe("Zebra Loop");
  });

  it("goes without the rest of the header or the game", () => {
    open(comb4, props);
    tap(v(0, 0));
    const [title, ...rest] = parts();
    expect(title).toMatch(/^<h1/);
    expect(rest).toHaveLength(3);
    const header = find("header").cloneNode(false);

    open(comb4, { ...props, showTitle: false });
    expect(container.querySelector("h1")).toBeNull();
    expect(container.textContent).not.toContain("Zebra Loop");
    expect(parts()).toEqual(rest);
    expect(find("header").cloneNode(false)).toEqual(header);
    expect(crosses()).toEqual([v(0, 0)]);
  });
});

describe("the question before something is thrown away", () => {
  it("comes before Reset, and only its answer resets the board", () => {
    const onAction = vi.fn();
    open(comb4, { onAction });
    tap(v(0, 0));
    expect(question()).toBeNull();
    press("Reset");
    expect(question().getAttribute("aria-labelledby")).toBe(
      question().querySelector("h2")!.id,
    );
    expect(question().textContent).toBe(
      "Reset the board?All lines and × marks go away. Undo brings them back.CancelReset",
    );
    expect(document.activeElement?.textContent).toBe("Cancel");
    answer("Cancel");
    expect([question(), crosses()]).toEqual([null, [v(0, 0)]]);
    expect(onAction).toHaveBeenCalledTimes(1);
    reset();
    expect([question(), crosses()]).toEqual([null, []]);
    expect(onAction).toHaveBeenLastCalledWith({ type: "RESET" });
  });

  it("is answered with no by Escape and by a click beside it, not in it", () => {
    open(comb4);
    tap(v(0, 0));
    press("Reset");
    // The browser closes a dialog on Escape like this.
    act(() => question().close());
    expect([question(), crosses()]).toEqual([null, [v(0, 0)]]);
    press("Reset");
    act(() => question().querySelector("p")!.click());
    expect(question()).not.toBeNull();
    act(() => {
      question().dispatchEvent(
        new PointerEvent("pointerdown", { bubbles: true }),
      );
      question().click();
    });
    expect([question(), crosses()]).toEqual([null, [v(0, 0)]]);
  });

  it("comes before a new puzzle while there are marks to lose", () => {
    const onNewPuzzle = vi.fn();
    open(comb4, { onNewPuzzle });
    drag([0, 1]);
    press("New puzzle");
    expect(question().textContent).toBe(
      "Start a new puzzle?The lines and × marks on this board will be lost.CancelNew puzzle",
    );
    answer("Cancel");
    expect([question(), lines()]).toEqual([null, [v(0, 0)]]);
    expect(onNewPuzzle).not.toHaveBeenCalled();
    press("New puzzle");
    answer("New puzzle");
    expect(question()).toBeNull();
    expect(onNewPuzzle).toHaveBeenCalledTimes(1);
  });

  it("does not come when there is nothing to lose", () => {
    const onNewPuzzle = vi.fn();
    open(comb4, { onNewPuzzle });
    // An untouched board, an empty one, and a completed one.
    press("New puzzle");
    expect(onNewPuzzle).toHaveBeenCalledTimes(1);
    drag([0, 1]);
    press("Undo");
    press("New puzzle");
    expect(onNewPuzzle).toHaveBeenCalledTimes(2);
    drag(tour(comb4.solution));
    press("New puzzle");
    expect(onNewPuzzle).toHaveBeenCalledTimes(3);
    expect(question()).toBeNull();
  });

  it("counts the stroke in progress, which becomes a step of its own", () => {
    const onAction = vi.fn();
    open(comb4, { onAction, onNewPuzzle: vi.fn() });
    pointer("down", centre(4, 0));
    pointer("move", centre(4, 1));
    press("New puzzle");
    expect(question()).not.toBeNull();
    expect(onAction.mock.calls).toEqual([[{ type: "STROKE", cells: [0, 1] }]]);
  });

  it("stays open under StrictMode", () => {
    render(
      <StrictMode>
        <Player {...comb4} engine={engine} lang="en" />
      </StrictMode>,
    );
    tap(v(0, 0));
    press("Reset");
    expect(question()).not.toBeNull();
    answer("Reset");
    expect([question(), crosses()]).toEqual([null, []]);
  });
});

describe("the switch for the automatic crosses", () => {
  const auto = () => sides(".zebra-auto");
  const flip = () => act(() => find<HTMLInputElement>("[role=switch]").click());

  it("is on at first, and stays as it was for the next puzzle", () => {
    open(comb4);
    drag([4, 5, 9]);
    expect(auto()).toEqual([v(1, 1), h(0, 1)]);
    flip();
    expect(auto()).toEqual([]);
    open(easy8);
    drag([0, 1, 2], 8);
    expect(auto()).toEqual([]);
    flip();
    expect(auto()).toEqual([new Grid(8).hSide(0, 1)]);
  });

  it("is as the host says, who hears of each turn", () => {
    const onAutoCrossesChange = vi.fn();
    const isOn = () => find<HTMLInputElement>("[role=switch]").checked;
    open(comb4, { autoCrosses: false, onAutoCrossesChange });
    drag([4, 5, 9]);
    expect([isOn(), auto()]).toEqual([false, []]);
    flip();
    expect(onAutoCrossesChange.mock.calls).toEqual([[true]]);
    expect([isOn(), auto()]).toEqual([false, []]);
    open(comb4, { autoCrosses: true, onAutoCrossesChange });
    expect([isOn(), auto()]).toEqual([true, [v(1, 1), h(0, 1)]]);
    flip();
    expect(onAutoCrossesChange).toHaveBeenLastCalledWith(false);
    // A host may only listen.
    onAutoCrossesChange.mockClear();
    open(comb4, { autoCrosses: undefined, onAutoCrossesChange });
    const before = isOn();
    flip();
    expect(isOn()).toBe(!before);
    expect(onAutoCrossesChange.mock.calls).toEqual([[!before]]);
  });

  it("says what the light crosses are while there is one", () => {
    open(comb4);
    const note = () =>
      document.getElementById(
        find("[role=switch]").getAttribute("aria-describedby")!,
      )!;
    expect(note().textContent).toMatch(/^The faint × marks are automatic/);
    // It keeps its room all the time.
    const shown = () => !note().classList.contains("invisible");
    expect(shown()).toBe(false);
    drag([4, 5]);
    expect(shown()).toBe(false);
    drag([5, 9]);
    expect(shown()).toBe(true);
    flip();
    expect(shown()).toBe(false);
    flip();
    expect(shown()).toBe(true);
    press("Undo");
    expect(shown()).toBe(false);
  });

  it("is no action, and its crosses are no marks", () => {
    const onAction = vi.fn();
    open(comb4, { onAction });
    drag([4, 5, 9]);
    flip();
    flip();
    expect(onAction).toHaveBeenCalledTimes(1);
    // A tap makes an automatic cross one of the player.
    tap(v(1, 1));
    expect([crosses(), auto()]).toEqual([[v(1, 1)], [h(0, 1)]]);
  });
});

/** Presses a key on an element of the player; says whether it was taken. */
function key(target: Element, name: string, init: KeyboardEventInit = {}) {
  const event = new KeyboardEvent("keydown", {
    key: name,
    bubbles: true,
    cancelable: true,
    ...init,
  });
  act(() => {
    target.dispatchEvent(event);
  });
  return event.defaultPrevented;
}

describe("the keys", () => {
  const board = () => find(".zebra-board");

  it("undo and redo while the player has the focus", () => {
    open(comb4);
    tap(v(0, 0));
    tap(v(2, 1));
    const [both, one] = [[v(0, 0), v(2, 1)], [v(0, 0)]];
    for (const [name, init, expected] of [
      ["z", { ctrlKey: true }, one],
      ["Z", { ctrlKey: true, shiftKey: true }, both],
      ["z", { metaKey: true }, one],
      ["z", { metaKey: true, shiftKey: true }, both],
      ["z", { ctrlKey: true }, one],
      ["y", { ctrlKey: true }, both],
    ] as const) {
      expect(key(board(), name, init)).toBe(true);
      expect(crosses()).toEqual(expected);
    }
    for (const [name, init] of [
      ["z", {}],
      ["y", { metaKey: true }],
      ["z", { ctrlKey: true, altKey: true }],
      ["a", { ctrlKey: true }],
    ] as const) {
      expect(key(board(), name, init)).toBe(false);
    }
    key(document.body, "z", { ctrlKey: true });
    expect(crosses()).toEqual(both);
  });

  it("do not reach the board from the question in front of it", () => {
    open(comb4);
    tap(v(0, 0));
    press("Reset");
    const cancel = question().querySelector("button")!;
    expect(key(cancel, "z", { ctrlKey: true })).toBe(false);
    expect(crosses()).toEqual([v(0, 0)]);
  });

  it("send no action when there is nothing to undo or redo", () => {
    const onAction = vi.fn();
    open(comb4, { onAction });
    key(board(), "z", { ctrlKey: true });
    key(board(), "y", { ctrlKey: true });
    expect(onAction).not.toHaveBeenCalled();
  });

  it("take back in the middle of a stroke what it has done, and it goes on", () => {
    const onAction = vi.fn();
    open(comb4, { onAction });
    drag([4, 5, 6]);
    // The stroke has erased the line when the key is pressed.
    pointer("down", centre(4, 4));
    pointer("move", centre(4, 5));
    pointer("move", centre(4, 6));
    expect(lines()).toEqual([]);
    key(board(), "z", { ctrlKey: true });
    expect(lines()).toEqual([v(1, 0), v(1, 1)]);
    pointer("move", centre(4, 7));
    pointer("up", centre(4, 7));
    expect(lines()).toEqual([v(1, 0), v(1, 1), v(1, 2)]);
    expect(onAction.mock.calls.map(([action]) => action)).toEqual([
      { type: "STROKE", cells: [4, 5, 6] },
      { type: "STROKE", cells: [4, 5, 6] },
      { type: "UNDO" },
      { type: "STROKE", cells: [6, 7] },
    ]);
    press("Undo");
    expect(lines()).toEqual([v(1, 0), v(1, 1)]);
  });

  it("take back a first stroke that is not finished", () => {
    open(comb4);
    pointer("down", centre(4, 0));
    pointer("move", centre(4, 1));
    key(board(), "z", { ctrlKey: true });
    expect(lines()).toEqual([]);
    pointer("up", centre(4, 1));
    expect(lines()).toEqual([]);
  });

  it("show where they go until a pointer is used", () => {
    open(comb4);
    const isQuiet = () => board().hasAttribute("data-quiet");
    act(() => find<SVGSVGElement>(".zebra-board").focus());
    expect(isQuiet()).toBe(false);
    tap(v(0, 0));
    expect(isQuiet()).toBe(true);
    act(() => button("Undo").focus());
    expect(isQuiet()).toBe(false);
  });

  it("still reach the player after a button was disabled by its own press", () => {
    open(comb4);
    tap(v(0, 0));
    button("Undo").focus();
    press("Undo");
    expect(document.activeElement).toBe(board());
  });
});

describe("the board by key", () => {
  const board = () => find<SVGSVGElement>(".zebra-board");
  /** Presses keys on the board one after the other; `+` stands for Shift. */
  const keys = (...names: string[]) =>
    names.map((name) =>
      name.startsWith("+")
        ? key(board(), name.slice(1), { shiftKey: true })
        : key(board(), name),
    );
  const [UP, RIGHT, DOWN, LEFT] = [
    "ArrowUp",
    "ArrowRight",
    "ArrowDown",
    "ArrowLeft",
  ];
  const cursor = () =>
    Number(find("[data-cursor]").getAttribute("data-cursor"));
  const waits = () => find("[data-cursor]").hasAttribute("data-waiting");
  const said = () => find("[aria-live]").textContent;
  const lit = () =>
    [...container.querySelectorAll(".zebra-refused")].map(
      (node) =>
        node.getAttribute("data-side") ??
        `cell ${node.getAttribute("data-cell")}`,
    );
  /** The keys of a way through neighbouring cells, each with Shift. */
  const wayOf = (path: readonly number[], n: number) =>
    path.slice(1).map((cell, i) => {
      const step = cell - path[i];
      return `+${{ [-n]: UP, [1]: RIGHT, [n]: DOWN, [-1]: LEFT }[step]}`;
    });

  describe("an arrow key", () => {
    it("moves the cursor from the top left cell, and it stops at the frame", () => {
      const onAction = vi.fn();
      open(comb4, { onAction });
      expect(cursor()).toBe(0);
      expect(keys(UP, LEFT)).toEqual([true, true]);
      expect(cursor()).toBe(0);
      keys(RIGHT, DOWN, DOWN);
      expect(cursor()).toBe(at(2, 1));
      keys(LEFT, UP);
      expect(cursor()).toBe(at(1, 0));
      expect(keys(RIGHT, RIGHT, RIGHT, RIGHT)).toEqual(Array(4).fill(true));
      expect(cursor()).toBe(at(1, 3));
      keys(DOWN, DOWN, DOWN);
      expect(cursor()).toBe(at(3, 3));
      expect(onAction).not.toHaveBeenCalled();
    });

    it("passes over walls and black cells, and begins in the first open cell", () => {
      open(walled4);
      keys(DOWN, RIGHT);
      expect(cursor()).toBe(at(1, 1));
      keys(DOWN, LEFT);
      expect(cursor()).toBe(at(2, 0));
      open({
        puzzle: puzzleOf(4, { black: [0, 1] }),
        solution: comb4.solution,
      });
      expect(cursor()).toBe(2);
    });
  });

  describe("Shift with an arrow key", () => {
    it("draws or erases and moves along, each step one action and one of Undo", () => {
      const onAction = vi.fn();
      open(comb4, { onAction });
      expect(keys(`+${RIGHT}`, `+${DOWN}`)).toEqual([true, true]);
      expect([cursor(), lines()]).toEqual([5, [v(0, 0), h(0, 1)]]);
      keys(`+${UP}`);
      expect([cursor(), lines()]).toEqual([1, [v(0, 0)]]);
      expect(onAction.mock.calls).toEqual([
        [{ type: "STROKE", cells: [0, 1] }],
        [{ type: "STROKE", cells: [1, 5] }],
        [{ type: "STROKE", cells: [5, 1] }],
      ]);
      key(board(), "z", { ctrlKey: true });
      expect(lines()).toEqual([v(0, 0), h(0, 1)]);
      key(board(), "z", { ctrlKey: true });
      expect(lines()).toEqual([v(0, 0)]);
    });

    it("draws over a cross", () => {
      open(comb4);
      keys("x", RIGHT);
      expect(crosses()).toEqual([v(0, 0)]);
      keys(`+${RIGHT}`);
      expect([lines(), crosses(), cursor()]).toEqual([[v(0, 0)], [], 1]);
    });

    it("is refused by a wall and by a black cell, which light up, and stays", () => {
      vi.useFakeTimers();
      open(walled4);
      keys(DOWN, DOWN, `+${RIGHT}`);
      expect([cursor(), lines(), lit()]).toEqual([
        at(2, 0),
        [],
        [String(v(2, 0))],
      ]);
      act(() => vi.advanceTimersByTime(700));
      keys(UP, `+${RIGHT}`);
      expect([cursor(), lines(), lit()]).toEqual([at(1, 0), [], ["cell 5"]]);
      act(() => vi.advanceTimersByTime(700));
      // Out of a black cell as well.
      keys(RIGHT, `+${UP}`);
      expect([cursor(), lines(), lit()]).toEqual([at(1, 1), [], ["cell 5"]]);
      expect(disabled("Undo")).toEqual([true]);
    });

    it("does nothing at the frame", () => {
      const onAction = vi.fn();
      open(comb4, { onAction });
      expect(keys(`+${UP}`, `+${LEFT}`)).toEqual([true, true]);
      expect([cursor(), lit()]).toEqual([0, []]);
      expect(onAction).not.toHaveBeenCalled();
    });
  });

  describe("X", () => {
    it("waits for an arrow key, which toggles the cross on that side", () => {
      const onAction = vi.fn();
      open(comb4, { onAction });
      keys(RIGHT, DOWN);
      expect(waits()).toBe(false);
      expect(keys("x")).toEqual([true]);
      expect(waits()).toBe(true);
      expect(onAction).not.toHaveBeenCalled();
      expect(keys(UP)).toEqual([true]);
      expect([waits(), cursor(), crosses()]).toEqual([false, 5, [h(0, 1)]]);
      // With the Shift key or Caps Lock.
      keys("X", LEFT, "x", UP);
      expect([cursor(), crosses()]).toEqual([5, [v(1, 0)]]);
      expect(onAction.mock.calls).toEqual([
        [{ type: "TOGGLE_CROSS", side: h(0, 1) }],
        [{ type: "TOGGLE_CROSS", side: v(1, 0) }],
        [{ type: "TOGGLE_CROSS", side: h(0, 1) }],
      ]);
      // The next arrow key moves again.
      keys(DOWN);
      expect(cursor()).toBe(9);
    });

    it("takes a line away, as a tap does", () => {
      open(comb4);
      keys(`+${RIGHT}`, "x", LEFT);
      expect([lines(), crosses(), cursor()]).toEqual([[], [], 1]);
    });

    it("has no cross for a wall, a black cell or the frame, and ends", () => {
      const onAction = vi.fn();
      open(walled4, { onAction });
      keys("x", UP);
      expect([waits(), cursor()]).toEqual([false, 0]);
      keys(DOWN, "x", RIGHT, DOWN, "x", RIGHT);
      expect([waits(), cursor(), lit()]).toEqual([false, at(2, 0), []]);
      keys(UP, RIGHT, "x", UP);
      expect(waits()).toBe(false);
      expect(onAction).not.toHaveBeenCalled();
    });

    it.each<[string, KeyboardEventInit, boolean]>([
      ["Escape", {}, true],
      ["x", {}, true],
      ["a", {}, false],
      ["Tab", {}, false],
      [" ", {}, false],
      ["Shift", { shiftKey: true }, false],
      ["Control", { ctrlKey: true }, false],
      ["ArrowRight", { altKey: true }, false],
    ])("stops waiting for any other key: %j %j", (name, init, taken) => {
      const onAction = vi.fn();
      open(comb4, { onAction });
      keys("x");
      expect(key(board(), name, init)).toBe(taken);
      expect(waits()).toBe(false);
      expect(said()).toMatch(/^Cross cancelled\. Row 1, column 1\./);
      expect(onAction).not.toHaveBeenCalled();
      keys(RIGHT);
      expect([cursor(), crosses()]).toEqual([1, []]);
    });

    it("takes the arrow key also with Shift still held from before", () => {
      open(comb4);
      keys("+X", `+${RIGHT}`);
      expect([lines(), crosses(), cursor()]).toEqual([[], [v(0, 0)], 0]);
      // Shift that is pressed after it is for a line.
      keys("x", "+Shift", `+${DOWN}`);
      expect([lines(), cursor()]).toEqual([[h(0, 0)], 4]);
    });

    it("is one key for as long as it is down, and so is the arrow key", () => {
      open(comb4);
      const repeat = (name: string) => key(board(), name, { repeat: true });
      keys("x");
      expect([repeat("x"), waits()]).toEqual([true, true]);
      expect([repeat("Shift"), waits()]).toEqual([false, true]);
      keys(RIGHT);
      expect([repeat(RIGHT), repeat(RIGHT)]).toEqual([true, true]);
      expect([cursor(), crosses()]).toEqual([0, [v(0, 0)]]);
      keys(RIGHT);
      repeat(RIGHT);
      expect(cursor()).toBe(2);
    });

    it("stops waiting when a pointer takes over or the focus leaves", () => {
      open(comb4);
      act(() => board().focus());
      keys("x");
      act(() => button("Check").focus());
      expect(waits()).toBe(false);
      act(() => board().focus());
      keys("x");
      pointer("down", centre(4, 5));
      expect(waits()).toBe(false);
      pointer("cancel", centre(4, 5));
      keys(RIGHT);
      expect([cursor(), crosses()]).toEqual([1, []]);
    });
  });

  describe("after a pointer", () => {
    it("goes on from where the pointer ended", () => {
      open(comb4);
      drag([4, 5, 6]);
      expect(cursor()).toBe(6);
      keys(`+${DOWN}`);
      expect(lines()).toEqual([v(1, 0), v(1, 1), h(1, 2)]);
      tap(v(0, 0));
      expect(cursor()).toBe(1);
      // In the middle of a cell, where a tap marks nothing.
      tapAt(centre(4, 14));
      expect(cursor()).toBe(14);
      rightClick(v(3, 0));
      expect(cursor()).toBe(at(3, 1));
      // Back in its first cell, where it is no stroke either.
      drag([0, 1, 0]);
      expect(cursor()).toBe(0);
    });

    it("stays where it was for what is no stroke and no tap", () => {
      open(comb4);
      keys(RIGHT);
      pointer("down", centre(4, 10));
      pointer("cancel", centre(4, 10));
      tapAt([-0.5, 3.5]);
      tapAt([4.6, 3.5], { button: 2 });
      expect(cursor()).toBe(1);
    });

    it("is where the loop was completed", () => {
      open(comb4);
      const path = tour(comb4.solution);
      pointer("down", centre(4, path[0]));
      for (const cell of path.slice(1)) pointer("move", centre(4, cell));
      expect([solved(), cursor()]).toEqual([true, path[path.length - 1]]);
    });

    it("acts in the middle of a stroke where that is, and the stroke goes on", () => {
      const onAction = vi.fn();
      open(comb4, { onAction });
      pointer("down", centre(4, 0));
      pointer("move", centre(4, 1));
      keys(`+${DOWN}`);
      expect([lines(), cursor()]).toEqual([[v(0, 0), h(0, 1)], 5]);
      pointer("move", centre(4, 2));
      pointer("up", centre(4, 2));
      expect(cursor()).toBe(2);
      expect(onAction.mock.calls).toEqual([
        [{ type: "STROKE", cells: [0, 1] }],
        [{ type: "STROKE", cells: [1, 5] }],
        [{ type: "STROKE", cells: [1, 2] }],
      ]);
    });
  });

  it("shows where the keys go from the first key to the next pointer", () => {
    open(comb4);
    const shows = () =>
      ["data-quiet", "data-keys"].map((name) => board().hasAttribute(name));
    act(() => board().focus());
    tap(v(0, 0));
    expect(shows()).toEqual([true, false]);
    key(board(), "z", { ctrlKey: true });
    key(board(), "Tab");
    expect(shows()).toEqual([true, false]);
    keys(RIGHT);
    expect(shows()).toEqual([false, true]);
    pointer("down", centre(4, 0));
    expect(shows()).toEqual([true, false]);
    pointer("up", centre(4, 0));
    keys("x");
    expect(shows()).toEqual([false, true]);
    act(() => board().blur());
    expect(shows()).toEqual([false, false]);
  });

  it("leaves to the browser what is not for the board", () => {
    const onAction = vi.fn();
    open(comb4, { onAction, onNewPuzzle: vi.fn() });
    for (const held of [
      { ctrlKey: true },
      { altKey: true },
      { metaKey: true },
    ]) {
      for (const name of [RIGHT, "x"]) {
        expect(key(board(), name, held)).toBe(false);
        expect(key(board(), name, { ...held, shiftKey: true })).toBe(false);
      }
    }
    for (const name of [
      "Escape",
      "Tab",
      " ",
      "Enter",
      "PageDown",
      "Home",
      "a",
    ]) {
      expect(key(board(), name)).toBe(false);
    }
    // The focus is in a control, or in the question before the board.
    tap(v(0, 0));
    onAction.mockClear();
    const place = cursor();
    const controls = [
      button("Undo"),
      button("New puzzle"),
      find("input[role=switch]"),
    ];
    press("Reset");
    for (const target of [...controls, question().querySelector("button")!]) {
      expect(key(target, RIGHT)).toBe(false);
      expect(key(target, RIGHT, { shiftKey: true })).toBe(false);
      expect(key(target, "x")).toBe(false);
    }
    expect([cursor(), waits(), said()]).toEqual([place, false, ""]);
    expect(onAction).not.toHaveBeenCalled();
  });

  it("solves a puzzle, and what it reports rebuilds the board", () => {
    const actions: GameAction[] = [];
    const onComplete = vi.fn();
    open(tutorial6, { onAction: (action) => actions.push(action), onComplete });
    const start = createInitialState(tutorial6.puzzle, tutorial6.solution);
    const replayed = () => {
      const game = actions.reduce(gameReducer, start);
      return [boardOf(game.marks), game.completed];
    };
    const shown = () => ({ lines: lines(), crosses: crosses() });
    keys("x", RIGHT, "x", DOWN, `+${RIGHT}`, `+${LEFT}`, RIGHT, "x", DOWN);
    key(board(), "z", { ctrlKey: true });
    keys(LEFT);
    expect(replayed()).toEqual([shown(), false]);
    expect(shown()).toEqual({ lines: [], crosses: [30] });

    const path = tour(tutorial6.solution);
    expect(path[0]).toBe(0);
    keys(...wayOf(path, 6));
    expect(solved()).toBe(true);
    expect(onComplete).toHaveBeenCalledTimes(1);
    expect(replayed()).toEqual([{ ...shown(), crosses: [] }, true]);
  });

  it("only looks around on a completed board", () => {
    const onAction = vi.fn();
    open(comb4, { onAction });
    keys(...wayOf(tour(comb4.solution), 4));
    expect(solved()).toBe(true);
    onAction.mockClear();
    keys(RIGHT);
    expect(cursor()).toBe(1);
    expect(keys(`+${RIGHT}`, "x")).toEqual([true, true]);
    expect([cursor(), waits()]).toEqual([1, false]);
    expect(said()).toBe(
      "Solved! Row 1, column 2. Lines down and left. Edge of the board up.",
    );
    expect(onAction).not.toHaveBeenCalled();
  });

  describe("for a screen reader", () => {
    it.each([
      ["en", "Board, 6×6", /^Arrow keys move/, /columns 5 and 6: 2\./],
      ["ja", "盤面（6×6）", /^矢印キーで/, /5列と6列の間は2。/],
    ] as const)(
      "has a name, the keys and the numbers: %s",
      (lang, ...texts) => {
        open(tutorial6, { lang });
        expect(board().getAttribute("role")).toBe("application");
        const described = board().getAttribute("aria-describedby")!;
        expect(board().getAttribute("aria-label")).toBe(texts[0]);
        expect(document.getElementById(described)!.textContent).toMatch(
          texts[1],
        );
        expect(find(".sr-only").textContent).toMatch(texts[2]);
        // The bare numbers of the drawing are not read out beside that.
        expect(
          [...container.querySelectorAll("text")].every((text) =>
            text.closest("[aria-hidden=true]"),
          ),
        ).toBe(true);
      },
    );

    it("says after each key what it did and what the cell holds now", () => {
      open(walled4);
      expect(find("[aria-live]").getAttribute("aria-live")).toBe("polite");
      expect(said()).toBe("");
      const edge = "Edge of the board up and left.";
      const down = `Row 2, column 1.`;
      for (const [name, text] of [
        [
          "x",
          `Cross: choose a side with an arrow key. Row 1, column 1. ${edge}`,
        ],
        [RIGHT, `Cross set right. Row 1, column 1. Cross right. ${edge}`],
        [UP, `No cell up. Row 1, column 1. Cross right. ${edge}`],
        [
          `+${DOWN}`,
          `Line drawn down. ${down} Line up. Black cell right. Edge of the board left.`,
        ],
        [
          `+${RIGHT}`,
          `Not possible: black cell right. ${down} Line up. Black cell right. Edge of the board left.`,
        ],
        [RIGHT, "Row 2, column 2. Black cell."],
        [
          `+${DOWN}`,
          "Not possible: this is a black cell. Row 2, column 2. Black cell.",
        ],
        [DOWN, "Row 3, column 2. Wall left. Black cell up."],
        [
          `+${LEFT}`,
          "Not possible: wall left. Row 3, column 2. Wall left. Black cell up.",
        ],
      ]) {
        keys(name);
        expect(said()).toBe(text);
      }
      const here = "Row 3, column 2. Wall left. Black cell up.";
      key(board(), "z", { ctrlKey: true });
      expect(said()).toBe(`Undone. ${here}`);
      key(board(), "y", { ctrlKey: true });
      expect(said()).toBe(`Redone. ${here}`);
      key(board(), "y", { ctrlKey: true });
      expect(said()).toBe(here);
      keys(LEFT, UP, UP, "x", RIGHT);
      expect(said()).toMatch(
        /^Cross erased right\. Row 1, column 1\. Line down\./,
      );
      keys(`+${DOWN}`);
      expect(said()).toMatch(/^Line erased down\. Row 2, column 1\. Black/);
      keys(`+${UP}`, "x", DOWN);
      expect(said()).toMatch(/^Line erased down\. Row 1, column 1\. Edge/);
    });

    it("says it in Japanese, and over again when it is the same", () => {
      open(walled4, { lang: "ja" });
      keys(DOWN, `+${RIGHT}`);
      expect(said()).toBe(
        "できません。右は黒マスです。2行1列。黒マス：右。盤面の端：左。",
      );
      const before = find("[aria-live]").firstElementChild;
      keys(`+${RIGHT}`);
      const after = find("[aria-live]").firstElementChild;
      expect(after!.textContent).toBe(before!.textContent);
      expect(after).not.toBe(before);
    });

    it("says nothing of what is done without the keys", () => {
      open(comb4);
      keys(`+${RIGHT}`);
      expect(said()).not.toBe("");
      press("Undo");
      expect(said()).toBe("");
      keys(RIGHT);
      tapAt(centre(4, 5));
      expect(said()).toBe("");
    });
  });
});

describe("the status line", () => {
  it("speaks of a finger where that is the main pointer, and hears of a change", () => {
    const query = Object.assign(new EventTarget(), { matches: true });
    const matchMedia = vi
      .spyOn(window, "matchMedia")
      .mockReturnValue(query as unknown as MediaQueryList);
    onTestFinished(() => matchMedia.mockRestore());
    open(comb4);
    expect(matchMedia).toHaveBeenCalledWith("(pointer: coarse)");
    expect(status()[0]).toBe(
      "Drag to draw, drag back to shorten. Tap between two cells for an ×. Tap a line or an × to erase it, or drag along the line again.",
    );
    query.matches = false;
    act(() => {
      query.dispatchEvent(new Event("change"));
    });
    expect(status()[0]).toBe(HELP);
  });

  it("says which rules are broken where something is red", () => {
    open({
      puzzle: puzzleOf(4, { vertical: [0, null, null] }),
      solution: comb4.solution,
    });
    expect(status()).toEqual([HELP, ""]);
    drag([1, 2, 6, 5, 1]);
    const lead = "Red shows a broken rule.";
    const early = "A loop closes before every cell is visited.";
    expect(status()[1]).toBe(`${lead} ${early}`);
    drag([6, 10]);
    const crowded = "The cell tinted red has too many lines.";
    // The closed path runs through the crowded cell, which is the fault now.
    expect(status()[1]).toBe(`${lead} ${crowded}`);
    drag([8, 12, 13, 9, 8]);
    // It stands in the place of the help.
    const over = "A red grid line is crossed too often.";
    expect(status()).toEqual(["", `${lead} ${crowded} ${early} ${over}`]);
    // The board keeps room from the start for all that can be red at once, in
    // the longer words for several cells and grid lines.
    const room = [
      ...container.querySelectorAll("[data-slot=notes] .invisible"),
    ].map((state) => state.children[1].textContent);
    expect(room).toContain(
      `${lead} The cells tinted red have too many lines. ${early} 2 red grid lines are crossed too often. 2 red grid lines have too few places left for their numbers.`,
    );
    // Under what Check says as well.
    press("Check");
    expect(status()[0]).toMatch(/wrong\. Dashed rings? marks? /);
    expect(status()[1]).toMatch(/^Red shows a broken rule/);
  });

  describe.each([
    {
      lang: "en",
      lead: "Red shows a broken rule. ",
      crowded: "The cell tinted red has too many lines.",
      twoCrowded: "The cells tinted red have too many lines.",
      over: "2 red grid lines are crossed too often.",
      short: "2 red grid lines have too few places left for their numbers.",
      gap: " ",
      wrong:
        "24 lines and 24 × marks on the board are wrong. Dashed rings mark them.",
      closed: "The loop is closed, but it breaks a rule (shown in red).",
    },
    {
      lang: "ja",
      lead: "赤はルール違反の印です。",
      crowded: "赤いマスの線が多すぎます（2本までです）。",
      twoCrowded: "赤いマスの線が多すぎます（2本までです）。",
      over: "数字より多く横切っている格子線があります。",
      short: "場所が足りず、数字に届かない格子線があります。",
      gap: "",
      wrong:
        "まちがっている線が24本、×が24か所あります。点線の丸で囲んであります。",
      closed:
        "輪はできていますが、ルールに合わないところがあります（赤で表示）。",
    },
  ] as const)("in $lang", ({ lang, lead, over, short, ...texts }) => {
    /** The loop of `comb4` with some of its numbers. */
    const numbered = (counts: Partial<Puzzle>) =>
      open({ ...comb4, puzzle: puzzleOf(4, counts) }, { lang });

    it("says that a cell has too many lines, be they three or four", () => {
      open(comb4, { lang });
      drag([1, 5, 9]);
      drag([4, 5]);
      expect(status()[1]).toBe(lead + texts.crowded);
      drag([5, 6]);
      expect(status()[1]).toBe(lead + texts.crowded);
    });

    it("says that several cells have too many lines", () => {
      open(comb4, { lang });
      drag([1, 5, 9]);
      drag([4, 5, 6, 7]);
      drag([2, 6]);
      expect(status()[1]).toBe(lead + texts.twoCrowded);
    });

    it("counts the grid lines that are crossed too often", () => {
      numbered({ vertical: [2, null, 2] });
      for (const row of [0, 4, 8]) {
        drag([row, row + 1]);
        drag([row + 2, row + 3]);
      }
      expect(status()[1]).toBe(lead + over);
    });

    it("counts the grid lines that can no longer reach their number", () => {
      numbered({ horizontal: [4, 4, null] });
      tap(h(0, 0));
      tap(h(1, 3));
      expect(status()[1]).toBe(lead + short);
    });

    it("keeps the room for the longest that it can say", () => {
      numbered({ vertical: [2, null, 2] });
      const room = [
        ...container.querySelectorAll("[data-slot=notes] .invisible"),
      ].map((state) => [...state.children].map((text) => text.textContent));
      const said = room.map(([first]) => first);
      // Of Check, with as many of both marks as the board has sides.
      expect(said).toContain(texts.wrong);
      // A closed loop breaks no other rule than that of the numbers.
      expect(room[said.indexOf(texts.closed)]?.[1]).toBe(
        over + texts.gap + short,
      );
    });
  });

  it("has the room for everything that it can say, hidden from readers", () => {
    open(comb4);
    const hidden = () =>
      [...container.querySelectorAll("[data-slot=notes] .invisible")].flatMap(
        (state) => {
          expect(state.getAttribute("aria-hidden")).toBe("true");
          return [...state.children].map((text) => text.textContent);
        },
      );
    const before = hidden();
    press("Check");
    expect(before).toContain(status()[0]);
    drag([0, 1]);
    reset();
    expect(before).toContain(status()[0]);
    expect(hidden()).toEqual(before);
    const { tallyNote } = MESSAGES.en;
    expect(before).not.toContain(tallyNote);
    open(easy8);
    expect(hidden()).toContain(tallyNote);
  });
});

describe("a tap on a number outside the grid", () => {
  // The solution crosses the vertical line 2 in the rows 2 and 3, and the
  // horizontal line 1 in every column. The vertical line 3 has a number that no
  // loop can meet: it has as many dark cells before it as light ones.
  const counted: Fixture = {
    puzzle: puzzleOf(4, {
      vertical: [null, 2, 3],
      horizontal: [4, null, null],
    }),
    solution: comb4.solution,
  };
  const above: At = [2, -0.6];
  const beside: At = [-0.6, 1];
  // The name of the grid line is for a screen reader; the eye has the band.
  const DOWN =
    "The grid line with the 2 between columns 2 and 3, by colour: ● dark cell on the left: 0/1 ○ light cell on the left: 0/1";
  const ACROSS =
    "The grid line with the 4 between rows 1 and 2, by colour: ● dark cell above: 0/2 ○ light cell above: 0/2";
  /** The markers: their sides, by kind, with a "+" where a line is drawn. */
  const places = () =>
    [...container.querySelectorAll<SVGElement>(".zebra-place")].map(
      ({ dataset }) =>
        `${dataset.kind} ${dataset.side}${dataset.drawn === undefined ? "" : "+"}`,
    );
  const inspected = () =>
    [...container.querySelectorAll("[data-inspected]")].map((text) =>
      text.getAttribute("data-line"),
    );
  const nothing = () => {
    expect([places(), inspected()]).toEqual([[], []]);
    expect(find("[data-layer=inspected]")).toBeNull();
    expect(find("[data-layer=places]")).toBeNull();
  };

  it("shows how its crossings split by colour, and ends that again", () => {
    open(counted);
    nothing();
    tapAt(above);
    expect(status()).toEqual([DOWN, ""]);
    expect(inspected()).toEqual(["v2"]);
    expect(places()).toEqual([
      `light ${v(0, 1)}`,
      `dark ${v(1, 1)}`,
      `light ${v(2, 1)}`,
      `dark ${v(3, 1)}`,
    ]);
    const band = find("[data-layer=inspected] line");
    expect(
      ["x1", "y1", "x2", "y2"].map((name) => band.getAttribute(name)),
    ).toEqual(["200", "0", "200", "400"]);
    tapAt(above);
    expect(status()).toEqual([HELP, ""]);
    nothing();
  });

  it("has a disc for a dark cell and a ring of the same size for a light one", () => {
    open(counted);
    tapAt(above);
    const [ring, disc] = [...container.querySelectorAll(".zebra-place")].map(
      (place) => {
        const [rim, sign] = [...place.querySelectorAll("circle")].map(
          (circle) => Number(circle.getAttribute("r")),
        );
        const width = Number(
          place.lastElementChild!.getAttribute("stroke-width"),
        );
        return { rim, sign, width };
      },
    );
    expect(ring.rim).toBe(disc.rim);
    expect(ring.sign + ring.width / 2).toBe(disc.sign);
    expect(disc.sign).toBeLessThan(disc.rim);
    // The hollow of the ring is as wide as its rim at least.
    expect(ring.sign - ring.width / 2).toBeGreaterThan(ring.width);
  });

  it.each([
    ["vertical", above, [0, 1, 2, 3].map((r) => v(r, 1))],
    ["horizontal", beside, [0, 1, 2, 3].map((c) => h(0, c))],
  ])(
    "has its markers in the middle of the sides of a %s grid line",
    (_, number, sides) => {
      open(counted);
      tapAt(number);
      const centres = [...container.querySelectorAll(".zebra-place")].map(
        (place) =>
          [...place.querySelectorAll("circle")].map((circle) =>
            ["cx", "cy"].map((name) => Number(circle.getAttribute(name))),
          ),
      );
      expect(centres).toEqual(
        sides.map((side) => {
          const at = middle(4, side).map((cells) => cells * 100);
          // The rim, and the disc or ring in it.
          return [at, at];
        }),
      );
    },
  );

  it("has its band under the lines and its markers over them", () => {
    open(counted);
    drag([9, 10]);
    tapAt(above);
    const layers = [...container.querySelectorAll("[data-layer]")].map(
      (layer) => layer.getAttribute("data-layer"),
    );
    expect(
      layers.filter((name) =>
        ["inspected", "marks", "places"].includes(name ?? ""),
      ),
    ).toEqual(["inspected", "marks", "places"]);
    expect(find("[data-layer=marks] .zebra-line")).not.toBeNull();
  });

  it("moves to another number, and stays where one cannot be split", () => {
    open(counted);
    tapAt(above);
    tapAt(beside);
    expect(status()[0]).toBe(ACROSS);
    expect(inspected()).toEqual(["h1"]);
    expect(places()).toEqual([
      `dark ${h(0, 0)}`,
      `light ${h(0, 1)}`,
      `dark ${h(0, 2)}`,
      `light ${h(0, 3)}`,
    ]);
    // An odd number, and a grid line without one.
    tapAt([3, -0.6]);
    tapAt([1, -0.6]);
    expect(status()[0]).toBe(ACROSS);
  });

  it("writes its tallies like those beside the board, with the note about them", () => {
    open(counted);
    const note = () => find("[data-slot=tally-note]")?.textContent ?? null;
    expect(note()).toBeNull();
    tapAt(above);
    // No line is drawn, so the board itself shows no tally.
    expect(container.querySelector(".zebra-tally")).toBeNull();
    expect(note()).toBe(MESSAGES.en.tallyNote);
    // The name of the grid line is not for the eye, and a kind is one piece.
    const said = find("[role=status]");
    const [lead, ...kinds] = [...said.children];
    expect(lead.className).toBe("sr-only");
    expect(kinds.map((kind) => kind.textContent)).toEqual([
      "● dark cell on the left: 0/1",
      "○ light cell on the left: 0/1",
    ]);
    for (const kind of kinds) expect(kind.className).toContain("inline-block");
    // The marks are those of the board, in its colour, and are not read out.
    const heard = said.cloneNode(true) as Element;
    const marks = [...heard.querySelectorAll(".zebra-kind")];
    expect(marks.map((mark) => mark.textContent)).toEqual(["●", "○"]);
    for (const mark of marks) {
      expect(mark.getAttribute("aria-hidden")).toBe("true");
      mark.remove();
    }
    expect(heard.textContent!.replace(/\s+/g, " ")).toBe(
      "The grid line with the 2 between columns 2 and 3, by colour: dark cell on the left: 0/1 light cell on the left: 0/1",
    );
    tapAt(above);
    expect(note()).toBeNull();
  });

  it("says it in Japanese", () => {
    open(counted, { lang: "ja" });
    tapAt(above);
    expect(status()[0]).toBe(
      "数字2の格子線（2列目と3列目の間）の色ごとの内訳： ● 左が濃いマス：0/1 ○ 左が薄いマス：0/1",
    );
    tapAt(beside);
    expect(status()[0]).toBe(
      "数字4の格子線（1行目と2行目の間）の色ごとの内訳： ● 上が濃いマス：0/2 ○ 上が薄いマス：0/2",
    );
  });

  it("follows the board, with the stroke that is being drawn", () => {
    open(counted);
    tapAt(above);
    pointer("down", centre(4, 9));
    pointer("move", centre(4, 10));
    const drawn = DOWN.replace(
      "light cell on the left: 0/1",
      "light cell on the left: 1/1",
    );
    expect(status()[0]).toBe(drawn);
    expect(places()[2]).toBe(`light ${v(2, 1)}+`);
    pointer("up", centre(4, 10));
    expect(status()[0]).toBe(drawn);
    tap(v(0, 1));
    expect(places()).toEqual([
      `dark ${v(1, 1)}`,
      `light ${v(2, 1)}+`,
      `dark ${v(3, 1)}`,
    ]);
    // The automatic cross right of a cell with two lines closes its side too.
    drag([1, 5, 4]);
    expect(places()).toEqual([`light ${v(2, 1)}+`, `dark ${v(3, 1)}`]);
    press("Undo");
    press("Undo");
    press("Undo");
    expect(status()[0]).toBe(DOWN);
    expect(places()).toHaveLength(4);
    press("Redo");
    expect(status()[0]).toBe(drawn);
  });

  it("leaves what is red under its sentence", () => {
    open(counted);
    drag([1, 2]);
    drag([5, 6]);
    drag([9, 10]);
    const red = status()[1];
    expect(red).toMatch(/^Red shows a broken rule\. A red grid line is/);
    expect(status()[0]).toBe("");
    tapAt(above);
    expect(status()).toEqual([
      "The grid line with the 2 between columns 2 and 3, by colour: ● dark cell on the left: 1/1 ○ light cell on the left: 2/1",
      red,
    ]);
    // Also under a closed loop, which has a line of its own else.
    open({
      puzzle: puzzleOf(4, { horizontal: [4, null, null] }),
      solution: comb4.solution,
    });
    drag(tour(otherLoop4));
    expect(status()[0]).toMatch(/^The loop is closed/);
    tapAt(beside);
    expect(status()[0]).toMatch(/^The grid line with the 4 between rows/);
    expect(status()[1]).toMatch(/^Red shows a broken rule/);
  });

  it("gives way to what a control has just done, and takes its place", () => {
    open(counted);
    tapAt(above);
    press("Check");
    expect(status()[0]).toBe("Nothing on the board is wrong so far.");
    expect(places()).toHaveLength(4);
    drag([0, 1]);
    expect(status()[0]).toBe(DOWN);
    press("Check");
    tapAt(beside);
    expect(status()[0]).toMatch(/^The grid line with the 4/);
  });

  it("brings its tallies back from under an answer, and ends only after that", () => {
    open(counted);
    tapAt(above);
    press("Check");
    expect(status()[0]).toBe("Nothing on the board is wrong so far.");
    tapAt(above);
    expect(status()[0]).toBe(DOWN);
    expect(inspected()).toEqual(["v2"]);
    expect(places()).toHaveLength(4);
    tapAt(above);
    expect(status()[0]).toBe(HELP);
    nothing();
  });

  it("ends with Reset once the board is reset, and with another puzzle", () => {
    open(counted);
    drag([9, 10]);
    tapAt(above);
    press("Reset");
    expect(places()).toHaveLength(4);
    answer("Cancel");
    expect(places()).toHaveLength(4);
    reset();
    nothing();
    expect(status()[0]).toMatch(/^Board reset/);
    press("Undo");
    nothing();
    tapAt(above);
    expect(places()).toHaveLength(4);
    open(easy8);
    nothing();
  });

  it("ends when the puzzle is solved, and does nothing then", () => {
    const puzzle = puzzleOf(4, { vertical: [null, 2, null] });
    open({ puzzle, solution: comb4.solution });
    tapAt(above);
    drag(tour(comb4.solution));
    expect(solved()).toBe(true);
    nothing();
    tapAt(above);
    nothing();
    press("Undo");
    expect(solved()).toBe(false);
    nothing();
  });

  it("ends when a hint is asked for, and closes one that is open", async () => {
    const requestHint = vi.fn(async () => {
      return { kind: "reveal", side: v(3, 0), mark: "line" } as const;
    });
    const onHintRequest = vi.fn();
    open(counted, { onHintRequest, engine: { ...engine, requestHint } });
    tapAt(above);
    expect(onHintRequest).not.toHaveBeenCalled();
    await act(async () => button("Hint").click());
    nothing();
    expect(find("[data-slot=hint]")).not.toBeNull();
    tapAt(above);
    expect(find("[data-slot=hint]")).toBeNull();
    expect(status()[0]).toBe(DOWN);
    // The hint does not come back.
    tapAt(above);
    expect(find("[data-slot=hint]")).toBeNull();
    expect(status()[0]).toBe(HELP);
    expect(onHintRequest).toHaveBeenCalledTimes(1);
  });

  it("drops a hint that the engine still works on", async () => {
    let answer!: (hint: Hint) => void;
    const requestHint = () =>
      new Promise<Hint>((resolve) => {
        answer = resolve;
      });
    open(counted, { engine: { ...engine, requestHint } });
    press("Hint");
    tapAt(above);
    expect(status()[0]).toBe(DOWN);
    await act(async () =>
      answer({ kind: "reveal", side: v(3, 0), mark: "line" }),
    );
    expect(find("[data-slot=hint]")).toBeNull();
    expect(status()[0]).toBe(DOWN);
    expect(places()).toHaveLength(4);
  });

  it.each(["check", "none"] as const)(
    "does nothing with the help %s, also if that comes later",
    (assist) => {
      open(counted, { assist });
      tapAt(above);
      tapAt(beside);
      nothing();
      expect(status()).toEqual([HELP, ""]);
      open(counted, { assist: "hint" });
      tapAt(above);
      expect(places()).toHaveLength(4);
      open(counted, { assist });
      nothing();
      open(counted, { assist: "hint" });
      nothing();
    },
  );

  it("leaves the answer of Check on the screen where it is not there", () => {
    open(counted, { assist: "check" });
    press("Check");
    tapAt(above);
    expect(status()[0]).toBe("Nothing on the board is wrong so far.");
  });

  it("is no action: a play around it is replayed to the same game", () => {
    const actions: GameAction[] = [];
    const onBoardChange = vi.fn();
    open(counted, {
      onAction: (action) => actions.push(action),
      onBoardChange,
    });
    tapAt(above);
    tapAt([2, -0.2]);
    tapAt(beside);
    expect([actions.length, onBoardChange.mock.calls.length]).toEqual([0, 0]);
    expect(disabled("Undo", "Reset")).toEqual([true, true]);
    drag([9, 10]);
    tapAt(above);
    tap(v(0, 1));
    tapAt(beside);
    press("Undo");
    tapAt(beside);
    expect(actions.map(({ type }) => type)).toEqual([
      "STROKE",
      "TOGGLE_CROSS",
      "UNDO",
    ]);
    expect(onBoardChange).toHaveBeenCalledTimes(3);
    const game = actions.reduce(
      gameReducer,
      createInitialState(counted.puzzle, counted.solution),
    );
    expect(boardOf(game.marks)).toEqual({ lines: lines(), crosses: crosses() });
    expect(lines()).toEqual([v(2, 1)]);
  });

  describe("by key", () => {
    const board = () => find(".zebra-board");
    const keys = (...names: string[]) =>
      names.map((name) => key(board(), name));
    const [RIGHT, DOWNWARD] = ["ArrowRight", "ArrowDown"];
    /** What the keys say, and what they are. */
    const said = () => find("[aria-live]").textContent;
    const helpOfKeys = () =>
      document.getElementById(board().getAttribute("aria-describedby")!)!
        .textContent;
    const SENTENCE =
      "C and then an arrow key splits the number of the grid line on that side by colour, or ends that.";

    it("is C and an arrow key, and the same keys end it", () => {
      const onAction = vi.fn();
      open(counted, { onAction });
      keys(RIGHT, "c");
      expect(find("[data-cursor]").hasAttribute("data-waiting")).toBe(true);
      expect(said()).toMatch(
        /^Split: choose a grid line with an arrow key\. Row 1, column 2\./,
      );
      nothing();
      keys(RIGHT);
      expect(status()).toEqual([DOWN, ""]);
      expect([places().length, inspected()]).toEqual([4, ["v2"]]);
      // The status line has said it.
      expect(said()).toBe("");
      expect(find("[data-cursor]").getAttribute("data-cursor")).toBe("1");
      // Another number, and the first one again from its other side.
      keys("c", DOWNWARD);
      expect([status()[0], inspected(), said()]).toEqual([ACROSS, ["h1"], ""]);
      keys("c", RIGHT, RIGHT, "c", "ArrowLeft");
      nothing();
      expect(status()).toEqual([HELP, ""]);
      expect(said()).toMatch(/^Split closed\. Row 1, column 3\./);
      expect(onAction).not.toHaveBeenCalled();
      expect(disabled("Undo", "Reset")).toEqual([true, true]);
    });

    it("is the same as a tap: each ends what the other has begun", () => {
      open(counted);
      tapAt(above);
      keys(RIGHT, "c", RIGHT);
      nothing();
      expect(said()).toMatch(/^Split closed\./);
      tapAt(above);
      // What the keys said is over.
      expect([inspected(), said()]).toEqual([["v2"], ""]);
      keys("c", RIGHT, "c", RIGHT);
      tapAt(above);
      nothing();
    });

    it("brings the tallies back from under an answer, and ends only after that", () => {
      open(counted);
      keys(RIGHT, "c", RIGHT);
      press("Check");
      expect(status()[0]).toBe("Nothing on the board is wrong so far.");
      keys("c", RIGHT);
      // The status line says them again, and the keys do not speak of an end.
      expect([status()[0], inspected(), said()]).toEqual([DOWN, ["v2"], ""]);
      expect(places()).toHaveLength(4);
      keys("c", RIGHT);
      expect(said()).toMatch(/^Split closed\./);
      nothing();
    });

    it("says where no number can be split, and leaves the one that is", () => {
      open(counted);
      keys(RIGHT, "c", RIGHT, RIGHT);
      const none =
        /^The grid line there has no number that can be split\. Row 1/;
      // An odd number, and a grid line without one.
      keys("c", RIGHT);
      expect(said()).toMatch(none);
      keys("ArrowLeft", "c", "ArrowLeft");
      expect(said()).toMatch(none);
      keys("c", "ArrowUp");
      expect(said()).toMatch(/^No cell up\./);
      expect([status()[0], inspected()]).toEqual([DOWN, ["v2"]]);
    });

    it("says it in Japanese", () => {
      open(counted, { lang: "ja" });
      keys(RIGHT, "c");
      expect(said()).toMatch(
        /^内訳を見る格子線を矢印キーで選んでください。1行/,
      );
      keys(RIGHT, "c", RIGHT);
      expect(said()).toMatch(/^内訳を閉じました。1行2列。/);
      expect(helpOfKeys()).toMatch(
        /元に戻します。C のあとに矢印キーを押すと、その方向の格子線の数字を/,
      );
    });

    it("closes a hint that is open, but not where there is nothing to split", async () => {
      const requestHint = async () =>
        ({ kind: "reveal", side: v(3, 0), mark: "line" }) as const;
      open(counted, { engine: { ...engine, requestHint } });
      await act(async () => button("Hint").click());
      keys(RIGHT, "c", "ArrowLeft", "c");
      expect(find("[data-slot=hint]")).not.toBeNull();
      // Escape is for the wait first.
      keys("Escape");
      expect(find("[data-slot=hint]")).not.toBeNull();
      keys("c", RIGHT);
      expect(find("[data-slot=hint]")).toBeNull();
      expect(status()[0]).toBe(DOWN);
      expect(places()).toHaveLength(4);
    });

    it("is there, and in the description of the keys, as long as the split is", () => {
      const puzzle = puzzleOf(4, { vertical: [null, 2, null] });
      open({ puzzle, solution: comb4.solution });
      const { help } = MESSAGES.en.speech;
      expect(helpOfKeys()).toBe(`${help} ${SENTENCE}`);
      drag(tour(comb4.solution));
      expect(solved()).toBe(true);
      expect(helpOfKeys()).toBe(help);
      expect(keys("c")).toEqual([false]);
      press("Undo");
      expect(helpOfKeys()).toBe(`${help} ${SENTENCE}`);
      for (const assist of ["check", "none"] as const) {
        open(counted, { assist });
        expect(helpOfKeys()).toBe(help);
        expect(keys("c", RIGHT)).toEqual([false, true]);
        nothing();
      }
    });
  });

  describe("as the pointer does it", () => {
    it("begins and ends at the number, wherever it goes in between", () => {
      open(counted);
      for (const [from, to] of [
        [above, [2, 0.3]],
        [above, [1.4, -0.6]],
        [above, [2.6, -0.6]],
        [above, [2, -1]],
        [above, beside],
        [[2, 0.05], above],
        [[1.4, -0.6], above],
      ] as [At, At][]) {
        pointer("down", from);
        pointer("move", to);
        pointer("up", to);
        nothing();
      }
      // From one end of its place to the other.
      pointer("down", [1.55, -0.65]);
      pointer("move", [2.45, -0.05]);
      pointer("up", [2.45, -0.05]);
      expect(inspected()).toEqual(["v2"]);
      expect(lines()).toEqual([]);
    });

    it("draws what a stroke from beside the frame has always drawn", () => {
      const onAction = vi.fn();
      open(counted, { onAction });
      const from: At = [1.6, -0.3];
      pointer("down", from);
      pointer("move", centre(4, 5));
      expect(lines()).toEqual([h(0, 1)]);
      pointer("up", centre(4, 5));
      nothing();
      // Along the numbers, and back to where it began: no tap either.
      pointer("down", from);
      pointer("move", [3.5, -0.3]);
      expect(lines()).toEqual([v(0, 1), v(0, 2), h(0, 1)]);
      pointer("move", from);
      pointer("up", from);
      nothing();
      expect(onAction.mock.calls).toEqual([
        [{ type: "STROKE", cells: [1, 5] }],
      ]);
      // Further out no stroke begins.
      pointer("down", above);
      pointer("move", centre(4, 14));
      pointer("up", centre(4, 14));
      expect(onAction).toHaveBeenCalledTimes(1);
      nothing();
    });

    it("is followed outside the board from the number on", () => {
      open(counted);
      const capture = vi.fn();
      find(".zebra-board").setPointerCapture = capture;
      pointer("down", above, { pointerId: 3 });
      expect(capture.mock.calls).toEqual([[3]]);
      pointer("up", above, { pointerId: 3 });
      expect(inspected()).toEqual(["v2"]);
    });

    it("is no tap for a second finger, a cancelled touch or a right-click", () => {
      open(counted);
      pointer("down", above, { isPrimary: true });
      pointer("down", beside, { pointerId: 2 });
      pointer("up", beside, { pointerId: 2 });
      pointer("up", above);
      nothing();
      pointer("down", above);
      pointer("cancel", above);
      pointer("up", above);
      nothing();
      tapAt(above, { button: 2, pointerType: "mouse" });
      nothing();
      tapAt(above, { ctrlKey: true, pointerType: "mouse" });
      nothing();
      tapAt(above);
      expect(inspected()).toEqual(["v2"]);
    });
  });
});

describe("the way on from a solved puzzle", () => {
  const solve = () => drag(tour(comb4.solution));

  it("is a button beside the word that it is solved, if the host has one", () => {
    open(comb4);
    solve();
    expect(buttons()).not.toContain("Next puzzle");
    press("Undo");
    const onNextPuzzle = vi.fn();
    open(comb4, { onNextPuzzle });
    expect(buttons()).not.toContain("Next puzzle");
    const said = find("[role=status]");
    const board = find<SVGSVGElement>(".zebra-playable");
    board.focus();
    solve();
    // The region that says it is the one that was there, and has nothing else.
    expect(find("[role=status]")).toBe(said);
    expect(said.textContent).toBe("Solved!");
    expect(said.nextElementSibling).toBe(button("Next puzzle"));
    expect(document.activeElement).toBe(board);
    expect(onNextPuzzle).not.toHaveBeenCalled();
    press("Next puzzle");
    expect(onNextPuzzle).toHaveBeenCalledTimes(1);
    press("Undo");
    expect(buttons()).not.toContain("Next puzzle");
    open(comb4, { onNextPuzzle, lang: "ja" });
    press("やり直す");
    expect(buttons()).toContain("次の問題");
  });

  it("takes no press while the next puzzle is in the making, and keeps the focus", () => {
    const onNextPuzzle = vi.fn();
    open(comb4, { onNextPuzzle });
    solve();
    button("Next puzzle").focus();
    open(comb4, { onNextPuzzle, nextPuzzlePending: true });
    const waiting = button("Generating…");
    expect(document.activeElement).toBe(waiting);
    expect(waiting.getAttribute("aria-disabled")).toBe("true");
    press("Generating…");
    expect(onNextPuzzle).not.toHaveBeenCalled();
  });
});

describe("the note about the tallies", () => {
  const note = () => find("[data-slot=tally-note]")?.textContent ?? null;
  const counted = (count: number): Fixture => ({
    ...comb4,
    puzzle: puzzleOf(4, { vertical: [count, null, null] }),
  });

  it("is there while a count shows a tally that is not met", () => {
    open(counted(2));
    expect(note()).toBeNull();
    // Beside the grid line with the count, and then across it.
    drag([1, 2]);
    expect(note()).toBeNull();
    drag([0, 1]);
    expect(note()).toBe(MESSAGES.en.tallyNote);
    drag([4, 5]);
    expect(find(".zebra-count").getAttribute("data-state")).toBe("met");
    expect(note()).toBeNull();
    drag([8, 9]);
    expect(find(".zebra-count").getAttribute("data-state")).toBe("broken");
    expect(note()).toBe(MESSAGES.en.tallyNote);
  });

  it("is not there for a count that is broken without a line", () => {
    open(counted(4));
    tap(v(0, 0));
    expect(find(".zebra-count").getAttribute("data-state")).toBe("broken");
    expect(note()).toBeNull();
  });

  it("is not there on a solved board, and neither is that of the crosses", () => {
    // A count that the solution does not have, so that it stays unmet.
    open(counted(4));
    drag(tour(comb4.solution));
    expect(solved()).toBe(true);
    expect(note()).toBeNull();
    const crosses = document.getElementById(
      find("[role=switch]").getAttribute("aria-describedby")!,
    )!;
    expect(crosses.classList.contains("invisible")).toBe(true);
  });
});

describe("the language", () => {
  it("is that of the browser unless the host sets it", () => {
    const language = vi.spyOn(navigator, "language", "get");
    onTestFinished(() => language.mockRestore());
    for (const [browser, name] of [
      ["ja-JP", "チェック"],
      ["ja", "チェック"],
      ["en-GB", "Check"],
      ["fr-FR", "Check"],
    ]) {
      language.mockReturnValue(browser);
      open(comb4, { lang: undefined });
      expect(buttons()).toContain(name);
    }
    language.mockReturnValue("ja-JP");
    open(comb4, { lang: "en" });
    expect(buttons()).toContain("Check");
  });

  it("holds for the questions", () => {
    open(comb4, { lang: "ja", onNewPuzzle: vi.fn() });
    tap(v(0, 0));
    press("リセット");
    expect(question().lang).toBe("ja");
    expect(question().textContent).toBe(
      "盤面をリセットしますか？線と×がすべて消えます。「元に戻す」を押すと戻ります。キャンセルリセット",
    );
    answer("キャンセル");
    press("新しい問題");
    expect(question().lang).toBe("ja");
    expect(question().textContent).toBe(
      "新しい問題に移りますか？この盤面の線と×は失われます。キャンセル新しい問題へ",
    );
  });

  it("holds for all that is said", () => {
    open(tutorial6, { lang: "ja" });
    expect(find(".zebra-player").getAttribute("lang")).toBe("ja");
    expect(find(".zebra-board").getAttribute("aria-label")).toBe("盤面（6×6）");
    tap(0, 6);
    press("チェック");
    expect(status()).toEqual([
      "まちがっている×が1か所あります。点線の丸で囲んであります。",
      "",
    ]);
    drag([1, 2, 8, 7, 1], 6);
    expect(status()[1]).toBe(
      "赤はルール違反の印です。すべてのマスを通る前に輪が閉じています。",
    );
    drag([1, 2, 8, 7, 1], 6);
    drag(tour(tutorial6.solution), 6);
    expect(status()[0]).toBe("クリア！");
  });
});
