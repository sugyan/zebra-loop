import { expect, test, type Locator, type Page } from "@playwright/test";
import type { Board } from "zebra-loop-player";
import { hintWords } from "../../zebra-loop-player/src/hints/words";
import { closedSides } from "../../zebra-loop-player/src/utils/marks";
import {
  LETTERS,
  defaultMessages,
  boardOf,
  buttonOf,
  centresOf,
  dragMouse,
  drawSome,
  errorsOf,
  fingerOn,
  followHints,
  generate,
  headerOf,
  hintOf,
  lookOf,
  nextFrames,
  openAt,
  searchOf,
  setLetters,
  tapNumber,
  type Generated,
} from "./support";

/*
 * The page and the player fit the windows that they were made for, with
 * generated puzzles that are hard on the layout: many numbers and walls, and
 * numbers of two digits beside the board and above it.
 */

type Window = readonly [width: number, height: number];

/** A small phone, and what a bar of a host that is 32 px high leaves of it. */
const SMALL_PHONE: Window = [360, 640];
const UNDER_BAR: Window = [360, 608];

/** The windows of each project; a finger is at work in those of the phone. */
const WINDOWS: Record<string, Window[]> = {
  desktop: [
    [1280, 800],
    [1366, 650],
    [1440, 900],
    [1024, 768],
  ],
  phone: [
    [768, 1024],
    [320, 568],
    // The numbers of the largest boards are not much larger there than they have
    // to be, so that a player that loses as much again is noticed.
    UNDER_BAR,
    [360, 740],
    [390, 664],
    [390, 844],
    [430, 932],
    [640, 360],
    [667, 375],
    [844, 390],
    [932, 430],
  ],
};

/**
 * The windows of a project for the letters of a test. That the whole player fits
 * under the bar is true of the texts that it has. Longer ones can take a line
 * more than there is room for, so the wider letters have the phone without it.
 */
const windowsOf = (project: string, letters: (typeof LETTERS)[number]) =>
  WINDOWS[project].map((window) =>
    window === UNDER_BAR && letters === "wider" ? SMALL_PHONE : window,
  );

/** A phone on its side: it scrolls to what does not fit. */
const isLow = ([width, height]: Window) => width > height && height < 600;
/** The controls stand in a column beside the board. */
const hasColumn = (window: Window) => isLow(window) || window[0] >= 1000;
/** Too small for the whole player: the board keeps its least width there. */
const isSmall = ([width]: Window) => width === 320;
const isPhone = ([width]: Window) => width >= 360 && width <= 430;

/** What stands where, in the coordinates of the window. */
const measure = (page: Page) =>
  page.evaluate(() => {
    type Box = { name: string; element: Element; box: DOMRect };
    const all = (selector: string): Box[] =>
      [...document.querySelectorAll(selector)].map((element) => ({
        name: (
          element.getAttribute("aria-label") ??
          element.textContent ??
          ""
        ).trim(),
        element,
        box: element.getBoundingClientRect(),
      }));
    const overlaps = (boxes: Box[]) =>
      boxes.flatMap((a, i) =>
        boxes
          .slice(i + 1)
          .filter(
            (b) =>
              a.box.left < b.box.right &&
              b.box.left < a.box.right &&
              a.box.top < b.box.bottom &&
              b.box.top < a.box.bottom &&
              !a.element.contains(b.element) &&
              !b.element.contains(a.element),
          )
          .map((b) => `"${a.name}" and "${b.name}"`),
      );

    const svg = document.querySelector<SVGSVGElement>(".zebra-playable")!;
    const board = svg.getBoundingClientRect();
    const scale = board.width / svg.viewBox.baseVal.width;
    const fontOf = (selector: string) =>
      Number(svg.querySelector(selector)!.getAttribute("font-size")) * scale;
    const numbers = all(".zebra-playable .zebra-count");
    const controls = all(".zebra-player button, .zebra-player label");
    // What is for a screen reader only is a pixel wide. The status line has all
    // that it can say in one place, and hides all but one.
    const parts = all(
      ".zebra-playable, button, label, .zebra-player p, .zebra-app > p, main [role=status]",
    ).filter(
      ({ element, box }) =>
        box.width > 1 &&
        box.height > 1 &&
        element.checkVisibility({ visibilityProperty: true }),
    );
    const { scrollWidth, clientWidth, scrollHeight } = document.documentElement;
    return {
      board: {
        left: board.left,
        top: board.top + scrollY,
        right: board.right,
        bottom: board.bottom + scrollY,
      },
      lastControl: Math.max(...controls.map(({ box }) => box.bottom)) + scrollY,
      leftmost: Math.min(...controls.map(({ box }) => box.left)),
      rightmost: Math.max(...controls.map(({ box }) => box.right)),
      countFont: fontOf(".zebra-count"),
      tallyFont: fontOf(".zebra-tally"),
      numbers: numbers.length,
      numbersOverlap: overlaps(numbers),
      numbersOutside: numbers
        .filter(
          ({ box }) =>
            box.left < board.left - 0.5 ||
            box.top < board.top - 3 ||
            box.right > board.right + 0.5,
        )
        .map(({ name }) => name),
      partsOverlap: overlaps(parts),
      // From the buttons to what stands under them: the notes, or a hint.
      underButtons: (() => {
        const notes = document.querySelector("[data-slot=notes]")!;
        const buttons = all("[data-slot=controls] button").filter(
          ({ element }) => !notes.contains(element),
        );
        const last = Math.max(...buttons.map(({ box }) => box.bottom));
        return [...notes.children].map(
          (part) => part.getBoundingClientRect().top - last,
        );
      })(),
      smallTargets: all("button, label")
        .filter(({ box }) => box.width < 39.95 || box.height < 39.95)
        .map(({ name, box }) => `${name} ${box.width}x${box.height}`),
      // An open hint is as high as it needs, and moves what is under it.
      belowWindow: parts
        .filter(
          ({ element, box }) =>
            box.bottom > innerHeight + 0.5 &&
            !element.closest("[data-slot=footer]"),
        )
        .filter(({ element }) => {
          const hint = document.querySelector("[data-slot=hint]");
          const isAfter =
            hint &&
            hint.compareDocumentPosition(element) &
              Node.DOCUMENT_POSITION_FOLLOWING;
          return !isAfter || element.matches("[data-slot=hint] button");
        })
        .map(({ name }) => name),
      sideways: scrollWidth - clientWidth,
      pageHeight: scrollHeight,
    };
  });

/** The board and the five buttons, each with its place on the page. */
const placesOf = (page: Page) =>
  page.evaluate(() =>
    [
      ...document.querySelectorAll(
        ".zebra-playable, [data-slot=controls] button",
      ),
    ]
      .filter((part) => !part.closest("[data-slot=notes]"))
      .map((part) => {
        const { left, top, width, height } = part.getBoundingClientRect();
        const name = part.ariaLabel ?? part.textContent;
        return [name, left + scrollX, top + scrollY, width, height].join(" ");
      }),
  );

