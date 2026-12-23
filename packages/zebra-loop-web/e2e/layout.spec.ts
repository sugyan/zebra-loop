import { expect, test, type Page } from "@playwright/test";
import {
  boardOf,
  centresOf,
  dragMouse,
  errorsOf,
  fingerOn,
  generate,
  scaleOf,
  searchOf,
  type Generated,
} from "./support";

/*
 * The page and the player fit the windows that they were made for, with
 * generated puzzles that are hard on the layout: many numbers and walls, and
 * numbers of two digits beside the board and above it.
 */

type Window = readonly [width: number, height: number];

/** The windows of each project; a finger is at work in those of the phone. */
const WINDOWS: Record<string, Window[]> = {
  desktop: [
    [1280, 800],
    [1366, 650],
    [1024, 768],
  ],
  phone: [
    [768, 1024],
    [320, 568],
    [360, 640],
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

/** A phone on its side: the board stands beside the controls, and it scrolls. */
const isLow = ([width, height]: Window) => width > height && height < 600;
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
      smallTargets: all("button, label")
        .filter(({ box }) => box.width < 39.95 || box.height < 39.95)
        .map(({ name, box }) => `${name} ${box.width}x${box.height}`),
      sideways: scrollWidth - clientWidth,
      pageHeight: scrollHeight,
    };
  });

/** The least size of a count and of a tally on a phone, in px. */
const READABLE = { count: 13, tally: 10.5 };

/** Checks the page in a window of a size, with a board that has some tallies. */
async function check(
  page: Page,
  window: Window,
  about: string,
  readable = READABLE,
) {
  const [width, height] = window;
  await page.setViewportSize({ width, height });
  await page.evaluate(() => scrollTo(0, 0));
  // The height of what is around the board is told in the next frame.
  await page.evaluate(
    () =>
      new Promise((done) =>
        requestAnimationFrame(() => requestAnimationFrame(done)),
      ),
  );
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
  if (isLow(window)) {
    expect
      .soft(seen.leftmost, say("controls beside the board"))
      .toBeGreaterThan(board.right);
    // As high as the window allows; the page scrolls to the rest.
    expect
      .soft(board.bottom - board.top, say("height of the board"))
      .toBeLessThanOrEqual(height);
    expect
      .soft(seen.lastControl, say("last control"))
      .toBeLessThanOrEqual(seen.pageHeight);
  } else if (!isSmall(window)) {
    expect
      .soft(seen.lastControl, say("last control"))
      .toBeLessThanOrEqual(height + 0.5);
    expect
      .soft(board.bottom, say("board, bottom"))
      .toBeLessThanOrEqual(height + 0.5);
  }
  if (isPhone(window)) {
    const { count, tally } = readable;
    expect.soft(seen.countFont, say("count")).toBeGreaterThanOrEqual(count);
    expect.soft(seen.tallyFont, say("tally")).toBeGreaterThanOrEqual(tally);
  }
  expect.soft(seen.numbers, say("numbers")).toBeGreaterThan(0);
  expect.soft(seen.numbersOverlap, say("numbers that overlap")).toEqual([]);
  expect.soft(seen.numbersOutside, say("numbers cut off")).toEqual([]);
  expect.soft(seen.partsOverlap, say("parts that overlap")).toEqual([]);
  expect.soft(seen.smallTargets, say("small targets")).toEqual([]);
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

/** Lines with tallies, a loop that closes too early, a crowded cell, a cross. */
async function drawSome(page: Page, n: number) {
  const last = n - 0.5;
  await dragMouse(page, [
    [
      [0.5, 0.5],
      [last, 0.5],
      [last, 2.5],
    ],
    [
      [0.5, 0.5],
      [0.5, 3.5],
      [1.5, 3.5],
      [1.5, 1.5],
      [2.5, 1.5],
      [2.5, 3.5],
    ],
    [
      [3.5, 3.5],
      [4.5, 3.5],
      [4.5, 4.5],
      [3.5, 4.5],
      [3.5, 3.5],
    ],
    [
      [1.5, last],
      [n - 1.5, last],
    ],
  ]);
  const place = await scaleOf(boardOf(page));
  await page.mouse.click(...place([n - 2, 1.5]));
}

/** All of the solution but its last line, for the widest tallies there are. */
const drawMost = (page: Page, { solution }: Generated) =>
  dragMouse(page, [centresOf(solution).slice(0, -1)]);

for (const [n, seed, difficulty] of [
  [6, "73", "hard"],
  [8, "77", "hard"],
  [10, "144", "hard"],
  [10, "33", "expert"],
] as const) {
  test(`${n}×${n}, ${difficulty}, seed ${seed}, fits every window`, async ({
    page,
  }, { project }) => {
    test.setTimeout(240_000);
    const errors = errorsOf(page);
    const puzzle = await generate(n, seed, difficulty);
    const lines = boardOf(page).locator(".zebra-segment");
    const [first] = WINDOWS[project.name];
    for (const lang of ["en", "ja"]) {
      const about = `${n}×${n}, ${lang}`;
      const open = async () => {
        await page.setViewportSize({ width: first[0], height: first[1] });
        await page.goto(`/${searchOf(puzzle)}&lang=${lang}`);
        await expect(boardOf(page)).toBeVisible();
        await expect(lines).toHaveCount(0);
      };

      await open();
      await drawSome(page, n);
      const drawn = await lines.count();
      expect(drawn).toBeGreaterThan(10);
      for (const window of WINDOWS[project.name]) {
        const seen = await check(page, window, `${about}, some lines`);
        if (!isLow(window)) continue;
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
        await page.getByRole("button", { name: /^(Undo|元に戻す)$/ }).click();
        await expect(lines).toHaveCount(drawn);
      }

      await page.evaluate(() => sessionStorage.clear());
      await open();
      await drawMost(page, puzzle);
      await expect(lines).toHaveCount(puzzle.solution.lines.length - 1);
      for (const window of WINDOWS[project.name]) {
        await check(page, window, `${about}, all but one line`);
      }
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

for (const [name, text] of [
  ["about another version", /generator has changed|作り方が変わった/],
  ["about another difficulty", /was found for this seed|見つかりませんでした/],
] as const) {
  test(`a line ${name} leaves the board and the controls in the window`, async ({
    page,
  }, { project }) => {
    const made = await generate(10, "144", "hard");
    let link = searchOf({ ...made, version: made.version + 1 });
    if (name === "about another difficulty") {
      await page.route("**/engine.worker*.js", (route) =>
        route.fulfill({ contentType: "text/javascript", body: missing(made) }),
      );
      link = searchOf({ ...made, asked: "master" });
    }
    for (const lang of ["en", "ja"]) {
      await page.goto(`/${link}&lang=${lang}`);
      await expect(page.getByText(text)).toBeVisible();
      await dragMouse(page, [centresOf(made.solution).slice(0, -1)]);
      for (const window of WINDOWS[project.name]) {
        // On a small phone the player fills the window. What the line takes
        // there is the board's, down to its least width.
        await check(page, window, `${lang}, with the line`, {
          count: 10.9,
          tally: 8.8,
        });
      }
      await page.evaluate(() => sessionStorage.clear());
    }
  });
}
