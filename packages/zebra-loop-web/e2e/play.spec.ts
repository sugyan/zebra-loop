import { expect, test } from "@playwright/test";
import {
  boardOf,
  centresOf,
  dragFinger,
  dragMouse,
  errorsOf,
  generate,
  headerOf,
  nativePuzzles,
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

for (const n of [6, 8, 10]) {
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
