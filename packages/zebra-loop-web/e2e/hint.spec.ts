import { readFileSync } from "node:fs";
import { expect, test, type Page } from "@playwright/test";
import { Grid } from "../../zebra-loop-player/src/grid";
import { closedSides } from "../../zebra-loop-player/src/utils/marks";
import {
  TEXTS,
  boardOf,
  buttonOf,
  dragFinger,
  dragMouse,
  errorsOf,
  followHints,
  generate,
  hintOf,
  lookOf,
  marksOn,
  neverFinish,
  openAt,
  searchOf,
} from "./support";

/*
 * Hints of the real engine: from its worker, through the player, onto the board.
 * What they have to be is what the package gives in Node.
 */

const texts = TEXTS.en;
const EMPTY = { lines: [], crosses: [] };

/** The two stages of a hint, as the panel tells them. */
const STAGE = "data-stage";

const hintButton = (page: Page) => buttonOf(page, texts.hint);
const inHint = (page: Page, name: string) => buttonOf(hintOf(page), name);
/** The hollow marks in the picture of a hint, in the order of their sides. */
const ghostsOn = (page: Page) =>
  boardOf(page)
    .locator("[data-layer=ghosts] [data-mark]")
    .evaluateAll((ghosts) =>
      ghosts
        .map((ghost) => (ghost as SVGElement).dataset)
        .map(({ side, mark }) => [Number(side), mark])
        .sort(([a], [b]) => Number(a) - Number(b)),
    );

test("a hint tells its place, then its reason, and sets its marks", async ({
  page,
  hasTouch,
}) => {
  const errors = errorsOf(page);
  const game = await generate(8, "77", "hard");
  const [{ hint }, second] = followHints(game);
  await page.goto(searchOf(game));
  const press = async (name: string) => {
    const button = buttonOf(page, name);
    await (hasTouch ? button.tap() : button.click());
  };
  const panel = hintOf(page);
  const text = panel.locator("p");
  await expect(panel).toHaveCount(0);

  await press(texts.hint);
  await expect(panel).toHaveAttribute(STAGE, "place");
  await expect(hintButton(page)).toHaveAccessibleDescription(texts.used(1));
  await expect(inHint(page, texts.showWhy)).toBeVisible();
  await expect(inHint(page, texts.apply)).toHaveCount(0);
  await expect(boardOf(page).locator("[data-layer^=lit]")).not.toHaveCount(0);
  expect(await ghostsOn(page)).toEqual([]);
  const place = await text.textContent();
  expect(place).not.toBe("");

  await press(texts.showWhy);
  await expect(panel).toHaveAttribute(STAGE, "whole");
  await expect(text).not.toHaveText(place!);
  expect(await ghostsOn(page)).toEqual(hint.marks);
  // The marks are only shown yet.
  expect(await marksOn(page)).toEqual(EMPTY);

  // Two taps at one place in a moment would be a double tap, which sets nothing.
  await page.waitForTimeout(hasTouch ? 400 : 0);
  await press(texts.apply);
  await expect(panel).toHaveCount(0);
  expect(await marksOn(page)).toEqual(second.board);
  await expect(hintButton(page)).toHaveAccessibleDescription(texts.used(1));

  await press(texts.hint);
  await expect(panel).toHaveAttribute(STAGE, "place");
  await expect(hintButton(page)).toHaveAccessibleDescription(texts.used(2));
  await press(texts.close);
  await expect(panel).toHaveCount(0);
  expect(await marksOn(page)).toEqual(second.board);
  expect(errors).toEqual([]);
});

for (const [n, difficulty] of [
  [6, "easy"],
  [8, "expert"],
  [10, "master"],
] as const) {
  test(`hints alone solve a game of size ${n}`, async ({ page }, {
    project,
  }) => {
    test.skip(n > 6 && project.name !== "desktop", "one window is enough");
    test.setTimeout(120_000);
    const game = await generate(n, "3", difficulty);
    const positions = followHints(game);
    await page.goto(searchOf(game));
    await expect(boardOf(page)).toBeVisible();
    for (const [k, { board }] of positions.entries()) {
      expect(await marksOn(page), `before hint ${k + 1}`).toEqual(board);
      await hintButton(page).click();
      // Only a step begins with its place: no mistake was found, and no mark was
      // given away without a reason.
      await expect(hintOf(page)).toHaveAttribute(STAGE, "place");
      await inHint(page, texts.showWhy).click();
      await inHint(page, texts.apply).click();
      await expect(hintOf(page)).toHaveCount(0);
    }
    await expect(page.getByText(texts.solved)).toBeVisible();
    await expect(boardOf(page)).toHaveAttribute("data-solved");
    const { lines } = await marksOn(page);
    expect(lines).toEqual(game.solution.lines.toSorted((a, b) => a - b));
    await expect(hintButton(page)).toBeDisabled();
    await expect(hintButton(page)).toHaveAccessibleDescription(
      texts.used(positions.length),
    );
  });
}