/** Gives the window a size, and the page the time to follow. */
async function resize(page: Page, [width, height]: Window) {
  await page.setViewportSize({ width, height });
  await page.evaluate(() => scrollTo(0, 0));
  await nextFrames(page);
}

/**
 * The least size of a count and of a tally on a phone, in px. Beside the texts
 * that the player has, that is: longer ones can take a line more, and what they
 * take is the board's.
 */
const READABLE = { count: 13, tally: 10.5 };

/**
 * Checks the page in a window of a size, with a board that has some tallies.
 * How large the numbers are is asked with the letters of the page alone.
 */
async function check(
  page: Page,
  window: Window,
  letters: (typeof LETTERS)[number],
  about: string,
  readable = READABLE,
) {
  const [width, height] = window;
  await resize(page, window);
  const seen = await measure(page);
  const say = (what: string) => `${what} at ${width}×${height}, ${about}`;
  const { board } = seen;

  // Less than 0 is the room that the page keeps for its scroll bar.
  expect.soft(seen.sideways, say("scrolls sideways")).toBeLessThanOrEqual(0);
  expect.soft(board.left, say("board, left")).toBeGreaterThanOrEqual(0);
  expect.soft(board.right, say("board, right")).toBeLessThanOrEqual(width);
  expect.soft(board.top, say("board, top")).toBeGreaterThanOrEqual(0);
  expect
    .soft(board.right - board.left, say("width of the board"))
    .toBeGreaterThanOrEqual(279.5);
  expect
    .soft(seen.rightmost, say("rightmost control"))
    .toBeLessThanOrEqual(width);
  if (hasColumn(window)) {
    expect
      .soft(seen.leftmost, say("controls beside the board"))
      .toBeGreaterThan(board.right);
  } else {
    expect
      .soft(seen.leftmost, say("controls under the board"))
      .toBeLessThan(board.right);
  }
  if (isLow(window)) {
    // As high as the window allows; the page scrolls to the rest.
    expect
      .soft(board.bottom - board.top, say("height of the board"))
      .toBeLessThanOrEqual(height);
    expect
      .soft(seen.lastControl, say("last control"))
      .toBeLessThanOrEqual(seen.pageHeight);
  } else if (!isSmall(window)) {
    expect.soft(seen.belowWindow, say("below the window")).toEqual([]);
    // In the column a hint has a limit, and nothing leaves the window.
    if (hasColumn(window) || (await hintOf(page).count()) === 0) {
      expect
        .soft(seen.lastControl, say("last control"))
        .toBeLessThanOrEqual(height + 0.5);
    }
  }
  if (isPhone(window) && letters === "own") {
    const { count, tally } = readable;
    expect.soft(seen.countFont, say("count")).toBeGreaterThanOrEqual(count);
    expect.soft(seen.tallyFont, say("tally")).toBeGreaterThanOrEqual(tally);
  }
  expect.soft(seen.numbers, say("numbers")).toBeGreaterThan(0);
  expect.soft(seen.numbersOverlap, say("numbers that overlap")).toEqual([]);
  expect.soft(seen.numbersOutside, say("numbers cut off")).toEqual([]);
  expect.soft(seen.partsOverlap, say("parts that overlap")).toEqual([]);
  expect.soft(seen.smallTargets, say("small targets")).toEqual([]);
  for (const space of seen.underButtons) {
    expect.soft(space, say("space under the buttons")).toBeCloseTo(8, 1);
  }
  return seen;
}

/** How far the page scrolls when a finger goes up it at `x`. */
async function swipe(page: Page, x: number, height: number) {
  await page.evaluate(() => scrollTo(0, 0));
  const touch = await fingerOn(page);
  await touch("touchStart", [x, height - 30]);
  for (let step = 1; step <= 10; step++) {
    await touch("touchMove", [x, height - 30 - (step * (height - 60)) / 10]);
    await page.waitForTimeout(16);
  }
  await touch("touchEnd");
  await page.waitForTimeout(350);
  return page.evaluate(() => scrollY);
}

/** All of the solution but its last line, for the widest tallies there are. */
const drawMost = (page: Page, { solution }: Generated) =>
  dragMouse(page, [centresOf(solution).slice(0, -1)]);
const drawLast = (page: Page, { solution }: Generated) =>
  dragMouse(page, [centresOf(solution).slice(-2)]);

/** How wide the board is when the page is too narrow for a column beside it. */
async function widthInOneColumn(page: Page) {
  const narrow = await page.addStyleTag({
    content: ":has(> main) { max-width: 42rem !important }",
  });
  const { width } = (await boardOf(page).boundingBox())!;
  await narrow.evaluate((style) => (style as Element).remove());
  return width;
}

