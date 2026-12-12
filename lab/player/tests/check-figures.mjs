// The example figures of the rules panel: which ones a board brings, what
// they show, and how much room they take.

import assert from "node:assert/strict";
import { join } from "node:path";
import { check } from "./harness.mjs";
import * as M from "./model.mjs";

const demo = (session, id) => session.env.demo.samples.find((sample) => sample.id === id);
const language = (board, lang) => board.press(`#lang button[data-lang="${lang}"]`);
const near = (a, b, slack = 1) => Math.abs(a - b) <= slack;

/** The figures a sample brings, worked out from its puzzle: the base rule, then the kinds of clue. */
function expected(sample) {
  const kinds = new Set((sample.puzzle.clues || []).map((clue) => clue.kind));
  const keys = ["figBase"];
  if (kinds.has("post")) keys.push("figPost3", "figPostCorner", "figPostPass", "figPost1");
  if (kinds.has("one-way")) keys.push("figLedgeYes", "figLedgeNo");
  if (kinds.has("one-way") || kinds.has("arrow")) keys.push("figOpposite");
  if (kinds.has("line-count")) keys.push("figLine");
  if (kinds.has("lake")) keys.push("figLakeYes", "figLakeNo");
  return keys;
}

/**
 * What the figures show, read from the page: per figure its texts, its box
 * and that of its drawing, and the shapes of the drawing in client
 * coordinates. Of a line the two ends are given, as [x1, y1, x2, y2].
 */
function readFigures(board) {
  return board.page.$$eval("#figures figure", (nodes) =>
    nodes.map((node) => {
      const svg = node.querySelector("svg.board");
      const rect = (el) => {
        const box = el.getBoundingClientRect();
        return { left: box.left, top: box.top, right: box.right, bottom: box.bottom, width: box.width, height: box.height };
      };
      const ends = (line) => {
        const to = line.getScreenCTM();
        const at = (x, y) => new DOMPoint(Number(line.getAttribute(x)), Number(line.getAttribute(y))).matrixTransform(to);
        const [p, q] = [at("x1", "y1"), at("x2", "y2")];
        return [p.x, p.y, q.x, q.y];
      };
      const centre = (el) => {
        const box = el.getBoundingClientRect();
        return [(box.left + box.right) / 2, (box.top + box.bottom) / 2];
      };
      const all = (selector) => [...svg.querySelectorAll(selector)];
      const caption = node.querySelector("figcaption");
      const mark = caption && caption.querySelector(".mark");
      return {
        key: node.dataset.fig,
        role: svg.getAttribute("role"),
        label: svg.getAttribute("aria-label"),
        title: node.title,
        caption: caption ? caption.textContent : "",
        mark: mark ? [...mark.classList].filter((name) => name !== "mark").join(" ") : "",
        markStroke: mark ? getComputedStyle(mark).stroke : "",
        box: rect(node),
        drawing: rect(svg),
        cut: svg.classList.contains("cut"),
        frame: rect(svg.querySelector("rect.frame")),
        segments: all("line.seg").map((line) => ({
          ends: ends(line),
          side: Number(line.getAttribute("data-side")),
          wrong: line.classList.contains("wrong"),
          stroke: getComputedStyle(line).stroke,
        })),
        marks: all("path.x").length,
        walls: all("line.wall").map((line) => ({ ends: ends(line), stroke: getComputedStyle(line).stroke })),
        blocked: all("rect.blocked").length,
        clockwise: all("path.cw").length,
        posts: all("g.post").map((group) => ({
          at: centre(group.querySelector("circle")),
          n: Number(group.querySelector("text").textContent),
          fill: getComputedStyle(group.querySelector("circle")).fill,
        })),
        ledges: all("g.ledge").map((group) => ({ ends: ends(group.querySelector("line")), teeth: centre(group.querySelector("path")) })),
        flows: all("path.flow").map((path) => ({ at: centre(path), side: Number(path.getAttribute("data-side")), dir: path.getAttribute("data-dir") })),
        counts: all("text.lc").map((label) => ({ text: label.textContent, fill: getComputedStyle(label.querySelector(".n")).fill })),
        focus: all("line.focus-side").map(ends),
        lakes: all("g.lake").map((group) => ({ bad: group.classList.contains("bad"), stroke: getComputedStyle(group.querySelector("path")).stroke })),
        tints: all('rect[fill^="url(#lake-"]').map(rect),
      };
    }),
  );
}

