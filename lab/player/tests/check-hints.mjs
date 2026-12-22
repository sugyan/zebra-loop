// What a hint draws to show why: the clue its step rests on, its grid points
// as inside or outside the loop, a region as a checkerboard, and none of it
// over the marks that the hint proposes.

import assert from "node:assert/strict";
import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { buildPage } from "../build.mjs";
import { verifySample } from "./check-data.mjs";
import { LONG_NOTE, NOUGHT_NOTE, PLACES_NOTE, countingPage } from "./counting-page.mjs";
import { COMB, snake } from "./fixtures.mjs";
import { CROSS, SEG, check } from "./harness.mjs";
import * as M from "./model.mjs";

const text = (en, ja) => ({ en, ja });
const sorted = (list) => [...list].sort((a, b) => a - b);
const near = (a, b, tolerance = 1) => Math.abs(a - b) <= tolerance;
const HINT = "rgb(242, 160, 7)";
// The deeper amber of the dark cells of a checkerboard that a hint paints.
const HINT_DEEP = "rgb(196, 119, 0)";
const INSIDE = "rgb(14, 143, 131)";
const OUTSIDE = "rgb(95, 107, 122)";
const WHITE = "rgb(255, 255, 255)";

/** A step of a trace as `lab samples` writes it; `kind` may be "". */
const step = (id, kind, marks, focus) => ({
  id,
  ...(kind ? { kind } : {}),
  technique: text(`T ${id}`, `技 ${id}`),
  note: text("Why.", "理由。"),
  marks,
  focus,
});

/**
 * A page of boards whose traces say what each step looks at, as a file of
 * `lab samples` does and as an older file did. Returns its samples by id.
 */
function whyPage(env) {
  const g = new M.Grid(4);
  const [v, h, pt, cell] = [(r, c) => g.vSide(r, c), (r, c) => g.hSide(r, c), (r, c) => g.point(r, c), (r, c) => g.cell(r, c)];
  const comb = M.fromAscii(COMB);
  const board = (id, clues, steps) => ({
    id,
    variant: "why",
    label: text(id, id),
    puzzle: { n: comb.n, blocked: comb.blocked, clues },
    solution: comb.lines,
    steps,
  });
  const lake = { kind: "lake", cells: [cell(1, 3), cell(2, 3), cell(3, 3)] };

  // Every kind of clue, and steps that rest on them. The last step also
  // names a clue twice and clues that the puzzle does not have.
  const clues = board(
    "why-clues",
    [
      { kind: "post", point: pt(1, 2), n: 2 },
      { kind: "line-count", vertical: true, index: 2, n: 2 },
      { kind: "line-count", vertical: false, index: 1, n: 4 },
      { kind: "count", sides: [v(1, 0), v(1, 1), v(1, 2)], n: 0 },
      lake,
      { kind: "wall", side: v(0, 1) },
      { kind: "one-way", side: v(2, 1), forward: true },
      { kind: "arrow", cell: cell(3, 3), dir: "W" },
      { kind: "one-way", side: v(1, 1), forward: false },
      { kind: "one-way", side: v(1, 0), forward: true },
    ],
    [
      step("count", "post", [[h(0, 1), "line"], [h(0, 2), "line"]], { cells: [], points: [pt(1, 2)], sides: [], clues: [0] }),
      step("count", "line-count", [[v(2, 1), "line"], [v(3, 1), "line"]], { cells: [], points: [], sides: [v(1, 1), v(2, 1), v(3, 1)], clues: [1] }),
      step("count", "lake-outline", [[v(1, 2), "cross"], [v(2, 2), "cross"]], { cells: lake.cells, points: [], sides: [], clues: [4] }),
      step("what-if-1", "", [[h(2, 1), "cross"]], { cells: [], points: [], sides: [], clues: [5, 6, 7, 3, 3, 99, -1, "x"] }),
      // An x on a ledge that the step rests on, and one on a ledge that it does not name.
      step("flow", "one-way", [[v(1, 1), "cross"], [v(1, 0), "cross"]], { cells: [], points: [], sides: [v(1, 1)], clues: [8] }),
    ],
  );

  // An older file: no kinds, and no clues named. A "count" step that looks
  // at one grid point with a number still rests on that number.
  const old = board(
    "why-old",
    [{ kind: "post", point: pt(1, 2), n: 2 }],
    [
      { id: "count", marks: [[h(0, 1), "line"]], focus: { cells: [], points: [pt(1, 2)], sides: [] } },
      { id: "count", marks: [[h(0, 2), "line"]], focus: { points: [pt(1, 2), pt(1, 3)] } },
      { id: "count", marks: [[v(2, 1), "line"]], focus: { points: [pt(3, 3)] } },
      { id: "flow", marks: [[v(3, 1), "line"]], focus: { points: [pt(1, 2)] } },
      { id: "count", marks: [[v(3, 0), "line"]], focus: { points: [pt(1, 2)], clues: [] } },
      { marks: [[v(0, 0), "line"]], focus: { points: [pt(1, 2)], clues: "none" } },
    ],
  );

  // Grid points: one with a number, one on the frame, and two more.
  const points = board(
    "why-points",
    [{ kind: "post", point: pt(3, 1), n: 2 }],
    [
      step("block-patterns", "", [[v(3, 1), "line"]], { cells: [cell(2, 1), cell(3, 1)], points: [pt(3, 1), pt(4, 1), pt(2, 2), pt(3, 2)], sides: [], clues: [] }),
      step("inside-outside", "bank", [[h(2, 2), "cross"]], { cells: [], points: [pt(3, 2), pt(4, 2)], sides: [h(2, 2)], clues: [] }),
      step("cell-patterns", "", [[v(0, 2), "line"]], { cells: [cell(0, 2)], points: [pt(1, 3)], sides: [], clues: [] }),
    ],
  );

  // Regions: a rectangle counted by colour, a part with two ways in, a count
  // of an older file that names only sides or only cells, and a tinted
  // region counted by colour.
  const regions = board(
    "why-regions",
    [lake],
    [
      step("colour-count", "rectangle", [[h(1, 0), "line"], [h(1, 1), "line"]], { cells: [cell(0, 0), cell(0, 1), cell(1, 0), cell(1, 1)], points: [], sides: [v(0, 1), v(1, 1), h(1, 0), h(1, 1)], clues: [] }),
      step("two-ways-in", "", [[v(3, 0), "line"], [v(2, 0), "cross"]], { cells: [cell(2, 0), cell(3, 0)], points: [], sides: [v(2, 0), v(3, 0), h(1, 0)], clues: [] }),
      { id: "colour-count", marks: [[v(0, 0), "line"]], focus: { cells: [], points: [], sides: [v(0, 0), v(0, 1)] } },
      step("colour-count", "lake", [[v(1, 2), "cross"], [v(2, 2), "cross"]], { cells: lake.cells, points: [], sides: [v(1, 2), v(2, 2), v(3, 2), h(0, 3)], clues: [0] }),
      { id: "colour-count", marks: [[v(0, 2), "line"]], focus: { cells: [cell(0, 2), cell(0, 3)], points: [], sides: [] } },
      // A cell of the tinted region alone, and a rectangle that is half on it.
      step("two-exits", "", [[h(2, 3), "line"]], { cells: [cell(3, 3)], points: [], sides: [], clues: [] }),
      step("colour-count", "rectangle", [[v(2, 1), "line"]], { cells: [cell(2, 2), cell(2, 3), cell(3, 2), cell(3, 3)], points: [], sides: [v(2, 1), v(3, 1), h(1, 2), h(1, 3)], clues: [] }),
    ],
  );

  // A board of ten by ten, for the sizes on a phone: twelve grid points
  // round six cells, a number, a grid line with its count and a rectangle
  // counted by colour.
  const wide = M.fromAscii(snake(10));
  const w = new M.Grid(10);
  const mark = (side) => [side, wide.lines[side] ? "line" : "cross"];
  const count = (sides) => sides.filter((side) => wide.lines[side]).length;
  const block = [0, 1].flatMap((r) => [0, 1, 2].map((c) => w.cell(r, c)));
  const square = [5, 6, 7].flatMap((r) => [4, 5, 6].map((c) => w.cell(r, c)));
  const [, inner] = M.lakeSides(w, block);
  const [edge] = M.lakeSides(w, square);
  const large = {
    id: "why-10",
    variant: "why",
    label: text("why-10", "why-10"),
    puzzle: {
      n: 10,
      blocked: wide.blocked,
      clues: [
        { kind: "post", point: w.point(1, 1), n: count(w.pointSides(w.point(1, 1))) },
        { kind: "line-count", vertical: true, index: 3, n: count(w.lineSides(true, 3)) },
      ],
    },
    solution: wide.lines,
    steps: [
      step("wide-patterns", "", inner.map(mark), { cells: block, points: [0, 1, 2].flatMap((pr) => [0, 1, 2, 3].map((pc) => w.point(pr, pc))), sides: [], clues: [] }),
      step("colour-count", "rectangle", edge.slice(0, 2).map(mark), { cells: square, points: [], sides: edge, clues: [] }),
      step("count", "line-count", w.lineSides(true, 3).slice(4, 6).map(mark), { cells: [], points: [], sides: w.lineSides(true, 3).slice(4), clues: [1] }),
    ],
  };

  const doc = {
    version: 2,
    variants: [{ id: "why", name: text("Why", "なぜ"), rules: [text("A loop.", "輪。")] }],
    samples: [clues, old, points, regions, large],
  };
  for (const sample of doc.samples) verifySample(sample);
  writeFileSync(join(env.outDir, "why.html"), buildPage(env.template, doc));
  return Object.fromEntries(doc.samples.map((sample) => [sample.id, sample]));
}

