import { expect, test, type Page } from "@playwright/test";
import {
  TEXTS,
  boardOf,
  buttonOf,
  dragMouse,
  errorsOf,
  generate,
  marksOn,
  openAt,
} from "./support";

/* A number outside the grid that is tapped, and its crossings by colour. */

const HARD = "/?n=8&seed=33&difficulty=hard";

const numberOf = (page: Page, line: string) =>
  boardOf(page).locator(`.zebra-count[data-line=${line}]`);
const placesOn = (page: Page) => boardOf(page).locator(".zebra-place");
/** The first line of the text under the buttons. */
const saidOn = (page: Page) =>
  page.locator("[data-slot=notes] [role=status]").first();
/** The room that this text has, how high it is, and where the board is. */
const measure = (page: Page) =>
  page.evaluate(() => {
    const room = document.querySelector("[data-slot=room]")!;
    const { x, y, width, height } = document
      .querySelector(".zebra-playable")!
      .getBoundingClientRect();
    return {
      room: room.getBoundingClientRect().height,
      text: room.parentElement!.getBoundingClientRect().height,
      board: [x, y + scrollY, width, height],
    };
  });

/** Taps the middle of a number, with a finger where there is one. */
async function tapNumber(page: Page, line: string, hasTouch: boolean) {
  const { x, y, width, height } = (await numberOf(page, line).boundingBox())!;
  const at = [x + width / 2, y + height / 2] as const;
  await (hasTouch ? page.touchscreen.tap(...at) : page.mouse.click(...at));
}

test("a tap on a number splits it by colour, and another one ends that", async ({
  page,
  hasTouch,
}) => {
  const errors = errorsOf(page);
  await page.goto(HARD);
  await expect(numberOf(page, "v4")).toHaveText("6");
  const help = await saidOn(page).textContent();
  const before = await boardOf(page).boundingBox();

  await tapNumber(page, "v4", hasTouch);
  await expect(saidOn(page)).toHaveText(
    "The grid line with the 6 between columns 4 and 5, by colour: ● dark cell on the left: 0/3 ○ light cell on the left: 0/3",
  );
  await expect(placesOn(page)).toHaveCount(8);
  await expect(page.locator(".zebra-place[data-kind=dark]")).toHaveCount(4);
  // It has its colour, and is no mark.
  await expect(numberOf(page, "v4")).toHaveCSS("fill", "rgb(15, 118, 110)");
  expect(await marksOn(page)).toEqual({ lines: [], crosses: [] });
  expect(await boardOf(page).boundingBox()).toEqual(before);

  // A line across it, in the row whose cell before it is light.
  await dragMouse(page, [
    [
      [3.5, 0.5],
      [4.5, 0.5],
    ],
  ]);
  await expect(saidOn(page)).toContainText("○ light cell on the left: 1/3");
  await expect(page.locator(".zebra-place[data-drawn]")).toHaveCount(1);

  await tapNumber(page, "h6", hasTouch);
  await expect(saidOn(page)).toContainText("between rows 6 and 7");
  await expect(numberOf(page, "v4")).not.toHaveAttribute("data-inspected");
  await tapNumber(page, "h6", hasTouch);
  await expect(placesOn(page)).toHaveCount(0);
  await expect(saidOn(page)).toHaveText(help!);
  expect(await boardOf(page).boundingBox()).toEqual(before);
  expect(errors).toEqual([]);
});

for (const lang of ["en", "ja"] as const) {
  test(`the split of every number fits in the room of the help, ${lang}`, async ({
    page,
    hasTouch,
  }) => {
    for (const link of [HARD, "/?n=10&seed=33&difficulty=expert"]) {
      await page.goto(`${link}&lang=${lang}`);
      await expect(boardOf(page)).toBeVisible();
      const lines = await boardOf(page)
        .locator(".zebra-count")
        .evaluateAll((all) =>
          all.map((text) => text.getAttribute("data-line")),
        );
      expect(lines.length).toBeGreaterThan(5);
      const { board } = await measure(page);
      for (const line of lines) {
        await tapNumber(page, line!, hasTouch);
        await expect(numberOf(page, line!)).toHaveAttribute("data-inspected");
        const seen = await measure(page);
        expect(seen.text, `${link} ${line}`).toBe(seen.room);
        expect(seen.board).toEqual(board);
      }
    }
  });

  test(`what Check and a split say over something red leaves the board as it is, ${lang}`, async ({
    page,
    hasTouch,
  }) => {
    // The height of this window is what limits the board.
    await page.setViewportSize({ width: 360, height: 640 });
    const game = await generate(8, "33", "hard");
    // A loop that closes too early, a cell with too many lines, and two lines
    // too many across the first grid lines.
    const lines = [0, 7, 15, 22, 29, 36, 43, 50, 56, 57, 64, 65];
    await openAt(page, game, { lines, crosses: [] }, `&lang=${lang}`);
    const { board, ...before } = await measure(page);
    expect(before.text).toBe(before.room);
    await buttonOf(page, TEXTS[lang].check).click();
    const checked = await measure(page);
    await tapNumber(page, "h6", hasTouch);
    await expect(placesOn(page)).not.toHaveCount(0);
    const split = await measure(page);
    // What Check says here is longer than the room in Japanese. The tallies
    // of the split are short, and fit over the red text in both languages.
    if (lang === "ja") expect(checked.text).toBeGreaterThan(checked.room);
    expect(split.text).toBe(split.room);
    expect(checked.board).toEqual(board);
    expect(split.board).toEqual(board);
  });
}
