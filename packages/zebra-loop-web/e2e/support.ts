import { readFileSync } from "node:fs";
import {
  expect,
  type FrameLocator,
  type Locator,
  type Page,
} from "@playwright/test";
import init, { generate_puzzle, next_hint } from "zebra-loop-wasm";
import type {
  Board,
  Difficulty,
  GenerateResult,
  Hint,
  Puzzle,
  Solution,
  Step,
} from "zebra-loop-player";
import { Grid } from "../../zebra-loop-player/src/grid";
import { defaultMessages } from "../../zebra-loop-player/src/messages/en";
import { PUZZLE_SIZES } from "../../zebra-loop-player/src/types";
import { derive } from "../../zebra-loop-player/src/utils/derive";
import { decodePuzzle } from "../../zebra-loop-player/src/utils/encoding";
import { marksOf } from "../../zebra-loop-player/src/utils/marks";
import { keepBoard } from "../../zebra-loop-player/src/utils/storage";

/** What the player says, for the tests that look for it. */
export { defaultMessages };

/**
 * A puzzle that the generator makes, with what it is asked for: a difficulty, or
 * `null` for whatever comes first.
 */
export interface Generated extends GenerateResult {
  seed: string;
  asked: Difficulty | null;
  version: number;
}

const read = (path: string) => readFileSync(new URL(path, import.meta.url));