/**
 * What a hint draws for the things its step looks at, in the order of the
 * page: per element its layer, what it is (the class behind "focus-"), its
 * other classes, what it belongs to, and where and how it is painted. The
 * board is brought into view first, as a hint may have moved the page:
 * `board.view` says where it is for what this returns.
 */
async function drawn(board) {
  await board.sync();
  return board.page.evaluate(() => {
    const number = (node, name) => (node.hasAttribute(name) ? Number(node.getAttribute(name)) : null);
    return [...document.querySelectorAll('#board > g [class^="focus-"]')].map((node) => {
      const to = node.getScreenCTM();
      const at = (x, y) => new DOMPoint(Number(node.getAttribute(x)), Number(node.getAttribute(y))).matrixTransform(to);
      const box = node.getBoundingClientRect();
      const style = getComputedStyle(node);
      const out = {
        layer: node.closest("#board > g").id,
        what: node.classList[0].slice("focus-".length),
        classes: [...node.classList].slice(1),
        clue: number(node, "data-clue"),
        cell: number(node, "data-cell"),
        point: number(node, "data-point"),
        side: number(node, "data-side"),
        left: box.left,
        top: box.top,
        right: box.right,
        bottom: box.bottom,
        d: node.getAttribute("d"),
        fill: style.fill,
        fillOpacity: Number(style.fillOpacity),
        stroke: style.stroke,
        width: parseFloat(style.strokeWidth),
      };
      if (node.tagName === "circle") {
        const centre = at("cx", "cy");
        Object.assign(out, { x: centre.x, y: centre.y, r: Number(node.getAttribute("r")) });
      }
      if (node.tagName === "line") {
        const [p, q] = [at("x1", "y1"), at("x2", "y2")];
        out.ends = [Math.min(p.x, q.x), Math.min(p.y, q.y), Math.max(p.x, q.x), Math.max(p.y, q.y)];
      }
      return out;
    });
  });
}

const of = (list, what) => list.filter((one) => one.what === what);

/** The channels of a CSS colour, `#rrggbb` or `rgb(...)`, as [r, g, b]. */
const channels = (colour) => (colour.startsWith("#") ? [1, 3, 5].map((at) => parseInt(colour.slice(at, at + 2), 16)) : colour.match(/[\d.]+/g).slice(0, 3).map(Number));
/** A colour laid over white at an opacity, as [r, g, b]. */
const overWhite = (colour, opacity) => channels(colour).map((channel) => channel * opacity + 255 * (1 - opacity));
/** The contrast of two colours [r, g, b], as WCAG measures it: 1 for the same, 21 for black on white. */
function contrast(a, b) {
  const luminance = (rgb) => {
    const [r, g, bl] = rgb.map((channel) => {
      const c = channel / 255;
      return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
    });
    return 0.2126 * r + 0.7152 * g + 0.0722 * bl;
  };
  const [high, low] = [luminance(a), luminance(b)].sort((x, y) => y - x);
  return (high + 0.05) / (low + 0.05);
}

/** The lines under the text of a hint that say how to read it: their text and the symbols drawn in them. */
const keys = (board) =>
  board.page.$$eval("#message .key", (lines) =>
    lines.map((line) => ({
      text: line.textContent,
      symbols: [...line.querySelectorAll('[class^="dot-"], [class^="shade-"]')].map((node) => {
        const style = getComputedStyle(node);
        return { name: node.className, background: style.backgroundColor, image: style.backgroundImage, border: style.borderTopColor, width: node.getBoundingClientRect().width };
      }),
    })),
  );

/** The sides a hint on show proposes a mark for. */
const hinted = (board) => board.numbers("#l-ghost .hint");

