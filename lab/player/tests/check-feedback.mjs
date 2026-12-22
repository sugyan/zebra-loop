// Check, Hint and Solution; the language toggle, the selectors and the
// remembered preferences.

import assert from "node:assert/strict";
import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { buildPage } from "../build.mjs";
import { snake } from "./fixtures.mjs";
import { CROSS, SEG, check } from "./harness.mjs";
import * as M from "./model.mjs";

const demo = (session, id) => session.env.demo.samples.find((sample) => sample.id === id);
const fixture = (session, id) => session.env.fixtures.samples.find((sample) => sample.id === id);
const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
const sorted = (list) => [...list].sort((a, b) => a - b);
const pressed = async (board, selector) => (await board.page.locator(selector).getAttribute("aria-pressed")) === "true";
const switchedOn = (board, selector) => board.page.locator(selector).isChecked();
// The sides a hint on show is about: it draws a ghost of every mark it will put there.
const hinted = (board) => board.numbers("#l-ghost .hint");

/** Sides that can carry a mark of the player's, split by whether the solution crosses them. */
function playable(sample) {
  const { n, blocked, clues } = sample.puzzle;
  const g = new M.Grid(n);
  const walls = new Set(clues.filter((clue) => clue.kind === "wall").map((clue) => clue.side));
  const given = M.givenSides(n, blocked, clues);
  const open = [...Array(g.nSides).keys()].filter(
    (s) => !walls.has(s) && !given.includes(s) && g.sideCells(s).every((cell) => !blocked[cell]),
  );
  return { g, on: open.filter((s) => sample.solution[s]), off: open.filter((s) => !sample.solution[s]) };
}

check("feedback: Check marks what contradicts the solution, counts it and reveals nothing else", async (session) => {
  const board = await session.open("demo.html", { sample: "demo-walls-6" });
  const sample = demo(session, "demo-walls-6");
  const { g, on, off } = playable(sample);
  // Marks that share no cell, so that no automatic x gets in the way.
  const apart = (side, others) => others.every((o) => g.sideCells(o).every((cell) => !g.sideCells(side).includes(cell)));
  const rightSegment = on[0];
  const wrongSegment = off.find((s) => apart(s, [rightSegment]));
  const wrongX = on.find((s) => apart(s, [rightSegment, wrongSegment]));
  const rightX = off.find((s) => apart(s, [rightSegment, wrongSegment, wrongX]));

  await board.press("#check");
  assert.equal(await board.text("#message"), "いまある線と×に、解答と食い違うものはありません。");

  await board.drag(g.sideCells(rightSegment));
  await board.drag(g.sideCells(wrongSegment));
  await board.tap(wrongX);
  await board.tap(rightX);
  assert.equal(await board.count("#board .bad"), 0, "something is marked before Check was pressed");
  const before = await board.marks();

  await board.press("#check");
  assert.equal(await board.text("#message"), "解答と食い違う線・×が 2 か所あります（点線で表示）。");
  assert.ok((await board.classes("#message")).includes("flag"));
  assert.deepEqual(await board.numbers("#l-loop line.seg.bad"), [wrongSegment]);
  assert.deepEqual(await board.numbers("#l-x path.x.bad"), [wrongX]);
  assert.equal(await board.count("#l-x circle.x-ring"), 1);
  // Nothing was added, removed or hinted at.
  assert.deepEqual(await board.marks(), before);
  assert.deepEqual(await board.numbers("#l-loop line.seg"), sorted([rightSegment, wrongSegment]));
  assert.deepEqual(await board.numbers("#l-x path.x:not(.auto)"), sorted([wrongX, rightX]));
  assert.equal(await board.count("#l-hint *, #l-ghost *"), 0);
  await board.shot("feedback-check");

  // A mark that is put right loses its red; the other keeps it.
  await board.tap(wrongSegment);
  assert.equal(await board.count("#l-loop line.seg.bad"), 0);
  assert.deepEqual(await board.numbers("#l-x path.x.bad"), [wrongX]);
  await board.press("#check");
  assert.equal(await board.text("#message"), "解答と食い違う線・×が 1 か所あります（点線で表示）。");
  await board.tap(wrongX);
  await board.press("#check");
  assert.equal(await board.text("#message"), "いまある線と×に、解答と食い違うものはありません。");
  assert.equal(await board.count("#board .bad"), 0);
});

check("feedback: what Check found is dashed and what breaks a rule is red, so that a mark can be told to be either or both", async (session) => {
  const INK = "rgb(33, 96, 212)";
  const WARNING = "rgb(215, 48, 31)";
  const board = await session.open("fixtures.html", { sample: "fx-plain" });
  const sample = fixture(session, "fx-plain");
  await board.sync();
  const g = board.grid;
  const [v, h] = [(r, c) => g.vSide(r, c), (r, c) => g.hSide(r, c)];
  /** How the line or the x of a side is painted, and the ring round the x if it has one. */
  const paint = (side) =>
    board.page.evaluate((s) => {
      const node = document.querySelector(`#l-loop line.seg[data-side="${s}"], #l-x path.x[data-side="${s}"]`);
      const style = getComputedStyle(node);
      const box = node.getBoundingClientRect();
      const ring = [...document.querySelectorAll("#l-x circle.x-ring")].find((circle) => {
        const at = circle.getBoundingClientRect();
        return Math.abs((at.left + at.right) / 2 - (box.left + box.right) / 2) < 1 && Math.abs((at.top + at.bottom) / 2 - (box.top + box.bottom) / 2) < 1;
      });
      const ringStyle = ring ? getComputedStyle(ring) : null;
      return {
        stroke: style.stroke,
        dashed: style.strokeDasharray !== "none",
        cap: style.strokeLinecap,
        ring: ring ? { stroke: ringStyle.stroke, dashed: ringStyle.strokeDasharray !== "none", width: parseFloat(ringStyle.strokeWidth), r: Number(ring.getAttribute("r")), case: ring.previousElementSibling.getAttribute("class") } : null,
      };
    }, side);

  // A ring of four cells, closed before every cell is visited: red at once.
  // One of its lines is not a line of the loop. A line elsewhere that the
  // loop does not have either, an x on a line of the loop and an x beside it.
  const ring = sorted([v(0, 0), h(0, 1), v(1, 0), h(0, 0)]);
  const [strayOnRing, stray, wrongX, rightX] = [v(1, 0), v(1, 2), h(1, 3), h(2, 1)];
  assert.deepEqual([strayOnRing, stray, wrongX, rightX].map((side) => sample.solution[side]), [false, false, true, false]);
  await board.drag([g.cell(0, 0), g.cell(0, 1), g.cell(1, 1), g.cell(1, 0), g.cell(0, 0)]);
  await board.drag(g.sideCells(stray));
  await board.tap(wrongX);
  await board.tap(rightX);
  assert.deepEqual(await board.numbers("#l-loop line.seg.wrong"), ring);
  for (const side of ring) assert.deepEqual([(await paint(side)).stroke, (await paint(side)).dashed], [WARNING, false], `side ${side} before Check`);
  assert.deepEqual([await paint(stray), await paint(wrongX)].map((one) => [one.dashed, one.ring]), [[false, null], [false, null]]);
  const plainX = (await paint(rightX)).stroke;

  for (const [lang, said] of [
    ["ja", "解答と食い違う線・×が 3 か所あります（点線で表示）。"],
    ["en", "3 marks on the board contradict the solution (shown dashed)."],
  ]) {
    await board.press(`#lang button[data-lang="${lang}"]`);
    await board.press("#check");
    assert.equal((await board.status()).said, said);
  }
  // Under it, the page says of the red ring what it says of anything red.
  assert.equal((await board.status()).alarm, "What is red breaks a rule. A loop closes before every cell is visited.");
  // The message stands out, and not in the colour of a broken rule.
  const message = await board.page.$eval("#message strong", (node) => ({ colour: getComputedStyle(node).color, weight: Number(getComputedStyle(node).fontWeight) }));
  assert.ok(message.colour !== WARNING && message.weight >= 600, `the message is ${message.colour}, weight ${message.weight}`);
  assert.deepEqual(await board.classes("#message"), ["flag"]);

  // The line that only contradicts the solution: dashed, in the colour of a
  // line. The one on the ring that does so too: dashed and red. The rest of
  // the ring: red and whole.
  assert.deepEqual(await board.numbers("#l-loop line.seg.bad"), sorted([strayOnRing, stray]));
  let one = await paint(stray);
  assert.deepEqual([one.stroke, one.dashed, one.cap], [INK, true, "butt"]);
  one = await paint(strayOnRing);
  assert.deepEqual([one.stroke, one.dashed], [WARNING, true]);
  for (const side of ring.filter((s) => s !== strayOnRing)) assert.deepEqual([(await paint(side)).stroke, (await paint(side)).dashed], [WARNING, false], `side ${side} after Check`);
  // The x on a line of the loop: an x like any other of the player's, in a
  // dashed ring on a light casing. The x beside the loop has none.
  one = await paint(wrongX);
  assert.deepEqual([one.stroke, one.dashed], [plainX, false]);
  assert.ok(one.ring && one.ring.dashed && one.ring.stroke !== WARNING && one.ring.width >= 1.5 && one.ring.case === "x-ring-case", JSON.stringify(one.ring));
  assert.equal(contrastOf(one.ring.stroke) >= 7, true, `the ring is ${one.ring.stroke}`);
  assert.equal((await paint(rightX)).ring, null);
  assert.equal(await board.count("#l-x circle.x-ring"), 1);
  await board.shot("feedback-check-marker");

  // Hint points at the same marks with the same marker, and says so.
  await board.press("#hint");
  assert.equal((await board.status()).said, WRONG.en(3));
  assert.deepEqual([(await paint(stray)).dashed, (await paint(wrongX)).ring.dashed], [true, true]);
  // A mark that is put right loses its marker; what breaks a rule stays red.
  await board.tap(stray);
  await board.tap(wrongX);
  assert.deepEqual([await board.numbers("#l-loop line.seg.bad"), await board.count("#l-x circle.x-ring")], [[strayOnRing], 0]);
  assert.deepEqual(await board.numbers("#l-loop line.seg.wrong"), ring);
});

