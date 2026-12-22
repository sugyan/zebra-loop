// What the board shows before anything is drawn: every clue kind, on both
// board sizes, on a desktop screen and on a phone, and the page around it.

import assert from "node:assert/strict";
import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { buildPage } from "../build.mjs";
import { SEG, check } from "./harness.mjs";
import * as M from "./model.mjs";

const byId = (doc, id) => doc.samples.find((sample) => sample.id === id);
const sorted = (list) => [...list].sort((a, b) => a - b);

/** Geometry and text of everything that belongs to a clue, plus the page around it. */
function readBoard(board) {
  return board.page.evaluate(() => {
    const svg = document.getElementById("board");
    const box = (node) => {
      const r = node.getBoundingClientRect();
      return { left: r.left, top: r.top, right: r.right, bottom: r.bottom, width: r.width, height: r.height };
    };
    const clues = {};
    for (const node of svg.querySelectorAll("[data-clue]")) {
      const label = node.tagName === "text" ? node : node.querySelector("text");
      const entry = {
        classes: node.getAttribute("class").split(/\s+/),
        box: box(node),
        text: label ? label.textContent : null,
        font: label ? parseFloat(getComputedStyle(label).fontSize) : null,
      };
      const key = node.getAttribute("data-clue");
      (clues[key] = clues[key] || []).push(entry);
    }
    const count = (selector) => svg.querySelectorAll(selector).length;
    return {
      svg: box(svg),
      clues,
      blocked: count("#l-blocked rect.blocked"),
      gridLines: count("#l-grid line.grid"),
      frames: count("#l-frame rect.frame"),
      clockwise: count("#l-frame path.cw"),
      lakeCells: count('#l-bg rect[fill^="url(#lake-"]'),
      flowToggle: document.getElementById("t-flow").offsetParent !== null,
      innerWidth: window.innerWidth,
      innerHeight: window.innerHeight,
      scrollWidth: document.documentElement.scrollWidth,
      scrollHeight: document.documentElement.scrollHeight,
    };
  });
}

check("page: the id arithmetic of the page agrees with the model", async (session) => {
  const board = await session.open("demo.html");
  const sizes = [2, 3, 6, 10, 16];
  const tables = await board.page.evaluate(
    (list) =>
      list.map((n) => {
        const g = window.loopPlayer.grid(n);
        const range = (count) => Array.from({ length: count }, (_, i) => i);
        return {
          counts: [g.nCells, g.nSides, g.nVSides, g.nPoints],
          sides: range(g.nSides).map((s) => [g.sideA[s], g.sideB[s], g.sideP[s], g.sideQ[s], g.sideRight[s], g.sideLeft(s), g.isV(s)]),
          cells: range(g.nCells).map((c) => [g.cellSides[c], g.cellNb[c]]),
          points: range(g.nPoints).map((p) => [g.pointSides(p), g.isBorderPoint(p)]),
          lines: [true, false].map((vertical) => range(n - 1).map((i) => g.lineSides(vertical, i + 1))),
        };
      }),
    sizes,
  );
  const orNone = (value) => (value === null ? -1 : value);
  sizes.forEach((n, k) => {
    const g = new M.Grid(n);
    const range = (count) => Array.from({ length: count }, (_, i) => i);
    assert.deepEqual(tables[k], {
      counts: [g.nCells, g.nSides, g.nVSides, g.nPoints],
      sides: range(g.nSides).map((s) => [...g.sideCells(s), ...g.sidePoints(s), g.sideRightPoint(s), g.sideLeftPoint(s), g.isVSide(s)]),
      cells: range(g.nCells).map((c) => [M.DIRS.map((d) => orNone(g.cellSide(c, d))), M.DIRS.map((d) => orNone(g.neighbor(c, d)))]),
      points: range(g.nPoints).map((p) => [g.pointSides(p).map(orNone), g.isBorderPoint(p)]),
      lines: [true, false].map((vertical) => range(n - 1).map((i) => g.lineSides(vertical, i + 1))),
    }, `board size ${n}`);
  });
});

check("page: the window for the checks hands out copies, and says where the board is in viewport coordinates", async (session) => {
  const board = await session.open("fixtures.html", { device: "phone", sample: "fx-open" });
  const page = board.page;
  await board.sync();
  const g = board.grid;

  // Two lines far apart, one across and one down. The middle of each lies
  // halfway between the centres of its two cells, as the view gives them.
  const sides = [g.vSide(0, 0), g.hSide(8, 9)];
  for (const side of sides) await board.drag(g.sideCells(side));
  const read = () =>
    page.evaluate((list) => {
      const middles = list.map((side) => {
        const box = document.querySelector(`#l-loop line.seg[data-side="${side}"]`).getBoundingClientRect();
        return [box.left + box.width / 2, box.top + box.height / 2];
      });
      return { view: window.loopPlayer.view(), middles, scrolled: window.scrollY };
    }, sides);
  const agree = ({ view, middles }, what) => {
    sides.forEach((side, k) => {
      const centres = g.sideCells(side).map((cell) => {
        const [r, c] = g.cellRC(cell);
        return [view.left + (c + 0.5) * view.cell, view.top + (r + 0.5) * view.cell];
      });
      for (const axis of [0, 1]) {
        const want = (centres[0][axis] + centres[1][axis]) / 2;
        assert.ok(Math.abs(middles[k][axis] - want) < 0.6, `${what}: the line on side ${side} is at ${middles[k]}, the view puts it at ${want} on axis ${axis}`);
      }
    });
  };
  await page.evaluate(() => window.scrollTo(0, 0));
  const top = await read();
  agree(top, "at the top of the page");
  assert.equal(top.view.n, 10);

  // Scrolled, the board is elsewhere in the window and the view says so: its
  // numbers are those of a pointer event (clientX, clientY), not places on the page.
  await page.evaluate(() => window.scrollTo(0, 90));
  const moved = await read();
  assert.ok(moved.scrolled > 40, `the page scrolled by ${moved.scrolled} px only`);
  assert.ok(Math.abs(moved.view.top - (top.view.top - moved.scrolled)) < 0.6, `top went from ${top.view.top} to ${moved.view.top} for ${moved.scrolled} px of scrolling`);
  assert.ok(Math.abs(moved.view.left - top.view.left) < 0.6);
  assert.equal(moved.view.cell, top.view.cell);
  agree(moved, "scrolled");

  // Whatever a check does to what it was handed, the page has its own. This
  // on a board with clues, so that every list has something in it.
  await board.choose("fx-counting");
  const small = board.grid;
  await board.drag([small.cell(0, 0), small.cell(0, 1)]);
  const marks = await board.marks();
  const [before, after] = await page.evaluate(() => {
    const api = window.loopPlayer;
    const all = () => JSON.stringify([api.marks(), api.given(), api.derived(), api.chains(), { ...api.run(), elapsed: 0 }, api.view(), api.sample(), api.samples(), api.variants()]);
    const was = all();
    const derived = api.derived();
    const chains = api.chains();
    // The bookkeeping is lists, and one answer: whether the lines are the loop.
    const lists = Object.values(derived).filter(Array.isArray);
    if (lists.length !== Object.keys(derived).length - 1 || typeof derived.loop !== "boolean") throw new Error("derived() holds something else than lists and `loop`");
    derived.loop = !derived.loop;
    for (const list of [api.marks(), api.given(), ...lists, chains.of, chains.colour, chains.colours, api.samples()]) list.fill(7);
    for (const variant of api.variants()) variant.samples.length = 0;
    Object.assign(api.run(), { finished: "solved", hints: 99 });
    Object.assign(api.view(), { left: -1, cell: 1 });
    return [was, all()];
  });
  assert.equal(after, before);
  assert.deepEqual(await board.marks(), marks);
  await board.drag([small.cell(0, 1), small.cell(0, 2)]);
  assert.deepEqual(await board.sides(SEG), [small.vSide(0, 0), small.vSide(0, 1)]);
});

const CLASS_OF = { wall: "wall", post: "post", "one-way": "ledge", arrow: "arrow", "line-count": "lc", lake: "lake" };

