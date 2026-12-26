import { readFileSync } from "node:fs";
import { expect, test, type Page } from "@playwright/test";
import { Grid } from "../../zebra-loop-player/src/grid";
import { hintPicture } from "../../zebra-loop-player/src/hints/picture";
import { closedSides } from "../../zebra-loop-player/src/utils/marks";
import {
  defaultMessages,
  boardOf,
  buttonOf,
  dragFinger,
  dragMouse,
  errorsOf,
  followHints,
  generate,
  hintOf,
  lookOf,
  marksOn,
  neverFinish,
  openAt,
  scaleOf,
  searchOf,
} from "./support";

/*
 * Hints of the real engine: from its worker, through the player, onto the board.
 * What they have to be is what the package gives in Node.
 */

const texts = defaultMessages;
const EMPTY = { lines: [], crosses: [] };

/** The two stages of a hint, as the panel tells them. */
const STAGE = "data-stage";

const hintButton = (page: Page) => buttonOf(page, texts.hint);
const inHint = (page: Page, name: string) => buttonOf(hintOf(page), name);
/** The marks in the picture of a hint, in the order of their sides. */
const ghostsOn = (page: Page) =>
  boardOf(page)
    .locator("[data-layer=ghosts] [data-mark]")
    .evaluateAll((ghosts) =>
      ghosts
        .map((ghost) => (ghost as SVGElement).dataset)
        .map(({ side, mark }) => [Number(side), mark])
        .sort(([a], [b]) => Number(a) - Number(b)),
    );

const css = readFileSync(
  new URL("../../zebra-loop-player/src/styles/app.css", import.meta.url),
  "utf8",
);

/** The colours of the pixels between two points of the board, each one once. */
async function coloursAlong(page: Page, ...points: [number, number][]) {
  const place = await scaleOf(boardOf(page));
  const [[x1, y1], [x2, y2]] = points.map(place);
  const clip = {
    x: Math.min(x1, x2),
    y: Math.min(y1, y2),
    width: Math.max(1, Math.abs(x2 - x1)),
    height: Math.max(1, Math.abs(y2 - y1)),
  };
  const picture = (await page.screenshot({ clip })).toString("base64");
  return page.evaluate(async (data) => {
    const image = new Image();
    image.src = `data:image/png;base64,${data}`;
    await image.decode();
    const canvas = document.createElement("canvas");
    const { width, height } = Object.assign(canvas, {
      width: image.width,
      height: image.height,
    });
    const context = canvas.getContext("2d")!;
    context.drawImage(image, 0, 0);
    const pixels = context.getImageData(0, 0, width, height).data;
    const colours = Array.from({ length: width * height }, (_, i) => {
      const [red, green, blue] = pixels.slice(4 * i);
      return `rgb(${red}, ${green}, ${blue})`;
    });
    return [...new Set(colours)];
  }, picture);
}

/** A colour of the board in one of its looks, in the words of the browser. */
function colourOf(page: Page, look: "light" | "dark", name: string) {
  const from = css.indexOf(look === "light" ? ".zebra-board" : "@variant dark");
  const [, value] = css
    .slice(from)
    .match(new RegExp(`--_zebra-${name}: var\\(--zebra-${name}, (.+)\\);`))!;
  return page.evaluate((colour) => {
    const probe = document.body.appendChild(document.createElement("i"));
    probe.style.color = colour;
    const { color } = getComputedStyle(probe);
    probe.remove();
    return color;
  }, value);
}