check("feedback: a trace with texts in two languages follows the language switch", async (session) => {
  const en = await session.open("fixtures.html", { sample: "fx-bilingual", lang: "en" });
  await en.press("#hint");
  assert.equal(await en.text("#message"), "Hint [corner] A corner cell has only two sides.Press Hint again to put it on the board.");
  await en.press("#hint");
  // A text given in one language only is shown in both.
  await en.press("#hint");
  assert.ok((await en.text("#message")).startsWith("Hint [english only] 日本語だけ"), await en.text("#message"));

  const ja = await session.open("fixtures.html", { sample: "fx-bilingual", lang: "ja" });
  await ja.press("#hint");
  assert.ok((await ja.text("#message")).startsWith("ヒント［かど］ かどのマスには辺が2つしかありません。"), await ja.text("#message"));
  await ja.press("#hint");
  await ja.press("#hint");
  assert.ok((await ja.text("#message")).startsWith("ヒント［english only］ 日本語だけ"), await ja.text("#message"));
});

check("feedback: Hint highlights the next step of the trace, a second press applies it", async (session) => {
  const board = await session.open("fixtures.html", { sample: "fx-traced", lang: "en" });
  const sample = fixture(session, "fx-traced");
  await board.sync();
  const g = board.grid;
  const [v, h] = [(r, c) => g.vSide(r, c), (r, c) => g.hSide(r, c)];
  const armed = async () => (await board.classes("#hint")).includes("armed");
  const empty = await board.marks();

  // First press: the two marks of the first step, its technique and its note.
  await board.press("#hint");
  assert.deepEqual(await hinted(board), sorted([v(0, 0), h(0, 0)]));
  assert.equal(await board.text("#message"), "Hint [corner] A corner cell has only two sides.Press Hint again to put it on the board.");
  assert.deepEqual(await board.marks(), empty, "the highlight already changed the board");
  assert.ok(await armed());
  let run = await board.run();
  assert.deepEqual([run.hints, run.running], [1, false]);
  await board.shot("feedback-hint-highlight");

  // Second press: the marks are on the board, as one undo step.
  await board.press("#hint");
  assert.deepEqual(await board.sides(SEG), sorted([v(0, 0), h(0, 0)]));
  assert.deepEqual(await hinted(board), []);
  assert.equal(await board.text("#message"), "The hint is on the board.");
  assert.equal(await armed(), false);
  assert.equal((await board.run()).running, true, "applying a hint did not start the timer");
  await board.press("#undo");
  assert.deepEqual(await board.marks(), empty);
  await board.press("#redo");

  // A step that is partly on the board shows only what is missing; a cross is applied as an x.
  await board.drag([g.cell(3, 0), g.cell(3, 1)]);
  await board.press("#hint");
  assert.deepEqual(await hinted(board), sorted([h(2, 0), h(2, 1)]));
  assert.equal(await board.text("#message"), "Hint [corner]Press Hint again to put it on the board.");
  await board.press("#hint");
  assert.deepEqual(await board.sides(SEG), sorted([v(0, 0), v(3, 0), h(0, 0), h(2, 0)]));
  assert.deepEqual(await board.sides(CROSS), [h(2, 1)]);

  // A step without a technique. Doing what it shows makes the highlight go away:
  // the segment is drawn by hand, and the x it asks for comes as an automatic one.
  await board.press("#hint");
  assert.deepEqual(await hinted(board), sorted([v(0, 1), h(0, 1)]));
  assert.ok((await board.text("#message")).startsWith("HintPress"), await board.text("#message"));
  await board.drag([g.cell(0, 1), g.cell(1, 1)]);
  assert.deepEqual(await board.numbers("#l-x path.x.auto"), [v(0, 1)]);
  assert.deepEqual(await hinted(board), []);
  assert.equal(await armed(), false);

  // The trace is used up: single segments of the solution from here on.
  await board.press("#hint");
  const [next] = await hinted(board);
  assert.equal((await hinted(board)).length, 1);
  assert.ok(sample.solution[next], `side ${next} is not part of the solution`);
  assert.equal(await board.text("#message"), "Hint The loop runs along the highlighted line.Press Hint again to put it on the board.");
  await board.press("#hint");
  assert.equal((await board.marks())[next], SEG);
  run = await board.run();
  assert.equal(run.hints, 4);

  // Undo and Check put a highlight away.
  await board.press("#hint");
  assert.equal((await hinted(board)).length, 1);
  await board.press("#check");
  assert.deepEqual(await hinted(board), []);
  await board.press("#hint");
  await board.press("#undo");
  assert.deepEqual(await hinted(board), []);
});

check("feedback: a step's focus is drawn with the hint and goes with it", async (session) => {
  const board = await session.open("fixtures.html", { sample: "fx-focus", lang: "en" });
  await board.sync();
  const g = board.grid;
  const [v, h] = [(r, c) => g.vSide(r, c), (r, c) => g.hSide(r, c)];
  const focus = "#l-hint .focus-cell, #l-hint .focus-side, #l-focus .focus-point";
  assert.equal(await board.count(focus), 0);

  // Ids that are off the board are dropped, and a side that the hint puts a
  // mark on is not traced as well.
  await board.press("#hint");
  assert.deepEqual(await hinted(board), sorted([v(0, 0), h(0, 0)]));
  assert.deepEqual(await board.numbers("#l-hint .focus-cell", "data-cell"), [0]);
  assert.deepEqual(await board.numbers("#l-focus .focus-point", "data-point"), [0, 6]);
  assert.deepEqual(await board.numbers("#l-hint .focus-side"), [v(0, 1)]);
  // The cells and sides of the focus lie under everything on the board and
  // its grid points above the walls and the frame; both lie under the marks
  // of the player, and the ghosts of the hint over those.
  const layers = await board.page.$$eval("#board > g", (nodes) => nodes.map((node) => node.id));
  const at = (id) => layers.indexOf(id);
  assert.ok(at("l-hint") >= 0 && at("l-hint") < Math.min(at("l-bars"), at("l-frame")), layers.join(" "));
  assert.ok(at("l-focus") > Math.max(at("l-bars"), at("l-frame")) && at("l-focus") < Math.min(at("l-x"), at("l-loop")), layers.join(" "));
  assert.ok(at("l-ghost") > Math.max(at("l-x"), at("l-loop")), layers.join(" "));
  assert.equal(await board.count("#l-hint .hint, #l-focus .hint, #l-ghost [class^=focus]"), 0);
  await board.shot("feedback-hint-focus");

  // Applying the hint clears the focus; a step whose focus is not an object
  // is shown without one.
  await board.press("#hint");
  assert.equal(await board.count(focus), 0);
  await board.press("#hint");
  assert.deepEqual(await hinted(board), [v(3, 0)]);
  assert.equal(await board.count(focus), 0);
});