for (const device of ["desktop", "phone"]) {
  check(`render (${device}): every clue of every demo sample is on the board and legible`, async (session) => {
    const board = await session.open("demo.html", { device });
    for (const sample of session.env.demo.samples) {
      await board.choose(sample.id);
      const { n, blocked, clues } = sample.puzzle;
      const where = `${sample.id} on ${device}`;
      const seen = await readBoard(board);
      const view = board.view;
      const given = M.givenSides(n, blocked, clues);

      assert.equal(seen.blocked, blocked.filter(Boolean).length, `${where}: blocked cells`);
      assert.equal(seen.gridLines, 2 * (n - 1), `${where}: grid lines`);
      assert.equal(seen.frames, 1, `${where}: frame`);
      assert.equal(Object.keys(seen.clues).length, clues.length, `${where}: clues with something to show`);

      clues.forEach((clue, i) => {
        const nodes = seen.clues[i] || [];
        const what = `${where}: clue ${i} (${clue.kind})`;
        if (clue.kind === "count") {
          // A dashed bar and its number.
          assert.equal(nodes.length, 2, what);
          const number = nodes.find((node) => node.classes.includes("count-n"));
          assert.ok(nodes.some((node) => node.classes.includes("count")) && number, what);
          assert.equal(number.text, String(clue.n), what);
          assert.ok(number.font >= 10, `${what}: number of ${number.font} px`);
        } else if (clue.kind === "line-count") {
          // Its grid line, and its number in the margin.
          assert.deepEqual(nodes.map((node) => node.classes.includes("lc")), [false, true], what);
          assert.ok(nodes[0].classes.includes("grid") && nodes[0].classes.includes("numbered"), `${what}: drawn as ${nodes[0].classes}`);
        } else {
          assert.equal(nodes.length, 1, what);
          assert.ok(nodes[0].classes.includes(CLASS_OF[clue.kind]), `${what}: drawn as ${nodes[0].classes}`);
        }
        if (clue.kind === "post") {
          assert.equal(nodes[0].text, String(clue.n), what);
          assert.ok(nodes[0].font >= 9, `${what}: number of ${nodes[0].font} px`);
          assert.ok(nodes[0].box.width >= 10, `${what}: disc of ${nodes[0].box.width} px`);
        }
        if (clue.kind === "line-count") {
          // The number alone, until a line crosses: the tally starts with
          // the given segments that cross the line.
          const start = board.grid.lineSides(clue.vertical, clue.index).filter((side) => given.includes(side)).length;
          assert.equal(nodes[1].text, start ? `${start}/${clue.n}` : String(clue.n), what);
          assert.ok(nodes[1].font >= 11, `${what}: number of ${nodes[1].font} px`);
        }
        if (clue.kind === "arrow") {
          assert.ok(Math.max(nodes[0].box.width, nodes[0].box.height) >= 10, `${what}: arrow too small`);
        }
        // Nothing is cut off at the edge of the drawing.
        for (const node of nodes) {
          assert.ok(
            node.box.left >= seen.svg.left - 1 &&
              node.box.top >= seen.svg.top - 1 &&
              node.box.right <= seen.svg.right + 1 &&
              node.box.bottom <= seen.svg.bottom + 1,
            `${what}: outside the drawing`,
          );
        }
      });
      assert.equal(seen.lakeCells, clues.filter((c) => c.kind === "lake").reduce((k, c) => k + c.cells.length, 0), `${where}: tinted cells`);

      // The clockwise reminder and the flow toggle come with one-way sides and arrows only.
      const directed = clues.some((c) => c.kind === "one-way" || c.kind === "arrow");
      assert.equal(seen.clockwise, directed ? 4 : 0, `${where}: clockwise arrows, one for each side of the frame`);
      assert.equal(seen.flowToggle, directed, `${where}: flow toggle`);

      // A post disc stays clear of the loop, which passes half a cell away.
      assert.ok(view.post + view.loop / 2 <= view.cell / 2 - 1, `${where}: posts would touch the loop`);

      // The board fits the screen and uses it.
      assert.ok(seen.scrollWidth <= seen.innerWidth, `${where}: the page scrolls sideways`);
      assert.ok(seen.svg.left >= -0.5 && seen.svg.right <= seen.innerWidth + 0.5, `${where}: the board leaves the screen`);
      if (device === "phone") {
        assert.ok(seen.svg.width >= seen.innerWidth - n, `${where}: the board is only ${seen.svg.width} px wide`);
        assert.ok(view.cell >= 30, `${where}: cells of ${view.cell} px`);
      } else {
        assert.ok(n * view.cell <= 640.5, `${where}: the board is ${n * view.cell} px wide`);
        assert.ok(view.cell >= 40, `${where}: cells of ${view.cell} px`);
      }
      await board.shot(`${device}-${sample.id}`);
    }
  });
}

for (const device of ["phone", "desktop"]) {
  check(`render (${device}): one clockwise arrow along the middle of each side of the frame, clear between frame and edge`, async (session) => {
    const board = await session.open("demo.html", { device });
    for (const id of ["demo-one-way-6", "demo-one-way-10", "demo-arrows-6", "demo-mixed-10"]) {
      await board.choose(id);
      const where = `${id} on ${device}`;
      const { n, cell, left, top } = board.view;
      const seen = await board.page.evaluate(() => {
        const svg = document.getElementById("board");
        const r = svg.getBoundingClientRect();
        const box = (node) => {
          const b = node.getBoundingClientRect();
          return { left: b.left, top: b.top, right: b.right, bottom: b.bottom };
        };
        return {
          svg: box(svg),
          screen: window.innerWidth,
          page: getComputedStyle(document.body).backgroundColor,
          frame: parseFloat(getComputedStyle(svg.querySelector("#l-frame rect.frame")).strokeWidth),
          labels: [...svg.querySelectorAll("#l-labels text.lc")].map(box),
          arrows: [...svg.querySelectorAll("#l-frame path.cw")].map((node) => {
            // "M tail L tip M wing L tip L wing", in the coordinates of the drawing.
            const points = node.getAttribute("d").match(/-?[\d.]+ -?[\d.]+/g).map((pair) => pair.split(" ").map(Number));
            const style = getComputedStyle(node);
            return {
              points: points.map(([x, y]) => [x + r.left, y + r.top]),
              stroke: style.stroke,
              width: parseFloat(style.strokeWidth),
            };
          }),
        };
      });
      // One for each side of the frame, and no more: arrows over single
      // columns and rows read like clues for those.
      assert.equal(seen.arrows.length, 4, where);
      const size = n * cell;
      const sides = { top: 0, right: 0, bottom: 0, left: 0 };
      for (const arrow of seen.arrows) {
        const [tail, tip, wingA, , wingB] = arrow.points;
        const xs = arrow.points.map((point) => point[0]);
        const ys = arrow.points.map((point) => point[1]);
        const half = arrow.width / 2;
        const box = { left: Math.min(...xs) - half, right: Math.max(...xs) + half, top: Math.min(...ys) - half, bottom: Math.max(...ys) + half };
        // Which stretch of the frame it runs along, and which way that is clockwise.
        const side = box.bottom <= top ? "top" : box.left >= left + size ? "right" : box.top >= top + size ? "bottom" : box.right <= left ? "left" : "";
        assert.notEqual(side, "", `${where}: an arrow lies on the board`);
        sides[side]++;
        const [dx, dy] = { top: [1, 0], right: [0, 1], bottom: [-1, 0], left: [0, -1] }[side];
        const length = (tip[0] - tail[0]) * dx + (tip[1] - tail[1]) * dy;
        assert.ok(Math.abs((tip[0] - tail[0]) * dy - (tip[1] - tail[1]) * dx) < 0.01, `${where}: an arrow at the ${side} is not parallel to the frame`);
        // It belongs to its side, not to a column or a row: it lies about
        // the middle of the side, is a good deal longer than a cell, and
        // leaves both ends of the side free.
        const along = ((tail[0] + tip[0]) / 2 - left) * Math.abs(dx) + ((tail[1] + tip[1]) / 2 - top) * Math.abs(dy);
        assert.ok(Math.abs(along - size / 2) <= 1, `${where}: the arrow at the ${side} is ${along.toFixed(1)} px along a side of ${size} px`);
        assert.ok(length >= 1.25 * cell && length >= 28, `${where}: an arrow of ${length.toFixed(1)} px at the ${side}, with cells of ${cell} px`);
        assert.ok(length <= 0.75 * size, `${where}: an arrow of ${length.toFixed(1)} px along a side of ${size} px`);
        // An open head at the tip: both wings behind it, one on each side of the shaft.
        const behind = (wing) => (tip[0] - wing[0]) * dx + (tip[1] - wing[1]) * dy;
        const aside = (wing) => (wing[0] - tip[0]) * dy - (wing[1] - tip[1]) * dx;
        assert.ok(behind(wingA) >= 2.5 && behind(wingB) >= 2.5, `${where}: the head of an arrow at the ${side} is ${behind(wingA)} px long`);
        assert.ok(aside(wingA) * aside(wingB) < 0 && Math.abs(aside(wingA) - aside(wingB)) >= 5, `${where}: the head of an arrow at the ${side} is too narrow`);
        assert.ok(arrow.width >= 1.5, `${where}: arrows drawn ${arrow.width} px thick`);
        assert.ok(contrast(arrow.stroke, seen.page) >= 4.5, `${where}: arrows of ${arrow.stroke} on ${seen.page}`);
        // A real margin on both sides: to the frame, and to the edge of the drawing.
        const edge = seen.frame / 2;
        const toFrame = { top: top - edge - box.bottom, right: box.left - (left + size + edge), bottom: box.top - (top + size + edge), left: left - edge - box.right }[side];
        const toEdge = { top: box.top - seen.svg.top, right: seen.svg.right - box.right, bottom: seen.svg.bottom - box.bottom, left: box.left - seen.svg.left }[side];
        assert.ok(toFrame >= 2.5, `${where}: an arrow at the ${side} is ${toFrame.toFixed(1)} px from the frame`);
        assert.ok(toEdge >= 3.5, `${where}: an arrow at the ${side} is ${toEdge.toFixed(1)} px from the edge of the drawing`);
        assert.ok(box.left >= 4 && box.right <= seen.screen - 4, `${where}: an arrow at the ${side} touches the edge of the screen`);
        // It keeps off the line counts in the margin.
        for (const label of seen.labels) {
          const apart = box.right <= label.left || label.right <= box.left || box.bottom <= label.top || label.bottom <= box.top;
          assert.ok(apart, `${where}: an arrow at the ${side} runs into a line count`);
        }
      }
      assert.deepEqual(sides, { top: 1, right: 1, bottom: 1, left: 1 }, where);
      await board.shot(`${device}-frame-arrows-${id}`);
    }
  });
}

