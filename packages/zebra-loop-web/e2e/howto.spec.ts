import { expect, test, type Locator, type Page } from "@playwright/test";
import { LADDER } from "../../zebra-loop-player/src/engine/hint";
import { HINT_TEXTS } from "../../zebra-loop-player/src/hints/texts";
import { techniqueName } from "../../zebra-loop-player/src/hints/words";
import { DIFFICULTIES } from "../../zebra-loop-player/src/types";
import {
  TEXTS,
  boardOf,
  buttonOf,
  followHints,
  generate,
  headerOf,
  hintOf,
  openAt,
  search,
  type Generated,
  type Position,
} from "./support";

/*
 * Finding one's way in How to play: by its contents, and from a hint to the
 * lesson of its technique.
 */

const windowOf = (page: Page) => page.getByRole("dialog");
/** What scrolls in the window. */
const contentOf = (page: Page) => windowOf(page).getByRole("region");

/**
 * Where a part is in what one sees of the window: how far below the contents it
 * begins, in px, and whether it is what one sees there, at its first line.
 */
const placeOf = (part: Locator) =>
  part.evaluate((element) => {
    const { left, top } = element.getBoundingClientRect();
    const contents = element.closest("[role=region]")!.querySelector("nav")!;
    return {
      below: Math.round(top - contents.getBoundingClientRect().bottom),
      isSeen: element.contains(document.elementFromPoint(left + 4, top + 12)),
    };
  });

for (const lang of ["en", "ja"] as const) {
  test(`the contents lead to every section from everywhere, ${lang}`, async ({
    page,
  }) => {
    await page.goto(`/?lang=${lang}`);
    const address = page.url();
    const { howToPlay, contents, rules, controls } = TEXTS[lang];
    await buttonOf(page, howToPlay).click();
    const content = contentOf(page);
    const links = page
      .getByRole("navigation", { name: contents, exact: true })
      .getByRole("link");
    const titles = [
      rules.title,
      controls.title,
      HINT_TEXTS[lang].techniquesTitle,
    ];
    await expect(links).toHaveText(titles);
    const ends = await content.evaluate((element) => [
      0,
      element.scrollHeight - element.clientHeight,
    ]);
    for (const from of ends) {
      for (const [i, name] of titles.entries()) {
        await content.evaluate((element, y) => element.scrollTo(0, y), from);
        const link = links.nth(i);
        // Playwright would scroll to a link that is not in view.
        await expect(link).toBeInViewport({ ratio: 1 });
        const { height } = (await link.boundingBox())!;
        expect(height).toBeGreaterThanOrEqual(40);
        await link.click();
        const title = content.getByRole("heading", { name, exact: true });
        const { below, isSeen } = await placeOf(title);
        expect(isSeen, `${name} from ${from}`).toBe(true);
        // The first one stands a little lower when nothing is scrolled.
        expect(below, `${name} from ${from}`).toBeGreaterThanOrEqual(0);
        expect(below, `${name} from ${from}`).toBeLessThanOrEqual(16);
        await expect(title).toBeFocused();
      }
    }
    expect(page.url()).toBe(address);
  });
}

test("the keys go to a section, and on from there", async ({ page }) => {
  await page.goto("/");
  await buttonOf(page, TEXTS.en.howToPlay).press("Enter");
  const content = contentOf(page);
  await expect(content).toBeFocused();
  for (let i = 0; i < 3; i++) await page.keyboard.press("Tab");
  await page.keyboard.press("Enter");
  const title = content.getByRole("heading", { name: "Techniques" });
  await expect(title).toBeFocused();
  // What the focus goes to next is not under the contents.
  const summaries = content.locator("[data-technique] > summary");
  const { below } = await placeOf(title);
  expect(below).toBeGreaterThanOrEqual(0);
  await page.keyboard.press("Tab");
  await expect(summaries.first()).toBeFocused();
  await page.keyboard.press("Tab");
  await page.keyboard.press("Shift+Tab");
  expect((await placeOf(summaries.first())).below).toBeGreaterThanOrEqual(0);
  // The keys scroll what they are in.
  const before = await content.evaluate(({ scrollTop }) => scrollTop);
  await page.keyboard.press("PageDown");
  await expect
    .poll(() => content.evaluate(({ scrollTop }) => scrollTop))
    .toBeGreaterThan(before);
});

