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
    // The sum stays on one line: its parts are joined by spaces that do not break.
    figRow: "例：外枠沿いの行。となりの格子線の数字が2なので、行の中の線は 4\u00a0−\u00a01\u00a0＝\u00a03\u00a0本",
    figLineChecker: "例：数字2の格子線。片側のマスは濃い・薄いが同数なので、濃いマスから1回、薄いマスから1回",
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
    figRow: "Example: a row along the frame. The grid line next to it has the number 2, so the row holds 4\u00a0−\u00a01\u00a0=\u00a03 lines",
    figLineChecker: "Example: a grid line with the number 2. The cells on one side are as many dark as light, so the loop crosses once from a dark and once from a light cell",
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
          n: Number(label.querySelector(".n").textContent),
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

// The hard tip of the checkerboard, as a samples file has it for boards
// without black cells: it speaks of a part of the board with k more dark
// cells than light ones.
const CHECKER_TIP = {
  en: "For harder puzzles: colour the cells like a checkerboard. The loop alternates between dark and light cells, so if a part of the board has k more dark cells than light ones, the lines that leave it from dark cells outnumber those that leave it from light cells by 2k.",
  ja: "むずかしい問題のコツ：マスを市松模様（濃い・薄い）に塗り分けると、輪は濃いマスと薄いマスを交互に通ります。盤面のある範囲に濃いマスが薄いマスより k 個多ければ、その範囲から外へ出る線は、濃いマスからのほうが薄いマスからより 2k 本多くなります。",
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
  const elsewhere = ["figPost0", "figPoints", "figChecker", "figRow", "figLineChecker"];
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


// The tip of the base rule, which every variant has first and which brings
// no figure, as a samples file has it.
const EARLY_LOOP_TIP = {
  en: "Never close a loop early: when the two ends of one chain of lines are neighbours, the side between them gets an ×, unless that line completes the whole loop.",
  ja: "輪を早く閉じすぎてはいけません。ひとつながりの線の両端がとなり合っているとき、そのあいだの辺は×です（その1本で輪全体が完成する場合を除きます）。",
};

// The tips of line counts that bring figures, as a samples file has them:
// that of the lines inside a row, that of one grid line on boards without
// and with black cells, and that of any part of the board.
const ROW_TIP = {
  en: "The lines that join the cells of a row (or column) are as many as its cells, less half the sum of the numbers of the two grid lines beside it (both need a number; the frame counts as 0). For example, if the grid line next to a row along the frame has the number 2, the row has just one line fewer than cells, so all its cells are joined in one straight run.",
  ja: "行（または列）の中でマスどうしをつなぐ線の本数は、その行のマスの数から、両側の格子線の数字の合計の半分を引いた数です（両側とも数字が必要です。外枠は0と数えます）。たとえば、外枠沿いの行のとなりの格子線の数字が2なら、線はマスの数より1本少ないだけなので、その行のマスはすべてまっすぐ1本につながります。",
};
const LINE_TIP_OPEN = {
  en: "For fairly hard puzzles: colour the cells like a checkerboard. The loop alternates between dark and light cells. Now take all the cells on one side of a grid line. On a board without black cells they are as many dark as light, so the loop crosses that grid line as often from the dark cells of that side as from its light cells. A grid line with the number 4, for example, is crossed twice from dark cells and twice from light cells. Once the crossings from one colour are all drawn, every other place where the loop could cross from a cell of that colour gets an ×.",
  ja: "ややむずかしい問題のコツ：マスを市松模様（濃い・薄い）に塗り分けると、輪は濃いマスと薄いマスを交互に通ります。そこで、格子線の片側にあるマス全部を見ます。黒マスのない盤面では濃いマスと薄いマスが同数なので、輪がその格子線を横切る回数は、その側の濃いマスからと薄いマスからで同じになります。たとえば数字4の格子線は、濃いマスから2回、薄いマスから2回横切ります。片方の色からの回数がそろったら、その色のマスから横切れる残りの場所はすべて×です。",
};
const LINE_TIP_BLOCKED = {
  en: "For fairly hard puzzles: colour the cells other than the black ones like a checkerboard. The loop alternates between dark and light cells. Now count all the cells on one side of a grid line. If they are as many dark as light, the loop crosses that grid line as often from the dark cells of that side as from its light cells. If one colour has one cell more, two more crossings come from the cells of that colour. Once the crossings from one colour are all drawn, every other place where the loop could cross from a cell of that colour gets an ×.",
  ja: "ややむずかしい問題のコツ：黒マス以外のマスを市松模様（濃い・薄い）に塗り分けると、輪は濃いマスと薄いマスを交互に通ります。そこで、格子線の片側にあるマス全部を数えます。濃いマスと薄いマスが同数なら、輪がその格子線を横切る回数は、その側の濃いマスからと薄いマスからで同じになります。どちらかの色が1個多ければ、その色のマスから横切る回数が2回多くなります。片方の色からの回数がそろったら、その色のマスから横切れる残りの場所はすべて×です。",
};
const AREA_TIP = {
  en: "For hard puzzles: the same count works for any part of the board, not only for one side of a grid line. If a part has k more dark cells than light ones, the lines that leave it from dark cells outnumber those that leave it from light cells by 2k. Parts worth trying: a row or column between two numbered grid lines, which as many lines leave as the two numbers say together, and a small block most of whose outline is already decided.",
  ja: "むずかしい問題のコツ：同じ数え方は、格子線の片側だけでなく、盤面のどんな範囲にも使えます。範囲の中に濃いマスが薄いマスより k 個多ければ、その範囲から外へ出る線は、濃いマスからのほうが薄いマスからより 2k 本多くなります。試しやすい範囲は、数字のある2本の格子線にはさまれた行や列（外へ出る線の数は、2つの数字の合計です）と、輪郭のほとんどがすでに決まっている小さなブロックです。",
};

// The tips of the other variants, as a samples file has them, the tip of
// the base rule once.
const OTHER_TIPS = [
  EARLY_LOOP_TIP,
  {
    en: "For harder puzzles: colour the cells like a checkerboard. The loop alternates between dark and light cells, so if a part of the board has k more dark cells than light ones, the lines that leave it from dark cells outnumber those that leave it from light cells by 2k.",
    ja: "むずかしい問題のコツ：マスを市松模様（濃い・薄い）に塗り分けると、輪は濃いマスと薄いマスを交互に通ります。盤面のある範囲に濃いマスが薄いマスより k 個多ければ、その範囲から外へ出る線は、濃いマスからのほうが薄いマスからより 2k 本多くなります。",
    when: "open",
  },
  {
    en: "For harder puzzles: colour the cells other than the black ones like a checkerboard. The loop alternates between dark and light cells, so if a part of the board has k more dark cells than light ones, the lines that leave it from dark cells outnumber those that leave it from light cells by 2k.",
    ja: "むずかしい問題のコツ：黒マス以外のマスを市松模様（濃い・薄い）に塗り分けると、輪は濃いマスと薄いマスを交互に通ります。盤面のある範囲に濃いマスが薄いマスより k 個多ければ、その範囲から外へ出る線は、濃いマスからのほうが薄いマスからより 2k 本多くなります。",
    when: "blocked",
  },
  {
    en: "A 3 means the loop turns round that point. A 0 means the loop crosses none of the four sides.",
    ja: "3 は、輪がその交点をぐるっと回り込む形です。0 は、4本とも横切りません。",
  },
  {
    en: "The loop cannot cross a side that carries a wall, so a wall never adds to a number: at a 3 beside a wall the loop crosses the other three sides.",
    ja: "壁のある辺は横切れないので、本数には入りません。壁に接した 3 は、残りの3本すべてを横切ります。",
    when: "walls",
  },
  {
    en: "For harder puzzles: think of every grid point as lying inside or outside the loop. The frame is outside, and the two ends of a side lie on different sides exactly when the loop crosses it. So a number counts the neighbouring grid points that lie on the other side.",
    ja: "むずかしい問題のコツ：交点を「輪の内側」と「輪の外側」に分けて考えます。外枠は外側です。輪が横切る辺の両端は内側と外側に分かれ、横切らない辺の両端は同じ側になります。つまり数字は、上下左右のとなりの交点のうち、自分と反対側にあるものの数です。",
  },
  {
    en: "Every cell the loop passes through has one way in and one way out, so a ledge works like a one-way door: a cell that already has its way out cannot use a ledge that only leads out of it, and a cell that already has its way in cannot use one that only leads into it.",
    ja: "輪が通るどのマスにも、入口が1つと出口が1つあります。段差は一方通行のドアのようなものです。出口がもう決まっているマスでは、出る向きにしか越えられない段差は使えません。入口が決まっているマスでは、入る向きにしか越えられない段差は使えません。",
  },
  {
    en: "Two neighbouring parallel lines always run in opposite directions, because the strip between them is either inside the loop or outside it.",
    ja: "となり合って並ぶ2本の線は、必ず逆向きに進みます。2本のあいだは、輪の内側か外側のどちらか一方だからです。",
  },
  {
    en: "For harder puzzles: think of every grid point as lying inside or outside the loop. The frame is outside. The two ends of a side lie on the same side when the loop does not cross it (a wall, an ×) and on different sides when it does. Going over a ledge, the end of the ledge on the right of the way across is inside and the end on its left is outside. So a ledge whose right-hand end is known to be outside, or whose left-hand end is known to be inside, stays uncrossed.",
    ja: "むずかしい問題のコツ：交点を「輪の内側」と「輪の外側」に分けて考えます。外枠は外側です。輪が横切らない辺（壁や×の辺）の両端は同じ側に、横切る辺の両端は内側と外側に分かれます。段差を越えるときは、越える向きの右手側の端が内側、左手側の端が外側になります。ですから、右手側の端が外側、または左手側の端が内側と分かっている段差は越えられません。",
  },
  {
    en: "The loop crosses the outline of a tinted region exactly twice, once on its way in and once on its way out. A region of k cells therefore has k - 1 lines between its cells.",
    ja: "輪が領域の輪郭を横切るのは、入るときと出るときのちょうど2回です。ですから k マスの領域では、中のマスどうしをつなぐ線はちょうど k−1 本になります。",
  },
  {
    en: "A cell from which only one side leads to another cell of its region is an end of the visit: the loop enters or leaves the region there.",
    ja: "同じ領域のマスへ進める方向が1つしかないマスは、通り抜けの端になります。輪はそのマスで領域に入るか、領域から出ます。",
  },
  {
    en: "For harder puzzles: colour the cells like a checkerboard. The loop alternates between dark and light cells, so if a part of the board has k more dark cells than light ones, the lines that leave it from dark cells outnumber those that leave it from light cells by 2k. For example, a tinted region with as many dark cells as light ones is entered at a cell of one colour and left at a cell of the other; a region with one more cell of one colour is entered and left at cells of that colour.",
    ja: "むずかしい問題のコツ：マスを市松模様（濃い・薄い）に塗り分けると、輪は濃いマスと薄いマスを交互に通ります。盤面のある範囲に濃いマスが薄いマスより k 個多ければ、その範囲から外へ出る線は、濃いマスからのほうが薄いマスからより 2k 本多くなります。たとえば、濃いマスと薄いマスが同数の領域では、入口と出口の一方が濃いマス、もう一方が薄いマスになります。どちらかが1個多い領域では、入口も出口も多いほうの色のマスになります。",
    when: "open",
  },
  {
    en: "For harder puzzles: colour the cells other than the black ones like a checkerboard. The loop alternates between dark and light cells, so if a part of the board has k more dark cells than light ones, the lines that leave it from dark cells outnumber those that leave it from light cells by 2k. For example, a tinted region with as many dark cells as light ones is entered at a cell of one colour and left at a cell of the other; a region with one more cell of one colour is entered and left at cells of that colour.",
    ja: "むずかしい問題のコツ：黒マス以外のマスを市松模様（濃い・薄い）に塗り分けると、輪は濃いマスと薄いマスを交互に通ります。盤面のある範囲に濃いマスが薄いマスより k 個多ければ、その範囲から外へ出る線は、濃いマスからのほうが薄いマスからより 2k 本多くなります。たとえば、濃いマスと薄いマスが同数の領域では、入口と出口の一方が濃いマス、もう一方が薄いマスになります。どちらかが1個多い領域では、入口も出口も多いほうの色のマスになります。",
    when: "blocked",
  },
];

/**
 * A page with three variants of line counts, each with a board of six by
 * six without black cells and one of four by four with two, and the
 * number of one grid line: one with the tip of the base rule and the four
 * tips of line counts that bring figures, one with the tip of one grid line
 * only and one with that of any part of the board only. A fourth variant
 * has the tips of all the other variants, on the same two boards without
 * a number. Returns the samples.
 */
function linesPage(env) {
  const open = M.fromAscii(snake(6));
  const black = M.fromAscii("┌──┐\n│##│\n│┌┐│\n└┘└┘");
  const crossings = (art, n, index) => new M.Grid(n).lineSides(true, index).filter((side) => art.lines[side]).length;
  const board = (variant, art, n, numbered) => ({
    id: `${variant}-${n === 6 ? "open" : "black"}`,
    variant,
    label: { en: `${variant} ${n}`, ja: `${variant} ${n}` },
    puzzle: { n, blocked: art.blocked, clues: numbered ? [{ kind: "line-count", vertical: true, index: 2, n: crossings(art, n, 2) }] : [] },
    solution: art.lines,
  });
  const variants = [
    ["lines", [EARLY_LOOP_TIP, ROW_TIP, { ...LINE_TIP_OPEN, when: "open" }, { ...LINE_TIP_BLOCKED, when: "blocked" }, AREA_TIP]],
    ["one-line", [{ ...LINE_TIP_OPEN, when: "open" }, { ...LINE_TIP_BLOCKED, when: "blocked" }]],
    ["any-part", [AREA_TIP]],
    ["others", OTHER_TIPS],
  ];
  const samples = variants.flatMap(([id]) => [board(id, open, 6, id !== "others"), board(id, black, 4, id !== "others")]);
  for (const one of samples) verifySample(one);
  const doc = {
    version: 2,
    variants: variants.map(([id, tips]) => ({ id, name: { en: id, ja: id }, rules: [{ en: "A loop.", ja: "輪。" }], tips })),
    samples,
  };
  writeFileSync(join(env.outDir, "lines.html"), buildPage(env.template, doc));
  return samples;
}

check("figures: the tips of a row and of one grid line bring figures of their own on boards with line counts, with or without black cells, and the tip of any part of the board the area", async (session) => {
  const samples = linesPage(session.env);
  const want = {
    lines: ["figBase", "figLine", "figLineTally", "figRow", "figLineChecker", "figChecker"],
    "one-line": ["figBase", "figLine", "figLineTally", "figLineChecker"],
    "any-part": ["figBase", "figLine", "figLineTally", "figChecker"],
    // The tips of the other variants bring what they brought before, and
    // no row.
    others: ["figBase", "figPoints", "figChecker"],
  };
  for (const lang of ["ja", "en"]) {
    const board = await session.open("lines.html", { device: "phone", sample: "lines-open", lang });
    for (const sample of samples) {
      await board.choose(sample.id);
      const figures = await readFigures(board);
      assert.deepEqual(figures.map((figure) => figure.key), want[sample.variant], `${sample.id} (${lang})`);
      for (const figure of figures) {
        if (figure.key !== "figLineTally") assert.equal(figure.caption, captionOf(lang, figure.key, sample), `${sample.id} (${lang}): ${figure.key}`);
      }
    }
    await session.close();
  }
});

check("figures: what is printed under the figure of one grid line is true of what it draws", async (session) => {
  linesPage(session.env);
  for (const lang of ["ja", "en"]) {
    const board = await session.open("lines.html", { device: "phone", sample: "lines-open", lang });
    const figures = await readFigures(board);
    const figure = figures.find((entry) => entry.key === "figLineChecker");
    assert.equal(figure.caption, CAPTIONS[lang].figLineChecker, lang);
    assert.equal(figure.label, figure.caption, lang);
    assert.ok(oneLoop(figure.segments, 16), `${lang}: the figure is not one loop through every cell`);
    // ONE grid line with a number, 2, drawn as the figure of a line count
    // draws one: stronger, with a tick and the number in the margin, and
    // traced from end to end in the colour of a hint.
    const line = figures.find((entry) => entry.key === "figLine");
    assert.deepEqual([figure.numbered.length, figure.counts.length, figure.ticks.length, figure.focus.length], [1, 1, 1, 1], lang);
    assert.equal(figure.counts[0].n, 2, lang);
    assert.equal(figure.gridNumbered, line.gridNumbered, lang);
    assert.equal(figure.counts[0].size, line.counts[0].size, lang);
    const [numbered] = figure.numbered;
    const vertical = near(numbered[0], numbered[2]);
    const across = vertical ? 0 : 1;
    const at = numbered[across];
    assert.ok(near(figure.focus[0][across], at) && near(figure.focus[0][across + 2], at), `${lang}: the traced line is not the numbered one`);
    // The loop crosses that line as often as its number says.
    const crossing = figure.segments.filter((segment) => (segment.ends[across] - at) * (segment.ends[across + 2] - at) < 0);
    assert.equal(crossing.length, figure.counts[0].n, `${lang}: the loop crosses the line ${crossing.length} times`);
    // The shaded cells are all the cells on one side of that line, as many
    // dark as light, in a checkerboard whose top-left cell is dark.
    const { left, top, width } = figure.frame;
    const n = Math.round(width / length(figure.segments[0].ends));
    assert.equal(n, 4, lang);
    const size = width / n;
    const place = (box) => [Math.floor(((box.top + box.bottom) / 2 - top) / size), Math.floor(((box.left + box.right) / 2 - left) / size)];
    const shaded = figure.shades.map((shade) => ({ ...shade, rc: place(shade.box) }));
    const side = (r, c) => Math.sign((vertical ? left + (c + 0.5) * size : top + (r + 0.5) * size) - at);
    const sides = new Set(shaded.map(({ rc: [r, c] }) => side(r, c)));
    assert.equal(sides.size, 1, `${lang}: shaded cells on both sides of the line`);
    const [which] = sides;
    const all = [];
    for (let r = 0; r < n; r++) for (let c = 0; c < n; c++) if (side(r, c) === which) all.push(`${r},${c}`);
    assert.deepEqual(shaded.map(({ rc }) => rc.join(",")).sort(), all.sort(), `${lang}: the shaded cells are not all the cells on one side`);
    for (const { rc: [r, c], dark, light } of shaded) assert.ok(dark === ((r + c) % 2 === 0) && light === !dark, `${lang}: cell ${r},${c} has the wrong shade`);
    assert.equal(shaded.filter((one) => one.dark).length, shaded.filter((one) => one.light).length, `${lang}: not as many dark as light cells`);
    assert.equal(figure.region, 1, lang);
    // One crossing from a dark cell of that side, one from a light one.
    const from = { dark: 0, light: 0 };
    for (const segment of crossing) {
      const inside = [segment.ends.slice(0, 2), segment.ends.slice(2)].map(([x, y]) => shaded.find((one) => x > one.box.left && x < one.box.right && y > one.box.top && y < one.box.bottom));
      assert.equal(inside.filter(Boolean).length, 1, `${lang}: a crossing that does not come from the shaded side`);
      from[inside.find(Boolean).dark ? "dark" : "light"]++;
    }
    assert.deepEqual(from, { dark: 1, light: 1 }, `${lang}: the loop crosses ${JSON.stringify(from)}`);
    await session.close();
  }
});

check("figures: what is printed under the figure of a row is true of what it draws", async (session) => {
  linesPage(session.env);
  for (const lang of ["ja", "en"]) {
    const board = await session.open("lines.html", { device: "phone", sample: "lines-open", lang });
    const figure = (await readFigures(board)).find((entry) => entry.key === "figRow");
    assert.equal(figure.caption, CAPTIONS[lang].figRow, lang);
    assert.equal(figure.label, figure.caption, lang);
    assert.ok(oneLoop(figure.segments, 16), `${lang}: the figure is not one loop through every cell`);
    // ONE grid line with a number, traced from end to end as a hint traces
    // the line it rests on.
    assert.deepEqual([figure.numbered.length, figure.counts.length, figure.focus.length], [1, 1, 1], lang);
    const number = figure.counts[0].n;
    const [numbered] = figure.numbered;
    const vertical = near(numbered[0], numbered[2]);
    const across = vertical ? 0 : 1;
    const at = numbered[across];
    assert.ok(near(figure.focus[0][across], at) && near(figure.focus[0][across + 2], at), `${lang}: the traced line is not the numbered one`);
    // The loop crosses it as often as its number says.
    const crossing = figure.segments.filter((segment) => (segment.ends[across] - at) * (segment.ends[across + 2] - at) < 0);
    assert.equal(crossing.length, number, `${lang}: the loop crosses the line ${crossing.length} times`);
    // The tinted cells are one whole row (or column) along the frame, in
    // one tint with an outline round it, and the numbered line is the grid
    // line next to it.
    const { left, top, width } = figure.frame;
    const n = Math.round(width / length(figure.segments[0].ends));
    const size = width / n;
    const place = (box) => [Math.floor(((box.top + box.bottom) / 2 - top) / size), Math.floor(((box.left + box.right) / 2 - left) / size)];
    const tinted = figure.shades.map((shade) => ({ ...shade, rc: place(shade.box) }));
    assert.ok(tinted.every((one) => !one.dark && !one.light), `${lang}: the row is a checkerboard`);
    assert.equal(figure.region, 1, lang);
    const along = vertical ? 1 : 0;
    const rows = new Set(tinted.map(({ rc }) => rc[along]));
    assert.equal(rows.size, 1, `${lang}: the tinted cells are not one row`);
    const [row] = rows;
    assert.ok(row === 0 || row === n - 1, `${lang}: the row ${row} is not along the frame`);
    assert.deepEqual(tinted.map(({ rc }) => rc[1 - along]).sort(), [...Array(n).keys()], `${lang}: the tinted cells are not the whole row`);
    const next = (vertical ? left : top) + (row === 0 ? 1 : n - 1) * size;
    assert.ok(near(at, next), `${lang}: the numbered line is not the one next to the row`);
    // The lines between two cells of the row: both ends in tinted cells.
    const inRow = ([x, y]) => tinted.some(({ box }) => x > box.left && x < box.right && y > box.top && y < box.bottom);
    const lines = figure.segments.filter(({ ends }) => inRow(ends.slice(0, 2)) && inRow(ends.slice(2))).length;
    // What the words say: the number of the line, and the sum of the row.
    const said = Number(figure.caption.match(lang === "ja" ? /格子線の数字が(\d+)/ : /has the number (\d+)/)[1]);
    const [cells, less, sum] = figure.caption.match(/(\d+)\s*−\s*(\d+)\s*[=＝]\s*(\d+)/).slice(1).map(Number);
    assert.deepEqual([said, cells, less, sum], [number, tinted.length, number / 2, lines], `${lang}: the words do not fit the drawing`);
    assert.equal(cells - less, sum, lang);
    // The example of the tip: a 2 makes one run of the whole row.
    assert.deepEqual([number, lines], [2, n - 1], lang);
    await session.close();
  }
});

for (const device of ["phone", "desktop"]) {
  check(`figures (${device}): the six figures of line counts stand as the panel lays them out, none over another and none cut`, async (session) => {
    linesPage(session.env);
    for (const lang of ["ja", "en"]) {
      const options = device === "phone" ? { device } : { viewport: { width: 1280, height: 900 } };
      const board = await session.open("lines.html", { ...options, sample: "lines-black", lang });
      const width = await board.page.evaluate(() => window.innerWidth);
      for (const id of ["lines-black", "lines-open"]) {
        await board.choose(id);
        const where = `${id} (${device}, ${lang})`;
        const figures = await readFigures(board);
        assert.equal(figures.length, 6, where);
        for (const figure of figures) {
          assert.ok(figure.box.left >= 0 && figure.box.right <= width, `${where}: ${figure.key} leaves the window`);
          assert.ok(figure.drawing.width >= (device === "phone" ? 88 : 104), `${where}: ${figure.key} is ${figure.drawing.width} px wide`);
          assert.ok(figure.captionShows && figure.captionBox.top >= figure.drawing.bottom, `${where}: the words of ${figure.key} are not under it`);
          const inside = figure.captionBox.left >= figure.box.left - 0.5 && figure.captionBox.right <= figure.box.right + 0.5 && figure.captionBox.bottom <= figure.box.bottom + 0.5;
          assert.ok(inside, `${where}: the words of ${figure.key} leave it`);
        }
        // Every word is whole: no caption is clipped or runs out of its box.
        const cut = await board.page.$$eval("#figures figcaption", (nodes) => nodes.filter((node) => node.scrollHeight > node.clientHeight + 1 || node.scrollWidth > node.clientWidth + 1).length);
        assert.equal(cut, 0, `${where}: a caption is cut`);
        for (const a of figures) {
          for (const b of figures) {
            const apart = a.box.right <= b.box.left || b.box.right <= a.box.left || a.box.bottom <= b.box.top || b.box.bottom <= a.box.top;
            assert.ok(a === b || apart, `${where}: ${a.key} and ${b.key} overlap`);
          }
        }
        if (device === "desktop") await lowest(board, where);
      }
      await board.shot(`figures-lines-${device}-${lang}`, "#rules");
      await session.close();
    }
  });
}