/** [[x, y], [x, y], [x, y]] per tooth: the two base corners, then the tip. */
function teeth(d) {
  return d
    .split("M")
    .slice(1)
    .map((tooth) =>
      tooth
        .replace("Z", "")
        .split("L")
        .map((pair) => pair.trim().split(/\s+/).map(Number)),
    );
}

function luminance(rgb) {
  const [r, g, b] = rgb.match(/[\d.]+/g).map(Number);
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

/** The contrast ratio of two colours given as "rgb(r, g, b)". */
function contrast(a, b) {
  const relative = (rgb) => {
    const [r, g, bl] = rgb.match(/[\d.]+/g).map((part) => {
      const c = Number(part) / 255;
      return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
    });
    return 0.2126 * r + 0.7152 * g + 0.0722 * bl;
  };
  const [hi, lo] = [relative(a), relative(b)].sort((x, y) => y - x);
  return (hi + 0.05) / (lo + 0.05);
}

check("render: a ledge has its teeth on the downstream face and is lighter than a wall", async (session) => {
  const board = await session.open("fixtures.html", { sample: "fx-one-way" });
  const sample = byId(session.env.fixtures, "fx-one-way");
  await board.sync();
  const g = board.grid;
  const ledges = await board.page.$$eval("#l-bars g.ledge", (nodes) =>
    nodes.map((node) => ({ clue: Number(node.dataset.clue), d: node.querySelector("path").getAttribute("d") })),
  );
  assert.equal(ledges.length, 5);
  for (const ledge of ledges) {
    const clue = sample.puzzle.clues[ledge.clue];
    const axis = g.isVSide(clue.side) ? 0 : 1; // the coordinate across the side
    const list = teeth(ledge.d);
    assert.ok(list.length >= 3, `clue ${ledge.clue}: ${list.length} teeth`);
    for (const [a, b, tip] of list) {
      assert.equal(a[axis], b[axis], `clue ${ledge.clue}: the base of a tooth is not on the side`);
      const height = (tip[axis] - a[axis]) * (clue.forward ? 1 : -1);
      assert.ok(height >= 3, `clue ${ledge.clue}: a tooth points upstream or is too small (${height} px)`);
      assert.ok(height <= board.view.cell * 0.25, `clue ${ledge.clue}: a tooth reaches too far into the cell`);
    }
  }
  await board.shot("ledges-fixture");

  // Next to walls: thinner and lighter.
  await session.close();
  const demo = await session.open("demo.html", { sample: "demo-one-way-6" });
  const look = await demo.page.evaluate(() => {
    const style = (selector) => {
      const node = document.querySelector(selector);
      const css = getComputedStyle(node);
      return { stroke: css.stroke, width: parseFloat(css.strokeWidth) };
    };
    return { wall: style("#l-bars line.wall"), ledge: style("#l-bars g.ledge line"), tooth: getComputedStyle(document.querySelector("#l-bars g.ledge path")).fill };
  });
  assert.ok(look.ledge.width <= look.wall.width * 0.6, `ledge ${look.ledge.width} px, wall ${look.wall.width} px`);
  assert.ok(luminance(look.ledge.stroke) >= luminance(look.wall.stroke) + 40, `ledge ${look.ledge.stroke}, wall ${look.wall.stroke}`);
  assert.equal(look.tooth, look.ledge.stroke);
});

for (const device of ["desktop", "phone"]) {
  check(`render (${device}): line counts sit in the margin, centred on their grid line`, async (session) => {
    const board = await session.open("demo.html", { device });
    for (const id of ["demo-line-counts-6", "demo-line-counts-10", "demo-mixed-10"]) {
      await board.choose(id);
      const seen = await readBoard(board);
      const { left, top, cell } = board.view;
      const labels = { true: [], false: [] };
      byId(session.env.demo, id).puzzle.clues.forEach((clue, i) => {
        if (clue.kind !== "line-count") return;
        const { box } = seen.clues[i].find((node) => node.classes.includes("lc"));
        const what = `${id} on ${device}: line count ${i}`;
        if (clue.vertical) {
          assert.ok(Math.abs((box.left + box.right) / 2 - (left + clue.index * cell)) <= 1.5, `${what} is off its line`);
          assert.ok(box.bottom <= top + 1, `${what} is not above the board`);
        } else {
          assert.ok(Math.abs((box.top + box.bottom) / 2 - (top + clue.index * cell)) <= 3, `${what} is off its line`);
          assert.ok(box.right <= left, `${what} is not left of the board`);
        }
        labels[clue.vertical].push(box);
      });
      // Neighbouring labels keep apart.
      labels.true.sort((a, b) => a.left - b.left);
      for (let k = 1; k < labels.true.length; k++) {
        assert.ok(labels.true[k - 1].right + 2 <= labels.true[k].left, `${id} on ${device}: labels above the board collide`);
      }
      labels.false.sort((a, b) => a.top - b.top);
      for (let k = 1; k < labels.false.length; k++) {
        assert.ok(labels.false[k - 1].bottom <= labels.false[k].top + 0.5, `${id} on ${device}: labels left of the board collide`);
      }
    }
  });
}

const WARNING = "rgb(215, 48, 31)";

/**
 * The line counts of the board on the page, by clue: the label in the margin
 * (its text and box), the tick that joins it to its grid line, and that grid
 * line (their ends as [left, top, right, bottom], and how the line is
 * drawn); with them how a grid line without a number is drawn, if there is
 * one. All in the coordinates of the window.
 */
function lineCounts(board) {
  return board.page.evaluate(() => {
    const svg = document.getElementById("board");
    const ends = (node) => {
      const to = node.getScreenCTM();
      const at = (x, y) => new DOMPoint(Number(node.getAttribute(x)), Number(node.getAttribute(y))).matrixTransform(to);
      const [p, q] = [at("x1", "y1"), at("x2", "y2")];
      return [Math.min(p.x, q.x), Math.min(p.y, q.y), Math.max(p.x, q.x), Math.max(p.y, q.y)];
    };
    const look = (node) => {
      const css = getComputedStyle(node);
      return { stroke: css.stroke, width: parseFloat(css.strokeWidth), classes: [...node.classList] };
    };
    const plain = svg.querySelector("#l-grid line.grid:not(.numbered)");
    const out = { plain: plain ? look(plain) : null, ticks: [...svg.querySelectorAll("#l-frame line.tick")].map(ends), counts: {} };
    for (const node of svg.querySelectorAll("#l-labels text.lc")) {
      const box = node.getBoundingClientRect();
      const line = svg.querySelector(`#l-grid line.numbered[data-clue="${node.dataset.clue}"]`);
      out.counts[node.dataset.clue] = {
        text: node.textContent,
        classes: [...node.classList],
        box: { left: box.left, top: box.top, right: box.right, bottom: box.bottom },
        line: line ? { ends: ends(line), ...look(line) } : null,
      };
    }
    return out;
  });
}

for (const device of ["desktop", "phone"]) {
  check(`render (${device}): a line count is its number alone, at the end of a tick, on a grid line that is drawn stronger`, async (session) => {
    const near = (a, b, tolerance = 1) => Math.abs(a - b) <= tolerance;
    for (const [file, id] of [["demo.html", "demo-line-counts-6"], ["demo.html", "demo-mixed-10"], ["fixtures.html", "fx-counting"], ["fixtures.html", "fx-wide"]]) {
      const board = await session.open(file, { device, sample: id });
      await board.sync();
      const { n, blocked, clues } = byId(file === "demo.html" ? session.env.demo : session.env.fixtures, id).puzzle;
      const given = M.givenSides(n, blocked, clues);
      const directed = clues.some((clue) => clue.kind === "one-way" || clue.kind === "arrow");
      const { left, top, cell } = board.view;
      const size = n * cell;
      const seen = await lineCounts(board);
      const numbered = clues.filter((clue) => clue.kind === "line-count");
      // Where the numbers above the board end: one row of them, or two.
      seen.rows = sorted([...new Set(clues.flatMap((clue, i) => (clue.kind === "line-count" && clue.vertical ? [Math.round(seen.counts[i].box.bottom)] : [])))]);
      assert.equal(seen.rows.length, id === "fx-wide" ? 2 : 1, `${id} on ${device}: rows of numbers above the board`);
      assert.deepEqual([seen.ticks.length, Object.keys(seen.counts).length], [numbered.length, numbered.length], id);
      clues.forEach((clue, i) => {
        if (clue.kind !== "line-count") return;
        const what = `${id} on ${device}: line count ${i}`;
        const { text, box, line } = seen.counts[i];
        // The number alone: no line of the player crosses yet.
        const start = board.grid.lineSides(clue.vertical, clue.index).filter((side) => given.includes(side)).length;
        assert.equal(text, start ? `${start}/${clue.n}` : String(clue.n), what);
        // Its grid line runs from frame to frame and is stronger than a line without a number.
        const at = (clue.vertical ? left : top) + clue.index * cell;
        const want = clue.vertical ? [at, top, at, top + size] : [left, at, left + size, at];
        assert.ok(line && line.ends.every((value, k) => near(value, want[k])), `${what}: its grid line runs ${line && line.ends}`);
        if (seen.plain) {
          assert.ok(line.width > seen.plain.width, `${what}: its grid line is ${line.width} px wide, others ${seen.plain.width}`);
          assert.ok(luminance(line.stroke) <= luminance(seen.plain.stroke) - 25, `${what}: its grid line is ${line.stroke}, others ${seen.plain.stroke}`);
        }
        // The tick lies on that grid line and starts at the frame.
        const tick = seen.ticks.find((one) => (clue.vertical ? near(one[0], at) && near(one[2], at) && near(one[3], top) : near(one[1], at) && near(one[3], at) && near(one[2], left)));
        assert.ok(tick, `${what}: no tick on its grid line`);
        const length = clue.vertical ? tick[3] - tick[1] : tick[2] - tick[0];
        assert.ok(length >= 3, `${what}: a tick of ${length.toFixed(1)} px`);
        // Where the clockwise arrows stand in the margin, the tick ends
        // before them. Elsewhere it is about a quarter of a cell long and
        // ends just before the number; up to a number on the second row
        // above the board it is longer by that row.
        if (directed) return;
        const gap = clue.vertical ? tick[1] - box.bottom : tick[0] - box.right;
        assert.ok(gap >= -4 && gap <= 6, `${what}: the tick ends ${gap.toFixed(1)} px from the number`);
        const lifted = clue.vertical && seen.rows.length === 2 && near(box.bottom, seen.rows[0], 1);
        const base = lifted ? length - (seen.rows[1] - seen.rows[0]) : length;
        assert.ok(near(base, cell / 4, Math.max(2, cell * 0.06)), `${what}: a tick of ${length.toFixed(1)} px beside cells of ${cell} px`);
      });
      if (id === "demo-mixed-10") assert.ok(seen.plain, "the board of this case has no grid line without a number");
      if (id === "fx-wide") await board.shot(`${device}-line-count-ticks-wide`);
      await session.close();
    }
  });
}

check("render: the tally of a line count shows from its first crossing, and a grid line that cannot have its number any more is red from end to end", async (session) => {
  const board = await session.open("fixtures.html", { sample: "fx-counting" });
  await board.sync();
  const g = board.grid;
  const { left, top, cell } = board.view;
  const [LINE_V, LINE_H] = [1, 2];
  const read = async () => {
    const { counts } = await lineCounts(board);
    return [LINE_V, LINE_H].map((clue) => ({ text: counts[clue].text, bad: counts[clue].classes.includes("bad"), line: counts[clue].line }));
  };
  const draw = (a, b) => board.drag([g.cell(...a), g.cell(...b)]);
  let [vertical, horizontal] = await read();
  const calm = vertical.line;
  assert.deepEqual([vertical.text, horizontal.text, vertical.bad, calm.classes.includes("bad")], ["2", "4", false, false]);
  // The first crossing brings the tally, the second fills the number.
  await draw([2, 1], [2, 2]);
  assert.deepEqual((await read()).map((one) => one.text), ["1/2", "4"]);
  await draw([3, 1], [3, 2]);
  [vertical] = await read();
  assert.deepEqual([vertical.text, vertical.bad, vertical.line.stroke, vertical.line.width], ["2/2", false, calm.stroke, calm.width]);
  // A third crossing is one too many: the number is red, and so is its
  // grid line, along the whole board.
  await draw([0, 1], [0, 2]);
  [vertical, horizontal] = await read();
  assert.deepEqual([vertical.text, vertical.bad, horizontal.bad], ["3/2", true, false]);
  assert.ok(vertical.line.classes.includes("bad") && vertical.line.stroke === WARNING, `the grid line is ${vertical.line.stroke}`);
  assert.ok(vertical.line.width > calm.width, `the red grid line is ${vertical.line.width} px wide`);
  const x = left + 2 * cell;
  assert.ok([x, top, x, top + 4 * cell].every((value, k) => Math.abs(vertical.line.ends[k] - value) <= 1), `the red line runs ${vertical.line.ends}`);
  assert.notEqual(horizontal.line.stroke, WARNING);
  await board.shot("line-count-red-line");
  // Taken back, the line is as it was.
  await board.press("#undo");
  [vertical] = await read();
  assert.deepEqual([vertical.text, vertical.line.stroke, vertical.line.classes.includes("bad")], ["2/2", calm.stroke, false]);
  // A grid line that can no longer be crossed often enough is red as
  // well, and its number stands alone while nothing crosses.
  await board.press("#reset");
  for (const side of [g.vSide(0, 1), g.vSide(2, 1), g.vSide(3, 1)]) await board.tap(side);
  [vertical] = await read();
  assert.deepEqual([vertical.text, vertical.bad, vertical.line.stroke], ["2", true, WARNING]);
});

for (const device of ["desktop", "phone"]) {
  check(`render (${device}): one line under the board says how to read a line count`, async (session) => {
    const board = await session.open("demo.html", { device, sample: "demo-line-counts-6" });
    const page = board.page;
    const note = page.locator("#board-note");
    const placed = async (where) => {
      const [svg, box] = [await page.locator("#board").boundingBox(), await note.boundingBox()];
      assert.ok(box.y >= svg.y + svg.height - 1 && box.y <= svg.y + svg.height + 12, `${where}: the note is not directly under the board`);
      assert.ok(box.x >= 0 && box.x + box.width <= page.viewportSize().width, `${where}: the note leaves the screen`);
      assert.ok(box.height <= 24, `${where}: the note takes ${box.height} px, more than one line`);
      // It reads like the labels in the margin: a small tally, a bold target.
      const look = await note.evaluate((node) => {
        const size = (selector) => parseFloat(getComputedStyle(node.querySelector(selector)).fontSize);
        return { tally: size(".t"), target: size(".n"), weight: getComputedStyle(node.querySelector(".n")).fontWeight };
      });
      assert.ok(look.tally < look.target && Number(look.weight) >= 600, `${where}: ${JSON.stringify(look)}`);
    };

    assert.equal((await note.textContent()).trim(), "2/4 ＝ 4回のうち、いま2回");
    await placed("demo-line-counts-6");
    await board.shot(`${device}-line-count-note`);
    await board.press('#lang button[data-lang="en"]');
    assert.equal((await note.textContent()).trim(), "2/4 = two of four crossings drawn");
    await placed("demo-line-counts-6 in English");

    // Every puzzle with a line count has the note, and no other puzzle.
    for (const sample of session.env.demo.samples) {
      await board.choose(sample.id);
      const wanted = sample.puzzle.clues.some((clue) => clue.kind === "line-count");
      assert.equal(await note.isVisible(), wanted, sample.id);
      if (wanted) await placed(sample.id);
    }
  });
}

for (const device of ["desktop", "phone"]) {
  check(`render (${device}): crowded line counts above the board alternate between two rows`, async (session) => {
    const board = await session.open("fixtures.html", { device, sample: "fx-wide" });
    const { clues } = byId(session.env.fixtures, "fx-wide").puzzle;
    for (const stage of ["empty", "complete"]) {
      if (stage === "complete") {
        // The tallies are at their widest once every line is drawn.
        await board.press("#solution");
        await board.press("#confirm-yes");
      }
      await board.sync();
      const seen = await readBoard(board);
      const { left, top, cell } = board.view;
      const above = [];
      clues.forEach((clue, i) => {
        if (clue.kind !== "line-count" || !clue.vertical) return;
        const { box, font, text } = seen.clues[i].find((node) => node.classes.includes("lc"));
        const what = `${stage} board on ${device}: the label of line ${clue.index}`;
        assert.equal(text, stage === "complete" ? `${clue.n}/${clue.n}` : String(clue.n), what);
        assert.ok(Math.abs((box.left + box.right) / 2 - (left + clue.index * cell)) <= 1.5, `${what} is off its line`);
        assert.ok(box.bottom <= top + 1, `${what} is not above the board`);
        assert.ok(box.top >= seen.svg.top - 1 && box.left >= seen.svg.left - 1 && box.right <= seen.svg.right + 1, `${what} is cut off`);
        above.push({ ...box, font, index: clue.index });
      });
      assert.equal(new Set(above.map((label) => Math.round(label.bottom))).size, 2, `${stage} board on ${device}: rows of labels`);
      for (const a of above) {
        for (const b of above) {
          if (a.index >= b.index) continue;
          const what = `${stage} board on ${device}: the labels of lines ${a.index} and ${b.index}`;
          if (Math.abs(a.bottom - b.bottom) < 1) {
            assert.ok(a.right + 2 <= b.left, `${what} collide`);
          } else {
            // Digits are about 0.7 em tall.
            assert.ok(Math.abs(a.bottom - b.bottom) >= 0.8 * a.font, `${what} are too close`);
          }
        }
      }
      assert.ok(seen.scrollWidth <= seen.innerWidth, `${stage} board on ${device}: the page scrolls sideways`);
      await board.shot(`${device}-fx-wide-${stage}`);
    }
  });
}

check("render: an arrow is a given piece of the loop from its cell to the next, with a head", async (session) => {
  for (const [file, id, device] of [
    ["fixtures.html", "fx-arrows", "desktop"],
    ["demo.html", "demo-arrows-10", "phone"],
  ]) {
    const board = await session.open(file, { sample: id, device });
    await board.sync();
    const g = board.grid;
    const doc = file === "demo.html" ? session.env.demo : session.env.fixtures;
    const { cell, loop } = board.view;
    const arrows = await board.page.$$eval("#l-arrows g.arrow", (nodes) =>
      nodes.map((node) => {
        const box = (child) => {
          const r = node.querySelector(child).getBoundingClientRect();
          return { left: r.left, top: r.top, right: r.right, bottom: r.bottom };
        };
        const shaft = getComputedStyle(node.querySelector(".arrow-line"));
        return {
          clue: Number(node.dataset.clue),
          side: Number(node.dataset.side),
          line: box(".arrow-line"),
          head: box(".arrow-head"),
          tip: node.querySelector(".arrow-head").getAttribute("d").match(/^M([-\d.]+) ([-\d.]+)/).slice(1).map(Number),
          colour: shaft.stroke,
          width: parseFloat(shaft.strokeWidth),
          cap: shaft.strokeLinecap,
          headFill: getComputedStyle(node.querySelector(".arrow-head")).fill,
        };
      }),
    );
    const clues = byId(doc, id).puzzle.clues;
    assert.equal(arrows.length, clues.filter((clue) => clue.kind === "arrow").length, id);
    const origin = await board.page.evaluate(() => {
      const r = document.getElementById("board").getBoundingClientRect();
      return [r.left, r.top];
    });
    const near = (a, b, slack = 1) => Math.abs(a - b) <= slack;
    for (const arrow of arrows) {
      const clue = clues[arrow.clue];
      const what = `${id}: arrow ${arrow.clue}`;
      const [dx, dy] = { N: [0, -1], E: [1, 0], S: [0, 1], W: [-1, 0] }[clue.dir];
      const from = board.center(clue.cell);
      const to = board.center(g.neighbor(clue.cell, clue.dir));
      // The shaft runs from the centre of its cell to the centre of the next, as wide as the loop.
      const mid = [(arrow.line.left + arrow.line.right) / 2, (arrow.line.top + arrow.line.bottom) / 2];
      assert.ok(near(mid[0], (from[0] + to[0]) / 2) && near(mid[1], (from[1] + to[1]) / 2), `${what}: the shaft is not between the two cell centres`);
      const along = dx !== 0 ? arrow.line.right - arrow.line.left : arrow.line.bottom - arrow.line.top;
      assert.ok(along >= cell - 0.5 && along <= cell + loop + 0.5, `${what}: a shaft of ${along} px in cells of ${cell} px`);
      assert.ok(near(arrow.width, loop, 0.1) && arrow.cap === "round", `${what}: shaft ${arrow.width} px wide, loop ${loop} px`);
      // The head sits on the side the arrow crosses, is wider than the shaft and points along it.
      assert.equal(arrow.side, g.cellSide(clue.cell, clue.dir), what);
      const [sx, sy] = board.mid(arrow.side);
      assert.ok(near((arrow.head.left + arrow.head.right) / 2, sx) && near((arrow.head.top + arrow.head.bottom) / 2, sy), `${what}: the head is not on its side`);
      const across = dx !== 0 ? arrow.head.bottom - arrow.head.top : arrow.head.right - arrow.head.left;
      assert.ok(across >= loop * 1.6 && across <= cell * 0.5, `${what}: a head ${across} px wide on a shaft of ${loop} px`);
      const tip = [origin[0] + arrow.tip[0], origin[1] + arrow.tip[1]];
      assert.ok((tip[0] - sx) * dx + (tip[1] - sy) * dy >= loop * 0.6, `${what}: the head does not point ${clue.dir}`);
      assert.equal(arrow.headFill, arrow.colour, what);
    }

    // The arrow is the segment of its side: the side holds a segment before
    // anything is drawn, and the loop layer draws none there.
    const { n, blocked } = byId(doc, id).puzzle;
    const given = M.givenSides(n, blocked, clues);
    assert.deepEqual(sorted(arrows.map((arrow) => arrow.side)), given, id);
    assert.deepEqual(await board.sides(SEG), given, `${id}: the board does not start with the segments of its arrows`);
    assert.deepEqual(await board.page.evaluate(() => window.loopPlayer.given().flatMap((on, side) => (on ? [side] : []))), given, id);
    assert.equal(await board.count("#l-loop line.seg"), 0, `${id}: the loop layer draws the segment of an arrow`);

    // A stroke into the cell of an arrow and on along the arrow draws the one
    // side that was empty. That line is told from the arrow by its colour, and
    // its end lies under the arrow.
    const cycle = M.cycle(n, blocked, byId(doc, id).solution);
    const before = (cell) => cycle[(cycle.indexOf(cell) + cycle.length - 1) % cycle.length];
    const first = clues.find((clue) => clue.kind === "arrow" && !given.includes(g.sideBetween(before(clue.cell), clue.cell)));
    const entry = g.sideBetween(before(first.cell), first.cell);
    await board.drag([before(first.cell), first.cell, g.neighbor(first.cell, first.dir)]);
    assert.deepEqual(await board.sides(SEG), sorted([...given, entry]), id);
    assert.deepEqual(await board.numbers("#l-loop line.seg"), [entry], id);
    const ink = await board.page.$eval("#l-loop line.seg", (node) => getComputedStyle(node).stroke);
    for (const arrow of arrows) assert.notEqual(arrow.colour, ink, `${id}: an arrow has the colour of the player's lines`);
    const stack = await board.stackAt(...board.center(first.cell));
    const [over, under] = [stack.indexOf("arrow-line"), stack.indexOf("seg")];
    assert.ok(over >= 0 && under >= 0 && over < under, `${id}: where a line meets an arrow: ${stack.join(", ")}`);
    const layers = await board.page.$$eval("#board > g", (nodes) => nodes.map((node) => node.id));
    assert.ok(layers.indexOf("l-arrows") > layers.indexOf("l-loop"));
    await board.shot(`${device}-arrows-${id}`);
    await session.close();
  }
});

/** What the page shows for the lakes of a sample: per lake its fill and outline, and the patterns there are. */
async function lakeLooks(board, sample) {
  const lakes = sample.puzzle.clues.flatMap((clue, i) => (clue.kind === "lake" ? [{ clue: i, cells: clue.cells }] : []));
  const seen = await board.page.evaluate(() => ({
    fills: [...document.querySelectorAll('#l-bg rect[fill^="url(#lake-"]')].map((node) => node.getAttribute("fill")),
    outlines: [...document.querySelectorAll("#l-lakes g.lake")].map((node) => {
      const path = node.querySelector("path");
      const r = path.getBoundingClientRect();
      return {
        clue: Number(node.dataset.clue),
        stroke: getComputedStyle(path).stroke,
        width: parseFloat(getComputedStyle(path).strokeWidth),
        box: { left: r.left, top: r.top, right: r.right, bottom: r.bottom },
      };
    }),
    patterns: [...document.querySelectorAll('#board pattern[id^="lake-"]')].map((node) => ({
      id: node.id,
      tint: node.querySelector("rect").getAttribute("fill"),
      drawing: node.innerHTML.replace(/\s+/g, " ").trim(),
    })),
  }));
  // One fill per lake, on each of its cells.
  let at = 0;
  for (const lake of lakes) {
    const own = seen.fills.slice(at, at + lake.cells.length);
    at += lake.cells.length;
    assert.equal(new Set(own).size, 1, `lake ${lake.clue} has cells of different tints`);
    lake.fill = own[0];
    assert.match(lake.fill, /^url\(#lake-\d+\)$/);
    assert.ok(seen.patterns.some((pattern) => lake.fill === `url(#${pattern.id})`), `lake ${lake.clue} is filled with a pattern that is not there`);
    lake.outline = seen.outlines.find((outline) => outline.clue === lake.clue);
  }
  assert.equal(at, seen.fills.length);
  return { lakes, patterns: seen.patterns };
}

/** The smallest number of king's moves between the cells of two lakes: 1 where they touch. */
function lakesApart(g, a, b) {
  let least = Infinity;
  for (const x of a.cells) {
    for (const y of b.cells) {
      const [[xr, xc], [yr, yc]] = [g.cellRC(x), g.cellRC(y)];
      least = Math.min(least, Math.max(Math.abs(xr - yr), Math.abs(xc - yc)));
    }
  }
  return least;
}

check("render: every lake of a board has a look of its own, with an inset outline", async (session) => {
  const board = await session.open("demo.html", { sample: "demo-lakes-10" });
  await board.sync();
  const g = board.grid;
  const { lakes, patterns } = await lakeLooks(board, byId(session.env.demo, "demo-lakes-10"));

  // No two patterns are the same drawing, and there are enough for the nine
  // lakes of the largest boards that `lab samples` writes.
  assert.ok(patterns.length >= 9, `${patterns.length} patterns`);
  assert.equal(new Set(patterns.map((pattern) => pattern.drawing)).size, patterns.length, "two patterns are the same drawing");
  // A look is a tint with a pattern: where two share a tint, the pattern differs anyway.
  const plain = patterns.filter((pattern) => !/<(path|circle)/.test(pattern.drawing));
  assert.equal(new Set(plain.map((pattern) => pattern.tint)).size, plain.length, "two plain tints are the same");

  // Seven lakes, seven looks: fill and outline.
  assert.equal(lakes.length, 7);
  assert.equal(new Set(lakes.map((lake) => lake.fill)).size, lakes.length, "two lakes of the board look the same");
  assert.equal(new Set(lakes.map((lake) => lake.outline.stroke)).size, lakes.length, "two lakes of the board have the same outline");

  // The outline is thin and runs inside the lake's cells.
  for (const lake of lakes) {
    assert.ok(lake.outline.width <= 2.5, `lake ${lake.clue}: outline ${lake.outline.width} px`);
    const rows = lake.cells.map((cell) => g.cellRC(cell)[0]);
    const cols = lake.cells.map((cell) => g.cellRC(cell)[1]);
    const { left, top, cell } = board.view;
    const inset = 1.5;
    assert.ok(
      lake.outline.box.left >= left + Math.min(...cols) * cell + inset &&
        lake.outline.box.top >= top + Math.min(...rows) * cell + inset &&
        lake.outline.box.right <= left + (Math.max(...cols) + 1) * cell - inset &&
        lake.outline.box.bottom <= top + (Math.max(...rows) + 1) * cell - inset,
      `lake ${lake.clue}: the outline is not inset`,
    );
  }
  await board.shot("lakes-demo-10");

  // The other boards with lakes: a look each as well.
  for (const sample of session.env.demo.samples) {
    if (sample.id === "demo-lakes-10" || !sample.puzzle.clues.some((clue) => clue.kind === "lake")) continue;
    await board.choose(sample.id);
    const other = await lakeLooks(board, sample);
    assert.equal(new Set(other.lakes.map((lake) => lake.fill)).size, other.lakes.length, `${sample.id}: two lakes look the same`);
  }
});

check("render: with more lakes than looks, lakes that touch never look the same", async (session) => {
  const board = await session.open("fixtures.html", { device: "phone", sample: "fx-lakes" });
  await board.sync();
  const g = board.grid;
  const { lakes, patterns } = await lakeLooks(board, byId(session.env.fixtures, "fx-lakes"));
  assert.ok(lakes.length > patterns.length, `${lakes.length} lakes for ${patterns.length} patterns`);
  // Every look is in use before one is used twice.
  assert.equal(new Set(lakes.map((lake) => lake.fill)).size, patterns.length);
  assert.equal(new Set(lakes.slice(0, patterns.length).map((lake) => lake.fill)).size, patterns.length);
  // The same look twice: never on lakes that touch, be it at a corner.
  let shared = 0;
  for (const a of lakes) {
    for (const b of lakes) {
      if (a.clue >= b.clue || a.fill !== b.fill) continue;
      shared++;
      assert.equal(a.outline.stroke, b.outline.stroke);
      assert.ok(lakesApart(g, a, b) >= 2, `the lakes of clues ${a.clue} and ${b.clue} touch and look the same`);
    }
  }
  assert.ok(shared >= lakes.length - patterns.length);
  await board.shot("phone-lakes-many");
});

check("layout: the header wraps on a phone and cuts no name", async (session) => {
  const { env } = session;
  const plain = env.fixtures.samples.find((sample) => sample.id === "fx-plain");
  const rule = [{ en: "A rule.", ja: "ルール。" }];
  // The longest names and labels that `lab samples` writes.
  const doc = {
    version: 2,
    variants: [
      { id: "walls", name: { en: "Walls only (base rule)", ja: "壁のみ（基本ルール）" }, rules: rule },
      { id: "fords", name: { en: "Line counts", ja: "格子線の通過回数" }, rules: rule },
    ],
    samples: [
      { ...plain, id: "blocks", variant: "walls", label: { en: "8×8 Medium, 2 black cells", ja: "8×8 ふつう・黒マス2個" } },
      { ...plain, id: "tutorial", variant: "walls", label: { en: "6×6 Tutorial", ja: "6×6 チュートリアル" } },
      { ...plain, id: "large", variant: "fords", label: { en: "10×10 Medium", ja: "10×10 むずかしい" } },
    ],
  };
  writeFileSync(join(env.outDir, "names.html"), buildPage(env.template, doc));

  /** Per selector of the header: its width, and the width its text needs. */
  const selects = (page) =>
    page.evaluate(() =>
      [...document.querySelectorAll(".bar select")].map((select) => {
        const clone = select.cloneNode(false);
        clone.removeAttribute("id");
        clone.append(select.selectedOptions[0].cloneNode(true));
        clone.style.cssText = "position: absolute; visibility: hidden; width: auto; min-width: 0; max-width: none;";
        select.parentNode.append(clone);
        const needed = clone.getBoundingClientRect().width;
        clone.remove();
        return { id: select.id, text: select.selectedOptions[0].textContent, width: select.getBoundingClientRect().width, needed };
      }),
    );
  const controls = (page) =>
    page.$$eval(".bar select, .bar button", (nodes) =>
      nodes.map((node) => {
        const r = node.getBoundingClientRect();
        return { id: node.id || node.dataset.lang, left: r.left, right: r.right, top: r.top, bottom: r.bottom, cut: node.scrollWidth > node.clientWidth };
      }),
    );

  for (const [device, width] of [
    ["phone", 390],
    ["narrow", 375],
  ]) {
    for (const lang of ["ja", "en"]) {
      const board = await session.open("names.html", { device, lang });
      const page = board.page;
      for (const sample of doc.samples) {
        await board.choose(sample.id);
        const header = async (label, where) => {
          const seen = await selects(page);
          assert.deepEqual(
            seen.map((select) => select.text),
            [doc.variants.find((variant) => variant.id === sample.variant).name[lang], label],
            where,
          );
          for (const select of seen) {
            assert.ok(select.width >= select.needed - 0.5, `${where}: "${select.text}" needs ${select.needed} px and has ${select.width}`);
          }
          const boxes = await controls(page);
          assert.deepEqual(boxes.map((box) => box.id), ["variant", "ja", "en", "puzzle", "rules-toggle"]);
          for (const box of boxes) {
            assert.ok(box.left >= 0 && box.right <= width, `${where}: ${box.id} leaves the screen`);
            assert.ok(!box.cut, `${where}: the text of ${box.id} is cut`);
          }
          // Two rows: the variant with the language, the puzzle with the rules button.
          const row = (id) => boxes.find((box) => box.id === id);
          assert.ok(row("puzzle").top >= row("variant").bottom, `${where}: the selectors share a row`);
          assert.ok(row("ja").top < row("variant").bottom && row("rules-toggle").top < row("puzzle").bottom, `${where}: more than two rows`);
          assert.ok(row("rules-toggle").bottom <= 104, `${where}: the header ends at ${row("rules-toggle").bottom} px`);
          assert.ok((await page.evaluate(() => document.documentElement.scrollWidth)) <= width, `${where}: the page scrolls sideways`);
        };
        await header(sample.label[lang], `${sample.id} in ${lang} at ${width} px`);
        // Solved, the puzzle has a mark behind its name, and still all of it shows.
        const cycle = M.cycle(sample.puzzle.n, sample.puzzle.blocked, sample.solution);
        await board.drag([...cycle, cycle[0]]);
        await header(`${sample.label[lang]} ★`, `${sample.id}, solved, in ${lang} at ${width} px`);
      }
      if (lang === "ja") await board.shot(`header-${device}`);
      await session.close();
    }
  }

  // With room to spare the header is one row, and still cuts nothing.
  const wide = await session.open("names.html", { sample: "blocks" });
  const boxes = await controls(wide.page);
  assert.ok(Math.max(...boxes.map((box) => box.top)) < Math.min(...boxes.map((box) => box.bottom)), "the header of a desktop window has more than one row");
  for (const select of await selects(wide.page)) assert.ok(select.width >= select.needed - 0.5, `desktop: "${select.text}" is cut`);
  await wide.shot("header-desktop");
});

check("layout: a 375 px wide phone screen", async (session) => {
  const board = await session.open("demo.html", { device: "narrow" });
  for (const id of ["demo-mixed-10", "demo-line-counts-10", "demo-posts-10", "demo-mixed-6"]) {
    await board.choose(id);
    const seen = await readBoard(board);
    const n = board.view.n;
    assert.equal(seen.innerWidth, 375);
    assert.ok(seen.scrollWidth <= 375, `${id}: the page scrolls sideways`);
    assert.ok(seen.svg.left >= -0.5 && seen.svg.right <= 375.5, `${id}: the board leaves the screen`);
    assert.ok(seen.svg.width >= 375 - n, `${id}: the board is only ${seen.svg.width} px wide`);
    assert.ok(board.view.cell >= (n === 10 ? 30 : 50), `${id}: cells of ${board.view.cell} px`);
    const controls = await board.page.$$eval(
      "#actions button, #toggles label:not([hidden]), .bar select, #lang button, #rules-toggle",
      (nodes) =>
        nodes.map((node) => ({
          id: node.id || node.dataset.lang || node.querySelector("input").id,
          ...node.getBoundingClientRect().toJSON(),
        })),
    );
    for (const control of controls) {
      assert.ok(control.left >= 0 && control.right <= 375, `${id}: ${control.id} leaves the screen`);
      assert.ok(control.height >= 34, `${id}: ${control.id} is ${control.height} px high`);
      assert.ok(control.width >= 34, `${id}: ${control.id} is ${control.width} px wide`);
    }
    await board.shot(`narrow-${id}`);
  }
});

check("layout (phone): the buttons under the board stand in one row, each label on one line", async (session) => {
  const LABELS = { ja: ["元に戻す", "やり直す", "リセット", "チェック", "ヒント", "解答"], en: ["Undo", "Redo", "Reset", "Check", "Hint", "Solution"] };
  for (const device of ["phone", "narrow"]) {
    for (const lang of ["ja", "en"]) {
      const board = await session.open("demo.html", { device, lang, sample: "demo-mixed-10" });
      const buttons = await board.page.$$eval("#actions button", (nodes) =>
        nodes.map((node) => {
          const words = document.createRange();
          words.selectNodeContents(node);
          return { text: node.textContent, lines: new Set([...words.getClientRects()].map((rect) => Math.round(rect.top))).size, ...node.getBoundingClientRect().toJSON() };
        }),
      );
      const where = `${device}, ${lang}`;
      assert.deepEqual(buttons.map((button) => button.text), LABELS[lang], where);
      for (const button of buttons) {
        assert.ok(Math.abs(button.top - buttons[0].top) <= 0.5, `${where}: ${button.text} is not in the row`);
        assert.equal(button.lines, 1, `${where}: ${button.text} takes ${button.lines} lines`);
        assert.ok(button.right <= buttons[0].left + (device === "phone" ? 390 : 375) - 2 * buttons[0].left + 0.5, `${where}: ${button.text} leaves the screen`);
      }
      if (lang === "ja" && device === "phone") await board.shot("buttons-phone-ja", "#actions");
      await session.close();
    }
  }
});

check("layout: Japanese breaks its lines between phrases, and no line holds the end of a sentence alone", async (session) => {
  const { env } = session;
  // A puzzle whose one hint is as long as the hints of the sample puzzles are.
  const plain = env.fixtures.samples.find((sample) => sample.id === "fx-plain");
  const step = {
    technique: { en: "Inside and outside", ja: "内側と外側" },
    marks: [[plain.solution.indexOf(true), "line"]],
    note: {
      en: "Points joined by sides with a cross lie on the same side of the loop, so a side between two of them gets a cross.",
      ja: "×の辺でつながった交点どうしは輪の同じ側にあり、外枠は外側なので、同じ側の交点にはさまれた辺は×、内側と外側の交点にはさまれた辺は線になります。",
    },
  };
  writeFileSync(join(env.outDir, "phrases.html"), buildPage(env.template, { ...env.fixtures, samples: [{ ...plain, steps: [step] }] }));

  /** The lines of every block of running text on the page, as they are laid out. */
  const blocks = (page) =>
    page.evaluate(() => {
      const out = [];
      for (const node of document.querySelectorAll("#rule-list li, #tip-list p, #legend p, #message")) {
        if (node.getClientRects().length === 0) continue;
        const lines = [];
        let top = null;
        const walker = document.createTreeWalker(node, NodeFilter.SHOW_TEXT);
        for (let text = walker.nextNode(); text; text = walker.nextNode()) {
          for (let i = 0; i < text.data.length; i++) {
            const range = document.createRange();
            range.setStart(text, i);
            range.setEnd(text, i + 1);
            const rect = range.getClientRects()[0];
            if (!rect || rect.width === 0) continue;
            if (top === null || Math.abs(rect.top - top) > rect.height / 2) {
              lines.push("");
              top = rect.top;
            }
            lines[lines.length - 1] += text.data[i];
          }
        }
        out.push(lines);
      }
      return out;
    });
  const wordBreak = (page) => page.evaluate(() => getComputedStyle(document.documentElement).wordBreak);
  /** No line of the page holds a letter or two alone, and some block has more lines than one. */
  const whole = async (page, where) => {
    const seen = await blocks(page);
    assert.ok(seen.some((lines) => lines.length > 1), `${where}: no block of text has two lines`);
    for (const lines of seen) {
      for (const line of lines) assert.ok(line.trim().length > 2, `${where}: a line holds only "${line}": ${lines.join(" | ")}`);
    }
  };

  for (const device of ["phone", "narrow"]) {
    // The rules of two puzzles over the help line and every legend line there is.
    const board = await session.open("demo.html", { device, sample: "demo-one-way-6" });
    const page = board.page;
    assert.equal(await page.evaluate(() => document.documentElement.lang), "ja");
    assert.equal(await wordBreak(page), "auto-phrase");
    await board.press("#t-points");
    await board.press("#t-chains");
    assert.equal(await board.count("#legend p"), 4);
    await whole(page, `${device}, demo-one-way-6`);
    // The board with every kind of clue has the switch for the x of a full
    // clue as well, and with its line counts the checkerboard, which is on.
    await board.choose("demo-mixed-10");
    await board.press("#t-autoclue");
    assert.equal(await board.count("#legend p"), 6);
    await whole(page, `${device}, demo-mixed-10`);
    if (device === "phone") await board.shot("phone-phrases");
    // English keeps the line breaking of the browser.
    await board.press('#lang button[data-lang="en"]');
    assert.equal(await wordBreak(page), "normal");
    await session.close();

    // The text of a hint.
    const hinted = await session.open("phrases.html", { device });
    await hinted.press("#hint");
    assert.match(await hinted.text("#message"), /^ヒント［内側と外側］/);
    await whole(hinted.page, `${device}, a hint`);
    await session.close();
  }
});

check("layout: a desktop window shows board and controls together", async (session) => {
  // A board with one kind of clue, as the puzzles of a variant are, fits a
  // small desktop window whole, rules and figures included. The board with
  // every kind of clue at once has three rows of figures, each with its
  // words under it; it fits a high window, and in the small one it must
  // only keep its two columns.
  for (const [id, width, height, whole] of [
    ["demo-mixed-10", 1280, 1100, true],
    ["demo-one-way-10", 1024, 768, true],
    ["demo-posts-10", 1024, 768, true],
    ["demo-mixed-10", 1024, 768, false],
  ]) {
    const board = await session.open("demo.html", { sample: id, viewport: { width, height } });
    await board.sync();
    const seen = await readBoard(board);
    const where = `${id} in ${width}x${height}`;
    assert.ok(10 * board.view.cell <= 640.5, `${where}: board of ${10 * board.view.cell} px`);
    assert.ok(board.view.cell >= 40, `${where}: cells of ${board.view.cell} px`);
    assert.ok(seen.scrollWidth <= width, `${where}: the page scrolls sideways`);
    if (whole) assert.ok(seen.scrollHeight <= height, `${where}: the page is ${seen.scrollHeight} px high`);
    const actions = await board.page.locator("#actions").boundingBox();
    assert.ok(actions.x >= seen.svg.right, `${where}: the controls are not beside the board`);
    await session.close();
  }

  // A window too narrow for two columns stacks them.
  const board = await session.open("demo.html", { sample: "demo-mixed-10", viewport: { width: 800, height: 900 } });
  await board.sync();
  const seen = await readBoard(board);
  assert.ok(10 * board.view.cell <= 640.5 && board.view.cell >= 40, `800x900: cells of ${board.view.cell} px`);
  assert.ok(seen.scrollWidth <= 800);
  const actions = await board.page.locator("#actions").boundingBox();
  assert.ok(actions.y >= seen.svg.bottom, "800x900: the controls are not below the board");
});

check("layout: a desktop window of any height holds the whole page, down to cells of 40 px", async (session) => {
  // Controls beside the board, and under it in a window too narrow for that.
  for (const [id, width] of [
    ["demo-walls-10", 1280],
    ["demo-line-counts-10", 1024],
    ["demo-posts-6", 1280],
    ["demo-walls-10", 800],
  ]) {
    const board = await session.open("demo.html", { sample: id, viewport: { width, height: 1000 } });
    let fitted = 0;
    for (let height = 1000; height >= 500; height -= 13) {
      await board.page.setViewportSize({ width, height });
      // The board is drawn anew in the frame after the window changed.
      await board.page.evaluate(() => new Promise((resolve) => requestAnimationFrame(() => requestAnimationFrame(resolve))));
      const cell = (await board.sync()).cell;
      const { page, column } = await board.page.evaluate(() => ({
        page: document.documentElement.scrollHeight,
        // Where the column of the board ends, with the padding under it,
        // while the controls stand beside the board; under it they are
        // part of what the board is fitted to.
        column: matchMedia("(min-width: 980px)").matches
          ? document.getElementById("main").getBoundingClientRect().bottom + scrollY + parseFloat(getComputedStyle(document.getElementById("app")).paddingBottom)
          : Infinity,
      }));
      assert.ok(cell >= 40, `${id} in ${width}x${height}: cells of ${cell} px`);
      // The board is fitted to the window. Smaller cells would not help
      // where it is the controls beside the board that reach below it.
      assert.ok(page <= height || cell === 40 || column <= height, `${id} in ${width}x${height}: the page is ${page} px high with cells of ${cell} px`);
      if (page <= height && cell > 40 && cell < 80) fitted++;
    }
    assert.ok(fitted >= 5, `${id} in a window ${width} px wide: the board was fitted to ${fitted} heights only`);
    await session.close();
  }
});

check("layout: the board follows the size of the window and keeps its marks", async (session) => {
  const board = await session.open("demo.html", { sample: "demo-walls-6" });
  const sample = byId(session.env.demo, "demo-walls-6");
  const cycle = M.cycle(6, sample.puzzle.blocked, sample.solution);
  await board.drag(cycle.slice(0, 4));
  const before = await board.marks();
  const wide = (await board.sync()).cell;

  await board.page.setViewportSize({ width: 420, height: 800 });
  await board.page.waitForFunction(() => document.getElementById("board").getBoundingClientRect().width <= 420);
  const narrow = (await board.sync()).cell;
  assert.ok(narrow < wide, `cells stayed ${narrow} px`);
  assert.deepEqual(await board.marks(), before);
  assert.equal(await board.count("#l-loop line.seg"), 3);

  // Input lands where the board is now.
  await board.drag(cycle.slice(3, 6));
  assert.equal(await board.count("#l-loop line.seg"), 5);
});