/** The order of the layers of the board. */
const layers = (board) => board.page.$$eval("#board > g", (nodes) => nodes.map((node) => node.id));

for (const device of ["phone", "desktop"]) {
  check(`hints (${device}): the clue a step rests on is marked while the hint shows`, async (session) => {
    whyPage(session.env);
    const board = await session.open("why.html", { device, sample: "why-clues" });
    await board.sync();
    const g = board.grid;
    const [v, h] = [(r, c) => g.vSide(r, c), (r, c) => g.hSide(r, c)];
    assert.equal((await drawn(board)).length, 0);

    // A number at a grid point: a ring round it, above the walls and the
    // frame, wide enough to see and clear of the number itself. The point
    // gets no other mark.
    await board.press("#hint");
    assert.deepEqual(await hinted(board), sorted([h(0, 1), h(0, 2)]));
    let all = await drawn(board);
    assert.deepEqual(all.map((one) => one.what), ["ring-case", "ring"]);
    const [casing, ring] = all;
    const { cell, post } = board.view;
    assert.deepEqual([ring.layer, ring.clue, ring.stroke, ring.fill], ["l-focus", 0, HINT, "none"]);
    const [px, py] = board.corner(g.point(1, 2));
    assert.ok(near(ring.x, px) && near(ring.y, py), "the ring is not round the number");
    assert.ok(ring.width >= 2, `the ring is ${ring.width} px wide`);
    assert.ok(ring.r - ring.width / 2 >= post + 1, `the ring of ${ring.r} px lies on the number of ${post} px`);
    assert.ok(ring.r + ring.width / 2 <= cell / 2 - 2, "the ring reaches the middle of a side, where a mark goes");
    // A light casing keeps it clear of a wall or a line under it.
    assert.deepEqual([casing.stroke, casing.r, casing.width > ring.width], [WHITE, ring.r, true]);
    assert.equal((await keys(board)).length, 0);
    await board.shot(`hints-${device}-number`);
    await board.press("#hint");
    assert.equal((await drawn(board)).length, 0, "the ring stays when the hint is on the board");

    // A grid line with a count: the whole line in one piece, from frame to
    // frame, and the number in the margin on a mark of its own. The sides
    // of the line are not traced one by one as well.
    await board.press("#hint");
    all = await drawn(board);
    assert.deepEqual(all.map((one) => one.what).sort(), ["label", "line"]);
    const [line] = of(all, "line");
    assert.deepEqual([line.layer, line.clue, line.stroke], ["l-hint", 1, HINT]);
    const { left, top } = board.view;
    const x = left + 2 * cell;
    assert.ok(near(line.ends[0], x) && near(line.ends[2], x) && near(line.ends[1], top) && near(line.ends[3], top + 4 * cell), `the line runs ${line.ends}`);
    assert.ok(line.width >= 2.5, `the line is ${line.width} px wide`);
    const [label] = of(all, "label");
    assert.deepEqual([label.layer, label.clue, label.fill], ["l-hint", 1, HINT]);
    const number = await board.page.$eval('#l-labels text.lc[data-clue="1"]', (node) => node.getBoundingClientRect().toJSON());
    assert.ok(label.left <= number.left + 0.5 && label.right >= number.right - 0.5, "the mark is narrower than the number");
    assert.ok(label.top <= number.top + 3 && label.bottom >= number.bottom - 3, "the mark is lower than the number");
    assert.ok(label.bottom <= top && label.left >= 0, "the mark leaves the margin");
    // The other count of the board has none.
    assert.equal(await board.count('#l-hint [data-clue="2"]'), 0);
    await board.shot(`hints-${device}-grid-line`);
    await board.press("#hint");

    // A tinted region: its outline again, in the colour of a hint and wider.
    await board.press("#hint");
    all = await drawn(board);
    const [lake] = of(all, "lake");
    assert.equal(of(all, "lake").length, 1);
    assert.deepEqual([lake.layer, lake.clue, lake.stroke, lake.fill], ["l-hint", 4, HINT, "none"]);
    const own = await board.page.$eval('#l-lakes g[data-clue="4"] path', (node) => ({ d: node.getAttribute("d"), width: parseFloat(getComputedStyle(node).strokeWidth) }));
    assert.equal(lake.d, own.d, "the mark does not follow the outline of the region");
    assert.ok(lake.width >= 2 && lake.width > own.width, `the mark is ${lake.width} px wide, the outline ${own.width}`);
    // The region is known by its colour, and keeps it: nothing is laid over its cells.
    assert.deepEqual(all.map((one) => one.what), ["lake"]);
    await board.shot(`hints-${device}-tinted-region`);
    await board.press("#hint");

    // A wall, a ledge, an arrow and a dashed bar: a glow under each, as
    // long as the clue and wider. A clue named twice is marked once, and
    // what the puzzle does not have is left out.
    await board.press("#hint");
    all = await drawn(board);
    assert.ok(all.every((one) => one.what === "bar" && one.layer === "l-hint" && one.stroke === HINT));
    assert.deepEqual(sorted(all.map((one) => one.clue)), [3, 3, 3, 5, 6, 7]);
    const along = (bar, side) => {
      const [p, q] = g.sidePoints(side).map((point) => board.corner(point));
      return near(bar.ends[0], Math.min(p[0], q[0])) && near(bar.ends[1], Math.min(p[1], q[1])) && near(bar.ends[2], Math.max(p[0], q[0])) && near(bar.ends[3], Math.max(p[1], q[1]));
    };
    const glow = (clue) => all.filter((one) => one.clue === clue);
    assert.ok(along(glow(5)[0], v(0, 1)), "the glow is not under the wall");
    assert.ok(along(glow(6)[0], v(2, 1)), "the glow is not under the ledge");
    for (const side of [v(1, 0), v(1, 1), v(1, 2)]) assert.ok(glow(3).some((bar) => along(bar, side)), `no glow under the bar on side ${side}`);
    // Under the arrow from end to end: from the centre of its cell to the next.
    const [from, to] = [board.center(g.cell(3, 3)), board.center(g.cell(3, 2))];
    assert.ok(near(glow(7)[0].ends[0], to[0]) && near(glow(7)[0].ends[2], from[0]) && near(glow(7)[0].ends[1], from[1]), "the glow is not under the arrow");
    const widths = await board.page.evaluate(() => ({
      wall: parseFloat(getComputedStyle(document.querySelector("#l-bars .wall")).strokeWidth),
      arrow: parseFloat(getComputedStyle(document.querySelector("#l-arrows .arrow-line")).strokeWidth),
    }));
    assert.ok(glow(5)[0].width >= widths.wall + 3 && glow(7)[0].width >= widths.arrow + 4, "a glow does not show round its clue");
    await board.shot(`hints-${device}-bars`);
    await board.press("#hint");
    assert.equal((await drawn(board)).length, 0);
    // The marks of the four steps are on the board.
    assert.deepEqual(await board.sides(CROSS), sorted([v(1, 2), v(2, 2), h(2, 1)]));
  });
}

