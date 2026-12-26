import { expect, test, type Locator, type Page } from "@playwright/test";
import { LADDER } from "../../zebra-loop-player/src/engine/hint";
import { DIFFICULTIES } from "../../zebra-loop-player/src/types";
import {
  LETTERS,
  defaultMessages,
  boardOf,
  buttonOf,
  followHints,
  generate,
  headerOf,
  hintOf,
  openAt,
  search,
  setLetters,
  type Generated,
  type Position,
} from "./support";

/*
 * Finding one's way in How to play: by its contents, by the list of the
 * techniques, and from a hint to the lesson of its technique.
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

for (const letters of LETTERS) {
  test(`the contents lead to every section from everywhere, ${letters} letters`, async ({
    page,
  }) => {
    await page.goto("/");
    await setLetters(page, letters);
    const address = page.url();
    const { howToPlay, contents, rules, controls } = defaultMessages;
    await buttonOf(page, howToPlay).click();
    const content = contentOf(page);
    const links = page
      .getByRole("navigation", { name: contents, exact: true })
      .getByRole("link");
    const titles = [
      rules.title,
      controls.title,
      defaultMessages.hints.techniquesTitle,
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

for (const letters of LETTERS) {
  test(`the list of the techniques leads to every lesson, ${letters} letters`, async ({
    page,
    hasTouch,
  }) => {
    await page.goto("/");
    await setLetters(page, letters);
    const address = page.url();
    const { howToPlay, contents, difficulties } = defaultMessages;
    const { techniquesList, techniquesTitle, lessons } = defaultMessages.hints;
    const press = (part: Locator) => (hasTouch ? part.tap() : part.click());
    await press(buttonOf(page, howToPlay));
    const content = contentOf(page);
    const toList = page
      .getByRole("navigation", { name: contents, exact: true })
      .getByRole("link", { name: techniquesTitle, exact: true });
    const list = content.getByRole("navigation", {
      name: techniquesList,
      exact: true,
    });
    for (const difficulty of DIFFICULTIES) {
      const group = list.getByRole("group", {
        name: difficulties[difficulty],
        exact: true,
      });
      await expect(group.getByRole("link")).toHaveText(
        LADDER.filter((rung) => rung.difficulty === difficulty).map(
          ({ technique }) => defaultMessages.hints.names[technique],
        ),
      );
    }

    // A finger hits each name and no other.
    await press(toList);
    const links = list.getByRole("link");
    const names = await links.evaluateAll((all) =>
      all.map((link) => {
        const { left, right, top, bottom } = link.getBoundingClientRect();
        const text = document.createRange();
        text.selectNodeContents(link);
        const words = text.getBoundingClientRect();
        const lines = text.getClientRects().length;
        return {
          box: { left, right, top, bottom },
          words: { left: words.left, right: words.right, top: words.top },
          lines,
        };
      }),
    );
    const room = (await content.boundingBox())!;
    for (const [i, { box, words, lines }] of names.entries()) {
      expect(box.bottom - box.top).toBeGreaterThanOrEqual(39.95);
      expect(box.right - box.left).toBeGreaterThanOrEqual(39.95);
      expect(lines).toBe(1);
      expect(box.right).toBeLessThanOrEqual(room.x + room.width);
      const next = names[i + 1];
      if (next?.words.top === words.top) {
        expect(next.words.left - words.right).toBeGreaterThanOrEqual(8);
        expect(next.box.left).toBeGreaterThan(box.right);
      }
    }

    for (const { technique } of LADDER) {
      const name = defaultMessages.hints.names[technique];
      await press(toList);
      await press(list.getByRole("link", { name, exact: true }));
      const lesson = content.locator(`[data-technique=${technique}]`);
      const title = lesson.locator("h5, summary").first();
      await expect(title).toHaveText(name);
      await expect(title).toBeFocused();
      const { below, isSeen } = await placeOf(title);
      expect(isSeen, name).toBe(true);
      expect(below, name).toBeGreaterThanOrEqual(0);
      // Only the last lessons may stand lower, where the window ends.
      const end = await content.evaluate(
        ({ scrollHeight, clientHeight, scrollTop }) =>
          scrollHeight - clientHeight - scrollTop,
      );
      expect(below, name).toBeLessThan(end > 1 ? 8 : 200);
      const text = lesson.getByText(lessons[technique][0]);
      await expect(text).toBeVisible();
      expect((await placeOf(text)).isSeen, name).toBe(true);
    }
    expect(page.url()).toBe(address);
  });

  test(`the list of the techniques is short, ${letters} letters`, async ({
    page,
    hasTouch,
  }) => {
    test.fixme(
      letters === "wider" && hasTouch,
      "it is 320 px high in a window of 640 px, more than 45% of it",
    );
    await page.goto("/");
    await setLetters(page, letters);
    await buttonOf(page, defaultMessages.howToPlay).click();
    const list = contentOf(page).getByRole("navigation", {
      name: defaultMessages.hints.techniquesList,
      exact: true,
    });
    const { height } = (await list.boundingBox())!;
    expect(height).toBeLessThan(page.viewportSize()!.height * 0.45);
  });
}

test("the keys go to a section, and on from there", async ({ page }) => {
  await page.goto("/");
  await buttonOf(page, defaultMessages.howToPlay).press("Enter");
  const content = contentOf(page);
  await expect(content).toBeFocused();
  for (let i = 0; i < 3; i++) await page.keyboard.press("Tab");
  await page.keyboard.press("Enter");
  const title = content.getByRole("heading", { name: "Techniques" });
  await expect(title).toBeFocused();
  // What the focus goes to next is not under the contents.
  const summaries = content.locator("[data-technique] > summary");
  const names = content
    .getByRole("navigation", { name: defaultMessages.hints.techniquesList })
    .getByRole("link");
  const { below } = await placeOf(title);
  expect(below).toBeGreaterThanOrEqual(0);
  for (let i = 0; i < LADDER.length; i++) {
    await page.keyboard.press("Tab");
    await expect(names.nth(i)).toBeFocused();
  }
  await page.keyboard.press("Tab");
  await expect(summaries.first()).toBeFocused();
  // From the last name to its lesson, and back from there into the list.
  await page.keyboard.press("Shift+Tab");
  await page.keyboard.press("Enter");
  await expect(summaries.last()).toBeFocused();
  expect((await placeOf(summaries.last())).below).toBeGreaterThanOrEqual(0);
  await summaries.first().focus();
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

test("a key that is held down on a name in the list unfolds its lesson once", async ({
  page,
  hasTouch,
}) => {
  await page.goto("/");
  await buttonOf(page, defaultMessages.howToPlay).press("Enter");
  const content = contentOf(page);
  const name = defaultMessages.hints.names["two-ways-in"];
  const lesson = content.locator("[data-technique=two-ways-in]");
  const title = lesson.locator("summary");
  const text = lesson.getByText(
    defaultMessages.hints.lessons["two-ways-in"][0],
  );
  // The lessons are unfolded from the start where there is room.
  if (!hasTouch) await title.click();
  await expect(text).toBeHidden();

  await content.getByRole("link", { name, exact: true }).focus();
  await page.keyboard.down("Enter");
  await expect(title).toBeFocused();
  await expect(text).toBeVisible();
  // The browser repeats the key, which goes to the title now.
  for (let i = 0; i < 3; i++) {
    await page.keyboard.down("Enter");
    await expect(text).toBeVisible();
  }
  await page.keyboard.up("Enter");
  await expect(text).toBeVisible();

  // Each press of its own folds the lesson or unfolds it.
  await page.keyboard.press("Enter");
  await expect(text).toBeHidden();
  await page.keyboard.press("Space");
  await expect(text).toBeVisible();
  await (hasTouch ? title.tap() : title.click());
  await expect(text).toBeHidden();
});

test("the part about the keyboard is folded under a finger", async ({
  page,
  hasTouch,
}) => {
  await page.goto("/");
  await buttonOf(page, defaultMessages.howToPlay).click();
  const { keys, undoKeysText } = defaultMessages.controls;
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

  const texts = defaultMessages;
  const panel = hintOf(page);
  const press = (button: Locator) => (hasTouch ? button.tap() : button.click());
  for (const [difficulty, { game, position }] of steps) {
    const { technique } = position.hint;
    const name = defaultMessages.hints.names[technique];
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
        const text = lesson.getByText(
          defaultMessages.hints.lessons[technique][0],
        );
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