test("a hint tells its place, then its reason, and sets its marks", async ({
  page,
  hasTouch,
}) => {
  const errors = errorsOf(page);
  const game = await generate(8, "77", "hard");
  const [{ hint }, second] = followHints(game);
  await page.goto(searchOf(game));
  const press = async (name: string) => {
    const button = buttonOf(page, name);
    await (hasTouch ? button.tap() : button.click());
  };
  const panel = hintOf(page);
  const text = panel.locator("p");
  await expect(panel).toHaveCount(0);

  await press(texts.hint);
  await expect(panel).toHaveAttribute(STAGE, "place");
  await expect(hintButton(page)).toHaveAccessibleDescription(texts.used(1));
  await expect(inHint(page, texts.showWhy)).toBeVisible();
  await expect(inHint(page, texts.apply)).toHaveCount(0);
  await expect(boardOf(page).locator("[data-layer^=lit]")).not.toHaveCount(0);
  expect(await ghostsOn(page)).toEqual([]);
  const place = await text.textContent();
  expect(place).not.toBe("");

  await press(texts.showWhy);
  await expect(panel).toHaveAttribute(STAGE, "whole");
  await expect(text).not.toHaveText(place!);
  expect(await ghostsOn(page)).toEqual(hint.marks);
  // The marks are only shown yet.
  expect(await marksOn(page)).toEqual(EMPTY);

  // Two taps at one place in a moment would be a double tap, which sets nothing.
  await page.waitForTimeout(hasTouch ? 400 : 0);
  await press(texts.apply);
  await expect(panel).toHaveCount(0);
  expect(await marksOn(page)).toEqual(second.board);
  await expect(hintButton(page)).toHaveAccessibleDescription(texts.used(1));

  await press(texts.hint);
  await expect(panel).toHaveAttribute(STAGE, "place");
  await expect(hintButton(page)).toHaveAccessibleDescription(texts.used(2));
  await press(texts.close);
  await expect(panel).toHaveCount(0);
  expect(await marksOn(page)).toEqual(second.board);
  expect(errors).toEqual([]);
});

// The hard one needs colour counts, on a board with an odd number of black cells.
for (const [n, seed, difficulty] of [
  [6, "3", "easy"],
  [7, "2", "hard"],
  [8, "3", "expert"],
  [10, "3", "master"],
] as const) {
  test(`hints alone solve a game of size ${n}`, async ({ page }, {
    project,
  }) => {
    test.skip(n > 6 && project.name !== "desktop", "one window is enough");
    test.setTimeout(120_000);
    const game = await generate(n, seed, difficulty);
    const positions = followHints(game);
    await page.goto(searchOf(game));
    await expect(boardOf(page)).toBeVisible();
    for (const [k, { board }] of positions.entries()) {
      expect(await marksOn(page), `before hint ${k + 1}`).toEqual(board);
      await hintButton(page).click();
      // Only a step begins with its place: no mistake was found, and no mark was
      // given away without a reason.
      await expect(hintOf(page)).toHaveAttribute(STAGE, "place");
      await inHint(page, texts.showWhy).click();
      await inHint(page, texts.apply).click();
      await expect(hintOf(page)).toHaveCount(0);
    }
    await expect(page.getByText(texts.solved)).toBeVisible();
    await expect(boardOf(page)).toHaveAttribute("data-solved");
    const { lines } = await marksOn(page);
    expect(lines).toEqual(game.solution.lines.toSorted((a, b) => a - b));
    await expect(hintButton(page)).toBeDisabled();
    await expect(hintButton(page)).toHaveAccessibleDescription(
      texts.used(positions.length),
    );
  });
}