check("hints: the ghost of an x on a ledge that the step rests on is a ring, and the teeth show through it", async (session) => {
  whyPage(session.env);
  const board = await session.open("why.html", { device: "phone", sample: "why-clues" });
  await board.sync();
  const g = board.grid;
  const v = (r, c) => g.vSide(r, c);
  // Four steps onto the board, then the step whose note is about a ledge.
  for (let k = 0; k < 8; k++) await board.press("#hint");
  await board.press("#hint");
  assert.deepEqual(await hinted(board), sorted([v(1, 0), v(1, 1)]));
  const ghosts = await board.page.$$eval("#l-ghost .hint-cross", (nodes) =>
    nodes.map((node) => {
      const disc = getComputedStyle(node.querySelector("circle"));
      return {
        side: Number(node.getAttribute("data-side")),
        open: node.classList.contains("open"),
        fill: Number(disc.fillOpacity),
        edge: disc.stroke,
        width: parseFloat(disc.strokeWidth),
        pulse: disc.animationName,
        cross: getComputedStyle(node.querySelector("path")).stroke,
        r: Number(node.querySelector("circle").getAttribute("r")),
      };
    }),
  );
  const [named, other] = [ghosts.find((one) => one.side === v(1, 1)), ghosts.find((one) => one.side === v(1, 0))];
  // On the ledge that the step names: a ring in the colour of a hint with
  // next to nothing in it, which does not pulse, so the teeth under it stay
  // to be read; the x in it is as dark as any.
  assert.ok(named.open && named.fill <= 0.15 && named.width >= 1.5 && named.edge === HINT && named.pulse === "none", JSON.stringify(named));
  // On a ledge that the step does not name, which way it leads is beside the
  // point: the disc as on any side.
  assert.ok(!other.open && other.fill >= 0.15 && other.pulse !== "none", JSON.stringify(other));
  assert.deepEqual([named.cross, named.r], [other.cross, other.r]);
  // The ledge it names has its glow, as any clue of a step.
  const glow = of(await drawn(board), "bar");
  assert.deepEqual(glow.map((one) => one.clue), [8]);
  await board.shot("hints-phone-x-on-ledge");
  await board.press("#hint");
  assert.deepEqual(await board.sides(CROSS), sorted([v(1, 0), v(1, 1), v(1, 2), v(2, 2), g.hSide(2, 1)]));
});

check("hints: a file that names no clues still has the number of a count at one grid point ringed", async (session) => {
  whyPage(session.env);
  const board = await session.open("why.html", { sample: "why-old" });
  await board.sync();
  const g = board.grid;
  const pt = (r, c) => g.point(r, c);
  const next = async () => {
    await board.press("#hint");
    const all = await drawn(board);
    await board.press("#hint");
    return all;
  };
  const marks = (all) => [of(all, "ring").map((one) => one.clue), of(all, "point").map((one) => [one.point, one.classes.includes("ring")])];

  // One grid point with a number: the number is the clue.
  assert.deepEqual(marks(await next()), [[0], []]);
  // Two grid points, or a point without a number: grid points, no clue. The
  // page knows nothing of the point with the number, and a ring in the
  // colour of a hint round it would read as the ring of a clue: that point
  // gets no mark at all.
  assert.deepEqual(marks(await next()), [[], [[pt(1, 3), false]]]);
  assert.deepEqual(marks(await next()), [[], [[pt(3, 3), false]]]);
  // Another technique, a list of clues that is empty, a trace without ids:
  // no clue, and still nothing known of the point.
  for (let k = 0; k < 3; k++) assert.deepEqual(marks(await next()), [[], []], `step ${3 + k}`);
  assert.equal((await board.sides(SEG)).length, 6);
  // Nothing in the colour of a hint was drawn round the number, and no line
  // under the text spoke of a point that is not known.
  assert.equal(await board.count("#l-focus *"), 0);
});