interface WireCall {
  function: string;
  arguments: { n: number; seed: string; difficulty: Difficulty | null };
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
      PUZZLE_SIZES.some((n) => n === call.arguments.n),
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

/** A board in a game that follows the hints, and the hint that comes for it. */
export interface Position {
  board: Board;
  hint: Extract<Hint, { kind: "step" }>;
}

/**
 * A game that does what each hint says, from the empty board to the solved one.
 * The hints are those of the package in Node, which has to be running: that is
 * after `generate`.
 */
export function followHints({ puzzle, solution }: Generated): Position[] {
  const positions: Position[] = [];
  let board: Board = { lines: [], crosses: [] };
  for (;;) {
    const hint = nativeHint(puzzle, solution, board);
    if (hint.kind === "solved") return positions;
    if (hint.kind !== "step") throw new Error(`a hint that is ${hint.kind}`);
    positions.push({ board, hint });
    board = withMarks(board, hint.marks);
  }
}

/** A board with more marks on it. */
export function withMarks(board: Board, marks: Step["marks"]): Board {
  const add = (sides: readonly number[], wanted: string) =>
    [
      ...sides,
      ...marks.flatMap(([side, mark]) => (mark === wanted ? [side] : [])),
    ].sort((a, b) => a - b);
  return {
    lines: add(board.lines, "line"),
    crosses: add(board.crosses, "cross"),
  };
}

/** The hint for a board as the player shows it, with its automatic crosses. */
function nativeHint(puzzle: Puzzle, solution: Solution, board: Board): Hint {
  const { autoCrosses } = derive(puzzle, marksOf(puzzle, board), {
    autoCrosses: true,
  });
  const shown = withMarks(
    board,
    autoCrosses.map((side) => [side, "cross"]),
  );
  return JSON.parse(
    next_hint(
      JSON.stringify(puzzle),
      JSON.stringify(solution),
      JSON.stringify(shown),
    ),
  );
}

/** The parameters in the URL of a puzzle, in the order in which they are written. */
export const searchOf = ({ puzzle, seed, asked, version }: Generated) =>
  `?n=${puzzle.n}&seed=${seed}${asked ? `&difficulty=${asked}` : ""}&v=${version}`;

export const boardOf = (page: Page | FrameLocator) =>
  page.locator(".zebra-playable");
/** The panel of an open hint. */
export const hintOf = (page: Page | FrameLocator) =>
  page.locator("[data-slot=hint]");
/**
 * A button by its whole name. The button of an open hint takes no press for a
 * moment after it has turned into another one, and is found only after that.
 */
export const buttonOf = (
  page: Page | FrameLocator | Locator,
  name: string,
): Locator =>
  page
    .getByRole("button", { name, exact: true })
    .locator("xpath=self::*[not(@data-settling)]");
export const headerOf = (page: Page) => page.locator("[data-slot=header]");
export const search = (page: Page) => new URL(page.url()).search;

/** The puzzle on the screen. */
export async function puzzleOn(page: Page): Promise<Puzzle> {
  const text = await boardOf(page).getAttribute("data-puzzle");
  return decodePuzzle(text!);
}

/** The marks on the screen, without the automatic crosses. */
export const marksOn = (page: Page): Promise<Board> =>
  boardOf(page).evaluate((board) => {
    const sides = (selector: string) =>
      [...board.querySelectorAll<SVGElement>(selector)]
        .map((mark) => Number(mark.dataset.side))
        .sort((a, b) => a - b);
    return {
      lines: sides(".zebra-segment"),
      crosses: sides(".zebra-cross:not(.zebra-auto)"),
    };
  });

/** Opens a puzzle with some marks, as after a reload in the middle of a game. */
export async function openAt(page: Page, game: Generated, board: Board) {
  // A page of the site, since the storage belongs to it.
  await page.goto("/favicon.svg");
  let kept: [key: string, text: string] | undefined;
  keepBoard(
    {
      getItem: () => null,
      setItem: (...entry) => (kept = entry),
      removeItem: () => {},
    },
    game.puzzle,
    board,
  );
  await page.evaluate((entry) => {
    sessionStorage.clear();
    if (entry) sessionStorage.setItem(...entry);
  }, kept);
  await page.goto(`/${searchOf(game)}`);
  await expect(boardOf(page)).toBeVisible();
  expect(await marksOn(page)).toEqual(board);
}

/**
 * Makes the worker of the page compute for ever once it gets its next call, so
 * that only its end can stop it.
 */
export async function neverFinish(page: Page) {
  expect(page.workers()).toHaveLength(1);
  await page.workers()[0].evaluate(() => {
    self.onmessage = () => {
      for (;;);
    };
  });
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

/** Lines with tallies, a loop that closes too early, a crowded cell, a cross. */
export async function drawSome(page: Page, n: number) {
  const last = n - 0.5;
  await dragMouse(page, [
    [
      [0.5, 0.5],
      [last, 0.5],
      [last, 2.5],
    ],
    [
      [0.5, 0.5],
      [0.5, 3.5],
      [1.5, 3.5],
      [1.5, 1.5],
      [2.5, 1.5],
      [2.5, 3.5],
    ],
    [
      [3.5, 3.5],
      [4.5, 3.5],
      [4.5, 4.5],
      [3.5, 4.5],
      [3.5, 3.5],
    ],
    [
      [1.5, last],
      [n - 1.5, last],
    ],
  ]);
  const place = await scaleOf(boardOf(page));
  await page.mouse.click(...place([n - 2, 1.5]));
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

/** A number outside the grid, by its grid line: `v4`, `h6`. */
export const numberOf = (page: Page, line: string) =>
  boardOf(page).locator(`.zebra-count[data-line=${line}]`);

/** Taps the middle of a number, with a finger where there is one. */
export async function tapNumber(page: Page, line: string, hasTouch: boolean) {
  const { x, y, width, height } = (await numberOf(page, line).boundingBox())!;
  const at = [x + width / 2, y + height / 2] as const;
  await (hasTouch ? page.touchscreen.tap(...at) : page.mouse.click(...at));
}

/**
 * Gives the page the time to follow a change: the height of what is around the
 * board is told in the next frame.
 */
export const nextFrames = (page: Page) =>
  page.evaluate(
    () =>
      new Promise((done) =>
        requestAnimationFrame(() => requestAnimationFrame(done)),
      ),
  );

/**
 * The letters of a test that sees whether the texts fit or keep their places: as
 * the page has them, and wider. The texts of a host can be longer than those of
 * the player, and break their lines elsewhere.
 */
export const LETTERS = ["own", "wider"] as const;

/**
 * Gives every text on the page the letters of a test, until the page is opened
 * anew. The wider ones make a text about a fifth longer. The numbers that a
 * board draws and a seed that is typed keep theirs, as they do in any language.
 */
export async function setLetters(
  page: Page,
  letters: (typeof LETTERS)[number],
) {
  if (letters === "own") return;
  await page.addStyleTag({
    content: `
      main :not(svg, svg *, input), input::placeholder { letter-spacing: 0.1em; }
      main :is(svg, input) { letter-spacing: normal; }
    `,
  });
  await nextFrames(page);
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

/**
 * How a part of the page looks: the colour that is painted behind it, and the
 * texts in it that are hard to read on what is behind them, each with its
 * contrast. That is the one of WCAG 2, which wants 4.5 for a text. The drawing
 * of the board is left out, and so is what is not visible or disabled.
 */
export const lookOf = (
  part: Locator,
): Promise<{ ground: number[]; hardToRead: string[] }> =>
  part.evaluate((root) => {
    type Rgba = [r: number, g: number, b: number, a: number];
    // Whatever way a colour is written, a canvas paints it in this one.
    const canvas = document.createElement("canvas");
    canvas.width = canvas.height = 1;
    const context = canvas.getContext("2d", { willReadFrequently: true })!;
    const read = (colour: string): Rgba => {
      context.clearRect(0, 0, 1, 1);
      context.fillStyle = colour;
      context.fillRect(0, 0, 1, 1);
      const [r, g, b, a] = context.getImageData(0, 0, 1, 1).data;
      return [r, g, b, a / 255];
    };
    const over = ([r, g, b, a]: Rgba, [r2, g2, b2]: Rgba): Rgba => [
      r * a + r2 * (1 - a),
      g * a + g2 * (1 - a),
      b * a + b2 * (1 - a),
      1,
    ];
    /** What is painted behind the texts of an element. */
    const behind = (element: Element | null): Rgba => {
      if (!element) return [255, 255, 255, 1];
      const own = read(getComputedStyle(element).backgroundColor);
      return own[3] === 1 ? own : over(own, behind(element.parentElement));
    };
    const luminance = (colour: Rgba) => {
      const [r, g, b] = colour.slice(0, 3).map((part) => {
        const c = part / 255;
        return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
      });
      return 0.2126 * r + 0.7152 * g + 0.0722 * b;
    };
    const elements = [...root.querySelectorAll("*")].filter(
      (element) =>
        !element.closest("svg, option, :disabled") &&
        element.checkVisibility({ visibilityProperty: true }) &&
        (element.matches("input, select") ||
          [...element.childNodes].some(
            (node) =>
              node.nodeType === Node.TEXT_NODE && node.nodeValue!.trim(),
          )),
    );
    if (elements.length === 0) throw new Error("there is no text");
    const hardToRead = elements.flatMap((element) => {
      const ground = behind(element);
      const text = over(read(getComputedStyle(element).color), ground);
      const [low, high] = [luminance(text), luminance(ground)].sort(
        (a, b) => a - b,
      );
      const contrast = (high + 0.05) / (low + 0.05);
      return contrast < 4.5
        ? [
            `${element.textContent || element.localName}: ${contrast.toFixed(2)}`,
          ]
        : [];
    });
    return { ground: behind(root).slice(0, 3), hardToRead };
  });