const middle = ([x1, y1, x2, y2]) => [(x1 + x2) / 2, (y1 + y2) / 2];
const length = ([x1, y1, x2, y2]) => Math.hypot(x2 - x1, y2 - y1);
/** Whether a point lies in the part of the drawing that shows. */
const shows = (figure, [x, y]) => x > figure.drawing.left && x < figure.drawing.right && y > figure.drawing.top && y < figure.drawing.bottom;

/** Whether the segments are one closed loop through `cells` cell centres. */
function oneLoop(segments, cells) {
  const key = (x, y) => `${Math.round(x)}:${Math.round(y)}`;
  const next = new Map();
  for (const { ends: [x1, y1, x2, y2] } of segments) {
    for (const [a, b] of [[key(x1, y1), key(x2, y2)], [key(x2, y2), key(x1, y1)]]) next.set(a, [...(next.get(a) || []), b]);
  }
  if (next.size !== cells || segments.length !== cells) return false;
  if ([...next.values()].some((list) => list.length !== 2)) return false;
  const [start] = next.keys();
  let [before, at, steps] = ["", start, 0];
  do {
    const to = next.get(at).find((other) => other !== before);
    [before, at] = [at, to];
    steps++;
  } while (at !== start && steps <= cells);
  return steps === cells;
}

check("figures: a board brings the figure of the base rule and those of its kinds of clue", async (session) => {
  const board = await session.open("demo.html", { device: "phone" });
  const kinds = new Set();
  for (const sample of session.env.demo.samples) {
    await board.choose(sample.id);
    const figures = await readFigures(board);
    assert.deepEqual(figures.map((figure) => figure.key), expected(sample), sample.id);
    for (const key of expected(sample)) kinds.add(key);

    // The base rule as the board has it: with a wall, with black cells, with
    // the clockwise arrows round the frame.
    const [base] = figures;
    const clues = sample.puzzle.clues.map((clue) => clue.kind);
    const black = sample.puzzle.blocked.includes(true);
    const flow = clues.includes("one-way") || clues.includes("arrow");
    assert.equal(base.walls.length, clues.includes("wall") ? 1 : 0, `${sample.id}: walls of the base figure`);
    assert.equal(base.blocked, black ? 2 : 0, `${sample.id}: black cells of the base figure`);
    assert.equal(base.clockwise, flow ? 8 : 0, `${sample.id}: clockwise arrows of the base figure`);
    assert.equal(base.caption, flow ? "時計回り" : "", sample.id);
    assert.ok(oneLoop(base.segments, black ? 14 : 16), `${sample.id}: the base figure is not one loop through every cell`);
    // The loop keeps clear of the wall.
    for (const wall of base.walls) {
      const [wx, wy] = middle(wall.ends);
      assert.ok(base.segments.every((segment) => Math.hypot(middle(segment.ends)[0] - wx, middle(segment.ends)[1] - wy) > 2), `${sample.id}: the loop of the base figure crosses its wall`);
    }
    if (session.env.shotsDir && sample.id.endsWith("-6")) {
      await board.page.locator("#rules").screenshot({ path: join(session.env.shotsDir, `figures-${sample.id}.png`) });
    }
  }
  assert.equal(kinds.size, 11, "the demo boards do not bring every figure");

  // A variant without a sentence has no panel, and no figures.
  const bare = await session.open("fixtures.html", { sample: "fx-stray" });
  assert.equal(await bare.count("#figures figure"), 0);
  await bare.choose("fx-plain");
  assert.deepEqual((await readFigures(bare)).map((figure) => figure.key), ["figBase"]);
});