for (const device of ["phone", "desktop"]) {
  check(`feedback (${device}): a hint shows the marks it will put on the board`, async (session) => {
    const board = await session.open("fixtures.html", { device, sample: "fx-traced", lang: "en" });
    await board.sync();
    const g = board.grid;
    const [v, h] = [(r, c) => g.vSide(r, c), (r, c) => g.hSide(r, c)];
    const near = (a, b, what) => assert.ok(Math.abs(a - b) <= 1, `${what}: ${a} instead of ${b}`);
    // Where a shape of the board is on the screen, and how it is painted. Of
    // a line, the box holds its two ends, without its width.
    const seen = (selector) =>
      board.page.$$eval(selector, (nodes) =>
        nodes.map((node) => {
          const style = getComputedStyle(node);
          let box = node.getBoundingClientRect();
          if (node.tagName === "line") {
            const to = node.getScreenCTM();
            const at = (x, y) => new DOMPoint(Number(node.getAttribute(x)), Number(node.getAttribute(y))).matrixTransform(to);
            const [p, q] = [at("x1", "y1"), at("x2", "y2")];
            box = { left: Math.min(p.x, q.x), right: Math.max(p.x, q.x), top: Math.min(p.y, q.y), bottom: Math.max(p.y, q.y) };
          }
          return {
            side: Number((node.closest("[data-side]") || node).getAttribute("data-side")),
            left: box.left,
            top: box.top,
            right: box.right,
            bottom: box.bottom,
            fill: style.fill,
            stroke: style.stroke,
            width: parseFloat(style.strokeWidth),
            d: node.getAttribute("d"),
          };
        }),
      );
    // A box that reaches `beyond` px past the two cell centres of a side on every side.
    const alongSegment = (box, side, beyond, what) => {
      const [a, b] = g.sideCells(side).map((cell) => board.center(cell));
      near(box.left, Math.min(a[0], b[0]) - beyond, `${what}: left`);
      near(box.right, Math.max(a[0], b[0]) + beyond, `${what}: right`);
      near(box.top, Math.min(a[1], b[1]) - beyond, `${what}: top`);
      near(box.bottom, Math.max(a[1], b[1]) + beyond, `${what}: bottom`);
    };
    const ghosts = () => board.count("#l-ghost .hint");

    // A line: a ghost of the segment between the two cell centres, as wide
    // as the loop, in the colour of the hint and not in that of a line.
    // (The window may have scrolled to show all that the hint says: the
    // board is read where it is now.)
    await board.press("#hint");
    await board.sync();
    const lines = await seen("#l-ghost .hint-line");
    assert.deepEqual(lines.map((ghost) => ghost.side), [v(0, 0), h(0, 0)]);
    for (const ghost of lines) alongSegment(ghost, ghost.side, 0, `the ghost of the line over side ${ghost.side}`);
    assert.equal(await ghosts(), 2);
    assert.equal(await board.count("#l-loop line.seg, #l-x path.x"), 0, "a ghost is not a mark");
    await board.shot(`${device}-hint-lines`);
    await board.press("#hint");
    const [segment] = await seen("#l-loop line.seg");
    assert.equal(lines[0].width, segment.width, "the ghost of a line is not as wide as a line");
    assert.notEqual(lines[0].stroke, segment.stroke, "the ghost of a line has the colour of a line");

    // The next step is on show when the player sets an x where it wants a
    // line and a line where it wants an x: the ghosts stay, and lie over
    // what is on the board.
    await board.press("#hint");
    await board.tap(v(3, 0));
    await board.drag(g.sideCells(h(2, 1)));
    assert.deepEqual([await board.sides(CROSS), (await board.marks())[h(2, 1)]], [[v(3, 0)], SEG]);
    assert.deepEqual(await board.numbers("#l-ghost .hint-line"), sorted([v(3, 0), h(2, 0)]));
    assert.deepEqual(await board.numbers("#l-ghost .hint-cross"), [h(2, 1)]);
    for (const ghost of await seen("#l-ghost .hint-line")) alongSegment(ghost, ghost.side, 0, `the ghost of the line over side ${ghost.side}`);
    // An x: a disc round the middle of the side with the x a player would set.
    const [mx, my] = board.mid(h(2, 1));
    const [disc] = await seen("#l-ghost .hint-cross circle");
    const [cross] = await seen("#l-ghost .hint-cross path");
    for (const part of [disc, cross]) {
      near((part.left + part.right) / 2, mx, "the ghost of an x is off the middle of its side");
      near((part.top + part.bottom) / 2, my, "the ghost of an x is off the middle of its side");
    }
    assert.ok(disc.right - disc.left > cross.right - cross.left + 4, "the disc does not show round the x");
    const [mark] = await seen(`#l-x path.x[data-side="${v(3, 0)}"]`);
    assert.notEqual(cross.stroke, mark.stroke, "the ghost of an x has the colour of an x");
    const layers = await board.page.$$eval("#board > g", (nodes) => nodes.map((node) => node.id));
    assert.ok(layers.indexOf("l-ghost") > Math.max(layers.indexOf("l-x"), layers.indexOf("l-loop")), layers.join(" "));
    await board.shot(`${device}-hint-over-marks`);
    await board.press("#hint");
    assert.deepEqual(await board.sides(CROSS), [h(2, 1)]);
    assert.equal((await board.marks())[v(3, 0)], SEG);
    // The x that came is the one the ghost showed.
    const [came] = await seen(`#l-x path.x[data-side="${h(2, 1)}"]`);
    assert.equal(came.d, cross.d);
    assert.equal(await ghosts(), 0);

  });
}

check("feedback (phone): what the page has to say brings the top of the board back into view, as far as both fit", async (session) => {
  const board = await session.open("demo.html", { device: "phone", sample: "demo-mixed-10" });
  const page = board.page;
  await board.sync();
  const where = () =>
    page.evaluate(() => {
      const box = document.getElementById("message").getBoundingClientRect();
      return { top: document.getElementById("board").getBoundingClientRect().top, bottom: box.bottom, height: window.innerHeight };
    });
  // The page stands 40 px past the top of the board, where a finger left it
  // or a long line of status pushed it; the status line is in view.
  const past = (px) => page.evaluate((by) => window.scrollBy(0, document.getElementById("board").getBoundingClientRect().top + by), px);
  await past(40);
  let now = await where();
  assert.ok(Math.abs(now.top + 40) <= 1 && now.bottom <= now.height - 40, `the page does not stand as the case needs it: ${JSON.stringify(now)}`);
  // Check has something to say about the board: the whole board is in view
  // again, and so is the line.
  await board.press("#check");
  now = await where();
  assert.ok(now.top >= -0.5 && now.top <= 0.5, `the top of the board is at ${now.top}`);
  assert.ok(now.bottom <= now.height + 0.5, "the line left the window");
  // A hint is another thing to say: once more.
  await past(30);
  await board.press("#hint");
  now = await where();
  assert.ok(now.top >= -0.5 && now.bottom <= now.height + 0.5, JSON.stringify(now));
  // The same words again move nothing: the page stays where a finger puts it.
  await board.press("#hint");
  await board.press("#check");
  await past(30);
  await board.press("#check");
  now = await where();
  assert.ok(Math.abs(now.top + 30) <= 1, `the page moved for words that were there already: ${JSON.stringify(now)}`);
  // In a window too low for the board and the line together, the line goes
  // first: the board comes back only as far as the line stays in view.
  await page.setViewportSize({ width: 390, height: 420 });
  await page.waitForTimeout(100);
  await past(0);
  await board.press("#hint");
  now = await where();
  assert.ok(now.bottom <= now.height + 0.5, "the line is cut off");
  assert.ok(now.top < -1, `the board of this case fits the window: ${JSON.stringify(now)}`);
  await past(200);
  await board.press("#hint");
  await board.press("#check");
  const then = await where();
  assert.ok(then.bottom <= then.height + 0.5 && then.bottom >= then.height - 1.5, `the board did not come back as far as the line allows: ${JSON.stringify(then)}`);
});