for (const [n, seed, difficulty] of [
  [6, "73", "hard"],
  [7, "1", "hard"],
  [8, "77", "hard"],
  [9, "262", "hard"],
  [10, "144", "hard"],
  [10, "33", "expert"],
] as const) {
  test(`${n}×${n}, ${difficulty}, seed ${seed}, fits every window`, async ({
    page,
    hasTouch,
  }, { project }) => {
    test.setTimeout(240_000);
    const errors = errorsOf(page);
    const puzzle = await generate(n, seed, difficulty);
    const lines = boardOf(page).locator(".zebra-segment");
    for (const letters of LETTERS) {
      const windows = windowsOf(project.name, letters);
      const [first] = windows;
      const about = `${n}×${n}, ${letters} letters`;
      const open = async () => {
        await page.setViewportSize({ width: first[0], height: first[1] });
        await page.goto(`/${searchOf(puzzle)}`);
        await expect(boardOf(page)).toBeVisible();
        await setLetters(page, letters);
        await expect(lines).toHaveCount(0);
      };

      // The notes come and go with what is on the board. That moves nothing.
      const places = new Map<Window, string[]>();
      const checkAll = async (state: string) => {
        for (const window of windows) {
          const say = `${about}, ${state}`;
          await check(page, window, letters, say);
          expect
            .soft(await placesOf(page), `places at ${window.join("×")}, ${say}`)
            .toEqual(places.get(window));
        }
      };

      await open();
      for (const window of windows) {
        await resize(page, window);
        places.set(window, await placesOf(page));
        if (!hasColumn(window) || isLow(window)) continue;
        const { width } = (await boardOf(page).boundingBox())!;
        expect
          .soft(width, `the board at ${window.join("×")}, ${about}`)
          .toBeGreaterThanOrEqual(await widthInOneColumn(page));
      }
      await resize(page, first);
      await drawSome(page, n);
      const drawn = await lines.count();
      expect(drawn).toBeGreaterThan(10);
      await checkAll("some lines");
      // Over what is red the split of a number above the board can be longer than
      // its room. That too moves nothing.
      const number = boardOf(page)
        .locator(".zebra-count[data-line^=v]")
        .first();
      const line = (await number.getAttribute("data-line"))!;
      for (const window of windows) {
        await resize(page, window);
        await tapNumber(page, line, hasTouch);
        await expect(number).toHaveAttribute("data-inspected");
        await nextFrames(page);
        expect
          .soft(
            await placesOf(page),
            `places at ${window.join("×")}, ${about}, split of ${line}`,
          )
          .toEqual(places.get(window));
        await tapNumber(page, line, hasTouch);
        await expect(number).not.toHaveAttribute("data-inspected");
      }
      for (const window of windows.filter(isLow)) {
        await resize(page, window);
        const seen = await measure(page);
        // Where everything fits there is no way to go.
        if (seen.pageHeight <= window[1]) continue;
        // A finger beside the board scrolls the page, and one on it draws.
        const [width, height] = window;
        const { left, right } = seen.board;
        for (const [where, x] of [
          ["in the gap", right + 12],
          ["in the column", (right + seen.rightmost) / 2],
          ["at the edge", width - 4],
        ] as const) {
          const way = await swipe(page, x, height);
          expect
            .soft(way, `${where} at ${width}×${height}, ${about}`)
            .toBeGreaterThan(0);
        }
        expect(await lines.count()).toBe(drawn);
        const way = await swipe(page, (left + right) / 2, height);
        expect
          .soft(way, `on the board at ${width}×${height}, ${about}`)
          .toBe(0);
        await page.getByRole("button", { name: "Undo", exact: true }).click();
        await expect(lines).toHaveCount(drawn);
      }

      await page.evaluate(() => sessionStorage.clear());
      await open();
      await drawMost(page, puzzle);
      await expect(lines).toHaveCount(puzzle.solution.lines.length - 1);
      await checkAll("all but one line");
      await resize(page, first);
      await drawLast(page, puzzle);
      await expect(boardOf(page)).toHaveAttribute("data-solved");
      await expect(buttonOf(page, defaultMessages.nextPuzzle)).toBeVisible();
      await checkAll("solved");
      await page.evaluate(() => sessionStorage.clear());
    }
    expect(errors).toEqual([]);
  });
}

/** A worker whose generator missed the difficulty, which the real one never does. */
const missing = (made: Generated) => `
  onmessage = ({ data: { id, kind } }) =>
    postMessage({
      id,
      result: kind === "generate"
        ? ${JSON.stringify(JSON.stringify({ ...made, exact: false }))}
        : "${made.version}",
    });
`;

/** The lines above the player: that of the page, and that of the app. */
const LINES = {
  link: "main > div:not(.zebra-app) [role=status]",
  difficulty: "[data-slot=notice] [role=status]",
};

for (const [name, line] of [
  ["about another version", LINES.link],
  ["about another difficulty", LINES.difficulty],
] as const) {
  test(`a line ${name} leaves the board and the controls in the window`, async ({
    page,
  }, { project }) => {
    // It draws a whole loop in every window, which takes a slow machine a while.
    test.setTimeout(120_000);
    const made = await generate(10, "144", "hard");
    let link = searchOf({ ...made, version: made.version + 1 });
    if (name === "about another difficulty") {
      await page.route("**/engine.worker*.js", (route) =>
        route.fulfill({ contentType: "text/javascript", body: missing(made) }),
      );
      link = searchOf({ ...made, asked: "master" });
    }
    for (const letters of LETTERS) {
      await page.goto(`/${link}`);
      await expect(page.locator(line)).toBeVisible();
      await setLetters(page, letters);
      await dragMouse(page, [centresOf(made.solution).slice(0, -1)]);
      for (const window of windowsOf(project.name, letters)) {
        // On a small phone the player fills the window. What the line takes
        // there is the board's, down to its least width.
        const about = `${letters} letters, with the line`;
        await check(page, window, letters, about, { count: 10.9, tally: 8.8 });
      }
      await page.evaluate(() => sessionStorage.clear());
    }
  });
}

/**
 * What an open hint does not show whole: the texts of which a part is outside of
 * an element that holds them, be it in width or in height. The text under the
 * head scrolls, so its own height is left out. So is the number of a round in
 * its line, whose space may reach under the words.
 */
const cutIn = (panel: Locator) =>
  panel.evaluate((element) =>
    [...element.querySelectorAll("h2, h2 *, p, p > span, button")]
      // The parts of a picture have no size of this kind.
      .filter((part) => part.clientWidth > 0)
      .filter(
        (part) =>
          part.scrollWidth > part.clientWidth ||
          (part.localName !== "p" && part.scrollHeight > part.clientHeight + 1),
      )
      .map((part) => `${part.localName}: ${part.textContent}`),
  );