test("a hint finds a wrong line and takes it off, and the next one is a step", async ({
  page,
  hasTouch,
}) => {
  const game = await generate(8, "77", "hard");
  const { puzzle, solution } = game;
  const grid = new Grid(puzzle.n);
  const closed = closedSides(puzzle);
  const wrong = closed.findIndex(
    (isClosed, side) => !isClosed && !solution.lines.includes(side),
  );
  await page.goto(searchOf(game));
  await expect(boardOf(page)).toBeVisible();
  const [from, to] = grid.sideCells(wrong).map((cell): [number, number] => {
    const [r, c] = grid.cellRC(cell);
    return [c + 0.5, r + 0.5];
  });
  await (hasTouch ? dragFinger : dragMouse)(page, [[from, to]]);
  expect(await marksOn(page)).toEqual({ lines: [wrong], crosses: [] });

  const marked = boardOf(page).locator(".zebra-segment[data-wrong]");
  await expect(marked).toHaveCount(0);
  await hintButton(page).click();
  await expect(hintOf(page)).toHaveAttribute(STAGE, "whole");
  await expect(inHint(page, texts.apply)).toHaveCount(0);
  await expect(marked).toHaveCount(1);
  await expect(marked).toHaveAttribute("data-side", String(wrong));
  // The ring round it is whole: it lies inside the frame of the board, round the
  // middle of the line.
  const ring = boardOf(page).locator(".zebra-ring");
  await expect(ring).toHaveCount(1);
  const [around, line, frame] = await Promise.all(
    [ring, marked, boardOf(page).locator(".zebra-frame")].map(
      async (part) => (await part.boundingBox())!,
    ),
  );
  const middle = (box: typeof line) => [
    box.x + box.width / 2,
    box.y + box.height / 2,
  ];
  middle(around).forEach((at, i) => {
    expect(at).toBeCloseTo(middle(line)[i], 0);
  });
  expect(around.x).toBeGreaterThan(frame.x);
  expect(around.y).toBeGreaterThan(frame.y);
  expect(around.x + around.width).toBeLessThan(frame.x + frame.width);
  expect(around.y + around.height).toBeLessThan(frame.y + frame.height);
  // And the line is whole inside of it: along its middle nothing else is seen.
  const looks = boardOf(page).locator(".zebra-line[data-wrong]");
  await expect(looks).toHaveCSS("stroke-dasharray", "none");
  await expect(looks).toHaveCSS("stroke-linecap", "round");
  expect(await coloursAlong(page, from, to)).toEqual([
    await looks.evaluate((path) => getComputedStyle(path).stroke),
  ]);
  await inHint(page, texts.takeOff).click();
  await expect(hintOf(page)).toHaveCount(0);
  expect(await marksOn(page)).toEqual(EMPTY);

  await hintButton(page).click();
  await expect(hintOf(page)).toHaveAttribute(STAGE, "place");
  await inHint(page, texts.showWhy).click();
  expect(await ghostsOn(page)).toEqual(followHints(game)[0].hint.marks);
});

test("a hint comes from the worker that took over after Cancel", async ({
  page,
}) => {
  await page.goto("/");
  const generateButton = buttonOf(page, texts.generate);
  await generateButton.click();
  await expect(boardOf(page)).toBeVisible();
  await buttonOf(page, texts.newPuzzle).click();
  await neverFinish(page);
  await generateButton.click();
  await buttonOf(page, texts.cancel).click();
  await generateButton.click();
  await expect(boardOf(page)).toBeVisible();
  await hintButton(page).click();
  await expect(hintOf(page)).toHaveAttribute(STAGE, "place");
  await inHint(page, texts.showWhy).click();
  await inHint(page, texts.apply).click();
  const { lines, crosses } = await marksOn(page);
  expect(lines.length + crosses.length).toBeGreaterThan(0);
});

test("a hint after a reload is the one for the board as it was", async ({
  page,
}) => {
  const game = await generate(8, "77", "hard");
  const positions = followHints(game);
  await page.goto(searchOf(game));
  for (let k = 0; k < 3; k++) {
    await hintButton(page).click();
    await inHint(page, texts.showWhy).click();
    await inHint(page, texts.apply).click();
    await expect(hintOf(page)).toHaveCount(0);
  }
  await hintButton(page).click();
  await inHint(page, texts.showWhy).click();
  const text = await hintOf(page).textContent();

  await page.reload();
  await expect(boardOf(page)).toBeVisible();
  await expect(hintOf(page)).toHaveCount(0);
  expect(await marksOn(page)).toEqual(positions[3].board);
  await hintButton(page).click();
  await expect(hintOf(page)).toHaveAttribute(STAGE, "place");
  await inHint(page, texts.showWhy).click();
  await expect(hintOf(page)).toHaveText(text!);
  expect(await ghostsOn(page)).toEqual(positions[3].hint.marks);
});

