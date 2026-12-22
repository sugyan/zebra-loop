// The example figures of the rules panel: which ones a board brings, what
// they show, what is printed under them, and how much room they take.

import assert from "node:assert/strict";
import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { buildPage } from "../build.mjs";
import { verifySample } from "./check-data.mjs";
import { snake } from "./fixtures.mjs";
import { check } from "./harness.mjs";
import * as M from "./model.mjs";

const demo = (session, id) => session.env.demo.samples.find((sample) => sample.id === id);
const language = (board, lang) => board.press(`#lang button[data-lang="${lang}"]`);
const near = (a, b, slack = 1) => Math.abs(a - b) <= slack;

/** The figures a sample brings, worked out from its puzzle: the base rule, then the kinds of clue. */
function expected(sample) {
  const clues = sample.puzzle.clues || [];
  const kinds = new Set(clues.map((clue) => clue.kind));
  const keys = ["figBase"];
  if (kinds.has("post")) {
    keys.push("figPost3", "figPostCorner", "figPostPass", "figPost1");
    if (clues.some((clue) => clue.kind === "post" && clue.n === 0)) keys.push("figPost0");
    if (kinds.has("wall")) keys.push("figPost3Wall");
  }
  if (kinds.has("one-way")) keys.push("figLedgeYes", "figLedgeNo");
  if (kinds.has("one-way") || kinds.has("arrow")) keys.push("figOpposite");
  if (kinds.has("arrow")) keys.push("figArrow");
  if (kinds.has("line-count")) keys.push("figLine", "figLineTally");
  if (kinds.has("lake")) keys.push("figLakeYes", "figLakeNo");
  return keys;
}

// What is printed under a figure, per language. That of the base rule says
// what the board has: black cells, a direction of travel.
const CAPTIONS = {
  ja: {
    figBase: (black, clockwise) => `例：${black ? "黒マス以外の" : ""}すべてのマスを通る輪${clockwise ? "（時計回りに進む）" : ""}`,
    figPost3: "3：輪が交点を回り込む",
    figPostCorner: "2：輪が角を曲がる",
    figPostPass: "2：2本の線が並んで通る",
    figPost1: "1：線が1本だけ横切る",
    figPost0: "0：4本とも横切らない",
    figPost3Wall: "壁に接した3：残りの3本をすべて横切る",
    figLedgeYes: "越えられる：ギザギザのとがっている向き",
    figLedgeNo: "越えられない：その逆の向き",
    figOpposite: "例：となり合って並ぶ2本の線は逆向き",
    figArrow: "矢印：はじめから引いてある線",
    figLine: "例：格子線を2回横切る輪",
    figLineTally: "2/4 ＝ 4回のうち、いま2回",
    figLakeYes: "正しい例：領域に1回入り、中をすべて通って出る",
    figLakeNo: "まちがいの例：領域に2回入っている",
    figPoints: "● 輪の内側 ○ 輪の外側：線の両側の交点は別の側、壁や×の両端は同じ側",
    figChecker: "例：濃いマス4個・薄いマス5個の範囲では、外へ出る線は薄いマスからのほうが2本多い",
  },
  en: {
    figBase: (black, clockwise) => `Example: a loop through every cell${black ? " except the black ones" : ""}${clockwise ? ", travelled clockwise" : ""}`,
    figPost3: "3: the loop turns round the point",
    figPostCorner: "2: the loop turns a corner",
    figPostPass: "2: two lines pass side by side",
    figPost1: "1: a single line crosses",
    figPost0: "0: the loop crosses none of the four borders",
    figPost3Wall: "3 beside a wall: the loop crosses the other three borders",
    figLedgeYes: "Allowed: the way the teeth point",
    figLedgeNo: "Not allowed: the other way",
    figOpposite: "Example: two neighbouring parallel lines run in opposite directions",
    figArrow: "Arrow: a line that is there from the start",
    figLine: "Example: a loop that crosses the grid line twice",
    figLineTally: "2/4 = two of four crossings drawn",
    figLakeYes: "Right: the loop enters the region once and runs through all of it",
    figLakeNo: "Wrong: the loop enters the region twice",
    figPoints: "● inside the loop, ○ outside: the grid points on either side of a line differ, the two ends of a wall or an × agree",
    figChecker: "Example: an area with 4 dark and 5 light cells: 2 more lines leave it from light cells",
  },
};

/** What is printed under figure `key` of a sample in a language. */
function captionOf(lang, key, sample) {
  const kinds = new Set((sample.puzzle.clues || []).map((clue) => clue.kind));
  const text = CAPTIONS[lang][key];
  return typeof text === "function" ? text(sample.puzzle.blocked.includes(true), kinds.has("one-way") || kinds.has("arrow")) : text;
}