check("feedback: hints alone lead to the solution, with and without a trace", async (session) => {
  const board = await session.open("demo.html", { sample: "demo-walls-6" });
  const finish = async (sample, limit) => {
    const shownBefore = (await board.run()).hints;
    let presses = 0;
    while ((await board.run()).complete === "") {
      assert.ok(presses < limit, `${sample.id}: not solved after ${presses} presses of Hint`);
      await board.press("#hint");
      presses++;
    }
    const run = await board.run();
    assert.deepEqual([run.complete, run.finished], ["solution", "solved"], sample.id);
    assert.deepEqual(await board.sides(SEG), sample.solution.flatMap((on, s) => (on ? [s] : [])), sample.id);
    assert.equal((run.hints - shownBefore) * 2, presses, `${sample.id}: every hint was shown, then applied`);
    assert.match(await board.text("#message"), /^クリア！.*ヒント \d+ 回/, sample.id);
  };

  // With a trace: one press shows a step, the next applies it.
  const traced = demo(session, "demo-walls-6");
  assert.ok(traced.steps.length > 0);
  await finish(traced, 2 * traced.steps.length);

  // Without one: segment by segment.
  const plain = demo(session, "demo-mixed-6");
  assert.equal(plain.steps, undefined);
  await board.choose(plain.id);
  await board.press("#hint");
  const [first] = await hinted(board);
  assert.ok(plain.solution[first]);
  assert.equal(await board.text("#message"), "ヒント 印のついたところに線が通ります。もう一度「ヒント」を押すと盤面に反映します。");
  await board.press("#hint");
  // The next one continues the path that was begun.
  await board.press("#hint");
  const [second] = await hinted(board);
  const g = new M.Grid(plain.puzzle.n);
  assert.ok(g.sideCells(second).some((cell) => g.sideCells(first).includes(cell)), "the second hint starts somewhere else");
  await board.press("#hint");
  await finish(plain, 2 * plain.solution.filter(Boolean).length);
});

/** How far a colour stands out from white, as a contrast ratio. */
function contrastOf(colour) {
  const [r, g, b] = colour.match(/\d+/g).slice(0, 3).map((part) => {
    const share = Number(part) / 255;
    return share <= 0.04045 ? share / 12.92 : ((share + 0.055) / 1.055) ** 2.4;
  });
  return 1.05 / (0.2126 * r + 0.7152 * g + 0.0722 * b + 0.05);
}

const WRONG = {
  ja: (k) => `盤面にまちがった線や×が ${k} か所あります（点線で表示）。先にそれを直しましょう。`,
  en: (k) => (k === 1 ? "1 mark on the board is wrong (shown dashed). Fix it first." : `${k} marks on the board are wrong (shown dashed). Fix them first.`),
};

for (const [device, lang] of [
  ["phone", "ja"],
  ["desktop", "en"],
]) {
  check(`feedback (${device}): Hint points at wrong marks first, as Check does, and uses up no hint for it`, async (session) => {
    const board = await session.open("fixtures.html", { device, sample: "fx-traced", lang });
    const sample = fixture(session, "fx-traced");
    await board.sync();
    const g = board.grid;
    const [v, h] = [(r, c) => g.vSide(r, c), (r, c) => g.hSide(r, c)];
    const armed = async () => (await board.classes("#hint")).includes("armed");
    const other = lang === "ja" ? "en" : "ja";

    // A right line, a line the loop does not have, an x on the loop and an x beside it.
    const [rightLine, wrongLine, wrongX, rightX] = [h(0, 0), v(1, 1), v(0, 2), v(1, 0)];
    assert.deepEqual([rightLine, wrongLine, wrongX, rightX].map((side) => sample.solution[side]), [true, false, true, false]);
    await board.drag(g.sideCells(rightLine));
    await board.drag(g.sideCells(wrongLine));
    await board.tap(wrongX);
    await board.tap(rightX);
    const before = await board.marks();
    assert.equal(await board.count("#board .bad"), 0);

    // No step is shown on top of that: the two wrong marks are, as Check shows them.
    await board.press("#hint");
    assert.equal(await board.text("#message"), WRONG[lang](2));
    assert.ok((await board.classes("#message")).includes("flag"));
    assert.deepEqual(await board.numbers("#l-loop line.seg.bad"), [wrongLine]);
    assert.deepEqual(await board.numbers("#l-x path.x.bad"), [wrongX]);
    assert.equal(await board.count("#l-x circle.x-ring"), 1);
    assert.deepEqual([await hinted(board), await armed()], [[], false]);
    assert.deepEqual(await board.marks(), before);
    assert.equal((await board.run()).hints, 0);
    await board.shot(`${device}-hint-wrong-marks`);
    // The same in the other language.
    await board.press(`#lang button[data-lang="${other}"]`);
    assert.equal(await board.text("#message"), WRONG[other](2));
    await board.press(`#lang button[data-lang="${lang}"]`);

    // Asked again, the page says the same again, and puts nothing on the board.
    await board.press("#hint");
    assert.equal(await board.text("#message"), WRONG[lang](2));
    assert.deepEqual(await board.marks(), before);
    assert.equal((await board.run()).hints, 0);

    // One of them put right: the other is still in the way.
    await board.tap(wrongLine);
    assert.deepEqual([await board.numbers("#l-loop line.seg.bad"), await board.numbers("#l-x path.x.bad")], [[], [wrongX]]);
    assert.notEqual(await board.text("#message"), WRONG[lang](2));
    await board.press("#hint");
    assert.equal(await board.text("#message"), WRONG[lang](1));
    assert.deepEqual(await hinted(board), []);

    // Both put right: the hint is the first step, less what is on the board.
    await board.tap(wrongX);
    assert.equal(await board.count("#board .bad"), 0);
    await board.press("#hint");
    assert.deepEqual(await hinted(board), [v(0, 0)]);
    assert.deepEqual([await armed(), (await board.run()).hints], [true, 1]);
    assert.equal(await board.count("#message.flag"), 0);

    // A wrong line drawn while a hint is on show does not take the hint
    // back: the second press puts it on the board. The next press is about
    // the wrong line.
    await board.drag(g.sideCells(wrongLine));
    assert.deepEqual(await hinted(board), [v(0, 0)]);
    await board.press("#hint");
    assert.equal((await board.marks())[v(0, 0)], SEG);
    assert.equal(await board.count("#board .bad"), 0);
    await board.press("#hint");
    assert.equal(await board.text("#message"), WRONG[lang](1));
    assert.deepEqual(await board.numbers("#l-loop line.seg.bad"), [wrongLine]);
    assert.equal((await board.run()).hints, 1);
  });
}