for (const look of ["light", "dark"] as const) {
  test(`only the marks of a hint have its colour, and those of a what-if no filling, ${look}`, async ({
    page,
  }) => {
    await page.emulateMedia({ colorScheme: look });
    const game = await generate(8, "105", "master");
    const positions = followHints(game);
    const crossingsAt = ({ hint, board }: (typeof positions)[number]) =>
      hintPicture(hint, game.puzzle, board).crossings ?? [];
    const whatIf = positions.find(({ hint }) => hint.reason.kind === "what-if");
    const counted = positions.find((position) => crossingsAt(position).length);
    /** The strokes in a part of the picture, by what they are drawn on. */
    const strokesIn = (layer: string) =>
      boardOf(page)
        .locator(`[data-layer=${layer}]`)
        .evaluate((element) =>
          [...element.querySelectorAll("line, path, circle")].map(
            (part) => getComputedStyle(part).stroke,
          ),
        );
    const open = async (position: (typeof positions)[number]) => {
      await openAt(page, game, position.board);
      await hintButton(page).click();
      await expect(hintOf(page)).toHaveAttribute(STAGE, "place");
    };

    await open(whatIf!);
    const edge = await colourOf(page, look, "hint");
    const filling = await colourOf(page, look, "hint-fill");
    const [side, mark] = whatIf!.hint.marks[0];
    const spot = boardOf(page).locator(".zebra-lit-spot");
    const trials = boardOf(page).locator("[data-layer=ghosts] [data-trial]");
    // The place is a round glow with the mark that is supposed over it, at both
    // stages.
    const showsPlace = async () => {
      await expect(spot).toHaveAttribute("data-side", String(side));
      await expect(boardOf(page).locator("[data-assumed]")).toHaveAttribute(
        "data-side",
        String(side),
      );
      expect(await strokesIn("lit")).not.toContain(edge);
      expect(await strokesIn("ghosts")).toContain(edge);
      expect(await strokesIn("ghosts")).not.toContain(filling);
    };
    await showsPlace();
    expect(await ghostsOn(page)).toEqual([
      [side, mark === "line" ? "cross" : "line"],
    ]);
    await inHint(page, texts.showWhy).click();
    await expect(hintOf(page)).toHaveAttribute(STAGE, "whole");
    await showsPlace();
    const shown = await ghostsOn(page);
    expect(shown.length).toBeGreaterThan(1);
    await expect(trials).toHaveCount(shown.length);
    const lines = trials.and(page.locator("[data-mark=line]"));
    await expect(lines.first()).toHaveCSS("stroke-linecap", "butt");
    await expect(lines.first()).not.toHaveCSS("stroke-dasharray", "none");

    await open(counted!);
    await inHint(page, texts.showWhy).click();
    const halos = boardOf(page).locator(".zebra-lit-crossing");
    await expect(halos).toHaveCount(crossingsAt(counted!).length);
    expect(await strokesIn("lit")).not.toContain(edge);
    expect(await strokesIn("ghosts")).toContain(edge);
    expect(await strokesIn("ghosts")).toContain(filling);
    await expect(trials).toHaveCount(0);
  });
}