check("figures: each shows its rule at work on a tiny puzzle, drawn like the board", async (session) => {
  const board = await session.open("demo.html", { sample: "demo-mixed-6", lang: "en" });
  const figures = Object.fromEntries((await readFigures(board)).map((figure) => [figure.key, figure]));
  assert.equal(Object.keys(figures).length, 11);
  for (const figure of Object.values(figures)) {
    assert.equal(figure.role, "img", figure.key);
    assert.equal(figure.marks, 0, `${figure.key}: x marks in a figure`);
    assert.ok(figure.segments.length > 0, figure.key);
  }

  // Corner numbers: as many lines cross the four sides at the point as it says.
  const crossed = (figure) => {
    const [post] = figure.posts;
    const cell = length(figure.segments[0].ends);
    const sides = { N: [0, -1], E: [1, 0], S: [0, 1], W: [-1, 0] };
    return Object.keys(sides).filter((dir) =>
      figure.segments.some((segment) => {
        const [mx, my] = middle(segment.ends);
        return near(mx, post.at[0] + (sides[dir][0] * cell) / 2) && near(my, post.at[1] + (sides[dir][1] * cell) / 2);
      }),
    );
  };
  const opposite = { N: "S", S: "N", E: "W", W: "E" };
  for (const [key, n] of [["figPost3", 3], ["figPostCorner", 2], ["figPostPass", 2], ["figPost1", 1]]) {
    const figure = figures[key];
    assert.equal(figure.posts.length, 1, key);
    assert.equal(figure.posts[0].n, n, key);
    assert.equal(crossed(figure).length, n, `${key}: ${crossed(figure).join("")} are crossed at a ${n}`);
    // The number stands in the middle of the part that shows.
    assert.ok(near(figure.posts[0].at[0], (figure.drawing.left + figure.drawing.right) / 2, 1.5) && near(figure.posts[0].at[1], (figure.drawing.top + figure.drawing.bottom) / 2, 1.5), key);
  }
  const corner = crossed(figures.figPostCorner);
  const pass = crossed(figures.figPostPass);
  assert.notEqual(opposite[corner[0]], corner[1], "the corner of a 2 is a straight pass");
  assert.equal(opposite[pass[0]], pass[1], "the two passes of a 2 are not parallel");

  // Ledges: the loop runs east over the ledge; that is right towards the
  // teeth and wrong against them, where the line is red.
  for (const [key, allowed] of [["figLedgeYes", true], ["figLedgeNo", false]]) {
    const figure = figures[key];
    assert.equal(figure.ledges.length, 1, key);
    const [ledge] = figure.ledges;
    const [lx, ly] = middle(ledge.ends);
    assert.ok(shows(figure, [lx, ly]), `${key}: the ledge is out of sight`);
    const over = figure.segments.filter((segment) => near(middle(segment.ends)[0], lx) && near(middle(segment.ends)[1], ly));
    assert.equal(over.length, 1, `${key}: nothing crosses the ledge`);
    const [chevron] = figure.flows.filter((flow) => flow.side === over[0].side);
    assert.equal(chevron.dir, "E", key);
    assert.equal(ledge.teeth[0] > lx, allowed, `${key}: the teeth are on the ${ledge.teeth[0] > lx ? "east" : "west"} face`);
    assert.equal(over[0].wrong, !allowed, key);
    assert.equal(figure.mark, allowed ? "yes" : "no", key);
  }
  assert.notEqual(figures.figLedgeNo.segments.find((segment) => segment.wrong).stroke, figures.figLedgeYes.segments[0].stroke);
  assert.notEqual(figures.figLedgeYes.markStroke, figures.figLedgeNo.markStroke);

  // Two neighbouring parallel lines, with marks of opposite directions.
  const rows = new Map();
  for (const flow of figures.figOpposite.flows.filter((mark) => shows(figures.figOpposite, mark.at))) {
    const y = Math.round(flow.at[1]);
    rows.set(y, [...(rows.get(y) || []), flow.dir]);
  }
  assert.equal(rows.size, 2, `the figure of opposite directions shows ${rows.size} lines`);
  const [upper, lower] = [...rows.keys()].sort((a, b) => a - b);
  assert.ok(near(lower - upper, length(figures.figOpposite.segments[0].ends), 1.5), "the two lines are not neighbours");
  for (const dirs of rows.values()) assert.equal(new Set(dirs).size, 1);
  assert.deepEqual([rows.get(upper)[0], rows.get(lower)[0]].sort(), ["E", "W"]);

  // A line count: the grid line is traced from edge to edge, its number
  // reads drawn/wanted, and the loop crosses it that many times.
  const line = figures.figLine;
  assert.deepEqual(line.counts.map((label) => label.text), ["2/2"]);
  const traced = line.focus;
  assert.ok(traced.length > 0 && traced.every((part) => near(part[1], traced[0][1]) && near(part[3], traced[0][1])), "the grid line is not traced straight");
  assert.ok(near(Math.min(...traced.map((part) => Math.min(part[0], part[2]))), line.frame.left, 2));
  assert.ok(near(Math.max(...traced.map((part) => Math.max(part[0], part[2]))), line.frame.right, 2));
  const crossings = line.segments.filter((segment) => near(middle(segment.ends)[1], traced[0][1]) && !near(segment.ends[1], segment.ends[3]));
  assert.equal(crossings.length, 2, "the loop does not cross the traced line twice");
  assert.ok(oneLoop(line.segments, 16));

  // Lakes: the loop crosses the shore twice where it is right, four times
  // where it is wrong, and there the outline is red.
  for (const [key, right] of [["figLakeYes", true], ["figLakeNo", false]]) {
    const figure = figures[key];
    assert.equal(figure.tints.length, 4, key);
    const [left, top, right_, bottom] = [
      Math.min(...figure.tints.map((tint) => tint.left)),
      Math.min(...figure.tints.map((tint) => tint.top)),
      Math.max(...figure.tints.map((tint) => tint.right)),
      Math.max(...figure.tints.map((tint) => tint.bottom)),
    ];
    const within = (x, y) => x > left && x < right_ && y > top && y < bottom;
    const shore = figure.segments.filter((segment) => within(segment.ends[0], segment.ends[1]) !== within(segment.ends[2], segment.ends[3]));
    assert.equal(shore.length, right ? 2 : 4, key);
    assert.deepEqual(figure.lakes.map((lake) => lake.bad), [!right], key);
    assert.equal(figure.mark, right ? "yes" : "no", key);
    // The whole lake shows, and the loop is complete behind the cut.
    assert.ok(left > figure.drawing.left && right_ < figure.drawing.right && top > figure.drawing.top && bottom < figure.drawing.bottom, `${key}: the lake is cut`);
    assert.ok(oneLoop(figure.segments, 16), key);
  }
  assert.notEqual(figures.figLakeYes.lakes[0].stroke, figures.figLakeNo.lakes[0].stroke);

  // The same shapes and colours as on the board: a line, a wall and a
  // number look in a figure as they do there, a kept clue included.
  const sample = demo(session, "demo-mixed-6");
  const given = M.givenSides(sample.puzzle.n, sample.puzzle.blocked, sample.puzzle.clues);
  const lineOn = sample.solution.findIndex((on, side) => on && !given.includes(side));
  await board.sync();
  await board.drag(board.grid.sideCells(lineOn));
  const onBoard = await board.page.evaluate(() => {
    const look = (selector, property) => getComputedStyle(document.querySelector(selector))[property];
    return { line: look("#l-loop line.seg", "stroke"), wall: look("#l-bars line.wall", "stroke"), post: look("#l-labels g.post:not(.ok):not(.bad) circle", "fill"), count: look("#l-labels text.lc .n", "fill") };
  });
  assert.equal(figures.figBase.segments[0].stroke, onBoard.line);
  assert.equal(figures.figBase.walls[0].stroke, onBoard.wall);
  for (const key of ["figPost3", "figPostCorner", "figPostPass", "figPost1"]) assert.equal(figures[key].posts[0].fill, onBoard.post, `${key}: the number is not drawn as on the board`);
  assert.equal(line.counts[0].fill, onBoard.count);
  await board.shot("figures-mixed-desktop");
});