/** Checks the panel of an open hint, in the window that the page has. */
async function checkHint(panel: Locator, window: Window, say: string) {
  const [width, height] = window;
  const seen = await panel.evaluate((element) => {
    const box = element.getBoundingClientRect();
    const [name, text] = ["h2", "p"].map((part) =>
      element.querySelector(part)!,
    );
    const buttons = [...element.querySelectorAll("button")];
    // The end of a text that is too long for its room.
    text.scrollTop = text.scrollHeight;
    const lines = (part: Element) =>
      part.clientHeight / parseFloat(getComputedStyle(part).lineHeight);
    const seen = {
      left: box.left,
      right: box.right,
      height: box.height,
      aboveButtons: Math.min(
        ...buttons.map(
          (button) => button.getBoundingClientRect().top - box.top,
        ),
      ),
      // The button that closes the hint is the last one of the head.
      afterButtons:
        box.right -
        element.firstElementChild!.lastElementChild!.getBoundingClientRect()
          .right,
      rounds: [...text.querySelectorAll("[data-round]")].map((round) => {
        const boxesOf = (text: Node, length: number) => {
          const range = document.createRange();
          range.setStart(text, 0);
          range.setEnd(text, length);
          return [...range.getClientRects()];
        };
        const [{ firstChild: number }, words] = round.childNodes;
        // The space after the number may reach under the words.
        const digits = number!.nodeValue!.trimEnd().length;
        return {
          number: boxesOf(number!, digits)[0].right,
          lines: boxesOf(words, words.nodeValue!.length).map(
            ({ left }) => left,
          ),
        };
      }),
      outside: [name, text, ...buttons]
        .filter((part) => {
          const { left, top, right, bottom } = part.getBoundingClientRect();
          return (
            left < box.left ||
            top < box.top ||
            right > box.right ||
            bottom > box.bottom
          );
        })
        .map((part) => part.textContent),
      rest: text.scrollHeight - text.clientHeight - text.scrollTop,
      hidden: text.scrollHeight > text.clientHeight,
      // A script can move what is hidden, but a finger only what scrolls.
      overflow: getComputedStyle(text).overflowY,
      linesSeen: lines(text),
      // Where the page has to scroll to a button, it can.
      outOfReach: buttons
        .filter((button) => {
          button.scrollIntoView({ block: "nearest" });
          const { left, top, width, height } = button.getBoundingClientRect();
          const at = [left + width / 2, top + height / 2] as const;
          return !button.contains(document.elementFromPoint(...at));
        })
        .map((button) => button.ariaLabel ?? button.textContent),
    };
    text.scrollTop = 0;
    scrollTo(0, 0);
    return seen;
  });
  expect.soft(seen.left, `${say}: left`).toBeGreaterThanOrEqual(0);
  expect.soft(seen.right, `${say}: right`).toBeLessThanOrEqual(width);
  expect
    .soft(seen.right - seen.left, `${say}: width`)
    .toBeLessThanOrEqual(28 * 16);
  if (hasColumn(window)) {
    expect.soft(seen.height, `${say}: height`).toBeLessThanOrEqual(height);
  } else {
    // The page scrolls to the end of the text, and not the text in the panel.
    expect.soft(seen.hidden, `${say}: a part is hidden`).toBe(false);
  }
  expect
    .soft(seen.aboveButtons, `${say}: space over the buttons`)
    .toBeGreaterThanOrEqual(6);
  // The buttons end at the right edge of the panel, however short the name is,
  // so they are at one place in both stages of a hint.
  expect
    .soft(seen.afterButtons, `${say}: space after the buttons`)
    .toBeLessThan(8);
  // Every line of a round begins at one place, to the right of the number.
  for (const { number, lines } of seen.rounds) {
    for (const left of lines) {
      expect.soft(left, `${say}: a line of a round`).toBeCloseTo(lines[0], 0);
      expect.soft(left, `${say}: beside the number`).toBeGreaterThan(number);
    }
  }
  expect.soft(seen.outside, `${say}: outside of the panel`).toEqual([]);
  expect.soft(await cutIn(panel), `${say}: cut off`).toEqual([]);
  expect.soft(seen.rest, `${say}: the end of the text`).toBeLessThan(1);
  if (seen.hidden) {
    expect.soft(seen.overflow, `${say}: the text`).toBe("auto");
    expect.soft(seen.linesSeen, `${say}: lines`).toBeGreaterThan(3);
  }
  expect.soft(seen.outOfReach, `${say}: buttons`).toEqual([]);
  return seen;
}

for (const letters of LETTERS) {
  test(`the longest hints fit every window and move nothing, ${letters} letters`, async ({
    page,
  }, { project }) => {
    test.setTimeout(240_000);
    const errors = errorsOf(page);
    const texts = defaultMessages;
    const hintsOf = (...games: Generated[]) =>
      games.flatMap((game) =>
        followHints(game).map((position) => ({ game, ...position })),
      );
    // Of all the hints of two games those with the most to say: one of any
    // technique, and one that follows a supposition a long way. On the boards of
    // odd size the longest of one game.
    const hints = hintsOf(
      await generate(10, "2", "master"),
      await generate(10, "6", "master"),
    );
    type Told = (typeof hints)[number];
    const lengthOf = ({ game, board, hint }: Told) =>
      hintWords(hint, game.puzzle, board, defaultMessages.hints).sentence
        .length;
    const longest = (some: Told[]) =>
      some.reduce((a, b) => (lengthOf(b) > lengthOf(a) ? b : a));
    // Whether a round of a what-if took more than one line anywhere.
    let wrapped = false;
    for (const { game, board, hint } of [
      longest(hints),
      longest(hints.filter(({ hint }) => hint.technique === "deep-what-if")),
      longest(hintsOf(await generate(7, "2", "master"))),
      longest(hintsOf(await generate(9, "2", "master"))),
    ]) {
      const size = `${game.puzzle.n}×${game.puzzle.n}`;
      const windows = windowsOf(project.name, letters);
      const [[width, height]] = windows;
      await page.setViewportSize({ width, height });
      await openAt(page, game, board);
      await setLetters(page, letters);
      const panel = hintOf(page);
      const places = new Map<Window, string[]>();
      // To the pixel, and to the fraction of one.
      const checkPlaces = async (window: Window, when: string) =>
        expect
          .soft(
            await placesOf(page),
            `${window.join("×")}, ${size}, ${letters} letters, ${hint.technique}, ${when}`,
          )
          .toEqual(places.get(window));

      for (const window of windows) {
        await resize(page, window);
        const before = await placesOf(page);
        expect(before).toHaveLength(6);
        places.set(window, before);
        for (const end of [texts.close, texts.apply]) {
          await buttonOf(page, texts.hint).click();
          await expect(panel.locator("h2")).toHaveText(
            defaultMessages.hints.names[hint.technique],
          );
          for (const stage of ["place", "whole"]) {
            await expect(panel).toHaveAttribute("data-stage", stage);
            await checkPlaces(window, stage);
            if (end === texts.close) {
              const about = `${size}, ${letters} letters, ${hint.technique}, ${stage}`;
              await check(page, window, letters, about);
              const at = `${window.join("×")}, ${about}`;
              const { rounds } = await checkHint(panel, window, at);
              if (stage === "whole" && hint.reason.kind === "what-if") {
                expect(rounds, at).toHaveLength(hint.reason.rounds.length);
                // What one copies has the lines and spaces of the sentence.
                const words = hintWords(
                  hint,
                  game.puzzle,
                  board,
                  defaultMessages.hints,
                );
                expect(await panel.locator("p").innerText(), at).toBe(
                  words.sentence,
                );
                wrapped ||= rounds.some(({ lines }) => lines.length > 1);
              }
            }
            if (stage === "place") {
              await buttonOf(panel, texts.showWhy).click();
            }
          }
          await buttonOf(panel, end).click();
          await expect(panel).toHaveCount(0);
          await checkPlaces(window, `after "${end}"`);
        }
        await buttonOf(page, texts.undo).click();
      }

      // The same when the window changes under an open hint.
      await buttonOf(page, texts.hint).click();
      await buttonOf(panel, texts.showWhy).click();
      for (const window of windows) {
        await resize(page, window);
        await checkPlaces(window, "in a window that has changed");
      }
    }
    expect(wrapped).toBe(true);
    expect(errors).toEqual([]);
  });
}

/**
 * What the style sheets of the page say about how words and lines break: each
 * rule that does, with the rules around it.
 */