test("the part about the keyboard is folded under a finger", async ({
  page,
  hasTouch,
}) => {
  await page.goto("/");
  await buttonOf(page, TEXTS.en.howToPlay).click();
  const { keys, undoKeysText } = TEXTS.en.controls;
  const text = windowOf(page).getByText(undoKeysText);
  if (hasTouch) {
    await expect(text).toBeHidden();
    await windowOf(page).getByText(keys, { exact: true }).tap();
  }
  await expect(text).toBeVisible();
});

test("a hint leads to the lesson of its technique, and is still there after it", async ({
  page,
  hasTouch,
}) => {
  test.setTimeout(120_000);
  // A step of every difficulty, from as few games as have them all.
  const steps = new Map<string, { game: Generated; position: Position }>();
  const difficultyOf = ({ hint }: Position) =>
    LADDER.find(({ technique }) => technique === hint.technique)!.difficulty;
  for (const seed of ["105", "2", "3", "77"]) {
    if (steps.size === DIFFICULTIES.length) break;
    const game = await generate(8, seed, "master");
    for (const position of followHints(game)) {
      const difficulty = difficultyOf(position);
      if (!steps.has(difficulty)) steps.set(difficulty, { game, position });
    }
  }
  expect([...steps.keys()].sort()).toEqual([...DIFFICULTIES].sort());

  const texts = TEXTS.en;
  const panel = hintOf(page);
  const press = (button: Locator) => (hasTouch ? button.tap() : button.click());
  for (const [difficulty, { game, position }] of steps) {
    const { technique } = position.hint;
    const name = techniqueName(technique, "en");
    await openAt(page, game, position.board);
    await press(buttonOf(page, texts.hint));
    const about = buttonOf(panel, texts.aboutTechnique(name));
    const lesson = contentOf(page).locator(`[data-technique=${technique}]`);
    for (const stage of ["place", "whole"]) {
      if (stage === "whole") await press(buttonOf(panel, texts.showWhy));
      await expect(panel).toHaveAttribute("data-stage", stage);
      // The button that has just turned into another one takes a moment to
      // take a press, and says so for that long.
      await expect(panel.locator("[data-settling]")).toHaveCount(0);
      const told = await panel.innerHTML();
      const address = search(page);
      expect((await about.boundingBox())!.height).toBeGreaterThanOrEqual(39.95);
      for (const opener of [about, buttonOf(headerOf(page), texts.howToPlay)]) {
        await press(opener);
        await expect(contentOf(page)).toBeFocused();
        // Its name and the beginning of its text, right under the contents. Only
        // the last lessons may stand lower, where the window ends.
        const { below, isSeen } = await placeOf(
          lesson.locator("h5, summary").first(),
        );
        expect(isSeen, `${name}, ${difficulty}`).toBe(true);
        expect(below, name).toBeGreaterThanOrEqual(0);
        expect(below, name).toBeLessThan(200);
        const text = lesson.getByText(HINT_TEXTS.en.lessons[technique][0]);
        expect((await placeOf(text)).isSeen, name).toBe(true);
        await page.keyboard.press("Escape");
        await expect(windowOf(page)).toHaveCount(0);
        await expect(opener).toBeFocused();
        await expect(panel).toHaveAttribute("data-stage", stage);
        expect(await panel.innerHTML()).toBe(told);
        expect(search(page)).toBe(address);
      }
    }
  }
  await expect(boardOf(page)).toBeVisible();
});