check("figures: each has a name in the language of the page, some a caption or a mark", async (session) => {
  const board = await session.open("demo.html", { sample: "demo-mixed-6" });
  const captions = {
    ja: { figBase: "時計回り", figOpposite: "逆向き", figLine: "2回横切る" },
    en: { figBase: "Clockwise", figOpposite: "Opposite", figLine: "2 crossings" },
  };
  const marks = { figLedgeYes: "yes", figLedgeNo: "no", figLakeYes: "yes", figLakeNo: "no" };
  const names = {};
  for (const lang of ["ja", "en"]) {
    await language(board, lang);
    const figures = await readFigures(board);
    names[lang] = figures.map((figure) => figure.label);
    for (const figure of figures) {
      assert.ok(figure.label.length > 3, `${lang} ${figure.key}: no name`);
      assert.equal(figure.title, figure.label, `${lang} ${figure.key}`);
      // English is plain ASCII; Japanese is not.
      assert.equal(/^[\x20-\x7e]+$/.test(figure.label), lang === "en", `${lang} ${figure.key}: ${figure.label}`);
      assert.equal(figure.caption, captions[lang][figure.key] || "", `${lang} ${figure.key}`);
      assert.equal(figure.mark, marks[figure.key] || "", `${lang} ${figure.key}`);
    }
  }
  assert.equal(new Set([...names.ja, ...names.en]).size, 22, "two figures share a name");
  assert.equal(names.en[1], "3: the loop turns round the point");
  assert.equal(names.ja[1], "3：輪が交点を回り込む");

  // Without a direction of travel the base figure needs no caption.
  await board.choose("demo-posts-6");
  assert.equal((await readFigures(board))[0].caption, "");
});