const breakRules = (page: Page) =>
  page.evaluate(() => {
    type Rule = CSSRule & Partial<Pick<CSSStyleRule, "style" | "cssRules">>;
    const read = (rules: CSSRuleList, around: string): string[] =>
      ([...rules] as Rule[]).flatMap((rule) => {
        const [head, ...body] = rule.cssText.split("{");
        // What stands after a nested rule is a rule without a head.
        const name = body.length > 0 ? `${around}${head.trim()} > ` : around;
        const { style, cssRules } = rule;
        return [
          ...["word-break", "line-break"].flatMap((property) => {
            const value = style?.getPropertyValue(property);
            return value ? [`${name}${property}: ${value}`] : [];
          }),
          ...(cssRules ? read(cssRules, name) : []),
        ];
      });
    return [...document.styleSheets].flatMap(({ cssRules }) =>
      read(cssRules, ""),
    );
  });

// The player sets no language, and its style sheet has a rule for that of the
// host. The test opens the form, the help, a hint, a what-if, How to play,
// something red, the answer of Check and a mistake, and looks at every text that
// is seen there. It does not open the others, such as the split of a number, the
// question before Reset, a failure of the form and "Solved!". For those it reads
// the style sheets of the page, in which no other rule may say how words or lines
// break. They hold every such class that is in the sources. Tailwind reads this
// file too, so one that is named here would be among them.
test("the lines break between phrases where the page is in Japanese", async ({
  page,
}) => {
  /**
   * The texts of the page that break in another way than `value`, with a
   * language on <html> and, if there is one for it, on the <main> around the app.
   */
  const othersThan = (value: string, lang: string, around?: string) =>
    page.evaluate(
      ({ value, lang, around }) => {
        const root = document.documentElement;
        const main = document.querySelector("main")!;
        const before = root.lang;
        root.lang = lang;
        if (around !== undefined) main.lang = around;
        const hasText = ({ childNodes }: Element) =>
          [...childNodes].some(
            (node) =>
              node.nodeType === Node.TEXT_NODE && node.nodeValue!.trim(),
          );
        const others = [...main.querySelectorAll(":not(svg, svg *)")]
          .filter((part) => part.checkVisibility() && hasText(part))
          .map((part) => ({
            text: part.textContent,
            breaks: getComputedStyle(part).wordBreak,
          }))
          .filter(({ breaks }) => breaks !== value);
        root.lang = before;
        main.removeAttribute("lang");
        return others;
      },
      { value, lang, around },
    );
  /**
   * Looks at every text of the page, in both kinds of pages. Those that a
   * state is there for have to be among them. No element may say by itself how
   * its words or lines break.
   */
  const checkBreaks = async (state: string, ...shown: Locator[]) => {
    for (const text of shown) await expect(text, state).toBeVisible();
    // Every text breaks in another way than in none.
    const looked = (await othersThan("", "ja")).map(({ text }) => text);
    for (const text of shown) {
      expect(looked, state).toContain(await text.textContent());
    }
    expect
      .soft(await othersThan("auto-phrase", "ja"), `${state}, lang="ja"`)
      .toEqual([]);
    expect
      .soft(await othersThan("normal", "en"), `${state}, lang="en"`)
      .toEqual([]);
    const own = await page.evaluate(() =>
      [...document.querySelectorAll<HTMLElement>("[style]")]
        .filter(({ style }) => style.wordBreak || style.lineBreak)
        .map((part) => `${part.localName}: ${part.style.cssText}`),
    );
    expect.soft(own, `${state}, styles of elements`).toEqual([]);
  };
  /** The same where only an element around the app is in Japanese. */
  const checkAround = async (state: string) =>
    expect
      .soft(
        await othersThan("auto-phrase", "en", "ja-JP"),
        `${state}, lang="ja-JP" around the app`,
      )
      .toEqual([]);
  /** Opens a game as in a host that has the player without the app around it. */
  const openAlone = async (game: Generated, board: Board) => {
    await openAt(page, game, board);
    await page
      .locator(".zebra-app")
      .evaluate((app) => app.classList.remove("zebra-app"));
  };
  const panel = hintOf(page);
  const [said, broken] = [0, 1].map((nth) =>
    page.locator("[data-slot=notes] [role=status]").nth(nth),
  );

  await page.goto("/");
  await checkBreaks("the form", buttonOf(page, defaultMessages.generate));
  expect
    .soft(await breakRules(page), "the style sheets")
    .toEqual([
      "@layer components > :is(.zebra-app, .zebra-player, .zebra-dialog):lang(ja) > word-break: auto-phrase",
    ]);

  const game = await generate(7, "2", "master");
  const { board } = followHints(game).find(
    ({ hint: { reason } }) =>
      reason.kind === "what-if" && reason.rounds.length > 1,
  )!;
  await openAlone(game, board);
  await checkBreaks("the help", said);
  await checkAround("the help");
  await buttonOf(page, defaultMessages.hint).click();
  await checkBreaks("a hint", panel.locator("h2"), panel.locator("p"));
  await buttonOf(panel, defaultMessages.showWhy).click();
  // One line for what is supposed, and one for each round.
  await checkBreaks(
    "a what-if",
    panel.locator("p > span").first(),
    panel.locator("[data-round]").first(),
  );
  await buttonOf(page, defaultMessages.howToPlay).click();
  const dialog = page.getByRole("dialog");
  await checkBreaks("How to play", dialog.locator("p").first());
  await checkAround("How to play");

  await openAlone(game, { lines: [], crosses: [] });
  await drawSome(page, game.puzzle.n);
  await checkBreaks("something red", broken);
  await buttonOf(page, defaultMessages.check).click();
  await checkBreaks("the answer of Check", said, broken);
  await buttonOf(page, defaultMessages.hint).click();
  await expect(buttonOf(panel, defaultMessages.takeOff)).toBeVisible();
  await checkBreaks("a mistake", panel.locator("h2"), panel.locator("p"));
});