test("a hint finds a wrong line and takes it off, and the next one is a step", async ({
  page,
  hasTouch,
}) => {
  const game = await generate(8, "77", "hard");
  const { puzzle, solution } = game;
  const grid = new Grid(puzzle.n);
  const closed = closedSides(puzzle);
  const wrong = closed.findIndex(
    (isClosed, side) => !isClosed && !solution.lines.includes(side),
  );
  await page.goto(searchOf(game));
  await expect(boardOf(page)).toBeVisible();
  const [from, to] = grid.sideCells(wrong).map((cell): [number, number] => {
    const [r, c] = grid.cellRC(cell);
    return [c + 0.5, r + 0.5];
  });
  await (hasTouch ? dragFinger : dragMouse)(page, [[from, to]]);
  expect(await marksOn(page)).toEqual({ lines: [wrong], crosses: [] });

  const marked = boardOf(page).locator(".zebra-segment[data-wrong]");
  await expect(marked).toHaveCount(0);
  await hintButton(page).click();
  await expect(hintOf(page)).toHaveAttribute(STAGE, "whole");
  await expect(inHint(page, texts.apply)).toHaveCount(0);
  await expect(marked).toHaveCount(1);
  await expect(marked).toHaveAttribute("data-side", String(wrong));
  await inHint(page, texts.takeOff).click();
  await expect(hintOf(page)).toHaveCount(0);
  expect(await marksOn(page)).toEqual(EMPTY);

  await hintButton(page).click();
  await expect(hintOf(page)).toHaveAttribute(STAGE, "place");
  await inHint(page, texts.showWhy).click();
  expect(await ghostsOn(page)).toEqual(followHints(game)[0].hint.marks);
});

test("a hint comes from the worker that took over after Cancel", async ({
  page,
}) => {
  await page.goto("/");
  const generateButton = buttonOf(page, texts.generate);
  await generateButton.click();
  await expect(boardOf(page)).toBeVisible();
  await buttonOf(page, texts.newPuzzle).click();
  await neverFinish(page);
  await generateButton.click();
  await buttonOf(page, texts.cancel).click();
  await generateButton.click();
  await expect(boardOf(page)).toBeVisible();
  await hintButton(page).click();
  await expect(hintOf(page)).toHaveAttribute(STAGE, "place");
  await inHint(page, texts.showWhy).click();
  await inHint(page, texts.apply).click();
  const { lines, crosses } = await marksOn(page);
  expect(lines.length + crosses.length).toBeGreaterThan(0);
});

test("a hint after a reload is the one for the board as it was", async ({
  page,
}) => {
  const game = await generate(8, "77", "hard");
  const positions = followHints(game);
  await page.goto(searchOf(game));
  for (let k = 0; k < 3; k++) {
    await hintButton(page).click();
    await inHint(page, texts.showWhy).click();
    await inHint(page, texts.apply).click();
    await expect(hintOf(page)).toHaveCount(0);
  }
  await hintButton(page).click();
  await inHint(page, texts.showWhy).click();
  const text = await hintOf(page).textContent();

  await page.reload();
  await expect(boardOf(page)).toBeVisible();
  await expect(hintOf(page)).toHaveCount(0);
  expect(await marksOn(page)).toEqual(positions[3].board);
  await hintButton(page).click();
  await expect(hintOf(page)).toHaveAttribute(STAGE, "place");
  await inHint(page, texts.showWhy).click();
  await expect(hintOf(page)).toHaveText(text!);
  expect(await ghostsOn(page)).toEqual(positions[3].hint.marks);
});

test.describe("in the dark look", () => {
  test.use({ colorScheme: "dark" });

  test("a hint and its picture can be read", async ({ page }) => {
    const css = readFileSync(
      new URL("../../zebra-loop-player/src/styles/app.css", import.meta.url),
      "utf8",
    );
    const dark = css.slice(css.indexOf("@variant dark"));
    /** A colour of the dark board, in the words of the browser. */
    const colour = (name: string) => {
      const [, value] = dark.match(
        new RegExp(`--_zebra-${name}: var\\(--zebra-${name}, (.+)\\);`),
      )!;
      return page.evaluate((colour) => {
        const probe = document.body.appendChild(document.createElement("i"));
        probe.style.color = colour;
        const { color } = getComputedStyle(probe);
        probe.remove();
        return color;
      }, value);
    };

    // The slate-800 of the panel, and nothing that is hard to read on it.
    const PANEL = { ground: [29, 41, 61], hardToRead: [] };

    // The step that lights up the most: marks with labels, and a place.
    const game = await generate(10, "2", "master");
    const { board } = followHints(game).find(
      ({ hint }) => hint.technique === "deep-what-if",
    )!;
    await openAt(page, game, board);
    await hintButton(page).click();
    const panel = hintOf(page);
    await expect(panel).toHaveAttribute(STAGE, "place");
    expect(await lookOf(panel)).toEqual(PANEL);
    const lit = boardOf(page).locator(".zebra-lit-side");
    await expect(lit).toHaveCSS("stroke", await colour("hint"));

    await inHint(page, texts.showWhy).click();
    await expect(panel).toHaveAttribute(STAGE, "whole");
    expect(await lookOf(panel)).toEqual(PANEL);
    const ghosts = boardOf(page).locator("[data-layer=ghosts]");
    expect(await ghostsOn(page)).not.toHaveLength(0);
    await expect(ghosts).toHaveCSS("stroke", await colour("hint"));
    for (const [part, property, name] of [
      [".zebra-hollow", "stroke", "hint-fill"],
      ["[data-assumed] text", "fill", "background"],
      [".zebra-ghost-label:not([data-assumed]) text", "fill", "count"],
    ] as const) {
      await expect(ghosts.locator(part).first()).toHaveCSS(
        property,
        await colour(name),
      );
    }
    await expect(boardOf(page).locator(".zebra-background")).toHaveCSS(
      "fill",
      await colour("background"),
    );
  });
});