for (const look of ["light", "dark"] as const) {
  test(`a what-if is red where it breaks a rule, ${look}`, async ({ page }) => {
    await page.emulateMedia({ colorScheme: look });
    const red = await colourOf(page, look, "warning");
    const board = boardOf(page);
    /** The colour of what is lit and is no glow, and of the glows. */
    const colourOn = (selector: string, property: "fill" | "stroke") =>
      board
        .locator(selector)
        .first()
        .evaluate((part, name) => getComputedStyle(part)[name], property);
    const conflicts = [
      ["105", "count-exceeded"],
      ["21", "too-few-sides"],
      ["21", "early-loop"],
    ] as const;
    for (const [seed, kind] of conflicts) {
      const game = await generate(8, seed, "master");
      const position = followHints(game).find(
        ({ hint: { reason } }) =>
          reason.kind === "what-if" && reason.conflict.kind === kind,
      )!;
      await openAt(page, game, position.board);
      await hintButton(page).click();
      await expect(hintOf(page)).toHaveAttribute(STAGE, "place");
      await expect(board.locator("[data-broken]")).toHaveCount(0);
      await inHint(page, texts.showWhy).click();
      await expect(hintOf(page)).toHaveAttribute(STAGE, "whole");

      const glow = await colourOf(page, look, "hint-glow");
      expect(await colourOn(".zebra-lit-spot", "fill")).toBe(glow);
      if (kind === "count-exceeded") {
        expect(await colourOn(".zebra-lit-line", "stroke")).toBe(red);
        expect(await colourOn(".zebra-lit-count", "fill")).toBe(red);
        expect(await colourOn(".zebra-lit .zebra-count", "fill")).toBe(
          await colourOf(page, look, "background"),
        );
        const { crossings } = hintPicture(
          position.hint,
          game.puzzle,
          position.board,
        );
        expect(crossings).not.toHaveLength(0);
        await expect(board.locator(".zebra-lit-crossing")).toHaveCount(
          crossings!.length,
        );
        expect(await colourOn(".zebra-lit-crossing", "stroke")).toBe(glow);
      } else if (kind === "too-few-sides") {
        expect(await colourOn(".zebra-lit-frame", "stroke")).toBe(red);
        // The tint is none of the yellow ones.
        expect(await colourOn(".zebra-lit-cell", "fill")).not.toBe(
          await colourOf(page, look, "hint-cell"),
        );
      } else {
        expect(await colourOn(".zebra-lit-chain", "stroke")).toBe(red);
      }
    }
  });
}

test.describe("in the dark look", () => {
  test.use({ colorScheme: "dark" });

  test("a hint and its picture can be read", async ({ page }) => {
    const colour = (name: string) => colourOf(page, "dark", name);

    // The slate-800 of the panel, and nothing that is hard to read on it.
    const PANEL = { ground: [29, 41, 61], hardToRead: [] };

    // The step that lights up the most: marks with labels, and a place.
    const game = await generate(10, "2", "master");
    const { board } = followHints(game).find(
      ({ hint }) => hint.technique === "deep-what-if",
    )!;
    await openAt(page, game, board);
    await hintButton(page).click();
    const panel = hintOf(page);
    await expect(panel).toHaveAttribute(STAGE, "place");
    expect(await lookOf(panel)).toEqual(PANEL);
    const lit = boardOf(page).locator(".zebra-lit-spot");
    await expect(lit).toHaveCSS("fill", await colour("hint-glow"));

    await inHint(page, texts.showWhy).click();
    await expect(panel).toHaveAttribute(STAGE, "whole");
    expect(await lookOf(panel)).toEqual(PANEL);
    const ghosts = boardOf(page).locator("[data-layer=ghosts]");
    expect(await ghostsOn(page)).not.toHaveLength(0);
    await expect(ghosts).toHaveCSS("stroke", await colour("hint"));
    for (const [part, property, name] of [
      ["[data-trial]", "stroke", "hint"],
      [".zebra-ghost-label:not([data-assumed])", "fill", "hint-fill"],
      ["[data-assumed] text", "fill", "background"],
      [".zebra-ghost-label:not([data-assumed]) text", "fill", "count"],
    ] as const) {
      await expect(ghosts.locator(part).first()).toHaveCSS(
        property,
        await colour(name),
      );
    }
    await expect(boardOf(page).locator(".zebra-background")).toHaveCSS(
      "fill",
      await colour("background"),
    );
  });
});