// The two stand in a row that wraps. Where "New puzzle" has just come up beside
// "?", the row has no room to spare, and they are as near as its gap and their
// margins let them be. A font only moves the width at which that happens.
test('"?" and "New puzzle" stay apart where they come into one row', async ({
  page,
}, { project }) => {
  test.skip(project.name !== "phone", "the windows of a phone");
  await page.goto(`/${searchOf(await generate(6, "73", "hard"))}`);
  await expect(boardOf(page)).toBeVisible();
  const difficulty = headerOf(page).locator("span").first();
  await expect(difficulty).toHaveText(defaultMessages.difficulties.hard);
  await expect(headerOf(page).getByRole("button")).toHaveText([
    "?",
    defaultMessages.newPuzzle,
  ]);
  /** Whether "New puzzle" is beside "?", and how much space is between them. */
  const seenAt = async (width: number, height: number) => {
    await resize(page, [width, height]);
    return headerOf(page).evaluate((header) => {
      const [help, leave] = [...header.querySelectorAll("button")].map(
        (button) => button.getBoundingClientRect(),
      );
      return {
        beside: leave.top < help.bottom,
        space: leave.left - help.right,
      };
    });
  };
  // Names that a host may have. Next to a short one "New puzzle" is beside "?"
  // at every width, and which of the player's are that short depends on the
  // font. These are too long for that, and short enough for the last widths.
  for (const name of ["Quite hard", "Rather difficult"]) {
    await difficulty.evaluate((label, name) => {
      label.firstChild!.nodeValue = name;
    }, name);
    // An upright phone and two on their side, which have a space of their own in
    // this row. It is narrowest in the first of the widths, which for a low
    // window is where the column begins, and is widest in the last.
    for (const [narrow, wide, height] of [
      [300, 430, 740],
      [560, 840, 360],
      [560, 840, 375],
    ]) {
      const about = `"${name}", ${height} px high`;
      expect(
        [
          (await seenAt(narrow, height)).beside,
          (await seenAt(wide, height)).beside,
        ],
        `beside "?" at ${narrow} and at ${wide} px, ${about}: the width at which "New puzzle" comes up has to be between these`,
      ).toEqual([false, true]);
      // The row gets wider with the window, so half of the widths go each time.
      let [under, first] = [narrow, wide];
      while (first - under > 1) {
        const middle = Math.floor((under + first) / 2);
        if ((await seenAt(middle, height)).beside) first = middle;
        else under = middle;
      }
      for (let width = first; width < first + 12; width++) {
        const { beside, space } = await seenAt(width, height);
        const at = `at ${width} px, ${about}`;
        expect.soft(beside, `beside "?" ${at}`).toBe(true);
        expect.soft(space, `space ${at}`).toBeGreaterThanOrEqual(0);
      }
    }
  }
});

/** Puts a name in the place of that of an open hint. */
const nameHint = (panel: Locator, name: string) =>
  // It is a link to the lesson of the technique, or plain text.
  panel.locator("h2").evaluate((heading, name) => {
    const walker = document.createTreeWalker(heading, NodeFilter.SHOW_TEXT);
    walker.nextNode()!.nodeValue = name;
  }, name);

/**
 * The words in the name of an open hint that are broken although they do not
 * begin their line. The next line has more room for these.
 */
const brokenIn = (panel: Locator) =>
  panel.locator("h2").evaluate((heading) => {
    const walker = document.createTreeWalker(heading, NodeFilter.SHOW_TEXT);
    const text = walker.nextNode()!;
    const topOf = (at: number) => {
      const range = document.createRange();
      range.setStart(text, at);
      range.setEnd(text, at + 1);
      return range.getBoundingClientRect().top;
    };
    return [...text.nodeValue!.matchAll(/\S+/g)]
      .filter(({ 0: word, index: start }) => {
        const top = topOf(start);
        const isBroken = topOf(start + word.length - 1) > top;
        // The letter before the space, for a space at the end of a line has no
        // place that means anything.
        return isBroken && start > 0 && topOf(start - 2) === top;
      })
      .map(([word]) => `${word} in "${text.nodeValue}"`);
  });

// The names that the player has are of short words, which stay whole with most
// fonts. A host can have a technique whose name is a single long one, in the head
// of the panel beside two buttons.
test("a hint whose name is one long word is no wider than its place", async ({
  page,
}, { project }) => {
  test.skip(project.name !== "phone", "the windows of a phone");
  const game = await generate(6, "73", "hard");
  const closed = closedSides(game.puzzle);
  const wrong = closed.findIndex(
    (isClosed, side) => !isClosed && !game.solution.lines.includes(side),
  );
  const panel = hintOf(page);
  const windows: Window[] = [
    [640, 360],
    [667, 375],
    [320, 568],
  ];
  /** The width and the height of the "?" beside the name, where there is one. */
  const signOf = () =>
    panel.locator("h2").evaluate((heading) =>
      [...heading.querySelectorAll("svg")].map((sign) => {
        const { width, height } = sign.getBoundingClientRect();
        return [width, height];
      }),
    );
  const checkPanel = async (stage: string, sign: number[][]) => {
    for (const window of windows) {
      const at = `at ${window.join("×")}, ${stage}`;
      await nameHint(panel, "Fallunterscheidungsverfahren");
      await resize(page, window);
      const seen = await panel.evaluate((element) => {
        const { scrollWidth, clientWidth } = document.documentElement;
        const place = element.closest("[data-slot=notes]")!;
        const [last] = [...element.querySelectorAll("button")].slice(-1);
        const range = document.createRange();
        const heading = element.querySelector("h2")!;
        range.selectNodeContents(heading.querySelector("span") ?? heading);
        const name = range.getBoundingClientRect();
        return {
          sideways: scrollWidth - clientWidth,
          tooWide:
            element.getBoundingClientRect().right -
            place.getBoundingClientRect().right,
          close: last.ariaLabel,
          closeEnds: last.getBoundingClientRect().right,
          underEdge: name.top - element.getBoundingClientRect().top,
          overText:
            element.querySelector("p")!.getBoundingClientRect().top -
            name.bottom,
        };
      });
      expect
        .soft(seen.sideways, `scrolls sideways ${at}`)
        .toBeLessThanOrEqual(0);
      expect.soft(seen.tooWide, `over its place ${at}`).toBeLessThan(0.5);
      expect(seen.close).toBe(defaultMessages.close);
      expect.soft(seen.closeEnds, `× ${at}`).toBeLessThanOrEqual(window[0]);
      expect
        .soft(seen.underEdge, `from the edge of the panel to the name ${at}`)
        .toBeGreaterThan(0);
      expect
        .soft(seen.overText, `from the name to the text ${at}`)
        .toBeGreaterThanOrEqual(0);
      expect.soft(await cutIn(panel), `cut off ${at}`).toEqual([]);
      expect.soft(await signOf(), `the "?" ${at}`).toEqual(sign);

      // A name of several words breaks between them. Which of these need more
      // than a line, and where that ends, depends on the font.
      for (const name of Object.values(defaultMessages.hints.names)) {
        await nameHint(panel, name);
        const about = `"${name}" ${at}`;
        expect.soft(await brokenIn(panel), `broken, ${about}`).toEqual([]);
        expect.soft(await cutIn(panel), `cut off, ${about}`).toEqual([]);
      }
    }
  };

  await openAt(page, game, { lines: [], crosses: [] });
  await buttonOf(page, defaultMessages.hint).click();
  await expect(panel.locator("h2 button")).toBeVisible();
  // The player's own name for this hint is short and leaves it all its room.
  const sign = await signOf();
  expect(sign).toHaveLength(1);
  await checkPanel("its place", sign);
  await buttonOf(panel, defaultMessages.showWhy).click();
  await expect(buttonOf(panel, defaultMessages.apply)).toBeVisible();
  await checkPanel("whole", sign);

  await openAt(page, game, { lines: [wrong], crosses: [] });
  await buttonOf(page, defaultMessages.hint).click();
  await expect(buttonOf(panel, defaultMessages.takeOff)).toBeVisible();
  await expect(panel.locator("h2 button")).toHaveCount(0);
  await checkPanel("a mistake", []);
});