check("feedback: with a line too many on the board, hints wait until it is taken away", async (session) => {
  const board = await session.open("fixtures.html", { sample: "fx-plain", lang: "en" });
  const sample = fixture(session, "fx-plain");
  await board.sync();
  const g = board.grid;
  const stray = g.vSide(1, 1);
  assert.equal(sample.solution[stray], false);
  await board.drag(g.sideCells(stray));

  // However often Hint is pressed, the board stays as it is.
  const before = await board.marks();
  for (let presses = 0; presses < 3; presses++) {
    await board.press("#hint");
    assert.equal(await board.text("#message"), WRONG.en(1));
    assert.deepEqual(await board.marks(), before);
  }
  assert.equal((await board.run()).hints, 0);

  // Without it, hints alone lead to the loop.
  await board.tap(stray);
  for (let presses = 0; (await board.run()).complete === ""; presses++) {
    assert.ok(presses < 40, "the hints do not come to an end");
    await board.press("#hint");
    assert.equal(await board.count("#message.flag"), 0);
  }
  assert.equal((await board.run()).complete, "solution");

  // The whole loop and one line too many: nothing is left to show but that line.
  await board.press("#reset");
  await board.drag(g.sideCells(stray));
  const cycle = M.cycle(sample.puzzle.n, sample.puzzle.blocked, sample.solution);
  await board.drag([...cycle, cycle[0]]);
  assert.equal((await board.run()).complete, "");
  await board.press("#hint");
  // (The loop with a line too many breaks the base rule as well, and the page says that under its message.)
  assert.equal((await board.status()).said, WRONG.en(1));
  assert.deepEqual(await board.numbers("#l-loop line.seg.bad"), [stray]);
  assert.deepEqual(await hinted(board), []);
  await board.tap(stray);
  assert.equal((await board.run()).complete, "solution");
});

check("feedback: Check and the question before the solution take the place of a hint on show", async (session) => {
  const board = await session.open("fixtures.html", { sample: "fx-traced", lang: "en" });
  await board.sync();
  const armed = async () => (await board.classes("#hint")).includes("armed");
  const empty = await board.marks();

  await board.press("#hint");
  assert.deepEqual([(await hinted(board)).length, await armed()], [2, true]);
  await board.press("#check");
  assert.deepEqual([await hinted(board), await armed()], [[], false]);
  assert.equal(await board.text("#message"), "No line or × on the board contradicts the solution.");

  // The question: the hint is gone at once, and does not come back with "No".
  await board.press("#hint");
  assert.equal((await hinted(board)).length, 2);
  await board.press("#solution");
  assert.match(await board.text("#message"), /^Show the solution\?/);
  assert.deepEqual([await hinted(board), await armed()], [[], false]);
  assert.equal(await board.count("#l-hint *"), 0);
  await board.press("#confirm-no");
  assert.deepEqual([await hinted(board), await armed()], [[], false]);
  assert.deepEqual(await board.marks(), empty);
  // The next press of Hint shows the step again; it does not put it on the board.
  await board.press("#hint");
  assert.equal((await hinted(board)).length, 2);
  assert.deepEqual(await board.marks(), empty);
  assert.equal((await board.run()).hints, 3);
});

check("feedback: Solution asks first, then shows the loop, stops the timer and flags the run", async (session) => {
  const board = await session.open("demo.html", { sample: "demo-arrows-6" });
  const sample = demo(session, "demo-arrows-6");
  const { g, on, off } = playable(sample);
  const lines = sample.solution.flatMap((crossed, s) => (crossed ? [s] : []));

  // A right segment, a wrong one, an x on a side of the loop and one beside it.
  const wrongX = on[on.length - 1];
  const rightX = off[off.length - 1];
  await board.drag(g.sideCells(on[0]));
  await board.drag(g.sideCells(off[0]));
  await board.tap(wrongX);
  await board.tap(rightX);
  const before = await board.marks();

  await board.press("#solution");
  assert.match(await board.text("#message"), /^解答を表示しますか？/);
  assert.equal(await board.page.evaluate(() => document.activeElement.id), "confirm-yes");
  assert.deepEqual(await board.marks(), before, "the question already changed the board");
  await board.shot("feedback-solution-question");
  await board.press("#confirm-no");
  assert.equal(await board.count("#confirm-yes"), 0);
  assert.deepEqual(await board.marks(), before);
  assert.equal((await board.run()).finished, "");

  // Any move on the board withdraws the question.
  await board.press("#solution");
  await board.tap(rightX);
  assert.equal(await board.count("#confirm-yes"), 0);
  await board.tap(rightX);

  await board.press("#solution");
  await board.press("#confirm-yes");
  assert.deepEqual(await board.sides(SEG), lines);
  assert.deepEqual(await board.sides(CROSS), [rightX], "an x beside the loop should stay, one on the loop should go");
  let run = await board.run();
  assert.deepEqual([run.finished, run.running, run.complete], ["revealed", false, "solution"]);
  assert.equal(await board.text("#message"), "解答を表示しました。");
  assert.ok(!(await board.classes("#board")).includes("solved"), "a revealed loop is shown as solved");
  assert.ok(!(await board.classes("#timer")).includes("done"));
  await sleep(600);
  assert.equal((await board.run()).elapsed, run.elapsed, "the timer went on after the solution was shown");
  await board.shot("feedback-solution-shown");

  // Undo brings the marks back, but the run stays flagged and the timer stays stopped.
  await board.press("#undo");
  assert.deepEqual(await board.marks(), before);
  await board.tap(wrongX);
  run = await board.run();
  assert.deepEqual([run.finished, run.running], ["revealed", false]);
  // Finished by hand afterwards, the run still counts as revealed. (The stroke
  // starts on the segment that is drawn already, and keeps it.)
  const cycle = M.cycle(sample.puzzle.n, sample.puzzle.blocked, sample.solution);
  const from = cycle.findIndex((cell, i) => g.sideBetween(cell, cycle[(i + 1) % cycle.length]) === on[0]);
  await board.tap(off[0]);
  await board.drag([...cycle.slice(from), ...cycle.slice(0, from + 1)], 1);
  assert.equal((await board.run()).complete, "solution");
  assert.equal(await board.text("#message"), "完成（解答を表示したあと）");
  assert.ok(!(await board.classes("#board")).includes("solved"));

  // Reset starts a clean run.
  await board.press("#reset");
  run = await board.run();
  assert.deepEqual([run.finished, run.running, run.elapsed], ["", false, 0]);
});

check("feedback (phone): the two answers to the question before the solution are as easy to hit as the buttons", async (session) => {
  const board = await session.open("demo.html", { device: "phone", sample: "demo-arrows-6" });
  const [width, height] = await board.page.evaluate(() => [window.innerWidth, window.innerHeight]);
  const boxes = (selector) =>
    board.page.$$eval(selector, (buttons) =>
      buttons.map((button) => {
        const box = button.getBoundingClientRect();
        return { id: button.id, left: box.left, right: box.right, top: box.top, bottom: box.bottom, height: box.height };
      }),
    );
  for (const lang of ["ja", "en"]) {
    await board.press(`#lang button[data-lang="${lang}"]`);
    await board.press("#solution");
    const [yes, no] = await boxes("#message .ask button");
    assert.deepEqual([yes.id, no.id], ["confirm-yes", "confirm-no"]);
    // One of the two ends the run: a finger must not take one for the other.
    const buttons = await boxes(".controls button");
    for (const one of [yes, no]) {
      assert.ok(one.height >= 40 && buttons.every((button) => one.height >= button.height), `${lang}: ${one.id} is ${one.height} px high`);
      // The page scrolls the question in; its last line may end on the edge of the screen.
      assert.ok(one.left >= 0 && one.right <= width && one.top >= 0 && one.bottom <= height + 0.5, `${lang}: ${one.id} is not on the screen`);
    }
    assert.ok(no.left - yes.right >= 10, `${lang}: ${no.left - yes.right} px between the two answers`);
    await board.press("#confirm-no");
    assert.equal(await board.count("#confirm-yes"), 0);
    assert.equal((await board.run()).finished, "");
  }
});