check("figures (phone): small, inside the screen, and folded away with the rules", async (session) => {
  const board = await session.open("demo.html", { device: "phone" });
  // Where the parts of the page are, from the top of the page.
  const boxes = () =>
    board.page.evaluate(() => {
      const box = (id) => {
        const node = document.getElementById(id);
        const rect = node.getBoundingClientRect();
        return { left: rect.left, top: rect.top + scrollY, right: rect.right, bottom: rect.bottom + scrollY, height: rect.height, shown: node.offsetParent !== null };
      };
      return { rules: box("rules"), text: box("rules-text"), figures: box("figures"), board: box("board"), scrollWidth: document.documentElement.scrollWidth };
    });

  for (const sample of session.env.demo.samples.filter((entry) => entry.id.endsWith("-6"))) {
    for (const lang of ["ja", "en"]) {
      await language(board, lang);
      await board.choose(sample.id);
      const where = `${sample.id} (${lang})`;
      const figures = await readFigures(board);
      const seen = await boxes();
      assert.equal(seen.scrollWidth, 390, `${where}: the page scrolls sideways`);
      for (const figure of figures) {
        assert.ok(figure.drawing.width >= 44 && figure.drawing.width <= 80, `${where}: ${figure.key} is ${figure.drawing.width} px wide`);
        assert.ok(figure.drawing.height >= 44 && figure.drawing.height <= 60, `${where}: ${figure.key} is ${figure.drawing.height} px high`);
        assert.ok(figure.box.height <= 74, `${where}: ${figure.key} takes ${figure.box.height} px with its caption`);
        assert.ok(figure.box.left >= 8 && figure.box.right <= 382, `${where}: ${figure.key} leaves the screen`);
      }
      // No two figures overlap.
      for (const a of figures) {
        for (const b of figures) {
          if (a === b) continue;
          const apart = a.box.right <= b.box.left || b.box.right <= a.box.left || a.box.bottom <= b.box.top || b.box.bottom <= a.box.top;
          assert.ok(apart, `${where}: ${a.key} and ${b.key} overlap`);
        }
      }
      // The figures of one kind of clue are one row; a single figure stands
      // beside the sentences and costs no line of its own.
      if (sample.id !== "demo-mixed-6") {
        assert.ok(figures.every((figure) => near(figure.box.top, figures[0].box.top)), `${where}: more than one row of figures`);
        assert.ok(seen.figures.height <= 74, `${where}: the figures are ${seen.figures.height} px high`);
      }
      if (figures.length === 1) assert.ok(seen.figures.left >= seen.text.right && near(seen.figures.top, seen.text.top), `${where}: a single figure is not beside the sentences`);
      else assert.ok(seen.figures.top >= seen.text.bottom, `${where}: the figures are not under the sentences`);
      assert.ok(seen.figures.bottom <= seen.board.top, `${where}: the figures reach into the board`);
      assert.ok(seen.text.right - seen.text.left >= 270, `${where}: the sentences are ${seen.text.right - seen.text.left} px wide`);
    }
  }
  await board.shot("figures-phone-mixed");

  // The Rules button folds the figures away with the sentences.
  await language(board, "ja");
  await board.choose("demo-lakes-6");
  const open = await boxes();
  assert.ok(open.figures.shown);
  await board.press("#rules-toggle");
  const folded = await boxes();
  assert.equal(folded.figures.shown, false);
  assert.ok(folded.board.top <= open.board.top - open.rules.height, "the board did not move up by the panel");
  await board.press("#rules-toggle");
  assert.equal((await readFigures(board)).length, 3);

  // A narrower phone: still inside the screen.
  const narrow = await session.open("demo.html", { device: "narrow", sample: "demo-mixed-10" });
  assert.equal(await narrow.page.evaluate(() => document.documentElement.scrollWidth), 375);
  for (const figure of await readFigures(narrow)) assert.ok(figure.box.left >= 0 && figure.box.right <= 375, figure.key);
});

