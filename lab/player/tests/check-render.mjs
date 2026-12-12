// What the board shows before anything is drawn: every clue kind, on both
// board sizes, on a desktop screen and on a phone, and the page around it.

import assert from "node:assert/strict";
import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { buildPage } from "../build.mjs";
import { check } from "./harness.mjs";
import * as M from "./model.mjs";

const byId = (doc, id) => doc.samples.find((sample) => sample.id === id);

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
          assert.equal(nodes[0].text, `0/${clue.n}`, what);
          assert.ok(nodes[0].font >= 11, `${what}: number of ${nodes[0].font} px`);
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
      assert.equal(seen.clockwise, directed ? 2 * n : 0, `${where}: clockwise chevrons`);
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
        const { box } = seen.clues[i][0];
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
        const { box, font, text } = seen.clues[i][0];
        const what = `${stage} board on ${device}: the label of line ${clue.index}`;
        assert.equal(text, `${stage === "complete" ? clue.n : 0}/${clue.n}`, what);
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

check("render: an arrow is a stub from the cell centre towards its side", async (session) => {
  for (const [file, id, device] of [
    ["fixtures.html", "fx-arrows", "desktop"],
    ["demo.html", "demo-arrows-10", "phone"],
  ]) {
    const board = await session.open(file, { sample: id, device });
    await board.sync();
    const seen = await readBoard(board);
    const doc = file === "demo.html" ? session.env.demo : session.env.fixtures;
    const { cell } = board.view;
    byId(doc, id).puzzle.clues.forEach((clue, i) => {
      if (clue.kind !== "arrow") return;
      const { box } = seen.clues[i][0];
      const [cx, cy] = board.center(clue.cell);
      const [dx, dy] = { N: [0, -1], E: [1, 0], S: [0, 1], W: [-1, 0] }[clue.dir];
      const offX = (box.left + box.right) / 2 - cx;
      const offY = (box.top + box.bottom) / 2 - cy;
      const what = `${id}: arrow ${i}`;
      assert.ok(offX * dx + offY * dy >= cell * 0.1, `${what} does not lean towards ${clue.dir}`);
      assert.ok(Math.abs(offX * dy - offY * dx) <= 1, `${what} is off the axis of its cell`);
      const along = dx !== 0 ? box.width : box.height;
      const across = dx !== 0 ? box.height : box.width;
      assert.ok(along >= cell * 0.3 && along <= cell * 0.5, `${what}: ${along} px long in a ${cell} px cell`);
      assert.ok(across >= cell * 0.2 && across <= cell * 0.36, `${what}: head ${across} px wide`);
      // It stays inside its cell, short of the side it points at.
      assert.ok(Math.abs(offX) + box.width / 2 < cell / 2 && Math.abs(offY) + box.height / 2 < cell / 2, `${what} leaves its cell`);
    });
    await session.close();
  }
});

check("render: neighbouring lakes get different tints, each with an inset outline", async (session) => {
  const board = await session.open("demo.html", { sample: "demo-lakes-10" });
  await board.sync();
  const sample = byId(session.env.demo, "demo-lakes-10");
  const g = board.grid;
  const lakes = sample.puzzle.clues.flatMap((clue, i) => (clue.kind === "lake" ? [{ clue: i, cells: clue.cells }] : []));
  const seen = await board.page.evaluate(() => ({
    fills: [...document.querySelectorAll('#l-bg rect[fill^="url(#lake-"]')].map((node) => node.getAttribute("fill")),
    outlines: [...document.querySelectorAll("#l-lakes g.lake")].map((node) => {
      const path = node.querySelector("path");
      const r = path.getBoundingClientRect();
      return {
        clue: Number(node.dataset.clue),
        width: parseFloat(getComputedStyle(path).strokeWidth),
        box: { left: r.left, top: r.top, right: r.right, bottom: r.bottom },
      };
    }),
    patterns: document.querySelectorAll('#board pattern[id^="lake-"]').length,
  }));

  // One tint per lake.
  let at = 0;
  for (const lake of lakes) {
    const own = seen.fills.slice(at, at + lake.cells.length);
    at += lake.cells.length;
    assert.equal(new Set(own).size, 1, `lake ${lake.clue} has cells of different tints`);
    lake.fill = own[0];
    assert.match(lake.fill, /^url\(#lake-\d\)$/);
  }
  assert.equal(at, seen.fills.length);
  assert.ok(new Set(lakes.map((lake) => lake.fill)).size >= Math.min(lakes.length, 4), "too few different tints");
  assert.ok(seen.patterns >= new Set(lakes.map((lake) => lake.fill)).size);

  // Lakes that share a side differ.
  const owner = new Map();
  lakes.forEach((lake, k) => lake.cells.forEach((cell) => owner.set(cell, k)));
  for (let s = 0; s < g.nSides; s++) {
    const [a, b] = g.sideCells(s).map((cell) => owner.get(cell));
    if (a !== undefined && b !== undefined && a !== b) {
      assert.notEqual(lakes[a].fill, lakes[b].fill, `the lakes of clues ${lakes[a].clue} and ${lakes[b].clue} touch and look the same`);
    }
  }

  // The outline is thin and runs inside the lake's cells.
  for (const lake of lakes) {
    const outline = seen.outlines.find((o) => o.clue === lake.clue);
    assert.ok(outline.width <= 2.5, `lake ${lake.clue}: outline ${outline.width} px`);
    const rows = lake.cells.map((cell) => g.cellRC(cell)[0]);
    const cols = lake.cells.map((cell) => g.cellRC(cell)[1]);
    const { left, top, cell } = board.view;
    const inset = 1.5;
    assert.ok(
      outline.box.left >= left + Math.min(...cols) * cell + inset &&
        outline.box.top >= top + Math.min(...rows) * cell + inset &&
        outline.box.right <= left + (Math.max(...cols) + 1) * cell - inset &&
        outline.box.bottom <= top + (Math.max(...rows) + 1) * cell - inset,
      `lake ${lake.clue}: the outline is not inset`,
    );
  }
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
        const where = `${sample.id} in ${lang} at ${width} px`;
        const seen = await selects(page);
        assert.deepEqual(
          seen.map((select) => select.text),
          [doc.variants.find((variant) => variant.id === sample.variant).name[lang], sample.label[lang]],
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

check("layout: a desktop window shows board and controls together", async (session) => {
  for (const [width, height] of [
    [1280, 860],
    [1024, 768],
  ]) {
    const board = await session.open("demo.html", { sample: "demo-mixed-10", viewport: { width, height } });
    await board.sync();
    const seen = await readBoard(board);
    const where = `${width}x${height}`;
    assert.ok(10 * board.view.cell <= 640.5, `${where}: board of ${10 * board.view.cell} px`);
    assert.ok(board.view.cell >= 40, `${where}: cells of ${board.view.cell} px`);
    assert.ok(seen.scrollWidth <= width, `${where}: the page scrolls sideways`);
    assert.ok(seen.scrollHeight <= height, `${where}: the page is ${seen.scrollHeight} px high`);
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