/**
 * What the figures show, read from the page: per figure its texts, its box
 * and those of its drawing and of the words under it, and the shapes of the
 * drawing in client coordinates. Of a line the two ends are given, as
 * [x1, y1, x2, y2]; of a ledge also its teeth, each as the two corners of
 * its base and its tip.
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
      const teeth = (path) => {
        const to = path.getScreenCTM();
        return path
          .getAttribute("d")
          .split("M")
          .slice(1)
          .map((tooth) =>
            tooth
              .replace("Z", "")
              .split("L")
              .map((pair) => {
                const [x, y] = pair.trim().split(/\s+/).map(Number);
                const at = new DOMPoint(x, y).matrixTransform(to);
                return [at.x, at.y];
              }),
          );
      };
      const all = (selector) => [...svg.querySelectorAll(selector)];
      const caption = node.querySelector("figcaption");
      const mark = caption.querySelector(".mark");
      const css = getComputedStyle(svg);
      return {
        key: node.dataset.fig,
        role: svg.getAttribute("role"),
        label: svg.getAttribute("aria-label"),
        title: node.title,
        caption: caption.textContent,
        captionBox: rect(caption),
        captionFont: parseFloat(getComputedStyle(caption).fontSize),
        captionShows: caption.offsetParent !== null,
        mark: mark ? [...mark.classList].filter((name) => name !== "mark").join(" ") : "",
        markStroke: mark ? getComputedStyle(mark).stroke : "",
        box: rect(node),
        drawing: rect(svg),
        card: `${css.borderTopWidth} ${css.borderTopStyle} ${css.borderTopColor} ${css.borderTopLeftRadius} ${css.backgroundColor}`,
        grid: all("line.grid:not(.numbered)").length ? getComputedStyle(svg.querySelector("line.grid:not(.numbered)")).stroke : "",
        gridNumbered: all("line.grid.numbered").length ? getComputedStyle(svg.querySelector("line.grid.numbered")).stroke : "",
        frame: rect(svg.querySelector("rect.frame")),
        frameWidth: parseFloat(getComputedStyle(svg.querySelector("rect.frame")).strokeWidth) * (svg.getBoundingClientRect().width / svg.viewBox.baseVal.width),
        segments: all("line.seg").map((line) => ({
          ends: ends(line),
          side: Number(line.getAttribute("data-side")),
          wrong: line.classList.contains("wrong"),
          stroke: getComputedStyle(line).stroke,
        })),
        marks: all("path.x").length,
        crosses: all("path.x").map(centre),
        points: all("circle[data-point]").map((dot) => ({ at: centre(dot), kind: dot.getAttribute("class") })),
        walls: all("line.wall").map((line) => ({ ends: ends(line), stroke: getComputedStyle(line).stroke })),
        blocked: all("rect.blocked").length,
        clockwise: all("path.cw").length,
        posts: all("g.post").map((group) => ({
          at: centre(group.querySelector("circle")),
          n: Number(group.querySelector("text").textContent),
          fill: getComputedStyle(group.querySelector("circle")).fill,
        })),
        ledges: all("g.ledge").map((group) => ({
          ends: ends(group.querySelector("line")),
          teeth: centre(group.querySelector("path")),
          shape: teeth(group.querySelector("path")),
        })),
        arrows: all("g.arrow").map((group) => ({
          ends: ends(group.querySelector("line.arrow-line")),
          stroke: getComputedStyle(group.querySelector("line.arrow-line")).stroke,
          head: centre(group.querySelector("path.arrow-head")),
        })),
        flows: all("path.flow").map((path) => ({ at: centre(path), side: Number(path.getAttribute("data-side")), dir: path.getAttribute("data-dir") })),
        counts: all("text.lc").map((label) => ({
          text: label.textContent,
          fill: getComputedStyle(label.querySelector(".n")).fill,
          size: parseFloat(getComputedStyle(label.querySelector(".n")).fontSize) * (svg.getBoundingClientRect().width / svg.viewBox.baseVal.width),
          box: rect(label),
        })),
        focus: all("line.focus-line").map(ends),
        focusLabels: all("rect.focus-label").map(rect),
        ticks: all("line.tick").map(ends),
        numbered: all("line.grid.numbered").map(ends),
        lakes: all("g.lake").map((group) => ({ bad: group.classList.contains("bad"), stroke: getComputedStyle(group.querySelector("path")).stroke })),
        tints: all('rect[fill^="url(#lake-"]').map(rect),
        shades: all("rect.focus-cell").map((cell) => ({ box: rect(cell), dark: cell.classList.contains("dark"), light: cell.classList.contains("light") })),
        region: all("path.focus-region").length,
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

/** A page with one 6×6 puzzle of corner numbers that has a 0, a 3 and a wall. */
function zeroPage(env) {
  // Four arms round the point in the middle, which no line passes.
  const { n, blocked, lines } = M.fromAscii(`
    ┌──┐┌┐
    └─┐│││
    ┌─┘└┘│
    │┌┐┌─┘
    │││└─┐
    └┘└──┘`);
  const g = new M.Grid(n);
  const clues = [
    { kind: "post", point: g.point(3, 3), n: 0 },
    { kind: "post", point: g.point(2, 2), n: 3 },
    { kind: "wall", side: g.vSide(0, 3) },
  ];
  for (const clue of clues) assert.ok(M.satisfies(n, lines, clue), `the loop breaks ${JSON.stringify(clue)}`);
  assert.equal(M.loopFault(n, blocked, lines), null);
  const doc = {
    version: 2,
    variants: [{ id: "zero", name: { en: "Zero", ja: "ゼロ" }, rules: [{ en: "Numbers.", ja: "数字。" }] }],
    samples: [{ id: "zero-6", variant: "zero", label: { en: "Zero", ja: "ゼロ" }, puzzle: { n, blocked, clues }, solution: lines }],
  };
  writeFileSync(join(env.outDir, "zero.html"), buildPage(env.template, doc));
  return doc.samples[0];
}

// The hard tip of the checkerboard, as a samples file has it.
const CHECKER_TIP = {
  en: "For harder puzzles: colour the cells like a checkerboard. The loop alternates between dark and light cells.",
  ja: "むずかしい問題のコツ：マスを市松模様（濃い・薄い）に塗り分けると、輪は濃いマスと薄いマスを交互に通ります。",
};

// The hard tip of corner numbers, as a samples file has it: it speaks of
// grid points inside and outside the loop.
const POINTS_TIP = {
  en: "For harder puzzles: think of every grid point as lying inside or outside the loop. The frame is outside.",
  ja: "むずかしい問題のコツ：交点を「輪の内側」と「輪の外側」に分けて考えます。外枠は外側です。",
};

/**
 * A page whose one variant has a tip that brings no figure and two that
 * do: that of grid points for boards with walls, and that of the
 * checkerboard for boards without black cells. Two boards of six by six,
 * the second with a wall, and one of four by four with black cells.
 * Returns the samples.
 */