/**
 * Checks the page with the form, in a window of a size. A field scrolls what is
 * too long for it; that the longest seed fits in its field is true beside the
 * labels that the player has, and is asked for with `seedFits`.
 */
async function checkForm(
  page: Page,
  window: Window,
  about: string,
  seedFits: boolean,
) {
  const [width, height] = window;
  await resize(page, window);
  const seen = await page.evaluate((seedFits) => {
    const parts = [
      ...document.querySelectorAll("h1, p, label, button, select, input, form"),
    ].map((element) => ({
      name: `${element.localName} ${element.textContent}`,
      element,
      box: element.getBoundingClientRect(),
    }));
    const controls = parts.filter(({ element }) =>
      element.matches("button, select, input"),
    );
    const { scrollWidth, clientWidth, scrollHeight } = document.documentElement;
    return {
      sideways: scrollWidth - clientWidth,
      outside: parts
        .filter(({ box }) => box.left < 0 || box.right > innerWidth)
        .map(({ name }) => name),
      cut: parts
        .filter(({ element }) => element.scrollWidth > element.clientWidth + 1)
        .filter(({ element }) => element.clientWidth > 0)
        .filter(({ element }) => seedFits || !element.matches("input"))
        .map(({ name }) => name),
      overlap: parts.flatMap((a, i) =>
        parts
          .slice(i + 1)
          .filter(
            (b) =>
              !a.element.contains(b.element) &&
              a.box.left < b.box.right &&
              b.box.left < a.box.right &&
              a.box.top < b.box.bottom &&
              b.box.top < a.box.bottom,
          )
          .map((b) => `"${a.name}" and "${b.name}"`),
      ),
      small: controls
        .filter(({ box }) => box.width < 39.95 || box.height < 39.95)
        .map(({ name }) => name),
      bottom: Math.max(...parts.map(({ box }) => box.bottom)),
      pageHeight: scrollHeight,
    };
  }, seedFits);
  const say = (what: string) => `${what} at ${width}×${height}, ${about}`;
  expect.soft(seen.sideways, say("scrolls sideways")).toBeLessThanOrEqual(0);
  expect.soft(seen.outside, say("outside of the window")).toEqual([]);
  expect.soft(seen.cut, say("cut off")).toEqual([]);
  expect.soft(seen.overlap, say("parts that overlap")).toEqual([]);
  expect.soft(seen.small, say("small targets")).toEqual([]);
  // A phone on its side scrolls to the rest.
  expect
    .soft(seen.bottom, say("the last part"))
    .toBeLessThanOrEqual(isLow(window) ? seen.pageHeight : height);
}

for (const letters of LETTERS) {
  const texts = defaultMessages;
  /** What the form tests do: open the page, and check it in every window. */
  const formOn = (page: Page, windows: Window[]) => ({
    button: buttonOf(page, texts.generate),
    open: async () => {
      const [[width, height]] = windows;
      await page.setViewportSize({ width, height });
      await page.goto("/");
      await expect(buttonOf(page, texts.generate)).toBeVisible();
      await setLetters(page, letters);
    },
    checkAll: async (about: string) => {
      for (const window of windows) {
        await checkForm(
          page,
          window,
          `${letters} letters, ${about}`,
          letters === "own",
        );
      }
    },
  });
  const file = "**/*.wasm";

  test(`the form fits every window, ${letters} letters`, async ({ page }, {
    project,
  }) => {
    const { button, open, checkAll } = formOn(
      page,
      windowsOf(project.name, letters),
    );
    await open();
    await checkAll("alone");
    await page.getByRole("textbox").fill("12a");
    await button.click();
    await expect(page.getByRole("alert")).toHaveText(texts.seedInvalid);
    await checkAll("with a wrong seed");

    // A route that does not answer holds the package back.
    await page.route(file, () => {});
    await open();
    await button.click();
    await expect(buttonOf(page, texts.cancel)).toBeVisible();
    await checkAll("with Cancel");
  });

  // What went wrong stands there too, and the seed that it was.
  test(`the form fits every window after a failure, ${letters} letters`, async ({
    page,
  }, { project }) => {
    const { button, open, checkAll } = formOn(
      page,
      windowsOf(project.name, letters),
    );
    await page.route(file, (route) => route.fulfill({ status: 404 }));
    await open();
    await page.getByRole("textbox").fill("18446744073709551615");
    await button.click();
    await expect(page.getByRole("alert")).toHaveText(texts.generateFailed);
    await expect(page.getByText(/HTTP status 404/)).toBeVisible();
    await checkAll("after a failure");
  });

  test(`How to play fits every window and scrolls inside, ${letters} letters`, async ({
    page,
  }, { project }) => {
    const windows = windowsOf(project.name, letters);
    const [[width, height]] = windows;
    await page.setViewportSize({ width, height });
    await page.goto("/");
    await setLetters(page, letters);
    await buttonOf(page, texts.howToPlay).click();
    const dialog = page.getByRole("dialog", { name: texts.howToPlay });
    for (const window of windows) {
      await resize(page, window);
      const seen = await dialog.evaluate((element) => {
        const boxOf = (part: Element) => part.getBoundingClientRect();
        const text = element.querySelector("[role=region]")!;
        const heading = element.querySelector("h2")!;
        const [close, gotIt] = ["header button", "[role=region] > button"].map(
          (part) => element.querySelector(part)!,
        );
        const isSeen = (part: Element) => {
          const { left, top, width, height } = boxOf(part);
          const at = [left + width / 2, top + height / 2] as const;
          return part.contains(document.elementFromPoint(...at));
        };
        text.scrollTop = 0;
        const atTop = [heading, close, gotIt].map(isSeen);
        text.scrollTop = text.scrollHeight;
        const atEnd = [heading, close, gotIt].map(isSeen);
        const root = document.documentElement;
        return {
          boxes: [element.firstElementChild!, text, close].map((part) => {
            const { left, top, right, bottom } = boxOf(part);
            return { left, top, right, bottom };
          }),
          scrolls: text.scrollTop,
          outside: element.scrollHeight - element.clientHeight,
          overflow: getComputedStyle(text).overflowY,
          sideways: [root, element, text].map(
            (part) => part.scrollWidth - part.clientWidth,
          ),
          atTop,
          atEnd,
        };
      });
      const say = (what: string) =>
        `${what} at ${window.join("×")}, ${letters} letters`;
      for (const { left, top, right, bottom } of seen.boxes) {
        expect.soft(left, say("left")).toBeGreaterThanOrEqual(0);
        expect.soft(top, say("top")).toBeGreaterThanOrEqual(0);
        expect.soft(right, say("right")).toBeLessThanOrEqual(window[0]);
        expect.soft(bottom, say("bottom")).toBeLessThanOrEqual(window[1]);
      }
      expect.soft(seen.scrolls, say("scrolls by")).toBeGreaterThan(100);
      // The window itself does not scroll round the text that does.
      expect.soft(seen.outside, say("the window itself")).toBe(0);
      expect.soft(seen.overflow, say("the text")).toBe("auto");
      expect
        .soft(Math.max(...seen.sideways), say("scrolls sideways"))
        .toBeLessThanOrEqual(0);
      // Its name and the × stay, and "Got it" is at the end.
      expect
        .soft(seen.atTop, say("seen at the top"))
        .toEqual([true, true, false]);
      expect
        .soft(seen.atEnd, say("seen at the end"))
        .toEqual([true, true, true]);
    }
  });
}

