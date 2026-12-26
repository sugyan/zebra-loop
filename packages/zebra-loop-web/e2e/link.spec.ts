import { expect, test } from "@playwright/test";
import {
  MESSAGES,
  boardOf,
  buttonOf,
  hintOf,
  generate,
  nativePuzzles,
  puzzleOn,
  search,
  searchOf,
} from "./support";

const [native] = nativePuzzles;

test("a link of another version opens the puzzle of this one, and says so", async ({
  page,
}) => {
  await page.goto(searchOf({ ...native, version: native.version + 1 }));
  const notice = page.getByText(
    "The generator has changed since this link was made, so this may be a different puzzle.",
  );
  await expect(notice).toBeVisible();
  expect(await puzzleOn(page)).toEqual(native.puzzle);
  // The URL is for the puzzle that is shown, so that a reload says nothing.
  expect(search(page)).toBe(searchOf(native));
  await page.getByRole("button", { name: MESSAGES.en.close }).click();
  await expect(notice).toHaveCount(0);
  await expect(boardOf(page)).toBeVisible();
  await page.reload();
  await expect(boardOf(page)).toBeVisible();
  expect(await puzzleOn(page)).toEqual(native.puzzle);
  await expect(notice).toHaveCount(0);
});

test("a link with a wrong value opens the form with what is right", async ({
  page,
}) => {
  await page.goto("/?n=8&seed=5&difficulty=extreme");
  await expect(
    page.getByText("This link does not lead to a puzzle."),
  ).toBeVisible();
  await expect(page.getByLabel("Size")).toHaveValue("8");
  await expect(page.getByLabel("Seed", { exact: true })).toHaveValue("5");
  expect(search(page)).toBe("?n=8&seed=5");
  await page.getByRole("button", { name: "Generate" }).click();
  const { puzzle } = await generate(8, "5", "easy");
  expect(await puzzleOn(page)).toEqual(puzzle);
});

test("the language changes in the middle of a game", async ({ page }) => {
  await page.goto(searchOf(native));
  await page.getByRole("button", { name: "Check" }).click();
  await page.getByRole("button", { name: "日本語" }).click();
  await expect(page.getByRole("button", { name: "チェック" })).toBeVisible();
  await expect(page.locator("html")).toHaveAttribute("lang", "ja");
  expect(await puzzleOn(page)).toEqual(native.puzzle);
  expect(search(page)).toBe(`${searchOf(native)}&lang=ja`);
  await page.reload();
  await expect(page.getByRole("button", { name: "チェック" })).toBeVisible();
  await page.getByRole("button", { name: "English" }).click();
  await expect(page.getByRole("button", { name: "Check" })).toBeVisible();
});

test("How to play opens and closes", async ({ page }) => {
  await page.goto("/");
  const dialog = page.getByRole("dialog", { name: "How to play" });
  const open = page.getByRole("button", { name: "How to play" });
  await open.click();
  await expect(dialog).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(dialog).toHaveCount(0);
  await page.goto(searchOf(native));
  await open.click();
  await expect(dialog).toBeVisible();
  await dialog.getByRole("button", { name: "Got it" }).click();
  await expect(dialog).toHaveCount(0);
  await expect(boardOf(page)).toBeVisible();
});

test("the page works in a frame that has no origin of its own", async ({
  page,
  baseURL,
}) => {
  // A site that lets its page into such a frame has to share its files.
  await page.route("**/*", async (route) => {
    const response = await route.fetch();
    await route.fulfill({
      response,
      headers: { ...response.headers(), "access-control-allow-origin": "*" },
    });
  });
  await page.route("**/host.html", (route) =>
    route.fulfill({
      contentType: "text/html",
      body: `<iframe sandbox="allow-scripts" src="/${searchOf(native).replaceAll("&", "&amp;")}" width="350" height="620"></iframe>`,
    }),
  );
  await page.goto(`${baseURL}/host.html`);
  const frame = page.frameLocator("iframe");
  const board = frame.locator(".zebra-playable");
  await expect(board).toBeVisible();
  expect(await page.frames()[1].evaluate(() => window.origin)).toBe("null");
  await board.press("Shift+ArrowRight");
  await expect(board.locator(".zebra-segment")).toHaveCount(1);
  await frame.getByRole("button", { name: "New puzzle" }).click();
  const question = frame.getByRole("dialog");
  await question.getByRole("button", { name: "New puzzle" }).click();
  await frame.getByLabel("Seed", { exact: true }).fill("9");
  await frame.getByRole("button", { name: "Generate" }).click();
  await expect(frame.getByText("Seed: 9")).toBeVisible();
  await expect(board).toBeVisible();
  const marks = board.locator(".zebra-segment, .zebra-cross");
  await expect(marks).toHaveCount(0);
  await buttonOf(frame, MESSAGES.en.hint).click();
  await expect(hintOf(frame)).toHaveAttribute("data-stage", "place");
  await buttonOf(hintOf(frame), MESSAGES.en.showWhy).click();
  await buttonOf(hintOf(frame), MESSAGES.en.apply).click();
  await expect(marks).not.toHaveCount(0);
});