function tipsPage(env) {
  const { n, blocked, lines } = M.fromAscii(snake(6));
  const g = new M.Grid(n);
  const sample = (id, clues) => ({ id, variant: "tips", label: { en: id, ja: id }, puzzle: { n, blocked, clues }, solution: lines });
  const samples = [sample("tips-plain", []), sample("tips-wall", [{ kind: "wall", side: g.vSide(1, 0) }])];
  const round = M.fromAscii("┌──┐\n│##│\n│┌┐│\n└┘└┘");
  samples.push({ id: "tips-black", variant: "tips", label: { en: "black", ja: "black" }, puzzle: { n: round.n, blocked: round.blocked, clues: [] }, solution: round.lines });
  for (const one of samples) verifySample(one);
  const tips = [{ en: "A tip of no figure.", ja: "図のないコツです。" }, { ...POINTS_TIP, when: "walls" }, { ...CHECKER_TIP, when: "open" }];
  const doc = { version: 2, variants: [{ id: "tips", name: { en: "Tips", ja: "コツ" }, rules: [{ en: "A loop.", ja: "輪。" }], tips }], samples };
  writeFileSync(join(env.outDir, "tips.html"), buildPage(env.template, doc));
  return samples;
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
    // the clockwise arrows round the frame, and the words under it say so.
    const [base] = figures;
    const clues = sample.puzzle.clues.map((clue) => clue.kind);
    const black = sample.puzzle.blocked.includes(true);
    const flow = clues.includes("one-way") || clues.includes("arrow");
    assert.equal(base.walls.length, clues.includes("wall") ? 1 : 0, `${sample.id}: walls of the base figure`);
    assert.equal(base.blocked, black ? 2 : 0, `${sample.id}: black cells of the base figure`);
    assert.equal(base.clockwise, flow ? 4 : 0, `${sample.id}: clockwise arrows of the base figure`);
    assert.equal(base.caption, CAPTIONS.ja.figBase(black, flow), sample.id);
    assert.ok(oneLoop(base.segments, black ? 14 : 16), `${sample.id}: the base figure is not one loop through every cell`);
    // The loop keeps clear of the wall.
    for (const wall of base.walls) {
      const [wx, wy] = middle(wall.ends);
      assert.ok(base.segments.every((segment) => Math.hypot(middle(segment.ends)[0] - wx, middle(segment.ends)[1] - wy) > 2), `${sample.id}: the loop of the base figure crosses its wall`);
    }
    if (sample.id.endsWith("-6")) await board.shot(`figures-${sample.id}`, "#rules");
  }
  // Every figure but that of a 0 and those of tips, which no demo board has.
  const elsewhere = ["figPost0", "figPoints", "figChecker"];
  assert.deepEqual([...kinds].sort(), Object.keys(CAPTIONS.ja).filter((key) => !elsewhere.includes(key)).sort(), "the demo boards do not bring every figure");

  // A variant without a sentence has no panel, and no figures.
  const bare = await session.open("fixtures.html", { sample: "fx-stray" });
  assert.equal(await bare.count("#figures figure"), 0);
  await bare.choose("fx-plain");
  assert.deepEqual((await readFigures(bare)).map((figure) => figure.key), ["figBase"]);
});