check("language: Japanese in a Japanese browser, English on request, remembered", async (session) => {
  const board = await session.open("demo.html", { sample: "demo-one-way-6" });
  const variant = session.env.demo.variants.find((v) => v.id === "demo-one-way");
  const page = board.page;
  const rules = () => page.$$eval("#rule-list li", (nodes) => nodes.map((node) => node.textContent));
  // The buttons, and the switches that this puzzle has: one without a number or a lake has none for their x.
  const labels = () =>
    page.$$eval("#actions button, #toggles label:not([hidden]) .name", (nodes) => nodes.map((node) => node.textContent));
  const sample = demo(session, "demo-one-way-6");
  const g = new M.Grid(6);

  assert.equal(await page.getAttribute("html", "lang"), "ja");
  assert.ok(await pressed(board, '#lang button[data-lang="ja"]'));
  assert.deepEqual(await rules(), variant.rules.ja);
  assert.deepEqual(await labels(), ["元に戻す", "やり直す", "リセット", "チェック", "ヒント", "解答", "×を自動でつける", "向きを表示", "内側・外側を表示", "線を色分け"]);
  assert.equal(await board.text("#rules-title"), "ルール");
  assert.equal(await board.text("#message"), "ドラッグで線を引きます。辺をタップ（クリック）すると×。もう一度なぞるかタップすると消えます。");
  assert.equal(await page.title(), "ループパズル 試遊ページ");
  assert.equal(await board.text("#variant option:checked"), variant.name.ja);

  // Marks survive the switch.
  const cycle = M.cycle(6, sample.puzzle.blocked, sample.solution);
  await board.drag(cycle.slice(0, 4));
  const marks = await board.marks();

  await board.press('#lang button[data-lang="en"]');
  assert.equal(await page.getAttribute("html", "lang"), "en");
  assert.ok(await pressed(board, '#lang button[data-lang="en"]'));
  assert.equal(await pressed(board, '#lang button[data-lang="ja"]'), false);
  assert.deepEqual(await rules(), variant.rules.en);
  assert.deepEqual(await labels(), ["Undo", "Redo", "Reset", "Check", "Hint", "Solution", "Auto ×", "Show direction", "Show inside/outside", "Colour chains"]);
  assert.equal(await board.text("#rules-title"), "Rules");
  assert.equal(await page.title(), "Loop puzzle sample player");
  assert.equal(await board.text("#variant option:checked"), variant.name.en);
  assert.equal(await board.text("#puzzle option:checked"), sample.label);
  assert.deepEqual(await board.marks(), marks);
  await board.press("#check");
  assert.equal(await board.text("#message"), "No line or × on the board contradicts the solution.");
  await board.drag(g.sideCells(playable(sample).off[0]));
  await board.press("#check");
  // (The line that the loop does not have is a third at a cell, which the page says under its message.)
  assert.deepEqual(await board.status(), { said: "1 mark on the board contradicts the solution (shown dashed).", alarm: "What is red breaks a rule. A cell has more than two lines." });
  await board.shot("language-en");

  await page.reload();
  assert.equal(await page.getAttribute("html", "lang"), "en");
  assert.deepEqual(await rules(), variant.rules.en);
  assert.equal((await board.status()).said, "Drag to draw a line; tap (click) a side for ×. Drag or tap again to erase.");
  await board.press('#lang button[data-lang="ja"]');
  assert.deepEqual(await rules(), variant.rules.ja);
});

check("help line: it speaks of a finger where a finger is the pointer, and says how a mark is taken away", async (session) => {
  const HELP = {
    desktop: {
      ja: "ドラッグで線を引きます。辺をタップ（クリック）すると×。もう一度なぞるかタップすると消えます。",
      en: "Drag to draw a line; tap (click) a side for ×. Drag or tap again to erase.",
    },
    phone: {
      ja: "なぞって線を引きます。辺をタップすると×がつきます。もう一度なぞるかタップすると消えます。",
      en: "Drag a finger to draw a line; tap a side for ×. Drag or tap again to erase.",
    },
  };
  for (const device of ["desktop", "phone"]) {
    const board = await session.open("demo.html", { device, sample: "demo-walls-6" });
    assert.equal(await board.page.evaluate(() => window.matchMedia("(pointer: coarse)").matches), device === "phone");
    for (const lang of ["ja", "en"]) {
      await board.press(`#lang button[data-lang="${lang}"]`);
      assert.equal(await board.text("#message"), HELP[device][lang], `${device} (${lang})`);
    }
    // No word of a click where there is no mouse, and in every case a word
    // on how to take a mark away again.
    assert.ok(!/click|クリック/i.test(HELP.phone.ja + HELP.phone.en));
    for (const line of Object.values(HELP[device])) assert.match(line, /erase|消えます/);
    // It is what the page says whenever it has nothing else to say: after a
    // move as well, and what it promises holds.
    const g = new M.Grid(6);
    const sample = demo(session, "demo-walls-6");
    const { on, off } = playable(sample);
    await board.drag(g.sideCells(on[0]));
    assert.equal(await board.text("#message"), HELP[device].en);
    await board.drag(g.sideCells(on[0]));
    await board.tap(off[0]);
    assert.deepEqual([await board.sides(SEG), await board.sides(CROSS)], [[], [off[0]]]);
    await board.tap(off[0]);
    assert.deepEqual(await board.sides(CROSS), []);
    await board.sync();
    const box = await board.page.evaluate(() => {
      const rect = document.getElementById("message").getBoundingClientRect();
      return { left: rect.left, right: rect.right, width: window.innerWidth, page: document.documentElement.scrollWidth };
    });
    assert.ok(box.left >= 0 && box.right <= box.width && box.page <= box.width, `${device}: the help line leaves the screen`);
    await board.shot(`help-line-${device}`);
    await session.close();
  }
});

check("language: a first visit follows the language of the browser, a choice made on the page wins", async (session) => {
  const stored = (board) => board.page.evaluate(() => JSON.parse(localStorage.getItem("loop-player:prefs") || "null"));
  const shown = async (board) => [await board.page.getAttribute("html", "lang"), await board.text("#undo")];

  // Japanese for a browser whose language starts with "ja", English for every other.
  for (const [locale, lang, undo] of [
    ["ja-JP", "ja", "元に戻す"],
    ["ja", "ja", "元に戻す"],
    ["en-US", "en", "Undo"],
    ["en-GB", "en", "Undo"],
    ["fr-FR", "en", "Undo"],
    ["zh-CN", "en", "Undo"],
  ]) {
    const board = await session.open("demo.html", { locale, sample: "demo-one-way-6" });
    assert.equal(await board.page.evaluate(() => navigator.language), locale);
    assert.deepEqual(await shown(board), [lang, undo], locale);
    assert.ok(await pressed(board, `#lang button[data-lang="${lang}"]`), locale);
    assert.equal(await stored(board), null, `${locale}: something was stored before anything was chosen`);
    await session.close();
  }

  // What the browser said is not a choice: another preference is stored without it.
  const board = await session.open("demo.html", { locale: "en-US", sample: "demo-one-way-6" });
  await board.press("#t-autox");
  assert.equal("lang" in (await stored(board)), false, "the language of the browser was stored as a choice");
  await board.page.reload();
  assert.deepEqual(await shown(board), ["en", "Undo"]);

  // A choice wins over the browser from then on, in both directions.
  await board.press('#lang button[data-lang="ja"]');
  assert.equal((await stored(board)).lang, "ja");
  await board.page.reload();
  assert.deepEqual(await shown(board), ["ja", "元に戻す"]);
  await board.shot("language-chosen-ja-in-english-browser");
  await board.press('#lang button[data-lang="en"]');
  await board.page.reload();
  assert.deepEqual(await shown(board), ["en", "Undo"]);
  await session.close();

  // Pressing the language that already shows is a choice too.
  const same = await session.open("demo.html", { locale: "ja-JP", sample: "demo-one-way-6" });
  await same.press('#lang button[data-lang="ja"]');
  assert.equal((await stored(same)).lang, "ja");
  await session.close();

  // A stored language the page does not have is ignored.
  const odd = await session.open("demo.html", {
    locale: "en-US",
    init: () => localStorage.setItem("loop-player:prefs", JSON.stringify({ lang: "xx", points: true })),
  });
  assert.deepEqual(await shown(odd), ["en", "Undo"]);
  assert.ok(await switchedOn(odd, "#t-points"), "the other stored preferences were dropped with the language");
});