// The page keeps room for its scroll bar, which the veil cannot cover.
test("the veil behind a window covers the page, and nothing moves under it", async ({
  page,
}, { project }) => {
  test.skip(project.name !== "desktop", "a phone has no such room");
  await page.goto(`/${searchOf(await generate(6, "73", "hard"))}`);
  await expect(boardOf(page)).toBeVisible();
  const rootWidth = () =>
    page.evaluate(() => document.documentElement.getBoundingClientRect().width);
  const [places, before] = [await placesOf(page), await rootWidth()];
  expect(before).toBeLessThan(1280);
  await buttonOf(page, defaultMessages.howToPlay).click();
  await expect(page.getByRole("dialog")).toBeVisible();
  expect(await rootWidth()).toBe(1280);
  expect(await placesOf(page)).toEqual(places);
  await page.keyboard.press("Escape");
  await expect(page.getByRole("dialog")).toHaveCount(0);
  expect(await rootWidth()).toBe(before);
  expect(await placesOf(page)).toEqual(places);
});

// A host may give the player the whole width of the window. The page of the demo
// has a margin, in which a few pixels too many would not be noticed.
test("the player is no wider than a window without a margin", async ({ page }, {
  project,
}) => {
  test.skip(project.name !== "phone", "the windows of a phone");
  const texts = defaultMessages;
  await page.goto(`/${searchOf(await generate(6, "73", "hard"))}`);
  await expect(boardOf(page)).toBeVisible();
  await page.addStyleTag({
    content: ":has(> main) { padding-inline: 0 !important }",
  });
  // The counts of their uses stand at the corners of these buttons.
  await buttonOf(page, texts.check).click();
  await buttonOf(page, texts.hint).click();
  await expect(hintOf(page)).toBeVisible();
  for (const width of [360, 390]) {
    await page.setViewportSize({ width, height: 740 });
    const wide = await page.evaluate(
      () => document.documentElement.scrollWidth,
    );
    expect(wide, `a window of ${width} px`).toBe(width);
  }
});

for (const look of ["light", "dark"] as const) {
  test(`what Check says of a board without a mistake is seen as an answer, ${look}`, async ({
    page,
  }) => {
    await page.emulateMedia({ colorScheme: look });
    for (const letters of LETTERS) {
      const texts = defaultMessages;
      const game = await generate(8, "77", "hard");
      await page.goto(`/${searchOf(game)}`);
      await expect(boardOf(page)).toBeVisible();
      await setLetters(page, letters);
      const notes = page.locator("[data-slot=notes]");
      const said = notes.locator("[role=status]").first();
      const colourOf = (part: Locator, property: "color" | "stroke") =>
        part.evaluate((element, property) => {
          const context = document.createElement("canvas").getContext("2d")!;
          context.fillStyle = getComputedStyle(element)[property];
          context.fillRect(0, 0, 1, 1);
          return [...context.getImageData(0, 0, 1, 1).data].slice(0, 3);
        }, property);
      const help = await colourOf(said, "color");
      const places = await placesOf(page);
      await buttonOf(page, texts.check).click();
      await expect(said).toHaveText(texts.checkNone);
      const answer = said.locator("strong");
      const [r, g, b] = await colourOf(answer, "color");
      expect([r, g, b]).not.toEqual(help);
      expect(g).toBeGreaterThan(1.5 * Math.max(r, b));
      const mark = said.locator("svg");
      await expect(mark).toBeVisible();
      expect(await colourOf(mark, "stroke")).toEqual([r, g, b]);
      expect((await lookOf(notes)).hardToRead).toEqual([]);
      expect(await placesOf(page)).toEqual(places);
      // The next line that is drawn brings the help back.
      await dragMouse(page, [centresOf(game.solution).slice(0, 2)]);
      await expect(said).not.toHaveText(texts.checkNone);
      await expect(mark).toHaveCount(0);
      await page.evaluate(() => sessionStorage.clear());
    }
  });
}

test.describe("in the dark look", () => {
  test.use({ colorScheme: "dark" });

  test("every text of the page can be read", async ({ page }) => {
    const texts = defaultMessages;
    const body = page.locator("body");
    // The slate-900 of the page, and nothing that is hard to read on it.
    const PAGE = { ground: [15, 23, 43], hardToRead: [] };
    /** What the browser draws itself, such as the scroll bars, is dark too. */
    const schemeOf = (part: Locator) =>
      part.evaluate((element) => getComputedStyle(element).colorScheme);

    await page.goto("/?n=8&seed=x");
    await page.getByRole("textbox").fill("12a");
    await buttonOf(page, texts.generate).click();
    await expect(page.getByRole("alert")).toBeVisible();
    expect(await schemeOf(page.locator("html"))).toBe("dark");
    expect(await schemeOf(page.getByRole("textbox"))).toBe("dark");
    expect(await lookOf(body)).toEqual(PAGE);

    await buttonOf(page, texts.howToPlay).click();
    const dialog = page.getByRole("dialog", { name: texts.howToPlay });
    await expect(dialog).toBeVisible();
    expect((await lookOf(dialog)).hardToRead).toEqual([]);
    await buttonOf(dialog, texts.gotIt).click();

    const game = await generate(8, "77", "hard");
    await page.goto(searchOf({ ...game, version: game.version + 1 }));
    await expect(boardOf(page)).toBeVisible();
    await expect(page.locator(LINES.link)).toBeVisible();
    await buttonOf(page, texts.check).click();
    expect(await lookOf(body)).toEqual(PAGE);
  });
});
