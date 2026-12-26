import { expect, test, type Page } from "@playwright/test";
import {
  LETTERS,
  defaultMessages,
  boardOf,
  buttonOf,
  dragMouse,
  drawSome,
  errorsOf,
  generate,
  marksOn,
  nextFrames,
  numberOf,
  openAt,
  setLetters,
  tapNumber,
} from "./support";

/* A number outside the grid that is split by colour, with a tap or by key. */

const HARD = "/?n=8&seed=33&difficulty=hard";
/** A game whose numbers break rules with the lines of `drawSome`. */
const DRAWN = "/?n=8&seed=77&difficulty=hard";

const placesOn = (page: Page) => boardOf(page).locator(".zebra-place");
/** The first line of the text under the buttons. */
const saidOn = (page: Page) =>
  page.locator("[data-slot=notes] [role=status]").first();
/** The room that this text has, how high it is, and where the board is. */
const measure = async (page: Page) => {
  await nextFrames(page);
  return page.evaluate(() => {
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
};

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

test("C and an arrow key split a number, and the same keys end that", async ({
  page,
  hasTouch,
}) => {
  test.skip(hasTouch, "a phone has no keys");
  const errors = errorsOf(page);
  await page.goto(HARD);
  await expect(numberOf(page, "v4")).toHaveText("6");
  const help = await saidOn(page).textContent();
  const before = await boardOf(page).boundingBox();
  // The focus is on the board. Each arrow key makes the cursor go.
  await expect(boardOf(page)).toBeFocused();
  for (let i = 0; i < 3; i++) await page.keyboard.press("ArrowRight");
  const arrows = boardOf(page).locator(".zebra-arrow");
  const split = async () => {
    await page.keyboard.press("c");
    await expect(arrows).toHaveCount(4);
    await expect(arrows.first()).toBeVisible();
    // They have the colour of the split, and not that of a cross that waits.
    await expect(arrows.first()).toHaveCSS("fill", "rgb(15, 118, 110)");
    await page.keyboard.press("ArrowRight");
    await expect(arrows).toHaveCount(0);
  };

  await split();
  await expect(placesOn(page)).toHaveCount(8);
  await expect(numberOf(page, "v4")).toHaveAttribute("data-inspected");
  await expect(saidOn(page)).toContainText("dark cell on the left: 0/3");
  await expect(saidOn(page)).toContainText("light cell on the left: 0/3");
  expect(await boardOf(page).boundingBox()).toEqual(before);
  await split();
  await expect(placesOn(page)).toHaveCount(0);
  await expect(saidOn(page)).toHaveText(help!);
  expect(await marksOn(page)).toEqual({ lines: [], crosses: [] });
  expect(errors).toEqual([]);
});

test("the tallies of a split have the marks of the board, for the eye only", async ({
  page,
  hasTouch,
}) => {
  await page.goto(HARD);
  await tapNumber(page, "v4", hasTouch);
  // What the browser hands to a screen reader has no mark.
  await expect(saidOn(page)).toMatchAriaSnapshot(`
    - status:
      - text: "The grid line with the 6 between columns 4 and 5, by colour: dark cell on the left:"
      - strong: 0/3
      - text: "light cell on the left:"
      - strong: 0/3
  `);
  const marks = saidOn(page).locator(".zebra-kind");
  await expect(marks).toHaveText(["●", "○"]);
  for (const [colorScheme, colour] of [
    ["light", "rgb(15, 118, 110)"],
    ["dark", "rgb(45, 212, 191)"],
  ] as const) {
    await page.emulateMedia({ colorScheme });
    for (const mark of await marks.all()) {
      await expect(mark).toHaveCSS("color", colour);
    }
    await expect(
      page.locator(".zebra-place[data-kind=dark]").first(),
    ).toHaveCSS("fill", colour);
  }
});

test("the board has a band, discs and rings on a rim for a split", async ({
  page,
  hasTouch,
}) => {
  await page.goto(HARD);
  await tapNumber(page, "v4", hasTouch);
  const TEAL = "rgb(15, 118, 110)";
  const PAPER = "rgb(255, 255, 255)";
  const ring = page.locator(".zebra-place[data-kind=light]").first();
  const disc = page.locator(".zebra-place[data-kind=dark]").first();
  for (const place of [ring, disc]) {
    await expect(place.locator(".zebra-rim")).toHaveCSS("fill", PAPER);
    await expect(place.locator(".zebra-rim")).toHaveCSS("stroke", "none");
  }
  // A ring is hollow, and the disc has no edge of its own.
  const sign = "circle:not(.zebra-rim)";
  await expect(ring.locator(sign)).toHaveCSS("fill", "none");
  await expect(ring.locator(sign)).toHaveCSS("stroke", TEAL);
  await expect(disc.locator(sign)).toHaveCSS("fill", TEAL);
  await expect(disc.locator(sign)).toHaveCSS("stroke", "none");
  const band = page.locator(".zebra-inspected");
  await expect(band).toHaveCount(1);
  await expect(band).not.toHaveCSS("stroke", "none");
});

test("a number that breaks a rule stays red while it is split", async ({
  page,
  hasTouch,
}) => {
  await page.goto(DRAWN);
  await expect(boardOf(page)).toBeVisible();
  await drawSome(page, 8);
  const RED = "rgb(212, 47, 30)";
  const number = boardOf(page)
    .locator(".zebra-count[data-state=broken]")
    .first();
  const line = (await number.getAttribute("data-line"))!;
  await expect(number).toHaveCSS("fill", RED);
  await tapNumber(page, line, hasTouch);
  await expect(numberOf(page, line)).toHaveAttribute("data-inspected");
  await expect(numberOf(page, line)).toHaveCSS("fill", RED);
});

test("a split over red text that is longer than its room leaves the board as it is", async ({
  page,
  hasTouch,
}) => {
  // On a phone this window has less height to spare than a line of text takes,
  // so the board would get smaller if what is over the room counted.
  await page.setViewportSize({ width: 360, height: 608 });
  await page.goto(DRAWN);
  await expect(boardOf(page)).toBeVisible();
  const { board } = await measure(page);
  await drawSome(page, 8);
  const drawn = await measure(page);
  expect(drawn.text).toBe(drawn.room);
  expect(drawn.board).toEqual(board);
  // Whether the tallies take one line or two over what is red here depends on
  // the fonts of the machine. So that they are longer than the room on every
  // machine, each kind gets a line of its own with air under it.
  await page.addStyleTag({
    content:
      "[data-slot=notes] [role=status] .inline-block { display: block; padding-bottom: 1.5em; }",
  });
  const line = (await boardOf(page)
    .locator(".zebra-count[data-line^=v]")
    .first()
    .getAttribute("data-line"))!;
  await tapNumber(page, line, hasTouch);
  await expect(placesOn(page)).not.toHaveCount(0);
  const split = await measure(page);
  expect(split.text).toBeGreaterThan(split.room + 30);
  expect(split.board).toEqual(board);
});

/** Opens a game with lines that break the rules in every way. */
async function openBroken(page: Page) {
  const game = await generate(8, "33", "hard");
  // A loop that closes too early, a cell with too many lines, and two lines
  // too many across the first grid lines.
  const lines = [0, 7, 15, 22, 29, 36, 43, 50, 56, 57, 64, 65];
  await openAt(page, game, { lines, crosses: [] });
}

for (const letters of LETTERS) {
  test(`the split of every number fits in the room of the help, ${letters} letters`, async ({
    page,
    hasTouch,
  }) => {
    for (const link of [
      HARD,
      "/?n=7&seed=1&difficulty=hard",
      "/?n=9&seed=262&difficulty=hard",
      "/?n=10&seed=33&difficulty=expert",
    ]) {
      await page.goto(link);
      await expect(boardOf(page)).toBeVisible();
      await setLetters(page, letters);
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

  // Whether these texts are longer than their room depends on the letters and on
  // the font of the machine, and the board keeps its place either way. Two tests
  // give the text air, so that it is longer on every machine: "a split over red
  // text that is longer than its room…" above, and the one in `room.spec.ts`.
  test(`what Check and a split say over something red leaves the board as it is, ${letters} letters`, async ({
    page,
    hasTouch,
  }) => {
    // On a phone this window has less height to spare than a line of text takes.
    await page.setViewportSize({ width: 360, height: 608 });
    await openBroken(page);
    await setLetters(page, letters);
    const { board } = await measure(page);
    await buttonOf(page, defaultMessages.check).click();
    const checked = await measure(page);
    await tapNumber(page, "h6", hasTouch);
    await expect(placesOn(page)).not.toHaveCount(0);
    const split = await measure(page);
    expect(checked.board).toEqual(board);
    expect(split.board).toEqual(board);
  });
}

// This is true of the texts that the player has. Longer texts of a host can
// need more lines than what stood there, and the board keeps its place all the
// same, as the test before this one has it.
test("the tallies of a split fit in the room over something red", async ({
  page,
  hasTouch,
}) => {
  await page.setViewportSize({ width: 360, height: 608 });
  await openBroken(page);
  const before = await measure(page);
  expect(before.text).toBe(before.room);
  await tapNumber(page, "h6", hasTouch);
  await expect(placesOn(page)).not.toHaveCount(0);
  const split = await measure(page);
  expect(split.text).toBe(split.room);
});