check("selectors: variants, the puzzles of the current variant, and the fragment of the address", async (session) => {
  const { demo: doc } = session.env;
  const board = await session.open("demo.html");
  const page = board.page;
  const current = () => page.evaluate(() => window.loopPlayer.sample());
  const puzzles = () => page.$$eval("#puzzle option", (nodes) => nodes.map((node) => [node.value, node.textContent]));
  const of = (variant) => doc.samples.filter((sample) => sample.variant === variant).map((sample) => [sample.id, sample.label]);

  assert.equal(await current(), doc.samples[0].id);
  assert.deepEqual(
    await page.$$eval("#variant option", (nodes) => nodes.map((node) => [node.value, node.textContent])),
    doc.variants.map((variant) => [variant.id, variant.name.ja]),
  );
  // Only the puzzles of the variant on screen are listed, in the order of the file.
  assert.deepEqual(await puzzles(), of("demo-walls"));
  assert.equal(await board.count("#puzzle optgroup"), 0);
  assert.equal(await board.text("#meta"), "demo-walls-6 · tier: demo · seed: 11");

  // A variant brings its first puzzle, its list of puzzles and its rules.
  for (const variant of doc.variants) {
    await page.selectOption("#variant", variant.id);
    assert.deepEqual(await puzzles(), of(variant.id), variant.id);
    assert.equal(await current(), of(variant.id)[0][0]);
    assert.equal(await page.inputValue("#puzzle"), of(variant.id)[0][0]);
  }
  await page.selectOption("#variant", "demo-lakes");
  assert.equal(await current(), "demo-lakes-6");
  assert.equal(new URL(page.url()).hash, "#demo-lakes-6");
  assert.deepEqual(
    await page.$$eval("#rule-list li", (nodes) => nodes.map((node) => node.textContent)),
    doc.variants.find((variant) => variant.id === "demo-lakes").rules.ja,
  );
  await board.shot("selectors-one-variant");

  // Another puzzle of the variant: the board starts empty with the clock at zero.
  await board.drag([0, 1]);
  await page.selectOption("#puzzle", "demo-lakes-10");
  assert.equal(await current(), "demo-lakes-10");
  assert.equal(await page.inputValue("#variant"), "demo-lakes");
  assert.equal(new URL(page.url()).hash, "#demo-lakes-10");
  assert.equal((await board.sync()).n, 10);
  assert.deepEqual(await board.sides(SEG), []);
  assert.equal(await board.text("#timer"), "0:00");
  assert.equal((await board.run()).running, false);
  await session.close();

  // The fragment selects the puzzle to start with, and with it the variant and its list.
  const direct = await session.open("demo.html", { sample: "demo-mixed-10" });
  assert.equal(await direct.page.evaluate(() => window.loopPlayer.sample()), "demo-mixed-10");
  assert.equal(await direct.text("#meta"), "demo-mixed-10");
  assert.equal(await direct.page.inputValue("#variant"), "demo-mixed");
  assert.deepEqual(await direct.page.$$eval("#puzzle option", (nodes) => nodes.map((node) => node.value)), ["demo-mixed-6", "demo-mixed-10"]);

  // A link to another sample of the open page changes the fragment only.
  await direct.page.evaluate(() => {
    location.hash = "#demo-posts-6";
  });
  await direct.page.waitForFunction(() => window.loopPlayer.sample() === "demo-posts-6");
  assert.equal(await direct.page.inputValue("#puzzle"), "demo-posts-6");
  assert.equal(await direct.page.inputValue("#variant"), "demo-posts");
  assert.deepEqual(await direct.page.$$eval("#puzzle option", (nodes) => nodes.map((node) => node.value)), ["demo-posts-6", "demo-posts-10"]);
  assert.equal((await direct.sync()).n, 6);
  // A fragment that names no sample leaves the board alone.
  await direct.drag([0, 1]);
  const drawn = await direct.sides(SEG);
  assert.equal(drawn.length, 1);
  await direct.page.evaluate(() => {
    location.hash = "#no-such-sample";
  });
  await direct.page.waitForFunction(() => location.hash === "#no-such-sample");
  await direct.page.evaluate(() => new Promise((done) => setTimeout(done, 50)));
  assert.equal(await direct.page.evaluate(() => window.loopPlayer.sample()), "demo-posts-6");
  assert.deepEqual(await direct.sides(SEG), drawn);
  await session.close();

  const unknown = await session.open("demo.html", { sample: "no-such-sample" });
  assert.equal(await unknown.page.evaluate(() => window.loopPlayer.sample()), doc.samples[0].id);
});

/**
 * A page of three variants whose puzzles have tags as the samples of a
 * file have them (`a-8-hard` and so on): `a` has 6-tutorial, 8-easy and
 * 8-hard, `b` 6-tutorial and 8-hard, `c` 6-tutorial and 8-easy.
 */
function levelsPage(env) {
  const loops = { 6: M.fromAscii(snake(6)), 8: M.fromAscii(snake(8)) };
  const sample = (variant, tag) => {
    const { n, blocked, lines } = loops[tag[0]];
    return { id: `${variant}-${tag}`, variant, label: { en: tag, ja: tag }, puzzle: { n, blocked, clues: [] }, solution: lines };
  };
  const tags = { a: ["6-tutorial", "8-easy", "8-hard"], b: ["6-tutorial", "8-hard"], c: ["6-tutorial", "8-easy"] };
  const doc = {
    version: 2,
    variants: Object.keys(tags).map((id) => ({ id, name: { en: id, ja: id }, rules: [{ en: "A loop.", ja: "輪。" }] })),
    samples: Object.entries(tags).flatMap(([variant, list]) => list.map((tag) => sample(variant, tag))),
  };
  writeFileSync(join(env.outDir, "levels.html"), buildPage(env.template, doc));
}

check("selectors: another variant keeps the level, or brings back the puzzle last played there on this visit", async (session) => {
  levelsPage(session.env);
  const board = await session.open("levels.html", { device: "phone", sample: "a-8-hard" });
  const page = board.page;
  const current = () => page.evaluate(() => window.loopPlayer.sample());
  const variant = async (id) => {
    await page.selectOption("#variant", id);
    await board.sync();
    return current();
  };
  // The puzzle with the same tag, and the first one where there is none.
  assert.equal(await variant("b"), "b-8-hard");
  assert.equal(await variant("c"), "c-6-tutorial");
  await board.choose("c-8-easy");
  await board.drag([0, 1]);
  // No move was made on a-8-hard: the tag of the puzzle on screen decides.
  assert.equal(await variant("a"), "a-8-easy");
  await board.drag([0, 1]);
  await board.choose("a-8-hard");
  assert.equal(await variant("b"), "b-8-hard");
  // Back in a variant played on this visit: the last puzzle with a move.
  assert.equal(await variant("a"), "a-8-easy");
  assert.equal(await page.inputValue("#puzzle"), "a-8-easy");
  assert.equal(await variant("c"), "c-8-easy");
  // A new visit remembers no puzzle played: the tag decides again.
  await page.reload();
  await page.waitForFunction(() => window.loopPlayer && window.loopPlayer.sample() === "c-8-easy");
  assert.equal(await variant("b"), "b-6-tutorial");
  assert.equal(await variant("a"), "a-6-tutorial");
});

