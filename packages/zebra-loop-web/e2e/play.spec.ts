import { expect, test } from "@playwright/test";
import { Grid } from "../../zebra-loop-player/src/grid";
import { PUZZLE_SIZES } from "../../zebra-loop-player/src/types";
import { closedSides } from "../../zebra-loop-player/src/utils/marks";
import {
  defaultMessages,
  boardOf,
  buttonOf,
  centresOf,
  dragFinger,
  dragMouse,
  errorsOf,
  generate,
  headerOf,
  nativePuzzles,
  openAt,
  puzzleOn,
  search,
  searchOf,
  strokesOf,
} from "./support";

test("the browser makes the puzzles that the native code makes", async ({
  page,
}) => {
  expect(nativePuzzles.length).toBeGreaterThanOrEqual(10);
  for (const native of nativePuzzles) {
    await page.goto(searchOf(native));
    await expect(boardOf(page)).toBeVisible();
    expect(await puzzleOn(page), searchOf(native)).toEqual(native.puzzle);
    const name = new RegExp(native.difficulty, "i");
    await expect(headerOf(page)).toContainText(name);
    // Nothing is said about the link.
    await expect(page.getByRole("button", { name: "Close" })).toHaveCount(0);
  }
});

for (const n of PUZZLE_SIZES) {
  test(`a game of size ${n} from the link to the solved puzzle`, async ({
    page,
    hasTouch,
  }) => {
    const errors = errorsOf(page);
    const game =
      nativePuzzles.find(
        ({ puzzle, asked }) => puzzle.n === n && asked === "hard",
      ) ?? (await generate(n, "18446744073709551615", "hard"));
    const url = searchOf(game);
    await page.goto(url);
    await expect(boardOf(page)).toBeVisible();
    expect(await puzzleOn(page)).toEqual(game.puzzle);

    const strokes = strokesOf(centresOf(game.solution), 7);
    const drag = hasTouch ? dragFinger : dragMouse;
    await drag(page, strokes.slice(0, -1));
    await expect(page.getByText("Solved!")).toHaveCount(0);
    await drag(page, strokes.slice(-1));
    await expect(page.getByText("Solved!")).toBeVisible();
    await expect(boardOf(page)).toHaveAttribute("data-solved");
    expect(search(page)).toBe(url);

    await page.reload();
    await expect(page.getByText("Solved!")).toBeVisible();
    await expect(boardOf(page).locator(".zebra-segment")).toHaveCount(
      game.solution.lines.length,
    );
    expect(search(page)).toBe(url);

    await page.getByRole("button", { name: "New puzzle" }).click();
    await expect(page.getByRole("button", { name: "Generate" })).toBeVisible();
    await expect(boardOf(page)).toHaveCount(0);
    expect(search(page)).toBe("");
    expect(errors).toEqual([]);
  });
}

test("a solved puzzle leads to the next one, of the same size and difficulty", async ({
  page,
  hasTouch,
}) => {
  const errors = errorsOf(page);
  const game = await generate(8, "77", "hard");
  await page.goto(searchOf(game));
  await expect(boardOf(page)).toBeVisible();
  const drag = hasTouch ? dragFinger : dragMouse;
  await drag(page, strokesOf(centresOf(game.solution), 7));
  await buttonOf(page, defaultMessages.nextPuzzle).click();

  await expect(boardOf(page)).not.toHaveAttribute("data-solved");
  await expect(boardOf(page)).toBeFocused();
  await expect(boardOf(page).locator(".zebra-segment")).toHaveCount(0);
  const params = new URLSearchParams(search(page));
  expect([params.get("n"), params.get("difficulty")]).toEqual(["8", "hard"]);
  const seed = params.get("seed")!;
  expect(seed).not.toBe(game.seed);
  await expect(page.getByText(defaultMessages.seedOf(seed))).toBeVisible();
  // The link is that of the puzzle on the screen.
  const next = await generate(8, seed, "hard");
  expect(await puzzleOn(page)).toEqual(next.puzzle);
  expect(errors).toEqual([]);
});

test("one line too many across the whole loop is red at its two cells only", async ({
  page,
}) => {
  const texts = defaultMessages;
  const game = await generate(8, "103", "hard");
  const { puzzle, solution } = game;
  const grid = new Grid(puzzle.n);
  const closed = closedSides(puzzle);
  const surplus = closed.findIndex(
    (isClosed, side) => !isClosed && !solution.lines.includes(side),
  );
  const lines = [...solution.lines, surplus].sort((a, b) => a - b);
  await openAt(page, game, { lines, crosses: [] });
  const cells = grid.sideCells(surplus);

  const crowded = boardOf(page).locator(".zebra-crowded");
  await expect(crowded).toHaveCount(2);
  for (const [i, cell] of cells.entries()) {
    await expect(crowded.nth(i)).toHaveAttribute("data-cell", String(cell));
    await expect(crowded.nth(i)).not.toHaveCSS("fill", "rgb(0, 0, 0)");
  }
  const red = await boardOf(page)
    .locator(".zebra-segment[data-broken]")
    .evaluateAll((segments) =>
      segments.map((segment) => Number((segment as SVGElement).dataset.side)),
    );
  expect(red).toEqual(
    lines.filter((side) =>
      grid.sideCells(side).some((cell) => cells.includes(cell)),
    ),
  );
  expect(red).toHaveLength(5);
  const line = page.getByText(texts.ruleBroken).filter({ visible: true });
  await expect(line).toContainText(texts.ruleCrowded(2));
  await expect(line).not.toContainText(texts.ruleEarly);
});