check("figures (desktop): beside the sentences, where they cost no height", async (session) => {
  const board = await session.open("demo.html", { sample: "demo-posts-10", viewport: { width: 1280, height: 860 } });
  const measure = () =>
    board.page.evaluate(() => {
      const box = (id) => document.getElementById(id).getBoundingClientRect().toJSON();
      return { rules: box("rules"), text: box("rules-text"), figures: box("figures"), board: box("board"), page: document.documentElement.scrollHeight };
    });
  for (const id of ["demo-walls-10", "demo-posts-10", "demo-one-way-10", "demo-line-counts-10", "demo-lakes-10"]) {
    await board.choose(id);
    const seen = await measure();
    assert.ok(seen.figures.left >= seen.text.right + 10, `${id}: the figures are not beside the sentences`);
    assert.ok(near(seen.figures.top, seen.text.top), `${id}: the figures do not start with the sentences`);
    assert.ok(seen.figures.right <= seen.rules.right + 0.5, `${id}: the figures leave the panel`);
    // The sentences keep their width, and the panel is as high as the higher of the two.
    assert.ok(seen.text.width >= 600, `${id}: the sentences are ${seen.text.width} px wide`);
    assert.ok(near(seen.rules.height, Math.max(seen.text.height, seen.figures.height)), id);
    assert.ok(seen.figures.height <= 74, `${id}: the figures are ${seen.figures.height} px high`);
    assert.ok(seen.page <= 860, `${id}: the page is ${seen.page} px high`);
  }
  await board.shot("figures-desktop-lakes");
});