check("hints: grid points show as inside, outside or not known, as the page works them out, with a line that says so", async (session) => {
  whyPage(session.env);
  const board = await session.open("why.html", { device: "phone", sample: "why-points" });
  await board.sync();
  const g = board.grid;
  const [v, h, pt] = [(r, c) => g.vSide(r, c), (r, c) => g.hSide(r, c), (r, c) => g.point(r, c)];
  const KEY = {
    ja: { lead: "交点：", in: "● 輪の内側", out: "○ 輪の外側", open: "◦ まだ分からない", gap: "　" },
    en: { lead: "Grid points: ", in: "● inside the loop", out: "○ outside the loop", open: "◦ not known yet", gap: "  " },
  };
  const kindOf = (one) => ["in", "out"].find((kind) => one.classes.includes(kind)) || "";
  const pointsOf = (all) => Object.fromEntries(of(all, "point").map((one) => [one.point, kindOf(one)]));

  // A line from the frame: the grid point at its inner end is inside. The
  // switch that shows such points is off, and stays off.
  await board.drag(g.sideCells(v(3, 0)));
  assert.equal(await board.page.locator("#t-points").isChecked(), false);
  await board.press("#hint");
  assert.deepEqual(await hinted(board), [v(3, 1)]);
  let all = await drawn(board);
  assert.deepEqual(pointsOf(all), { [pt(3, 1)]: "in", [pt(4, 1)]: "out", [pt(2, 2)]: "", [pt(3, 2)]: "" });
  assert.equal(await board.count("#l-points *"), 0);
  const order = await layers(board);
  const at = (id) => order.indexOf(id);
  assert.ok(of(all, "point").every((one) => one.layer === "l-focus") && of(all, "halo").every((one) => one.layer === "l-focus"));
  assert.ok(at("l-focus") > Math.max(at("l-bars"), at("l-frame")) && at("l-focus") < Math.min(at("l-x"), at("l-loop"), at("l-ghost")), order.join(" "));

  // Each on its grid point. Inside: a full disc. Outside: a white disc with
  // a dark edge, also on the frame. Both on a disc of the hint's colour.
  // Not known: a smaller ring in the hint's colour, without that disc.
  const by = Object.fromEntries(of(all, "point").map((one) => [one.point, one]));
  for (const one of of(all, "point")) {
    const [x, y] = board.corner(one.point);
    assert.ok(near(one.x, x) && near(one.y, y), `the mark of point ${one.point} is off it`);
  }
  const [outside, open] = [by[pt(4, 1)], by[pt(2, 2)]];
  assert.deepEqual([outside.fill, outside.stroke], [WHITE, OUTSIDE]);
  assert.deepEqual([open.fill, open.stroke], [WHITE, HINT]);
  assert.ok(outside.r >= 4 && outside.width >= 1.5, `the mark of a point outside has a radius of ${outside.r} px`);
  assert.ok(open.r >= 3 && open.r <= outside.r - 1, `a point that is not known has a mark of ${open.r} px, one that is known ${outside.r}`);
  const halos = of(all, "halo");
  assert.equal(halos.length, 2);
  for (const halo of halos) {
    const under = of(all, "point").find((one) => near(one.x, halo.x) && near(one.y, halo.y));
    assert.ok(kindOf(under) !== "" && halo.r >= under.r + 2 && halo.fill === HINT, "a disc of the hint's colour lies under a point that is not known, or does not show round its mark");
  }
  // Round a number the mark is a ring in the colour of its side, and the
  // number stays to be read.
  const numbered = by[pt(3, 1)];
  assert.deepEqual([numbered.classes.includes("ring"), numbered.fill, numbered.stroke], [true, "none", INSIDE]);
  assert.ok(numbered.r - numbered.width / 2 >= board.view.post + 1 && numbered.width >= 2, "the ring lies on the number");
  assert.equal(of(all, "ring").length, 0, "the number is marked as the clue of the step");

  // The line under the text names what is on the board, each entry behind
  // the mark it stands for.
  const said = async (lang, names) => {
    const lines = await keys(board);
    assert.equal(lines.length, 1, `${lang}: ${lines.length} lines`);
    assert.equal(lines[0].text, KEY[lang].lead + names.map((name) => KEY[lang][name]).join(KEY[lang].gap));
    assert.deepEqual(lines[0].symbols.map((symbol) => symbol.name), names.map((name) => `dot-${name}`));
    return lines[0].symbols;
  };
  const symbols = await said("ja", ["in", "out", "open"]);
  assert.deepEqual([symbols[0].background, symbols[1].border, symbols[2].border], [INSIDE, OUTSIDE, HINT]);
  assert.ok(symbols[2].width < symbols[1].width, "the ring of the legend is as large as its dots");
  const message = await board.text("#message");
  assert.ok(message.indexOf("理由。") < message.indexOf(KEY.ja.lead) && message.indexOf(KEY.ja.open) < message.indexOf("もう一度"), `the line is not between the text of the hint and what to do next: ${message}`);
  await board.shot("hints-phone-grid-points");

  // An x between a point that is inside and its neighbour: the neighbour is
  // inside as well, and its mark follows at once.
  await board.tap(h(2, 1));
  assert.deepEqual(await hinted(board), [v(3, 1)]);
  all = await drawn(board);
  assert.deepEqual(pointsOf(all), { [pt(3, 1)]: "in", [pt(4, 1)]: "out", [pt(2, 2)]: "", [pt(3, 2)]: "in" });
  const inside = of(all, "point").find((one) => one.point === pt(3, 2));
  assert.deepEqual([inside.fill, inside.stroke, inside.r], [INSIDE, WHITE, outside.r]);
  await board.press('#lang button[data-lang="en"]');
  await said("en", ["in", "out", "open"]);

  // Only what shows is named: both sides of the loop, then a point that is
  // not known alone.
  await board.press("#hint");
  assert.equal((await keys(board)).length, 0);
  await board.press("#hint");
  assert.deepEqual(pointsOf(await drawn(board)), { [pt(3, 2)]: "in", [pt(4, 2)]: "out" });
  await said("en", ["in", "out"]);
  await board.press("#hint");
  await board.press("#hint");
  assert.deepEqual(pointsOf(await drawn(board)), { [pt(1, 3)]: "" });
  await said("en", ["open"]);

  // With the switch on, the points of the hint keep their marks above those
  // of the switch.
  await board.press("#t-points");
  assert.ok((await board.count("#l-points *")) > 0);
  assert.deepEqual(pointsOf(await drawn(board)), { [pt(1, 3)]: "" });
});