check("selectors: the label of a puzzle follows the page language", async (session) => {
  const { env } = session;
  const listed = async (board) =>
    Object.fromEntries(await board.page.$$eval("#puzzle option", (nodes) => nodes.map((node) => [node.value, node.textContent])));

  // The fixtures have labels in two languages; a sample without label is listed by its id.
  const board = await session.open("fixtures.html", { device: "phone" });
  const variants = [...new Set(env.fixtures.samples.map((sample) => sample.variant))];
  const wanted = (lang, variant) =>
    Object.fromEntries(
      env.fixtures.samples
        .filter((sample) => sample.variant === variant)
        .map((sample) => [sample.id, sample.label ? sample.label[lang] : sample.id]),
    );
  for (const lang of ["ja", "en"]) {
    await board.press(`#lang button[data-lang="${lang}"]`);
    for (const variant of variants) {
      await board.page.selectOption("#variant", variant);
      assert.deepEqual(await listed(board), wanted(lang, variant), `${variant} in ${lang}`);
    }
  }
  await board.choose("fx-loose");
  assert.equal(await board.text('#puzzle option[value="fx-loose"]'), "fx-loose");
  await board.choose("fx-walls");
  assert.equal(await board.text("#puzzle option:checked"), "4×4 fx-walls");
  await board.press('#lang button[data-lang="ja"]');
  assert.equal(await board.text("#puzzle option:checked"), "4×4 fx-walls（試験用）");
  assert.equal(await board.text('#puzzle option[value="fx-wall-only"]'), "4×4 fx-wall-only（試験用）");
  await session.close();

  // A label as plain text, in one language only, or unusable.
  const plain = env.fixtures.samples[0];
  const doc = {
    version: 2,
    samples: [
      { ...plain, id: "text", label: "Plain text" },
      { ...plain, id: "ja-only", label: { ja: "日本語だけ" } },
      { ...plain, id: "en-only", label: { en: "English only" } },
      { ...plain, id: "empty", label: { en: "", ja: "" } },
      { ...plain, id: "odd", label: 7 },
    ],
  };
  writeFileSync(join(env.outDir, "labels.html"), buildPage(env.template, doc));
  const loose = await session.open("labels.html");
  const fallbacks = { text: "Plain text", "ja-only": "日本語だけ", "en-only": "English only", empty: "empty", odd: "odd" };
  assert.deepEqual(await listed(loose), fallbacks);
  await loose.press('#lang button[data-lang="en"]');
  assert.deepEqual(await listed(loose), fallbacks);
});

for (const device of ["phone", "desktop"]) {
  check(`small print (${device}): the lab data of a puzzle shows only where the address asks for it, folded away behind a labelled summary`, async (session) => {
    // A player's page has no such block, whatever the puzzle and the language.
    const plain = await session.open("demo.html", { device, sample: "demo-walls-6" });
    for (const step of [() => {}, () => plain.choose("demo-walls-10"), () => plain.press('#lang button[data-lang="en"]'), () => plain.page.reload()]) {
      await step();
      assert.equal(await plain.page.locator("#data").isVisible(), false, "the lab data shows on a page that did not ask for it");
      assert.equal(await plain.page.locator("#data summary").isVisible(), false);
      const shown = await plain.page.evaluate(() => document.getElementById("app").innerText);
      assert.ok(!/tier|seed|demo-walls-\d|開発用|lab data/.test(shown), "lab data is among the visible text of the page");
    }
    await session.close();

    // With "?dev" in the address it is there.
    const board = await session.open("demo.html", { device, sample: "demo-walls-6", query: "dev" });
    assert.equal(new URL(board.page.url()).search, "?dev");
    const page = board.page;
    const summary = page.locator("#data summary");
    const line = page.locator("#meta");

    // Folded: the label shows, the line with id, tier and seed does not.
    assert.equal(await page.locator("#data").evaluate((node) => node.tagName), "DETAILS");
    assert.equal(await page.locator("#data").evaluate((node) => node.open), false);
    assert.equal((await summary.textContent()).trim(), "この問題のデータ（開発用）");
    assert.ok(await summary.isVisible());
    assert.equal(await line.isVisible(), false, "the lab data shows without being asked for");
    const visible = await page.evaluate(() => document.getElementById("app").innerText);
    assert.ok(!/tier|seed|demo-walls-6/.test(visible), "lab data is among the visible text of the page");
    await board.shot(`data-folded-${device}`);

    // Unfolded: the same line as before, below its label and inside the screen.
    await board.press("#data summary");
    assert.ok(await line.isVisible());
    assert.equal((await line.textContent()).trim(), "demo-walls-6 · tier: demo · seed: 11");
    const [label, text] = [await summary.boundingBox(), await line.boundingBox()];
    assert.ok(text.y >= label.y + label.height - 1, "the line is not below its label");
    assert.ok(text.x >= 0 && text.x + text.width <= page.viewportSize().width, "the line leaves the screen");
    assert.ok(label.height >= 24, `the summary is ${label.height} px high`);
    await board.shot(`data-open-${device}`);

    // It follows the puzzle and the language, and stays as the reader left it.
    await board.choose("demo-walls-10");
    assert.ok((await line.textContent()).startsWith("demo-walls-10"));
    assert.ok(await line.isVisible());
    await board.press('#lang button[data-lang="en"]');
    assert.equal((await summary.textContent()).trim(), "About this puzzle (lab data)");
    await board.press("#data summary");
    assert.equal(await line.isVisible(), false);
    // The address keeps the request when the puzzle changes.
    assert.equal(new URL(page.url()).search, "?dev");
    assert.equal(new URL(page.url()).hash, "#demo-walls-10");
  });
}

check("preferences: toggles, language and the folded rules are remembered", async (session) => {
  const board = await session.open("demo.html", { device: "phone", sample: "demo-one-way-6" });
  const page = board.page;
  const read = async () => ({
    autoX: await switchedOn(board, "#t-autox"),
    flow: await switchedOn(board, "#t-flow"),
    points: await switchedOn(board, "#t-points"),
    chains: await switchedOn(board, "#t-chains"),
    rules: (await page.getAttribute("#rules-toggle", "aria-expanded")) === "true",
    lang: await page.getAttribute("html", "lang"),
  });
  assert.deepEqual(await read(), { autoX: true, flow: true, points: false, chains: false, rules: true, lang: "ja" });
  // The other puzzle of the variant has had its rules on screen as well: it
  // has black cells, and a panel that is folded away opens for what is new.
  await board.choose("demo-one-way-10");
  await board.choose("demo-one-way-6");

  const top = (await page.locator("#board").boundingBox()).y;
  for (const selector of ["#t-autox", "#t-flow", "#t-points", "#t-chains", "#rules-toggle", '#lang button[data-lang="en"]']) await board.press(selector);
  const changed = { autoX: false, flow: false, points: true, chains: true, rules: false, lang: "en" };
  assert.deepEqual(await read(), changed);
  assert.ok((await page.locator("#board").boundingBox()).y < top, "folding the rules did not move the board up");
  // The rules are folded away for the variant on screen. The switches for
  // the x of a full clue and for the checkerboard are not offered here and
  // stay as they were.
  assert.deepEqual(JSON.parse(await page.evaluate(() => localStorage.getItem("loop-player:prefs"))), {
    autoX: false,
    autoClue: false,
    flow: false,
    points: true,
    chains: true,
    checker: true,
    folded: "demo-one-way",
    lang: "en",
  });

  await page.reload();
  assert.deepEqual(await read(), changed);
  // Another puzzle of the variant starts with the same choices.
  await board.choose("demo-one-way-10");
  assert.deepEqual(await read(), changed);
});

check("preferences: without localStorage the page works and forgets silently", async (session) => {
  for (const init of [
    // Reading the property throws, as in a sandboxed frame or with storage blocked.
    () => Object.defineProperty(window, "localStorage", { get: () => { throw new DOMException("denied", "SecurityError"); } }),
    // Writing throws, as with a full or disabled store.
    () => { Storage.prototype.setItem = () => { throw new DOMException("full", "QuotaExceededError"); }; },
  ]) {
    const board = await session.open("demo.html", { sample: "demo-one-way-6", init });
    const sample = demo(session, "demo-one-way-6");
    assert.ok(await switchedOn(board, "#t-autox"));
    await board.press("#t-points");
    await board.press("#t-autox");
    await board.press('#lang button[data-lang="en"]');
    assert.deepEqual([await switchedOn(board, "#t-points"), await switchedOn(board, "#t-autox")], [true, false]);
    assert.equal(await board.text("#undo"), "Undo");
    await board.drag(M.cycle(6, sample.puzzle.blocked, sample.solution).slice(0, 3));
    assert.equal((await board.sides(SEG)).length, 2);
    await board.page.reload();
    assert.deepEqual([await switchedOn(board, "#t-points"), await switchedOn(board, "#t-autox")], [false, true]);
    assert.equal(await board.text("#undo"), "元に戻す");
    await session.close();
  }
});
