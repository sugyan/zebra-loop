import { readFileSync } from "node:fs";
import { expect, type Locator, type Page } from "@playwright/test";
import init, { generate_puzzle } from "zebra-loop-wasm";
import type {
  Difficulty,
  GenerateResult,
  Puzzle,
  Solution,
} from "zebra-loop-player";
import { Grid } from "../../zebra-loop-player/src/grid";
import { TEXTS } from "../../zebra-loop-player/src/i18n";
import { decodePuzzle } from "../../zebra-loop-player/src/utils/encoding";

/** What the player says, for the tests that look for it. */
export { TEXTS };

/** A puzzle that the generator makes, with what it is asked for. */
export interface Generated extends GenerateResult {
  seed: string;
  asked: Difficulty;
  version: number;
}

const read = (path: string) => readFileSync(new URL(path, import.meta.url));

interface WireCall {
  function: string;
  arguments: { n: number; seed: string; difficulty: Difficulty };
  result: GenerateResult & { version: number };
}

/**
 * The puzzles of the golden file, which are what the native code generates, of
 * the sizes that the app offers.
 */
export const nativePuzzles: Generated[] = (
  JSON.parse(
    read("../../../crates/zebra-loop-wasm/tests/data/wire.json").toString(),
  ) as { calls: WireCall[] }
).calls
  .filter(
    (call) =>
      call.function === "generate_puzzle" &&
      [6, 8, 10].includes(call.arguments.n),
  )
  .map(({ arguments: { seed, difficulty }, result }) => ({
    ...result,
    seed,
    asked: difficulty,
  }));

/** A puzzle of the package in Node, for the tests that need its solution. */
export async function generate(
  n: number,
  seed: string,
  asked: Difficulty,
): Promise<Generated> {
  const path = "../../../crates/zebra-loop-wasm/pkg/zebra_loop_wasm_bg.wasm";
  await init({ module_or_path: read(path) });
  const made = JSON.parse(generate_puzzle(n, BigInt(seed), asked));
  return { ...made, seed, asked };
}

/** The parameters in the URL of a puzzle, in the order in which they are written. */
export const searchOf = ({ puzzle, seed, asked, version }: Generated) =>
  `?n=${puzzle.n}&seed=${seed}&difficulty=${asked}&v=${version}`;

export const boardOf = (page: Page) => page.locator(".zebra-playable");
export const headerOf = (page: Page) => page.locator("[data-slot=header]");
export const search = (page: Page) => new URL(page.url()).search;

/** The puzzle on the screen. */
export async function puzzleOn(page: Page): Promise<Puzzle> {
  const text = await boardOf(page).getAttribute("data-puzzle");
  return decodePuzzle(text!);
}

/** Collects what the page reports as an error, for the end of a test. */
export function errorsOf(page: Page): string[] {
  const errors: string[] = [];
  page.on("pageerror", (error) => errors.push(error.message));
  page.on("console", (message) => {
    if (["error", "warning"].includes(message.type())) {
      errors.push(message.text());
    }
  });
  return errors;
}

type Point = [x: number, y: number];

/**
 * Where a point of the drawing is on the screen. The unit is a cell, and the
 * origin the top left corner of the grid.
 */
export async function scaleOf(board: Locator) {
  const [k, x0, y0] = await board.evaluate((element) => {
    const svg = element as unknown as SVGSVGElement;
    const { left, top, width } = svg.getBoundingClientRect();
    const box = svg.viewBox.baseVal;
    const scale = width / box.width;
    return [scale, left - box.x * scale, top - box.y * scale];
  });
  return ([x, y]: Point): Point => [x0 + x * 100 * k, y0 + y * 100 * k];
}

/** Draws strokes through points of the drawing, with the mouse. */
export async function dragMouse(page: Page, strokes: Point[][]) {
  const place = await scaleOf(boardOf(page));
  for (const stroke of strokes) {
    const [start, ...rest] = stroke.map(place);
    await page.mouse.move(...start);
    await page.mouse.down();
    for (const point of rest) await page.mouse.move(...point, { steps: 3 });
    await page.mouse.up();
  }
}

/** Draws strokes with one finger. */
export async function dragFinger(page: Page, strokes: Point[][]) {
  const place = await scaleOf(boardOf(page));
  const touch = await fingerOn(page);
  for (const stroke of strokes) {
    const [start, ...rest] = stroke.map(place);
    await touch("touchStart", start);
    for (const point of rest) await touch("touchMove", point);
    await touch("touchEnd");
  }
}

/** Playwright has no finger that moves, but the browser has. */
export async function fingerOn(page: Page) {
  const session = await page.context().newCDPSession(page);
  return (type: "touchStart" | "touchMove" | "touchEnd", at?: Point) =>
    session.send("Input.dispatchTouchEvent", {
      type,
      touchPoints: at ? [{ x: at[0], y: at[1] }] : [],
    });
}

/** The centres of the cells of a loop in their order, the first one twice. */
export function centresOf({ n, lines }: Solution): Point[] {
  const grid = new Grid(n);
  const next = new Map<number, number[]>();
  for (const side of lines) {
    const [a, b] = grid.sideCells(side);
    next.set(a, [...(next.get(a) ?? []), b]);
    next.set(b, [...(next.get(b) ?? []), a]);
  }
  const start = grid.sideCells(lines[0])[0];
  const cells = [start];
  for (let last = -1, cell = start; ;) {
    const step = next.get(cell)!.find((other) => other !== last)!;
    last = cell;
    cell = step;
    cells.push(cell);
    if (cell === start) break;
  }
  expect(cells).toHaveLength(lines.length + 1);
  return cells.map((cell) => {
    const [r, c] = grid.cellRC(cell);
    return [c + 0.5, r + 0.5];
  });
}

/** Cuts a path into strokes of so many steps; each goes on from the last. */
export function strokesOf(path: Point[], steps: number): Point[][] {
  const strokes: Point[][] = [];
  for (let k = 0; k < path.length - 1; k += steps) {
    strokes.push(path.slice(k, k + steps + 1));
  }
  return strokes;
}