check("figures: each shows its rule at work on a tiny puzzle, drawn like the board", async (session) => {
  const board = await session.open("demo.html", { sample: "demo-mixed-6", lang: "en" });
  const figures = Object.fromEntries((await readFigures(board)).map((figure) => [figure.key, figure]));
  assert.equal(Object.keys(figures).length, 14);
  for (const figure of Object.values(figures)) {
    assert.equal(figure.role, "img", figure.key);
    assert.equal(figure.marks, 0, `${figure.key}: x marks in a figure`);
    assert.ok(figure.segments.length > 0, figure.key);
  }

  // Corner numbers: as many lines cross the four sides at the point as it says.
  const sides = { N: [0, -1], E: [1, 0], S: [0, 1], W: [-1, 0] };
  const crossed = (figure) => {
    const [post] = figure.posts;
    const cell = length(figure.segments[0].ends);
    return Object.keys(sides).filter((dir) =>
      figure.segments.some((segment) => {
        const [mx, my] = middle(segment.ends);
        return near(mx, post.at[0] + (sides[dir][0] * cell) / 2) && near(my, post.at[1] + (sides[dir][1] * cell) / 2);
      }),
    );
  };
  const opposite = { N: "S", S: "N", E: "W", W: "E" };
  for (const [key, n] of [["figPost3", 3], ["figPostCorner", 2], ["figPostPass", 2], ["figPost1", 1], ["figPost3Wall", 3]]) {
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
  // A 3 beside a wall: the wall lies on the one side the loop does not cross.
  {
    const figure = figures.figPost3Wall;
    const [free] = Object.keys(sides).filter((dir) => !crossed(figure).includes(dir));
    const cell = length(figure.segments[0].ends);
    assert.equal(figure.walls.length, 1, "the figure of a 3 beside a wall has no wall");
    const [wx, wy] = middle(figure.walls[0].ends);
    assert.ok(near(wx, figure.posts[0].at[0] + (sides[free][0] * cell) / 2) && near(wy, figure.posts[0].at[1] + (sides[free][1] * cell) / 2), `the wall is not on the ${free} side of the 3`);
    assert.equal(figures.figPost3.walls.length, 0);
  }

  // Ledges: the same ledge in both, with its teeth on the east face. The
  // loop runs east over it, towards the teeth, where that is right, and
  // west, against them, where it is wrong, and there the line is red.
  for (const [key, allowed] of [["figLedgeYes", true], ["figLedgeNo", false]]) {
    const figure = figures[key];
    assert.equal(figure.ledges.length, 1, key);
    const [ledge] = figure.ledges;
    const [lx, ly] = middle(ledge.ends);
    assert.ok(shows(figure, [lx, ly]), `${key}: the ledge is out of sight`);
    assert.ok(shows(figure, ledge.ends.slice(0, 2)) && shows(figure, ledge.ends.slice(2)), `${key}: the ledge is cut off`);
    const over = figure.segments.filter((segment) => near(middle(segment.ends)[0], lx) && near(middle(segment.ends)[1], ly));
    assert.equal(over.length, 1, `${key}: nothing crosses the ledge`);
    const [chevron] = figure.flows.filter((flow) => flow.side === over[0].side);
    assert.equal(chevron.dir, allowed ? "E" : "W", key);
    assert.ok(ledge.teeth[0] > lx, `${key}: the teeth are on the west face`);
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

  // An arrow: a given piece of the loop, whole in the figure, with the
  // line of the loop going on at both of its ends.
  {
    const figure = figures.figArrow;
    assert.equal(figure.arrows.length, 1, "the figure of an arrow has no arrow");
    const [arrow] = figure.arrows;
    assert.ok(shows(figure, arrow.ends.slice(0, 2)) && shows(figure, arrow.ends.slice(2)) && shows(figure, arrow.head), "the arrow is cut off");
    assert.ok(near(arrow.ends[1], arrow.ends[3]) && arrow.ends[2] > arrow.ends[0], "the arrow does not point east");
    for (const end of [arrow.ends.slice(0, 2), arrow.ends.slice(2)]) {
      const joined = figure.segments.filter((segment) => [segment.ends.slice(0, 2), segment.ends.slice(2)].some(([x, y]) => near(x, end[0]) && near(y, end[1])));
      assert.equal(joined.length, 1, "the loop does not go on at an end of the arrow");
    }
    assert.ok(oneLoop([...figure.segments, { ends: arrow.ends }], 36), "arrow and lines are not one loop");
  }

  // A line count: the grid line is traced from edge to edge in one piece,
  // as a hint marks the line it rests on, with the number in the margin
  // marked as well; the number reads drawn/wanted, and the loop crosses the
  // line that many times.
  const line = figures.figLine;
  assert.deepEqual(line.counts.map((label) => label.text), ["2/2"]);
  const crossings = (figure) => {
    const traced = figure.focus;
    assert.equal(traced.length, 1, `${figure.key}: the grid line is traced in ${traced.length} pieces`);
    assert.ok(near(traced[0][1], traced[0][3]), `${figure.key}: the grid line is not traced straight`);
    assert.ok(near(Math.min(traced[0][0], traced[0][2]), figure.frame.left, 2), figure.key);
    assert.ok(near(Math.max(traced[0][0], traced[0][2]), figure.frame.right, 2), figure.key);
    // The number stands as it does beside the board: nothing behind it, at
    // the end of a tick on its grid line, which is the traced one.
    const [label] = figure.counts;
    assert.equal(figure.focusLabels.length, 0, `${figure.key}: the number has a mark behind it`);
    assert.deepEqual([figure.ticks.length, figure.numbered.length], [1, 1], figure.key);
    const [tick] = figure.ticks;
    assert.ok(near(tick[1], traced[0][1]) && near(tick[3], traced[0][1]) && near(tick[2], figure.frame.left, 2), `${figure.key}: the tick runs ${tick}`);
    assert.ok(tick[2] - tick[0] >= 3 && tick[0] >= label.box.right - 1, `${figure.key}: the tick runs ${tick}, the number ends at ${label.box.right}`);
    assert.ok(near(figure.numbered[0][1], traced[0][1]), `${figure.key}: another grid line has the number`);
    return figure.segments.filter((segment) => near(middle(segment.ends)[1], traced[0][1]) && !near(segment.ends[1], segment.ends[3])).length;
  };
  assert.equal(crossings(line), 2, "the loop does not cross the traced line twice");
  assert.ok(oneLoop(line.segments, 16));
  // How a count reads while it is open: two of four crossings are drawn,
  // on a loop that is not closed yet.
  const tally = figures.figLineTally;
  assert.deepEqual(tally.counts.map((label) => label.text), ["2/4"]);
  assert.equal(crossings(tally), 2, "two crossings of four are not what is drawn");
  assert.ok(tally.segments.length < 16 && !oneLoop(tally.segments, tally.segments.length), "the loop of the open count is closed");
  for (const figure of [line, tally]) {
    const [label] = figure.counts;
    assert.ok(label.size >= 12, `${figure.key}: the number is ${label.size} px high`);
    assert.ok(label.box.left >= figure.drawing.left && label.box.right <= figure.frame.left, `${figure.key}: the number is not in the margin`);
  }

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

  // The same shapes and colours as on the board: a line, a wall, a number
  // and an arrow look in a figure as they do there, a kept clue included.
  const sample = demo(session, "demo-mixed-6");
  const given = M.givenSides(sample.puzzle.n, sample.puzzle.blocked, sample.puzzle.clues);
  const lineOn = sample.solution.findIndex((on, side) => on && !given.includes(side));
  await board.sync();
  await board.drag(board.grid.sideCells(lineOn));
  const onBoard = await board.page.evaluate(() => {
    const look = (selector, property) => getComputedStyle(document.querySelector(selector))[property];
    return {
      line: look("#l-loop line.seg", "stroke"),
      wall: look("#l-bars line.wall", "stroke"),
      post: look("#l-labels g.post:not(.ok):not(.bad) circle", "fill"),
      count: look("#l-labels text.lc .n", "fill"),
      arrow: look("#l-arrows line.arrow-line", "stroke"),
    };
  });
  assert.equal(figures.figBase.segments[0].stroke, onBoard.line);
  assert.equal(figures.figBase.walls[0].stroke, onBoard.wall);
  for (const key of ["figPost3", "figPostCorner", "figPostPass", "figPost1", "figPost3Wall"]) assert.equal(figures[key].posts[0].fill, onBoard.post, `${key}: the number is not drawn as on the board`);
  assert.equal(figures.figPost3Wall.walls[0].stroke, onBoard.wall);
  assert.equal(line.counts[0].fill, onBoard.count);
  assert.equal(figures.figArrow.arrows[0].stroke, onBoard.arrow);
  await board.shot("figures-mixed-desktop");
});

check("figures: a ledge has the same teeth in a figure as on the board, clear of the line that crosses it", async (session) => {
  // Per tooth of a ledge on a side from `start`, `cell` px long: where it
  // stands along the side, half the width of its base and its height, each
  // as a share of the side.
  const shape = (teeth, vertical, start, cell) => {
    const [along, across] = vertical ? [1, 0] : [0, 1];
    return teeth
      .map(([a, b, tip]) => ({
        at: ((a[along] + b[along]) / 2 - start) / cell,
        base: Math.abs(a[along] - b[along]) / 2 / cell,
        height: Math.abs(tip[across] - a[across]) / cell,
      }))
      .sort((x, y) => x.at - y.at);
  };
  const same = (seen, where) => {
    assert.equal(seen.length, 4, `${where}: ${seen.length} teeth`);
    seen.forEach((tooth, k) => {
      assert.ok(near(tooth.at, [0.12, 0.3, 0.7, 0.88][k], 0.012), `${where}: tooth ${k} stands at ${tooth.at}`);
      assert.ok(near(tooth.base, 0.085, 0.012) && near(tooth.height, 0.15, 0.012), `${where}: tooth ${k} is ${JSON.stringify(tooth)}`);
      // A line that crosses the side takes the middle of it: 0.19 of a cell at the most.
      assert.ok(tooth.at + tooth.base <= 0.4 || tooth.at - tooth.base >= 0.6, `${where}: tooth ${k} stands where a line crosses`);
    });
  };

  for (const device of ["desktop", "phone"]) {
    const board = await session.open("demo.html", { device, sample: "demo-one-way-6" });
    await board.sync();
    const { left, top, cell } = board.view;
    const g = board.grid;
    // On the board.
    const ledges = await board.page.$$eval("#l-bars g.ledge", (nodes) =>
      nodes.map((node) => {
        const path = node.querySelector("path");
        const to = path.getScreenCTM();
        const teeth = path
          .getAttribute("d")
          .split("M")
          .slice(1)
          .map((tooth) =>
            tooth
              .replace("Z", "")
              .split("L")
              .map((pair) => {
                const [x, y] = pair.trim().split(/\s+/).map(Number);
                const at = new DOMPoint(x, y).matrixTransform(to);
                return [at.x, at.y];
              }),
          );
        return { clue: Number(node.dataset.clue), teeth };
      }),
    );
    const sample = demo(session, "demo-one-way-6");
    assert.ok(ledges.length >= 3);
    for (const ledge of ledges) {
      const side = sample.puzzle.clues[ledge.clue].side;
      const vertical = g.isVSide(side);
      const [pr, pc] = g.pointRC(g.sidePoints(side)[0]);
      same(shape(ledge.teeth, vertical, vertical ? top + pr * cell : left + pc * cell, cell), `${device}, ledge of clue ${ledge.clue} on the board`);
    }
    // In the two figures: the ledge is on a vertical side, one cell long.
    for (const figure of (await readFigures(board)).filter((entry) => entry.key.startsWith("figLedge"))) {
      const [ledge] = figure.ledges;
      const side = length(figure.segments[0].ends);
      const start = (ledge.ends[1] + ledge.ends[3]) / 2 - side / 2;
      same(shape(ledge.shape, true, start, side), `${device}, ${figure.key}`);
      // All four teeth show, none under the line.
      for (const tooth of ledge.shape) for (const corner of tooth) assert.ok(shows(figure, corner), `${device}, ${figure.key}: a tooth is cut off`);
    }
    await session.close();
  }
});

check("figures: a puzzle with a 0 brings the figure of a 0, where no line crosses at the point", async (session) => {
  const sample = zeroPage(session.env);
  const board = await session.open("zero.html", { device: "phone" });
  const figures = await readFigures(board);
  assert.deepEqual(figures.map((figure) => figure.key), expected(sample));
  assert.deepEqual(figures.map((figure) => figure.key).slice(-2), ["figPost0", "figPost3Wall"]);
  const zero = figures.find((figure) => figure.key === "figPost0");
  assert.equal(zero.caption, CAPTIONS.ja.figPost0);
  assert.deepEqual(zero.posts.map((post) => post.n), [0]);
  const [post] = zero.posts;
  assert.ok(near(post.at[0], (zero.drawing.left + zero.drawing.right) / 2, 1.5) && near(post.at[1], (zero.drawing.top + zero.drawing.bottom) / 2, 1.5), "the 0 is not in the middle");
  // No line passes between two of the four cells round the point, and
  // each of the four has its piece of the loop.
  const cell = length(zero.segments[0].ends);
  const beside = zero.segments.filter((segment) => Math.hypot(middle(segment.ends)[0] - post.at[0], middle(segment.ends)[1] - post.at[1]) < cell * 0.6);
  assert.equal(beside.length, 0, "a line crosses a side at the 0");
  const round = zero.segments.filter((segment) => shows(zero, middle(segment.ends)));
  assert.ok(round.length >= 4, `only ${round.length} lines show round the 0`);
  assert.ok(oneLoop(zero.segments, 36), "the loop of the figure is not one loop through every cell");
  await board.shot("figures-zero-phone");
  await language(board, "en");
  assert.equal((await readFigures(board)).find((figure) => figure.key === "figPost0").caption, CAPTIONS.en.figPost0);
  await session.close();

  // A board of corner numbers without a 0 has no such figure.
  const none = await session.open("demo.html", { device: "phone", sample: "demo-posts-6" });
  assert.ok(demo(session, "demo-posts-6").puzzle.clues.every((clue) => clue.kind !== "post" || clue.n !== 0));
  const keys = (await readFigures(none)).map((figure) => figure.key);
  assert.ok(keys.includes("figPost3") && !keys.includes("figPost0"), `the figures of a board without a 0: ${keys}`);
});

check("figures: each has what it shows printed under it in the language of the page, some with a mark", async (session) => {
  const board = await session.open("demo.html", { sample: "demo-mixed-6" });
  const sample = demo(session, "demo-mixed-6");
  const marks = { figLedgeYes: "yes", figLedgeNo: "no", figLakeYes: "yes", figLakeNo: "no" };
  const names = {};
  for (const lang of ["ja", "en"]) {
    await language(board, lang);
    const figures = await readFigures(board);
    names[lang] = figures.map((figure) => figure.caption);
    for (const figure of figures) {
      const where = `${lang} ${figure.key}`;
      assert.equal(figure.caption, captionOf(lang, figure.key, sample), where);
      // The same words name the drawing for a reader that does not see it; no tooltip repeats them.
      assert.equal(figure.label, figure.caption, where);
      assert.equal(figure.title, "", where);
      // English is plain ASCII; Japanese is not.
      assert.equal(/^[\x20-\x7e]+$/.test(figure.caption), lang === "en", `${where}: ${figure.caption}`);
      assert.equal(figure.mark, marks[figure.key] || "", where);
      // Printed: on show, under the drawing, in letters of 11 px at least.
      assert.ok(figure.captionShows && figure.captionBox.height >= 12, `${where}: the words do not show`);
      assert.ok(figure.captionBox.top >= figure.drawing.bottom, `${where}: the words are not under the drawing`);
      assert.ok(figure.captionFont >= 11, `${where}: letters of ${figure.captionFont} px`);
    }
  }
  assert.equal(new Set([...names.ja, ...names.en]).size, 28, "two figures share their words");

  // The words of the base rule follow the board: no black cell and no
  // direction of travel here.
  await board.choose("demo-posts-6");
  assert.equal((await readFigures(board))[0].caption, "Example: a loop through every cell");
  await language(board, "ja");
  assert.equal((await readFigures(board))[0].caption, "例：すべてのマスを通る輪");
  await board.choose("demo-walls-6");
  assert.equal((await readFigures(board))[0].caption, "例：黒マス以外のすべてのマスを通る輪");
  await board.choose("demo-one-way-6");
  assert.equal((await readFigures(board))[0].caption, "例：すべてのマスを通る輪（時計回りに進む）");
});

/** The contrast ratio of a colour "rgb(r, g, b)" against white. */
function onWhite(rgb) {
  const [r, g, b] = rgb.match(/[\d.]+/g).map((part) => {
    const c = Number(part) / 255;
    return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
  });
  return 1.05 / (0.2126 * r + 0.7152 * g + 0.0722 * b + 0.05);
}

check("figures (phone): at least 88 px wide, inside the screen, and folded away with the rules", async (session) => {
  const board = await session.open("demo.html", { device: "phone" });
  // Where the parts of the page are, from the top of the page.
  const boxes = () =>
    board.page.evaluate(() => {
      const box = (id) => {
        const node = document.getElementById(id);
        const rect = node.getBoundingClientRect();
        return { left: rect.left, top: rect.top + scrollY, right: rect.right, bottom: rect.bottom + scrollY, height: rect.height, shown: node.offsetParent !== null };
      };
      const stroke = (selector) => {
        const node = document.querySelector(selector);
        return node ? getComputedStyle(node).stroke : "";
      };
      return {
        rules: box("rules"),
        text: box("rules-text"),
        figures: box("figures"),
        board: box("board"),
        scrollWidth: document.documentElement.scrollWidth,
        // How the board draws a grid line without a number and one with a
        // number, where it has one of the kind.
        boardGrid: stroke("#l-grid line.grid:not(.numbered)"),
        boardNumbered: stroke("#l-grid line.grid.numbered"),
      };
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
        // A square drawing, large enough to read, with its words under it in the same column.
        assert.ok(figure.drawing.width >= 88 && figure.drawing.width <= 130, `${where}: ${figure.key} is ${figure.drawing.width} px wide`);
        assert.ok(near(figure.drawing.height, figure.drawing.width, 0.5), `${where}: ${figure.key} is ${figure.drawing.width} by ${figure.drawing.height} px`);
        assert.ok(figure.box.left >= 8 && figure.box.right <= 382, `${where}: ${figure.key} leaves the screen`);
        assert.ok(figure.captionBox.left >= figure.box.left - 0.5 && figure.captionBox.right <= figure.box.right + 0.5, `${where}: the words of ${figure.key} leave its column`);
        assert.ok(figure.captionBox.bottom <= figure.box.bottom + 0.5, `${where}: the words of ${figure.key} leave the figure`);
        // Every figure stands on the same card, and the grid inside it is
        // dark enough to show which border a line crosses.
        assert.equal(figure.card, figures[0].card, `${where}: ${figure.key} has a card of its own kind`);
        if (figure.grid) {
          assert.ok(onWhite(figure.grid) >= 2.3, `${where}: the grid of ${figure.key} is ${figure.grid}`);
          if (seen.boardGrid) assert.ok(onWhite(figure.grid) > onWhite(seen.boardGrid) + 0.8, `${where}: the grid of ${figure.key} is no darker than that of the board`);
        }
        // A grid line with a number is stronger than the others in a
        // figure as on the board, and darker in the figure than on the board.
        if (figure.gridNumbered) {
          assert.ok(onWhite(figure.gridNumbered) > onWhite(figure.grid) + 0.8, `${where}: the numbered grid line of ${figure.key} is ${figure.gridNumbered}, the others ${figure.grid}`);
          assert.ok(seen.boardNumbered && onWhite(figure.gridNumbered) > onWhite(seen.boardNumbered) + 0.8, `${where}: the numbered grid line of ${figure.key} is no darker than that of the board`);
        }
      }
      // The first figure is a board like the others are parts of one: its
      // frame stands inside the card, clear of the edge, and is no bar round it.
      const [base] = figures;
      const inset = Math.min(base.frame.left - base.drawing.left, base.drawing.right - base.frame.right, base.frame.top - base.drawing.top, base.drawing.bottom - base.frame.bottom);
      assert.ok(inset >= 4, `${where}: the frame of the first figure is ${inset} px from the edge of its card`);
      assert.ok(base.frameWidth <= 2.5, `${where}: the frame of the first figure is ${base.frameWidth} px thick`);
      // No two figures overlap.
      for (const a of figures) {
        for (const b of figures) {
          if (a === b) continue;
          const apart = a.box.right <= b.box.left || b.box.right <= a.box.left || a.box.bottom <= b.box.top || b.box.bottom <= a.box.top;
          assert.ok(apart, `${where}: ${a.key} and ${b.key} overlap`);
        }
      }
      // Up to four figures are one row; a single figure stands beside the
      // sentences and costs no line of its own.
      if (figures.length <= 4) assert.ok(figures.every((figure) => near(figure.box.top, figures[0].box.top)), `${where}: more than one row of figures`);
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

  // A narrower phone: still inside the screen, and no smaller.
  const narrow = await session.open("demo.html", { device: "narrow", sample: "demo-mixed-10" });
  assert.equal(await narrow.page.evaluate(() => document.documentElement.scrollWidth), 375);
  for (const figure of await readFigures(narrow)) {
    assert.ok(figure.box.left >= 0 && figure.box.right <= 375, figure.key);
    assert.ok(figure.drawing.width >= 88, `${figure.key} is ${figure.drawing.width} px wide on the narrow phone`);
  }
});

/**
 * Asserts that the figures on a desktop page stand as the panel is lowest:
 * beside the sentences in rows of equal length of up to five, or in rows
 * under them. Tries each and puts the page back as it was.
 */
async function lowest(board, where) {
  const tried = await board.page.evaluate(() => {
    const rules = document.getElementById("rules");
    const figures = document.getElementById("figures");
    const count = figures.children.length;
    const height = () => rules.getBoundingClientRect().height;
    const was = [figures.style.getPropertyValue("--cols"), rules.classList.contains("under")];
    const seen = height();
    const others = [];
    for (let cols = 1; cols <= Math.min(5, count); cols++) {
      const rows = Math.ceil(count / cols);
      if (count - (rows - 1) * cols < cols - 1) continue;
      rules.classList.remove("under");
      figures.style.setProperty("--cols", String(cols));
      others.push([`${cols} beside`, height()]);
    }
    rules.classList.add("under");
    others.push(["under", height()]);
    figures.style.setProperty("--cols", was[0]);
    rules.classList.toggle("under", was[1]);
    return { seen, others, back: height() };
  });
  assert.equal(tried.back, tried.seen, `${where}: the page was not put back`);
  for (const [name, height] of tried.others) assert.ok(tried.seen <= height + 0.5, `${where}: the panel is ${tried.seen} px high, ${height} px with the figures ${name}`);
}

/**
 * A page with one puzzle of one-way on a board of eight by eight that brings
 * five figures (a ledge and an arrow), under rules as long as those of a
 * samples file.
 */
function squeezePage(env) {
  const { n, blocked, lines } = M.fromAscii(snake(8));
  const g = new M.Grid(n);
  const clues = [
    { kind: "one-way", side: g.vSide(0, 1), forward: true },
    { kind: "arrow", cell: g.cell(0, 0), dir: "E" },
  ];
  const sample = { id: "squeeze-8", variant: "squeeze", label: { en: "Squeeze", ja: "Squeeze" }, puzzle: { n, blocked, clues }, solution: lines };
  verifySample(sample);
  const long = (k) => ({ en: `Rule ${k}: ${"a sentence of a rule that goes on for a while, ".repeat(3)}and ends.`, ja: `ルール${k}：${"しばらく続くルールの文です。".repeat(5)}` });
  const doc = { version: 2, variants: [{ id: "squeeze", name: { en: "Squeeze", ja: "Squeeze" }, rules: [1, 2, 3, 4, 5].map(long), tips: [long(6), long(7)] }], samples: [sample] };
  writeFileSync(join(env.outDir, "squeeze.html"), buildPage(env.template, doc));
}

check("figures (desktop): five figures beside long rules leave the board larger than in one row", async (session) => {
  squeezePage(session.env);
  const board = await session.open("squeeze.html", { viewport: { width: 1280, height: 900 }, lang: "en" });
  const figures = await readFigures(board);
  assert.equal(figures.length, 5);
  const rows = new Set(figures.map((figure) => Math.round(figure.box.top))).size;
  assert.ok(rows > 1, "the five figures stand in one row");
  await lowest(board, "squeeze");
  const cell = (await board.sync()).cell;
  const panel = await board.page.evaluate(() => document.getElementById("rules").getBoundingClientRect().height);
  await board.shot("figures-desktop-squeeze");
  // A window that grows from one column to two: the figures stand anew,
  // as the panel is lowest there.
  const grown = await session.open("squeeze.html", { viewport: { width: 900, height: 900 }, lang: "en" });
  await grown.page.setViewportSize({ width: 1280, height: 900 });
  await grown.page.waitForTimeout(200);
  await lowest(grown, "squeeze, grown to 1280 px");
  // The five in one row beside the sentences, as the page had them before:
  // the sentences are squeezed, the panel is higher and the board smaller.
  await board.page.addStyleTag({ content: "#rules #figures { flex: 0 0 auto !important; grid-template-columns: repeat(5, 104px) !important; }" });
  await board.page.evaluate(() => window.dispatchEvent(new Event("resize")));
  await board.page.waitForTimeout(200);
  const one = await board.page.evaluate(() => ({ panel: document.getElementById("rules").getBoundingClientRect().height, cell: window.loopPlayer.view().cell }));
  assert.equal(new Set((await readFigures(board)).map((figure) => Math.round(figure.box.top))).size, 1);
  assert.ok(one.panel > panel + 20, `the panel is ${panel} px high, ${one.panel} px with the figures in one row`);
  assert.ok(cell > one.cell, `the board has cells of ${cell} px, ${one.cell} px with the figures in one row`);
});

check("figures (desktop): at least 104 px wide, beside the sentences", async (session) => {
  const board = await session.open("demo.html", { sample: "demo-posts-10", viewport: { width: 1280, height: 860 } });
  const measure = () =>
    board.page.evaluate(() => {
      const box = (id) => document.getElementById(id).getBoundingClientRect().toJSON();
      return { rules: box("rules"), text: box("rules-text"), figures: box("figures"), board: box("board"), page: document.documentElement.scrollHeight };
    });
  for (const id of ["demo-walls-10", "demo-posts-10", "demo-one-way-10", "demo-line-counts-10", "demo-lakes-10"]) {
    await board.choose(id);
    const seen = await measure();
    const figures = await readFigures(board);
    assert.ok(seen.figures.left >= seen.text.right + 10, `${id}: the figures are not beside the sentences`);
    assert.ok(near(seen.figures.top, seen.text.top), `${id}: the figures do not start with the sentences`);
    assert.ok(seen.figures.right <= seen.rules.right + 0.5, `${id}: the figures leave the panel`);
    for (const figure of figures) {
      assert.ok(figure.drawing.width >= 104 && near(figure.drawing.height, figure.drawing.width, 0.5), `${id}: ${figure.key} is ${figure.drawing.width} by ${figure.drawing.height} px`);
      assert.ok(figure.captionFont >= 12, `${id}: the words of ${figure.key} are ${figure.captionFont} px high`);
    }
    // The sentences keep a width to read, and the panel is as high as the higher of the two.
    assert.ok(seen.text.width >= 420, `${id}: the sentences are ${seen.text.width} px wide`);
    assert.ok(near(seen.rules.height, Math.max(seen.text.height, seen.figures.height)), id);
    assert.ok(seen.page <= 860, `${id}: the page is ${seen.page} px high`);
    await lowest(board, id);
  }
  await board.shot("figures-desktop-lakes");

  // Fourteen figures, in rows of equal length or under the sentences.
  await board.choose("demo-mixed-10");
  const many = await readFigures(board);
  assert.equal(many.length, 14);
  const tops = [...new Set(many.map((figure) => Math.round(figure.box.top)))];
  const rows = tops.map((top) => many.filter((figure) => Math.round(figure.box.top) === top).length);
  assert.ok(rows.every((length) => length >= rows[0] - 1 && length <= rows[0]), `rows of ${rows}`);
  for (const figure of many) assert.ok(figure.drawing.width >= 104, `${figure.key} is ${figure.drawing.width} px wide`);
  await lowest(board, "demo-mixed-10");
  await board.shot("figures-desktop-mixed");
});

check("figures: a tip of grid points inside and outside brings them, with a wall and an x whose ends agree", async (session) => {
  tipsPage(session.env);
  for (const lang of ["ja", "en"]) {
    const board = await session.open("tips.html", { device: "phone", sample: "tips-plain", lang });
    // The tip is for boards with walls: so is its figure.
    assert.deepEqual((await readFigures(board)).map((figure) => figure.key), ["figBase", "figChecker"], lang);
    await board.choose("tips-wall");
    const figures = await readFigures(board);
    assert.deepEqual(figures.map((figure) => figure.key), ["figBase", "figPoints", "figChecker"], lang);
    // A board with black cells has neither tip.
    await board.choose("tips-black");
    assert.deepEqual((await readFigures(board)).map((figure) => figure.key), ["figBase"], lang);
    await board.choose("tips-wall");
    const figure = figures[1];
    assert.equal(figure.caption, CAPTIONS[lang].figPoints, lang);
    // The two marks in the words are drawn as on the board.
    assert.deepEqual(await board.page.$$eval('#figures figure[data-fig="figPoints"] figcaption span', (nodes) => nodes.map((node) => node.className)), ["dot-in", "dot-out"]);
    // Every grid point off the frame is marked, inside as the loop has it.
    assert.ok(oneLoop(figure.segments, 16), lang);
    const cell = length(figure.segments[0].ends);
    const markAt = ([x, y]) => {
      const found = figure.points.filter((point) => near(point.at[0], x, 1.5) && near(point.at[1], y, 1.5));
      assert.ok(found.length <= 1, `${lang}: two marks at ${x}, ${y}`);
      return found.length ? found[0].kind : "frame";
    };
    assert.equal(figure.points.length, 9, lang);
    assert.deepEqual([figure.points.filter((point) => point.kind === "pt-in").length, figure.points.filter((point) => point.kind === "pt-out").length], [7, 2], lang);
    // A side that a line crosses has ends of either kind; one that the loop
    // does not cross, under the wall and the x, ends of one kind.
    const ends = ([x, y], vertical) => (vertical ? [[x, y - cell / 2], [x, y + cell / 2]] : [[x - cell / 2, y], [x + cell / 2, y]]);
    for (const segment of figure.segments) {
      const [a, b] = ends(middle(segment.ends), near(segment.ends[1], segment.ends[3])).map(markAt);
      if (a !== "frame" && b !== "frame") assert.notEqual(a, b, `${lang}: a line crosses between two points of one kind`);
    }
    assert.equal(figure.walls.length, 1, lang);
    assert.equal(figure.crosses.length, 1, lang);
    const kinds = [];
    for (const [at, vertical] of [[middle(figure.walls[0].ends), near(figure.walls[0].ends[0], figure.walls[0].ends[2])], [figure.crosses[0], true]]) {
      const [a, b] = ends(at, vertical).map(markAt);
      assert.ok(a === b && a !== "frame", `${lang}: the ends of a side without a line are ${a} and ${b}`);
      kinds.push(a);
    }
    // One of the two is between points outside, the other between points inside.
    assert.deepEqual(kinds.sort(), ["pt-in", "pt-out"], lang);
    if (lang === "ja") await board.shot("figures-points-phone", "#rules");
    await session.close();
  }
});

check("figures: a tip of the checkerboard brings an area of four dark and five light cells, from which two more lines leave at light cells", async (session) => {
  tipsPage(session.env);
  for (const lang of ["ja", "en"]) {
    const board = await session.open("tips.html", { device: "phone", sample: "tips-plain", lang });
    const figure = (await readFigures(board)).find((entry) => entry.key === "figChecker");
    assert.equal(figure.caption, CAPTIONS[lang].figChecker, lang);
    assert.ok(oneLoop(figure.segments, 16), lang);
    // The area: three by three cells in two shades, with an outline round it.
    assert.equal(figure.shades.length, 9, lang);
    assert.equal(figure.region, 1, lang);
    const dark = figure.shades.filter((cell) => cell.dark);
    const light = figure.shades.filter((cell) => cell.light);
    assert.deepEqual([dark.length, light.length], [4, 5], lang);
    // A checkerboard: two cells that share a side have two shades.
    const cell = length(figure.segments[0].ends);
    const centre = (box) => [(box.left + box.right) / 2, (box.top + box.bottom) / 2];
    for (const a of figure.shades) {
      for (const b of figure.shades) {
        const [[ax, ay], [bx, by]] = [centre(a.box), centre(b.box)];
        if (near(Math.hypot(ax - bx, ay - by), cell, 1.5)) assert.notEqual(a.dark, b.dark, `${lang}: two neighbours of one shade`);
      }
    }
    // Count the lines that leave it, by the shade of the cell they leave.
    const inside = ([x, y]) => figure.shades.find((one) => x > one.box.left && x < one.box.right && y > one.box.top && y < one.box.bottom);
    const leave = { dark: 0, light: 0 };
    for (const segment of figure.segments) {
      const [a, b] = [inside(segment.ends.slice(0, 2)), inside(segment.ends.slice(2))];
      if (!a === !b) continue;
      leave[(a || b).dark ? "dark" : "light"]++;
    }
    assert.deepEqual(leave, { dark: 1, light: 3 }, `${lang}: lines leave the area ${JSON.stringify(leave)}`);
    assert.equal(leave.light - leave.dark, 2 * (light.length - dark.length), lang);
    if (lang === "ja") await board.shot("figures-checker-phone", "#rules");
    await session.close();
  }
});

