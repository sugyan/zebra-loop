import { expect, test, type Page, type Route } from "@playwright/test";
import {
  defaultMessages,
  boardOf,
  buttonOf,
  hintOf,
  neverFinish,
  puzzleOn,
  search,
} from "./support";

const texts = defaultMessages;

/** The file of the WebAssembly package, which the worker fetches. */
const PACKAGE = "**/*.wasm";

const generate = (page: Page) => buttonOf(page, texts.generate);
const cancel = (page: Page) => buttonOf(page, texts.cancel);
/** What the page says of a puzzle that failed: a sentence, and the reason. */
const failure = (page: Page) => page.getByRole("alert");
const NO_SCRIPT =
  "the puzzle generator could not be started: its script did not load";

test("a puzzle that waits for the package can be cancelled", async ({
  page,
}) => {
  const held: Route[] = [];
  await page.route(PACKAGE, (route) => void held.push(route));
  await page.goto("/");
  await page.getByLabel("Size").selectOption("10");
  await page.getByLabel("Difficulty").selectOption("hard");
  await page.getByLabel("Seed", { exact: true }).fill("7");
  // The worker asks for the package before anybody asks for a puzzle.
  await expect.poll(() => held.length).toBe(1);

  await generate(page).click();
  await expect(buttonOf(page, texts.generating)).toBeDisabled();
  await cancel(page).click();
  await expect(generate(page)).toBeEnabled();
  await expect(generate(page)).toBeFocused();
  await expect(page.getByLabel("Size")).toHaveValue("10");
  await expect(page.getByLabel("Difficulty")).toHaveValue("hard");
  await expect(page.getByLabel("Seed", { exact: true })).toHaveValue("7");
  await expect(page.getByRole("alert")).toHaveCount(0);
  expect(search(page)).toBe("");
  // Another worker has taken over, and asks for the package again.
  await expect.poll(() => held.length).toBe(2);

  await generate(page).click();
  await held[1].continue();
  await expect(boardOf(page)).toBeVisible();
  await expect.poll(() => search(page)).toMatch(/^\?n=10&seed=7&/);
});

test("a puzzle that is being computed can be cancelled", async ({ page }) => {
  await page.goto("/");
  const seed = page.getByLabel(texts.seed, { exact: true });
  await seed.fill("7");
  await generate(page).click();
  const puzzle = await puzzleOn(page);
  await buttonOf(page, texts.newPuzzle).click();

  await neverFinish(page);
  await seed.fill("7");
  await generate(page).click();
  await cancel(page).click();
  await expect(generate(page)).toBeFocused();
  await expect(seed).toHaveValue("7");
  await expect(failure(page)).toHaveCount(0);
  expect(search(page)).toBe("");

  // Another worker answers, and the first one does not go on in vain. The
  // browser lets it run for a moment before it stops it by force.
  await generate(page).click();
  expect(await puzzleOn(page)).toEqual(puzzle);
  await expect.poll(() => page.workers().length).toBe(1);
});

test("without the files no other worker starts after Cancel, until they are back", async ({
  page,
}) => {
  await page.goto("/");
  await generate(page).click();
  await expect(boardOf(page)).toBeVisible();
  await buttonOf(page, texts.newPuzzle).click();
  // As after a new version of the site, whose files have other names.
  const files = "**/assets/*";
  await page.route(files, (route) => route.fulfill({ status: 404, body: "" }));

  // The worker that is there needs them no more.
  await generate(page).click();
  await expect(boardOf(page)).toBeVisible();
  await buttonOf(page, texts.newPuzzle).click();

  await neverFinish(page);
  await page.getByLabel(texts.size).selectOption("8");
  await page.getByLabel(texts.seed, { exact: true }).fill("7");
  await generate(page).click();
  await cancel(page).click();
  for (let k = 0; k < 2; k++) {
    await generate(page).click();
    await expect(failure(page)).toHaveText(texts.generateFailed);
    await expect(page.getByText(NO_SCRIPT)).toBeVisible();
    await expect(page.getByLabel(texts.size)).toHaveValue("8");
    await expect(generate(page)).toBeEnabled();
  }
  // The rest of the page is as it was.
  await buttonOf(page, texts.howToPlay).click();
  await buttonOf(page, texts.gotIt).click();

  await page.unroute(files);
  await generate(page).click();
  await expect(boardOf(page)).toBeVisible();
  await expect(failure(page)).toHaveCount(0);
  await buttonOf(page, texts.hint).click();
  await expect(hintOf(page)).toBeVisible();
});

for (const [name, fail, reason] of [
  [
    "is missing",
    (route: Route) => route.fulfill({ status: 404, body: "" }),
    /^the puzzle generator did not load: HTTP status 404 for zebra_loop_wasm_bg.*\.wasm$/,
  ],
  [
    "is out of reach",
    (route: Route) => route.abort("internetdisconnected"),
    /^the puzzle generator did not load: Failed to fetch$/,
  ],
] as const) {
  test(`a package that ${name} is reported, and tried again`, async ({
    page,
  }) => {
    await page.route(PACKAGE, fail);
    await page.goto("/");
    for (let k = 0; k < 2; k++) {
      await generate(page).click();
      await expect(failure(page)).toHaveText(texts.generateFailed);
      await expect(page.getByText(reason)).toBeVisible();
      await expect(generate(page)).toBeEnabled();
    }
    await page.unroute(PACKAGE);
    await generate(page).click();
    await expect(boardOf(page)).toBeVisible();
    await expect(page.getByRole("alert")).toHaveCount(0);
  });
}

test("a worker that is missing is reported, and tried again", async ({
  page,
}) => {
  const script = "**/engine.worker*.js";
  await page.route(script, (route) => route.fulfill({ status: 404, body: "" }));
  await page.goto("/");
  await generate(page).click();
  await expect(page.getByText(NO_SCRIPT)).toBeVisible();
  await page.unroute(script);
  await generate(page).click();
  await expect(boardOf(page)).toBeVisible();
});
