import { expect, test } from "@playwright/test";
import {
  defaultMessages,
  boardOf,
  headerOf,
  puzzleOn,
  search,
} from "./support";

test("without a seed a puzzle comes, and its seed is shown", async ({
  page,
}) => {
  await page.goto("/");
  const seeds = new Set<string>();
  for (let k = 0; k < 2; k++) {
    await page.getByRole("button", { name: "Generate" }).click();
    await expect(boardOf(page)).toBeFocused();
    const line = await page.getByText(/^Seed: \d{1,9}$/).textContent();
    const seed = line!.replace("Seed: ", "");
    await expect
      .poll(() => search(page))
      .toMatch(new RegExp(`^\\?n=6&seed=${seed}&difficulty=easy&v=\\d+$`));
    seeds.add(seed);
    await page.getByRole("button", { name: "New puzzle" }).click();
  }
  expect(seeds.size).toBe(2);
});

test("a typed seed gives the same puzzle twice", async ({ page }) => {
  await page.goto("/");
  const puzzles = [];
  for (let k = 0; k < 2; k++) {
    await page.getByLabel("Size").selectOption("8");
    await page.getByLabel("Difficulty").selectOption("medium");
    await page.getByLabel("Seed", { exact: true }).fill("12345678901234567890");
    await page.keyboard.press("Enter");
    puzzles.push(await puzzleOn(page));
    await expect(page.getByText("Seed: 12345678901234567890")).toBeVisible();
    await page.getByRole("button", { name: "New puzzle" }).click();
  }
  expect(puzzles[0].n).toBe(8);
  expect(puzzles[1]).toEqual(puzzles[0]);
});

test("a seed that is no number is refused in words", async ({ page }) => {
  await page.goto("/");
  await page.getByLabel("Seed", { exact: true }).fill("12a");
  await page.getByRole("button", { name: "Generate" }).click();
  await expect(page.getByRole("alert")).toHaveText(defaultMessages.seedInvalid);
  await expect(boardOf(page)).toHaveCount(0);
  expect(search(page)).toBe("");
});

test("every difficulty gives a puzzle that has it", async ({ page }) => {
  await page.goto("/");
  for (const name of ["Easy", "Medium", "Hard", "Expert", "Master"]) {
    await page.getByLabel("Difficulty").selectOption(name);
    await page.getByRole("button", { name: "Generate" }).click();
    await expect(headerOf(page)).toContainText(name);
    expect((await puzzleOn(page)).n).toBe(6);
    // Nothing above the player says that it has another one.
    const note = page.locator(".zebra-app > :not(.zebra-player) [role=status]");
    await expect(note).toHaveCount(0);
    await page.getByRole("button", { name: "New puzzle" }).click();
  }
});
