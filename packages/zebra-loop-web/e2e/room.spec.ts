import { expect, test, type Page } from "@playwright/test";
import { defaultMessages, buttonOf, generate, openAt } from "./support";

/* The room that the text under the buttons keeps, and the board over it. */

/** The room of that text, how high the text is, and where the board is. */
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

test("what Check says over something red leaves the board as it is", async ({
  page,
}) => {
  // On a phone this window has less height to spare than a line of text takes,
  // so the board would get smaller if what is over the room counted.
  await page.setViewportSize({ width: 360, height: 608 });
  const game = await generate(8, "33", "hard");
  // A loop that closes too early, a cell with too many lines, and two lines
  // too many across the first grid lines.
  const lines = [0, 7, 15, 22, 29, 36, 43, 50, 56, 57, 64, 65];
  await openAt(page, game, { lines, crosses: [] });
  // Whether the answer of Check with the red text under it is longer than the
  // room depends on the fonts of the machine. So that it is on every machine,
  // it has air under it.
  await page.addStyleTag({
    content:
      "[data-slot=notes] [role=status] > strong { display: block; padding-bottom: 1.5em; }",
  });
  const before = await measure(page);
  expect(before.text).toBe(before.room);
  await buttonOf(page, defaultMessages.check).click();
  const checked = await measure(page);
  expect(checked.text).toBeGreaterThan(checked.room);
  expect(checked.board).toEqual(before.board);
});