check("hints: a region is outlined, one that is counted by colour is a checkerboard with a line that names its shades", async (session) => {
  whyPage(session.env);
  const board = await session.open("why.html", { sample: "why-regions" });
  await board.sync();
  const g = board.grid;
  const [v, h] = [(r, c) => g.vSide(r, c), (r, c) => g.hSide(r, c)];
  const SHADES = { ja: "■ 濃いマス　□ 薄いマス", en: "■ dark cells  □ light cells" };
  /** Whether the box of a drawing is the box of cells `r0..r1` by `c0..c1`, at most 3 px inside it. */
  const boxOf = (one, [r0, c0, r1, c1]) => {
    const { left, top, cell } = board.view;
    const want = [left + c0 * cell, top + r0 * cell, left + (c1 + 1) * cell, top + (r1 + 1) * cell];
    const have = [one.left, one.top, one.right, one.bottom];
    return have.every((edge, k) => Math.abs(edge - want[k]) <= 3 + one.width / 2);
  };
  const shadeOf = (one) => ["dark", "light"].find((shade) => one.classes.includes(shade)) || "";
  const shades = (all) => Object.fromEntries(of(all, "cell").map((one) => [one.cell, shadeOf(one)]));
  const alpha = (colour) => {
    const parts = colour.match(/[\d.]+/g).map(Number);
    return parts.length > 3 ? parts[3] : 1;
  };

  // A rectangle counted by colour: the top-left cell of the board is dark,
  // and so is every cell whose row and column add up to an even number.
  await board.press("#hint");
  assert.deepEqual(await hinted(board), sorted([h(1, 0), h(1, 1)]));
  let all = await drawn(board);
  assert.deepEqual(shades(all), { 0: "dark", 1: "light", 4: "light", 5: "dark" });
  const [dark, light] = [of(all, "cell").find((one) => one.cell === 0), of(all, "cell").find((one) => one.cell === 1)];
  assert.deepEqual([dark.fill, light.fill], [HINT_DEEP, HINT]);
  assert.ok(dark.fillOpacity >= light.fillOpacity + 0.2 && light.fillOpacity > 0 && dark.fillOpacity <= 0.5, `the shades are ${dark.fillOpacity} and ${light.fillOpacity}`);
  // Laid over the white of the board, a glance tells the dark cells from
  // the light ones, and every mark on a dark cell stays readable: a line,
  // an x, the ink of an x that the hint proposes, the bright orange of
  // what it proposes, and the grid lines between the cells.
  const [deep, pale] = [overWhite(dark.fill, dark.fillOpacity), overWhite(light.fill, light.fillOpacity)];
  assert.ok(contrast(deep, pale) >= 1.6, `the two shades are too close: ${deep} and ${pale}`);
  const ink = await board.page.evaluate(() => Object.fromEntries(["--ink", "--x", "--hint", "--hint-ink", "--rule"].map((name) => [name, getComputedStyle(document.documentElement).getPropertyValue(name).trim()])));
  for (const name of ["--ink", "--x", "--hint-ink"]) assert.ok(contrast(channels(ink[name]), deep) >= 3, `${name} on a dark cell: ${contrast(channels(ink[name]), deep)}`);
  const distance = Math.hypot(...channels(ink["--hint"]).map((channel, k) => channel - deep[k]));
  assert.ok(distance >= 100, `the orange of a hint is ${distance} from a dark cell`);
  for (const shade of [deep, pale]) assert.ok(contrast(channels(ink["--rule"]), shade) >= 1.2, `a grid line on ${shade}`);
  // An outline round the region, and the boundary sides that are still open
  // traced, but for those the hint puts a mark on.
  assert.equal(of(all, "region").length, 1);
  const [outline] = of(all, "region");
  assert.ok(boxOf(outline, [0, 0, 1, 1]) && outline.width >= 1.5 && outline.fill === "none", "the outline is not round the region");
  assert.deepEqual(sorted(of(all, "side").map((one) => one.side)), sorted([v(0, 1), v(1, 1)]));
  assert.ok(all.every((one) => one.layer === "l-hint"));
  // The line under the text: the two shades, drawn as the cells are.
  let lines = await keys(board);
  assert.deepEqual(lines.map((line) => line.text), [SHADES.ja]);
  assert.deepEqual(lines[0].symbols.map((symbol) => symbol.name), ["shade-dark", "shade-light"]);
  // Each swatch is the colour of a hint, as strong as on its cells, over
  // the white of the board, not over the page.
  const white = await board.page.$eval("#l-bg rect.bg", (node) => getComputedStyle(node).fill);
  assert.deepEqual(lines[0].symbols.map((symbol) => symbol.background), [white, white]);
  assert.deepEqual(lines[0].symbols.map((symbol) => alpha(symbol.image)), [dark.fillOpacity, light.fillOpacity]);
  assert.deepEqual(lines[0].symbols.map((symbol) => channels(symbol.image)), [channels(dark.fill), channels(light.fill)], lines[0].symbols[0].image);
  await board.shot("hints-desktop-checkerboard");
  await board.press('#lang button[data-lang="en"]');
  assert.deepEqual((await keys(board)).map((line) => line.text), [SHADES.en]);
  await board.press("#hint");
  assert.equal((await drawn(board)).length, 0);

  // A part of the board with two ways in: one tint, an outline, no shades.
  await board.press("#hint");
  all = await drawn(board);
  assert.deepEqual(shades(all), { 8: "", 12: "" });
  assert.ok(of(all, "cell").every((one) => one.fillOpacity > 0 && one.fillOpacity < dark.fillOpacity));
  assert.equal(of(all, "region").length, 1);
  assert.ok(boxOf(of(all, "region")[0], [2, 0, 3, 0]));
  assert.deepEqual(of(all, "side").map((one) => one.side), [h(1, 0)]);
  assert.equal((await keys(board)).length, 0);
  await board.shot("hints-desktop-two-ways-in");
  await board.press("#hint");

  // A count by colour that names no cells, as an older file may: its sides
  // alone, and no line about shades.
  await board.press("#hint");
  all = await drawn(board);
  assert.deepEqual(all.map((one) => [one.what, one.side]), [["side", v(0, 1)]]);
  assert.equal((await keys(board)).length, 0);
  await board.press("#hint");

  // A tinted region counted by colour: a checkerboard, and one outline,
  // that of the region the step rests on. The region keeps its hue, by
  // which it is known: its dark cells are darker and its light cells
  // lighter, and none has the colour of a hint laid over it.
  const BLACK = "rgb(0, 0, 0)";
  await board.press("#hint");
  all = await drawn(board);
  assert.deepEqual(shades(all), { 7: "dark", 11: "light", 15: "dark" });
  assert.deepEqual([of(all, "lake").length, of(all, "region").length], [1, 0]);
  assert.deepEqual(sorted(of(all, "side").map((one) => one.side)), sorted([v(3, 2), h(0, 3)]));
  const [ownDark, ownLight] = [of(all, "cell").find((one) => one.cell === 7), of(all, "cell").find((one) => one.cell === 11)];
  assert.ok(of(all, "cell").every((one) => one.classes.includes("own")));
  assert.deepEqual([ownDark.fill, ownLight.fill], [BLACK, WHITE]);
  assert.ok(ownDark.fillOpacity >= 0.15 && ownDark.fillOpacity <= 0.3 && ownLight.fillOpacity >= 0.3, `the veils are ${ownDark.fillOpacity} and ${ownLight.fillOpacity}`);
  // The line under the text shows the two shades as they are on the board:
  // the tint of the region under the same veils, in a frame of its outline.
  lines = await keys(board);
  assert.deepEqual(lines.map((line) => line.text), [SHADES.en]);
  const tint = await board.page.evaluate(() => {
    const fill = document.querySelector('#l-bg rect[fill^="url(#lake-"]').getAttribute("fill");
    const probe = document.createElement("span");
    probe.style.color = document.querySelector(`${fill.slice(4, -1)} rect`).getAttribute("fill");
    document.body.append(probe);
    const [tinted, outline] = [getComputedStyle(probe).color, getComputedStyle(document.querySelector("#l-lakes .lake-line")).stroke];
    probe.remove();
    return {
      tinted,
      outline,
      swatches: [...document.querySelectorAll("#message .key [class^=shade-]")].map((node) => ({ image: getComputedStyle(node).backgroundImage, colour: getComputedStyle(node).backgroundColor, border: getComputedStyle(node).borderTopColor })),
    };
  });
  assert.deepEqual(tint.swatches.map((swatch) => [swatch.colour, swatch.border]), [[tint.tinted, tint.outline], [tint.tinted, tint.outline]]);
  assert.match(tint.swatches[0].image, /^linear-gradient\(rgba\(0, 0, 0, 0\.22\)/);
  assert.match(tint.swatches[1].image, /^linear-gradient\(rgba\(255, 255, 255, 0\.5\)/);
  await board.shot("hints-desktop-tinted-checkerboard");
  await board.press("#hint");

  // A count by colour that names only cells: the checkerboard and its outline.
  await board.press("#hint");
  all = await drawn(board);
  assert.deepEqual(shades(all), { 2: "dark", 3: "light" });
  assert.deepEqual([of(all, "region").length, of(all, "side").length], [1, 0]);
  assert.equal((await keys(board)).length, 1);
  await board.press("#hint");

  // One cell of the tinted region: a little darker, in its own hue.
  await board.press("#hint");
  all = await drawn(board);
  assert.deepEqual(all.map((one) => [one.what, one.cell, one.classes.join(" "), one.fill]), [["cell", 15, "own", BLACK]]);
  assert.ok(all[0].fillOpacity > 0.05 && all[0].fillOpacity <= 0.15);
  await board.press("#hint");

  // A rectangle that is half on the tinted region: every cell in the shade
  // of its place, the tinted ones in their own colour and the others in
  // that of a hint; the line under the text shows the shades of a hint.
  await board.press("#hint");
  all = await drawn(board);
  assert.deepEqual(shades(all), { 10: "dark", 11: "light", 14: "light", 15: "dark" });
  assert.deepEqual(Object.fromEntries(of(all, "cell").map((one) => [one.cell, one.fill])), { 10: HINT_DEEP, 11: WHITE, 14: HINT, 15: BLACK });
  assert.equal(of(all, "region").length, 1);
  lines = await keys(board);
  assert.deepEqual(lines[0].symbols.map((symbol) => channels(symbol.image)), [channels(HINT_DEEP), channels(HINT)], lines[0].symbols[0].image);
  await board.shot("hints-desktop-checkerboard-half-tinted");
});

check("hints (phone): on a board of ten by ten the marks of a hint can be read, and none lies on what the hint proposes", async (session) => {
  whyPage(session.env);
  const board = await session.open("why.html", { device: "phone", sample: "why-10" });
  await board.sync();
  const g = board.grid;
  const { cell } = board.view;
  assert.ok(cell < 40, `cells of ${cell} px are no small cells`);
  const inScreen = async () => {
    const seen = await board.page.evaluate(() => {
      const box = document.getElementById("message").getBoundingClientRect();
      return { left: box.left, right: box.right, scrollWidth: document.documentElement.scrollWidth, innerWidth: window.innerWidth };
    });
    assert.ok(seen.scrollWidth <= seen.innerWidth && seen.left >= 0 && seen.right <= seen.innerWidth, "the page scrolls sideways with a hint on show");
  };
  /** Where the ghosts of the marks stand: the middle of the side of each. */
  const proposals = async () => (await hinted(board)).map((side) => board.mid(side));

  // Twelve grid points round six cells, six of them on the frame. One has
  // a number that the step does not rest on, and nothing is known of it: it
  // gets no mark, so that no ring makes the number look like a clue.
  await board.press("#hint");
  let all = await drawn(board);
  const points = of(all, "point");
  assert.equal(points.length, 11);
  assert.ok(!points.some((one) => one.point === g.point(1, 1)) && of(all, "ring").length === 0, "a number that is no clue of the step has a ring");
  assert.deepEqual(await keys(board).then((lines) => lines.map((line) => line.symbols.map((symbol) => symbol.name))), [["dot-out", "dot-open"]]);
  const known = points.filter((one) => one.classes.includes("out"));
  assert.equal(known.length, 6, "the points on the frame are outside");
  for (const one of points) {
    const kind = one.classes.includes("out") || one.classes.includes("in");
    assert.ok(one.r >= (kind ? 4 : 3) && one.width >= 1.5, `point ${one.point}: a mark of ${one.r} px with an edge of ${one.width} px`);
  }
  // Nothing that marks a grid point reaches the middle of a side, where a
  // proposed line crosses and a proposed x stands; and all of it lies
  // under the ghosts.
  const order = await layers(board);
  const marks = await proposals();
  assert.ok(marks.length >= 5);
  for (const one of [...points, ...of(all, "halo")]) {
    for (const [x, y] of marks) assert.ok(Math.hypot(one.x - x, one.y - y) >= one.r + one.width / 2 + 3, `a mark on a grid point reaches a proposed mark at ${x}, ${y}`);
  }
  assert.ok(all.every((one) => order.indexOf(one.layer) < order.indexOf("l-ghost")), "a mark of the focus lies over the ghosts");
  assert.equal(await board.count("#l-ghost [class^=focus]"), 0);
  await inScreen();
  await board.shot("hints-phone-ten-points");
  await board.press("#hint");

  // A checkerboard of nine cells: the shades differ, the outline shows, and
  // the ghosts lie over both.
  await board.press("#hint");
  all = await drawn(board);
  const cells = of(all, "cell");
  assert.equal(cells.length, 9);
  for (const one of cells) {
    const [r, c] = g.cellRC(one.cell);
    assert.equal(one.classes.includes("dark"), (r + c) % 2 === 0, `cell ${one.cell}`);
    assert.ok(near(one.right - one.left, cell, 0.5) && near(one.bottom - one.top, cell, 0.5));
  }
  assert.ok(of(all, "region")[0].width >= 1.5);
  assert.ok(all.every((one) => order.indexOf(one.layer) < order.indexOf("l-x")));
  await inScreen();
  await board.shot("hints-phone-ten-checkerboard");
  await board.press("#hint");

  // A grid line with its count: the mark behind the number can be seen.
  await board.press("#hint");
  all = await drawn(board);
  const [label] = of(all, "label");
  assert.ok(label.bottom - label.top >= 12 && label.right - label.left >= 16, "the mark behind the number is too small to see");
  assert.ok(of(all, "line")[0].width >= 2.5);
  await inScreen();
  await board.shot("hints-phone-ten-grid-line");
});

check("hints: a note that quotes numbers says that they are those of the route of the hints, where the board is ahead of it", async (session) => {
  countingPage(session.env);
  const AHEAD = {
    ja: "※ 文中の本数は、ヒントの手順どおりに進めた盤面でのものです。",
    en: "Note: the numbers in this sentence are those of the board on the hint's own route.",
  };
  const g = new M.Grid(8);
  const [v, h, cell] = [(r, c) => g.vSide(r, c), (r, c) => g.hSide(r, c), (r, c) => g.cell(r, c)];
  /** The lines under the note of the hint on show, as [class, text], and the sides of its ghosts. */
  const shown = async (board) => ({
    lines: await board.page.$$eval("#message > .sub", (nodes) => nodes.map((node) => [node.className.replace("sub", "").trim(), node.textContent])),
    note: await board.text("#message .say"),
    ghosts: await board.numbers("#l-ghost [data-side]"),
  });
  const cautions = (seen) => seen.lines.filter(([kind]) => kind === "caution").map(([, words]) => words);
  /** Puts the next `count` hints on the board. */
  const apply = async (board, count) => {
    for (let k = 0; k < 2 * count; k++) await board.press("#hint");
  };

  for (const lang of ["ja", "en"]) {
    // On the route of the hints no note needs the line: the count of
    // colours, whose sides carry two lines of earlier steps, the x marks of
    // the count of nought, and the count on the grid line, whose other
    // places carry those x marks.
    const route = await session.open("counting.html", { lang });
    await apply(route, 2);
    for (const [note, ghosts] of [[LONG_NOTE, [v(2, 6), h(2, 7)]], [NOUGHT_NOTE, [1, 2, 3, 4, 5, 6].map((r) => v(r, 0))], [PLACES_NOTE, [v(0, 0), v(7, 0)]]]) {
      await route.press("#hint");
      const seen = await shown(route);
      assert.ok(seen.note.endsWith(note[lang]), `${lang}: the note on show is ${seen.note}`);
      assert.deepEqual([seen.ghosts, cautions(seen)], [sorted(ghosts), []], `${lang}: ${note.en.slice(0, 30)}`);
      await route.press("#hint");
    }
    await session.close();

    // The count of colours after one of its two lines was drawn by hand:
    // the note still speaks of two lines to come and of two open sides,
    // the board has one of each, and the line under the note says whose
    // numbers these are.
    const hand = await session.open("counting.html", { lang });
    await apply(hand, 2);
    await hand.drag([cell(2, 6), cell(2, 7)]);
    await hand.press("#hint");
    let seen = await shown(hand);
    assert.ok(seen.note.endsWith(LONG_NOTE[lang]));
    assert.deepEqual([seen.ghosts, cautions(seen)], [[h(2, 7)], [AHEAD[lang]]]);
    // It stands right under the note, before the legend of the shades, in the colour of that legend.
    assert.deepEqual(seen.lines.map(([kind]) => kind), ["caution", "key", ""]);
    const look = await hand.page.evaluate(() => {
      const css = (selector) => getComputedStyle(document.querySelector(selector));
      return { caution: [css("#message .caution").color, css("#message .caution").fontSize], key: [css("#message .key").color, css("#message .key").fontSize] };
    });
    assert.deepEqual(look.caution, look.key);
    if (lang === "ja") await hand.shot("hints-ahead-of-the-route");
    await session.close();

    // The same while the hint is on show: the line comes with the mark
    // that puts the board ahead, and goes with it.
    const live = await session.open("counting.html", { lang });
    await apply(live, 2);
    await live.press("#hint");
    assert.deepEqual(cautions(await shown(live)), []);
    await live.drag([cell(2, 6), cell(2, 7)]);
    seen = await shown(live);
    assert.deepEqual([seen.ghosts, cautions(seen)], [[h(2, 7)], [AHEAD[lang]]]);
    await live.press("#undo");
    assert.equal((await live.status()).said.includes(AHEAD[lang]), false);
    await session.close();

    // The count on the grid line after one of its two crossings was drawn
    // by hand: one crossing is needed and one place is open, not two.
    const line = await session.open("counting.html", { lang });
    await apply(line, 4);
    await line.drag([cell(0, 0), cell(0, 1)]);
    await line.press("#hint");
    seen = await shown(line);
    assert.ok(seen.note.endsWith(PLACES_NOTE[lang]));
    assert.deepEqual([seen.ghosts, cautions(seen)], [[v(7, 0)], [AHEAD[lang]]]);
    await session.close();

    // A note that quotes no number of the board needs no such line,
    // however far ahead the board is: a step without a count, and the count
    // of nought with one of its x marks set by hand.
    const plain = await session.open("counting.html", { lang });
    await plain.drag([cell(0, 6), cell(0, 7)]);
    await plain.press("#hint");
    seen = await shown(plain);
    assert.deepEqual([seen.ghosts, cautions(seen)], [[h(0, 7)], []]);
    await plain.press("#hint");
    await apply(plain, 2);
    await plain.tap(v(3, 0));
    await plain.press("#hint");
    seen = await shown(plain);
    assert.ok(seen.note.endsWith(NOUGHT_NOTE[lang]));
    assert.deepEqual([seen.ghosts.length, cautions(seen)], [5, []]);
    await session.close();
  }
});

check("hints (phone): under a long note the board stays whole in the window, and the note scrolls in a box of its own", async (session) => {
  countingPage(session.env);
  const AGAIN = { ja: "もう一度「ヒント」を押すと盤面に反映します。", en: "Press Hint again to put it on the board." };
  /** Where board, message and note stand in the window, and what the note box holds. */
  const look = (board) =>
    board.page.evaluate(() => {
      const box = (node) => node.getBoundingClientRect();
      const say = document.querySelector("#message .say");
      const more = document.querySelector("#message .more");
      return {
        height: window.innerHeight,
        board: [box(document.getElementById("board")).top, box(document.getElementById("board")).bottom],
        message: [box(document.getElementById("message")).top, box(document.getElementById("message")).bottom],
        say: [box(say).top, box(say).bottom],
        shown: say.clientHeight,
        whole: say.scrollHeight,
        line: parseFloat(getComputedStyle(say).lineHeight),
        cue: getComputedStyle(more).display !== "none",
        subs: [...document.querySelectorAll("#message > .sub")].map((node) => node.textContent),
      };
    });
  for (const [height, lang] of [[664, "ja"], [664, "en"], [600, "ja"], [600, "en"]]) {
    const board = await session.open("counting.html", { device: "phone", viewport: { width: 390, height }, lang });
    // A hint without a note keeps the line that tells to press again.
    await board.press("#hint");
    assert.ok((await look(board)).subs.includes(AGAIN[lang]));
    await board.press("#hint");
    await board.press("#hint");
    await board.press("#hint");
    await board.press("#hint");
    const seen = await look(board);
    const where = `${lang}, a window of ${height} px: ${JSON.stringify(seen)}`;
    assert.ok((await board.text("#message .say")).endsWith(LONG_NOTE[lang]), where);
    // The board with the numbers above it, the buttons and the message are all in the window.
    assert.ok(seen.board[0] >= -0.5 && seen.message[1] <= seen.height + 0.5, where);
    // The line that tells to press again has gone; the legend of the shades stays.
    assert.ok(!seen.subs.includes(AGAIN[lang]) && seen.subs.length === 1, where);
    if (seen.whole > seen.shown + 1) {
      // The note stands in a box of whole lines, with the cue that there is more.
      assert.ok(Math.abs(seen.shown / seen.line - Math.round(seen.shown / seen.line)) < 0.05 && seen.shown >= 3 * seen.line, where);
      assert.ok(seen.cue, where);
      await board.page.evaluate(() => {
        const say = document.querySelector("#message .say");
        say.scrollTop = say.scrollHeight;
      });
      await board.page.waitForFunction(() => !document.querySelector("#message .say").classList.contains("cut"));
      if (height === 600 && lang === "ja") await board.shot("hints-phone-long-note-scrolled");
    } else assert.ok(!seen.cue, where);
    // In the lower window the note has to give way.
    if (height === 600) assert.ok(seen.whole > seen.shown + 1, where);
    if (height === 664) await board.shot(`hints-phone-long-note-${lang}`);
    await session.close();
  }
});
