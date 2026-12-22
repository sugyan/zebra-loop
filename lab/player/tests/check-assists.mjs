// The assists: automatic x marks, flow chevrons, inside/outside points, and
// the live state of the clues. All of them are bookkeeping on what is drawn.
// The chevrons show what is read off the board: the direction of a line at
// the frame, of an arrow, of a line over a ledge, and of the lines joined to
// those. What takes the points inside and outside to tell shows only with
// that assist switched on as well.

import assert from "node:assert/strict";
import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { buildPage } from "../build.mjs";
import { countingPage } from "./counting-page.mjs";
import { CROSS, SEG, check } from "./harness.mjs";
import * as M from "./model.mjs";

const demo = (session, id) => session.env.demo.samples.find((sample) => sample.id === id);
const fixture = (session, id) => session.env.fixtures.samples.find((sample) => sample.id === id);
const switchedOn = (board, id) => board.page.locator(`#${id}`).isChecked();
const sorted = (list) => [...list].sort((a, b) => a - b);
const hinted = (board) => board.numbers("#l-ghost .hint");
/** The sides with an automatic x, as the bookkeeping has them. */
const automatic = async (board) => (await board.derived()).auto.flatMap((on, side) => (on ? [side] : []));
/** How a clue is drawn: "bad", "ok", "live" or "". */
async function look(board, clue) {
  const classes = await board.classes(`#board [data-clue="${clue}"]`);
  return classes.includes("bad") ? "bad" : classes.includes("ok") ? "ok" : classes.includes("live") ? "live" : "";
}

/** { side: direction } of the chevrons on the board. */
function flows(board) {
  return board.page.$$eval("#l-loop path.flow", (nodes) =>
    Object.fromEntries(nodes.map((node) => [node.getAttribute("data-side"), node.getAttribute("data-dir")])),
  );
}

/** { point: class } of the marked points. */
function points(board) {
  return board.page.$$eval("#l-points circle[data-point]", (nodes) =>
    Object.fromEntries(nodes.map((node) => [node.getAttribute("data-point"), node.getAttribute("class")])),
  );
}

check("assists: automatic x marks surround a cell with two segments and are never stored", async (session) => {
  const board = await session.open("fixtures.html", { sample: "fx-plain" });
  await board.sync();
  const g = board.grid;
  assert.ok(await switchedOn(board, "t-autox"), "auto x is not on by default");

  // Cell (1,1) gets its west and south sides drawn; north and east are left.
  await board.drag([g.cell(1, 0), g.cell(1, 1), g.cell(2, 1)]);
  const expected = sorted([g.vSide(1, 1), g.hSide(0, 1)]);
  assert.deepEqual(await board.numbers("#l-x path.x.auto"), expected);
  assert.deepEqual(await board.sides(CROSS), [], "an automatic x was stored as a mark");
  assert.deepEqual((await board.derived()).auto.flatMap((on, s) => (on ? [s] : [])), expected);
  assert.equal(await board.count("#l-x path.x:not(.auto)"), 0);
  await board.shot("assist-auto-x");

  // A tap turns an automatic x into a mark of the user's.
  await board.tap(g.vSide(1, 1));
  assert.deepEqual(await board.sides(CROSS), [g.vSide(1, 1)]);
  assert.deepEqual(await board.numbers("#l-x path.x.auto"), [g.hSide(0, 1)]);
  assert.deepEqual(await board.numbers("#l-x path.x:not(.auto)"), [g.vSide(1, 1)]);
  // The automatic x is smaller than the player's, not only lighter.
  const sizes = await board.page.$$eval("#l-x path.x", (nodes) => nodes.map((node) => [node.classList.contains("auto"), node.getBBox().width]));
  const [own] = sizes.filter(([auto]) => !auto).map(([, width]) => width);
  for (const [auto, width] of sizes) if (auto) assert.ok(width <= own * 0.8 && width >= own * 0.6, `an automatic x is ${width} wide, the player's ${own}`);

  // Switched off, only the user's marks remain. The choice survives a
  // reload, and so does the board: with the marks of the user, and no other.
  await board.press("#t-autox");
  assert.equal(await switchedOn(board, "t-autox"), false);
  assert.equal(await board.count("#l-x path.x.auto"), 0);
  assert.equal(await board.count("#l-x path.x"), 1);
  await board.page.reload();
  await board.sync();
  assert.equal(await switchedOn(board, "t-autox"), false);
  assert.deepEqual(await board.sides(SEG), sorted([g.vSide(1, 0), g.hSide(1, 1)]));
  assert.deepEqual(await board.sides(CROSS), [g.vSide(1, 1)], "an automatic x was stored as a mark");
  assert.deepEqual(await board.numbers("#l-x path.x"), [g.vSide(1, 1)]);
  await board.press("#t-autox");
  assert.deepEqual(await board.numbers("#l-x path.x.auto"), [g.hSide(0, 1)]);

  // Taking a segment away takes the automatic marks away.
  await board.tap(g.vSide(1, 0));
  assert.deepEqual(await board.numbers("#l-x path.x"), [g.vSide(1, 1)]);
  assert.equal(await board.count("#l-x path.x.auto"), 0);
});

check("assists: with its switch on, a clue that has reached its number gets an automatic x on its other sides", async (session) => {
  const board = await session.open("fixtures.html", { sample: "fx-counting" });
  await board.sync();
  const g = board.grid;
  const [v, h] = [(r, c) => g.vSide(r, c), (r, c) => g.hSide(r, c)];
  // Clues of the fixture, by index.
  const [POST, LINE_V, , COUNT_ONE, COUNT_NONE, LAKE] = [0, 1, 2, 3, 4, 5];
  const shown = () => board.numbers("#l-x path.x.auto");

  // Crossing out what a full clue leaves is the player's to do, until the
  // switch for it is on: a count of nought is muted from the start, and its
  // sides stay open.
  const nought = [v(1, 0), v(1, 1), v(1, 2)];
  assert.equal(await switchedOn(board, "t-autoclue"), false, "the x of a full clue is on by default");
  assert.deepEqual([await automatic(board), await shown()], [[], []]);
  assert.equal(await look(board, COUNT_NONE), "ok");
  await board.press("#t-autoclue");

  // A count of nought is reached before anything is drawn.
  assert.deepEqual([await automatic(board), await shown()], [nought, nought]);
  assert.equal(await look(board, COUNT_NONE), "ok");
  assert.deepEqual(await board.sides(CROSS), [], "an automatic x was stored as a mark");
  assert.ok(await board.page.locator("#undo").isDisabled(), "an automatic x is a step of the history");

  // A count of one: with its line drawn, its other side is crossed out.
  await board.drag([g.cell(2, 1), g.cell(2, 2)]);
  assert.deepEqual(await automatic(board), sorted([...nought, h(2, 1)]));
  assert.equal(await look(board, COUNT_ONE), "ok");
  // A grid line with its two crossings: the rest of the line.
  await board.drag([g.cell(3, 1), g.cell(3, 2)]);
  assert.deepEqual(await automatic(board), sorted([...nought, v(0, 1), h(2, 1)]));
  assert.deepEqual([await look(board, LINE_V), await shown()], ["ok", sorted([...nought, v(0, 1), h(2, 1)])]);
  await board.shot("assist-auto-x-full-clues");

  // None of them is a mark, and none a step: Undo takes a line back and its x goes with it.
  assert.deepEqual(await board.sides(CROSS), []);
  await board.press("#undo");
  assert.deepEqual(await automatic(board), sorted([...nought, h(2, 1)]));
  await board.press("#undo");
  assert.deepEqual(await automatic(board), nought);
  assert.ok(await board.page.locator("#undo").isDisabled());
  await board.press("#redo");
  await board.press("#redo");

  // A tap makes an automatic x a mark of the player's, and Undo an automatic one again.
  await board.tap(v(0, 1));
  assert.deepEqual([await board.sides(CROSS), await shown()], [[v(0, 1)], sorted([...nought, h(2, 1)])]);
  await board.press("#undo");
  assert.deepEqual([await board.sides(CROSS), await shown()], [[], sorted([...nought, v(0, 1), h(2, 1)])]);

  // Switched off they are gone, switched on they are back. The switch for
  // the cells has no say in them.
  await board.press("#t-autoclue");
  assert.deepEqual([await automatic(board), await shown()], [[], []]);
  await board.press("#t-autoclue");
  assert.deepEqual(await shown(), sorted([...nought, v(0, 1), h(2, 1)]));
  await board.press("#t-autox");
  assert.deepEqual(await shown(), sorted([...nought, v(0, 1), h(2, 1)]));
  await board.press("#t-autox");

  // A number at a grid point with its two lines: the other two sides round the point.
  await board.press("#reset");
  assert.deepEqual(await automatic(board), nought);
  await board.drag([g.cell(0, 1), g.cell(1, 1)]);
  assert.deepEqual(await automatic(board), nought);
  await board.drag([g.cell(0, 2), g.cell(1, 2)]);
  assert.deepEqual(await automatic(board), sorted([...nought, v(0, 1)]));
  assert.equal(await look(board, POST), "ok");
  // A lake that is crossed twice: the rest of its shore.
  await board.drag([g.cell(0, 3), g.cell(1, 3)]);
  assert.deepEqual(await automatic(board), sorted([...nought, v(0, 1)]));
  await board.drag([g.cell(3, 2), g.cell(3, 3)]);
  assert.deepEqual(await automatic(board), sorted([...nought, v(0, 1), v(2, 2)]));
  assert.equal(await look(board, LAKE), "");
});

check("assists: a lake crossed twice closes its shore, and a lake whose cells are joined its last inner side", async (session) => {
  const board = await session.open("fixtures.html", { sample: "fx-lake-square" });
  await board.sync();
  const g = board.grid;
  const [v, h] = [(r, c) => g.vSide(r, c), (r, c) => g.hSide(r, c)];
  const shore = sorted([h(0, 1), h(0, 2), h(2, 1), h(2, 2), v(1, 0), v(2, 0), v(1, 2), v(2, 2)]);
  assert.deepEqual(await automatic(board), []);

  // Into the lake and out of it: the six other sides of the shore are closed,
  // once the switch for the clues is on.
  await board.drag([g.cell(0, 1), g.cell(1, 1)]);
  assert.deepEqual(await automatic(board), []);
  await board.drag([g.cell(0, 2), g.cell(1, 2)]);
  assert.deepEqual(await automatic(board), []);
  await board.press("#t-autoclue");
  assert.deepEqual(await automatic(board), shore.filter((side) => side !== h(0, 1) && side !== h(0, 2)));

  // A third crossing is one too many: the lake is red and closes nothing.
  // What is left are the sides of the cell that has its two lines.
  await board.drag([g.cell(1, 2), g.cell(1, 3)]);
  assert.equal(await look(board, 0), "bad");
  assert.deepEqual(await automatic(board), sorted([v(1, 1), h(1, 2)]));

  // The four cells joined by three lines: the fourth inner side is closed,
  // although the cells at its two ends have one line each.
  await board.press("#reset");
  await board.drag([g.cell(1, 1), g.cell(2, 1), g.cell(2, 2)]);
  assert.equal((await board.derived()).auto[v(1, 1)], 0);
  await board.drag([g.cell(2, 2), g.cell(1, 2)]);
  assert.deepEqual(await automatic(board), sorted([v(1, 1), v(2, 0), v(2, 2), h(2, 1), h(2, 2)]));
  assert.equal(await look(board, 0), "");
  await board.shot("assist-auto-x-lake");
  // Without the fourth cell joined, that side is open.
  await board.press("#undo");
  assert.equal((await board.derived()).auto[v(1, 1)], 0);
});

check("assists: the automatic x of a full clue can leave another clue too few sides, and that one turns red", async (session) => {
  const board = await session.open("fixtures.html", { sample: "fx-counting" });
  await board.sync();
  const g = board.grid;
  const [v, h] = [(r, c) => g.vSide(r, c), (r, c) => g.hSide(r, c)];
  const [POST, , LINE_H] = [0, 1, 2];
  const nought = [v(1, 0), v(1, 1), v(1, 2)];
  await board.press("#t-autoclue");

  // Two lines at the number 2 fill it. That closes the side east of the
  // point, which the grid line with the 4 needs: three of its four sides are left.
  await board.drag([g.cell(0, 2), g.cell(0, 1), g.cell(1, 1)]);
  assert.deepEqual(await automatic(board), sorted([...nought, v(0, 0), h(0, 2)]));
  let derived = await board.derived();
  assert.deepEqual([derived.state[POST], derived.state[LINE_H], derived.tally[LINE_H]], ["ok", "bad", 1]);
  assert.deepEqual([await look(board, POST), await look(board, LINE_H)], ["ok", "bad"]);
  await board.shot("assist-auto-x-starves-a-clue");

  // The red comes from the automatic x: without it the line count has room.
  await board.press("#t-autoclue");
  derived = await board.derived();
  assert.deepEqual([derived.state[POST], derived.state[LINE_H]], ["ok", ""]);
  assert.equal(await look(board, LINE_H), "live");
  await board.press("#t-autoclue");
  assert.equal(await look(board, LINE_H), "bad");

  // With one of the two lines gone the number is open again, and so is the side.
  await board.tap(h(0, 1));
  assert.deepEqual(await automatic(board), nought);
  assert.equal(await look(board, LINE_H), "");
});

check("assists: a hint never offers an x that is on the board as an automatic x", async (session) => {
  const board = await session.open("fixtures.html", { sample: "fx-counting-traced", lang: "en" });
  const sample = fixture(session, "fx-counting-traced");
  await board.sync();
  const g = board.grid;
  const [v, h] = [(r, c) => g.vSide(r, c), (r, c) => g.hSide(r, c)];
  const nought = [v(1, 0), v(1, 1), v(1, 2)];
  const row = [h(0, 0), h(0, 1), h(0, 2), h(0, 3)];
  const armed = async () => (await board.classes("#hint")).includes("armed");
  assert.deepEqual(sample.steps[0].marks.map((mark) => mark[0]), nought);
  await board.press("#t-autoclue");

  // The first step of the trace crosses out the sides of the count of nought.
  // They carry an automatic x already, so the first hint is the second step.
  assert.deepEqual(await automatic(board), nought);
  await board.press("#hint");
  assert.deepEqual(await hinted(board), row);
  assert.equal(await board.text("#message"), "Hint [all four]Press Hint again to put it on the board.");
  await board.press("#hint");
  assert.deepEqual(await board.sides(SEG), row);
  // That fills the number at the grid point. The third step crosses out its
  // other two sides, which is done: the hint goes on to the fourth.
  assert.deepEqual(await automatic(board), sorted([...nought, v(0, 1)]));
  await board.press("#hint");
  assert.deepEqual(await hinted(board), sorted([v(0, 0), v(0, 2)]));
  assert.equal((await board.run()).hints, 2);
  await board.press("#hint");
  assert.deepEqual(await board.sides(CROSS), [], "a hint put an x where an automatic one stood");

  // Without the automatic marks the same steps are hints: each x has to be set.
  await board.press("#reset");
  await board.press("#t-autoclue");
  await board.press("#hint");
  assert.deepEqual(await hinted(board), nought);
  assert.deepEqual(await board.numbers("#l-ghost .hint-cross"), nought);
  assert.equal(await board.text("#message"), "Hint [nought]Press Hint again to put it on the board.");
  // Switched on while the hint shows, the automatic marks take its place: nothing is left to show.
  await board.press("#t-autoclue");
  assert.deepEqual([await hinted(board), await armed()], [[], false]);
  assert.deepEqual(await board.sides(CROSS), []);
  // Switched off again, the hint is asked for anew and put on the board: three marks of the player's.
  await board.press("#t-autoclue");
  await board.press("#hint");
  await board.press("#hint");
  assert.deepEqual(await board.sides(CROSS), nought);
  await board.press("#hint");
  assert.deepEqual(await hinted(board), row);

  // With the marks switched on again and three of the four lines drawn by
  // hand, the hint is the fourth line; and with the number at the grid point
  // full once more, the step after it is the fourth of the trace.
  await board.press("#reset");
  await board.press("#t-autoclue");
  await board.drag([g.cell(0, 0), g.cell(1, 0)]);
  await board.drag([g.cell(0, 1), g.cell(1, 1)]);
  await board.drag([g.cell(0, 3), g.cell(1, 3)]);
  await board.press("#hint");
  assert.deepEqual(await hinted(board), [h(0, 2)]);
  await board.press("#hint");
  await board.press("#hint");
  assert.deepEqual(await hinted(board), sorted([v(0, 0), v(0, 2)]));
});

/** The contrast ratio of two colours given as "rgb(r, g, b)" or "#rrggbb". */
function contrast(a, b) {
  const luminance = (colour) => {
    const parts = colour.startsWith("#") ? colour.match(/[0-9a-f]{2}/gi).map((part) => parseInt(part, 16)) : colour.match(/\d+/g).map(Number);
    const [r, g, bl] = parts.map((part) => {
      const c = part / 255;
      return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
    });
    return 0.2126 * r + 0.7152 * g + 0.0722 * bl;
  };
  const [hi, lo] = [luminance(a), luminance(b)].sort((x, y) => y - x);
  return (hi + 0.05) / (lo + 0.05);
}

check("assists: an automatic x stays clear on tinted cells, outlines and ledges", async (session) => {
  const board = await session.open("demo.html", { device: "phone", sample: "demo-mixed-10" });
  const sample = demo(session, "demo-mixed-10");
  const { n, blocked, clues } = sample.puzzle;
  await board.sync();
  const g = board.grid;
  const cycle = M.cycle(n, blocked, sample.solution);
  await board.drag(cycle.slice(0, Math.round(cycle.length * 0.7)));

  const seen = await board.page.evaluate(() => {
    const marks = [...document.querySelectorAll("#l-x path.x.auto")].map((node) => {
      const under = node.previousElementSibling;
      const below = under && under.previousElementSibling;
      const disc = below && below.getAttribute("class") === "x-halo" ? below : null;
      const [box, round] = [node.getBBox(), disc && disc.getBBox()];
      return {
        side: Number(node.dataset.side),
        stroke: getComputedStyle(node).stroke,
        width: parseFloat(getComputedStyle(node).strokeWidth),
        halo: under && under.getAttribute("class") === "x-case" && under.getAttribute("d") === node.getAttribute("d") ? getComputedStyle(under) : null,
        // The disc under an x on a ledge: its paint, how far it reaches, and
        // how far its centre is from that of the x.
        disc: disc && {
          fill: getComputedStyle(disc).fill,
          opacity: Number(getComputedStyle(disc).fillOpacity),
          r: Number(disc.getAttribute("r")),
          off: Math.hypot(round.x + round.width / 2 - (box.x + box.width / 2), round.y + round.height / 2 - (box.y + box.height / 2)),
        },
        reach: Math.hypot(box.width, box.height) / 2,
      };
    });
    return {
      marks: marks.map((mark) => ({
        ...mark,
        halo: mark.halo && { stroke: mark.halo.stroke, width: parseFloat(mark.halo.strokeWidth), opacity: Number(mark.halo.strokeOpacity) },
      })),
      ledge: getComputedStyle(document.querySelector("#l-bars .ledge line")).stroke,
      tints: [...document.querySelectorAll('#board pattern[id^="lake-"] rect:first-child')].map((node) => node.getAttribute("fill")),
    };
  });
  assert.ok(seen.marks.length >= 20, `only ${seen.marks.length} automatic marks to look at`);

  // Some of them lie where they used to drown: on the shore of a lake and on a ledge.
  const lakeCell = new Set(clues.flatMap((clue) => (clue.kind === "lake" ? clue.cells : [])));
  const ledges = new Set(clues.flatMap((clue) => (clue.kind === "one-way" ? [clue.side] : [])));
  const sides = seen.marks.map((mark) => mark.side);
  assert.ok(sides.some((side) => g.sideCells(side).some((cell) => lakeCell.has(cell))), "no automatic mark at a lake");
  assert.ok(sides.some((side) => ledges.has(side)), "no automatic mark on a ledge");

  for (const mark of seen.marks) {
    const what = `the automatic x on side ${mark.side}`;
    // A white halo, wider than the mark by a pixel or more on each side.
    assert.ok(mark.halo, `${what} has no halo`);
    assert.equal(mark.halo.stroke, "rgb(255, 255, 255)", what);
    assert.ok(mark.halo.opacity >= 0.85 && mark.halo.width >= mark.width + 2, `${what}: halo of ${mark.halo.width} px round ${mark.width} px`);
    // Dark enough for white and for every tint of a lake.
    assert.ok(contrast(mark.stroke, "#ffffff") >= 3, `${what}: ${contrast(mark.stroke, "#ffffff").toFixed(2)} to 1 against white`);
    for (const tint of seen.tints) {
      assert.ok(contrast(mark.stroke, tint) >= 2.5, `${what}: ${contrast(mark.stroke, tint).toFixed(2)} to 1 against the tint ${tint}`);
    }
    // The bar of a ledge is about as dark as the mark, which is lost on it
    // (not 1.5 to 1 between them). So a mark on a ledge stands on a light
    // disc that reaches beyond the ends of its strokes and parts the bar;
    // a mark elsewhere has none.
    if (ledges.has(mark.side)) {
      assert.ok(contrast(mark.stroke, seen.ledge) < 1.5, `${what}: the bar under it is no trouble any more, at ${contrast(mark.stroke, seen.ledge).toFixed(2)} to 1`);
      assert.ok(mark.disc, `${what} has no disc under it`);
      assert.ok(mark.disc.fill === "rgb(255, 255, 255)" && mark.disc.opacity >= 0.9 && mark.disc.off < 0.5, `${what}: ${JSON.stringify(mark.disc)}`);
      assert.ok(mark.disc.r >= mark.reach + mark.width / 2 + 0.5, `${what}: a disc of ${mark.disc.r} px under strokes that reach ${mark.reach} px`);
      assert.ok(mark.disc.r <= board.view.cell * 0.25, `${what}: the disc of ${mark.disc.r} px hides the ledge`);
    } else {
      assert.equal(mark.disc, null, `${what} stands on a disc`);
    }
  }
  await board.shot("phone-auto-x-on-tints");

  // A mark of the player's is still the darker one.
  const auto = seen.marks[0];
  await board.tap(auto.side);
  const own = await board.page.$eval(`#l-x path.x:not(.auto)[data-side="${auto.side}"]`, (node) => getComputedStyle(node).stroke);
  assert.ok(contrast(own, "#ffffff") >= contrast(auto.stroke, "#ffffff") + 2, `own ${own}, automatic ${auto.stroke}`);
});

check("assists: flow chevrons appear where the direction of travel is known", async (session) => {
  const board = await session.open("fixtures.html", { sample: "fx-one-way" });
  await board.sync();
  const g = board.grid;
  const [v, h] = [(r, c) => g.vSide(r, c), (r, c) => g.hSide(r, c)];
  assert.ok(await board.page.locator("#t-flow").isVisible());
  assert.ok(await switchedOn(board, "t-flow"), "flow is not on by default");

  // A segment in the middle of the board: nothing says which way it runs.
  await board.drag([g.cell(1, 1), g.cell(2, 1)]);
  assert.deepEqual(await flows(board), {});

  // A line over a ledge runs down it, and the line joined to it runs the same way.
  await board.drag([g.cell(2, 1), g.cell(2, 2)]);
  assert.deepEqual(await flows(board), { [v(2, 1)]: "E", [h(1, 1)]: "S" });

  // At the frame the direction is known at once: the loop runs clockwise.
  await board.drag([g.cell(3, 3), g.cell(3, 2)]);
  assert.deepEqual(await flows(board), { [v(2, 1)]: "E", [h(1, 1)]: "S", [v(3, 2)]: "W" });
  const derived = await board.derived();
  assert.deepEqual([derived.flow[v(2, 1)], derived.flow[h(1, 1)], derived.flow[v(3, 2)]], [1, 1, 2]);
  await board.shot("assist-flow-fixture");

  // Switched off, the chevrons go; switched on, they are back.
  await board.press("#t-flow");
  assert.deepEqual(await flows(board), {});
  await board.press("#t-flow");
  assert.equal(Object.keys(await flows(board)).length, 3);

  // A puzzle without one-way sides or arrows has no flow at all.
  await board.choose("fx-plain");
  assert.ok(await board.page.locator("#t-flow").isHidden());
  await board.drag([g.cell(3, 3), g.cell(3, 2)]);
  assert.deepEqual(await flows(board), {});
});

for (const [id, device] of [
  ["demo-one-way-10", "desktop"],
  ["demo-arrows-6", "phone"],
  ["demo-mixed-10", "phone"],
]) {
  check(`assists (${device}): the chevrons on ${id} agree with the clockwise loop`, async (session) => {
    const board = await session.open("demo.html", { device, sample: id });
    const sample = demo(session, id);
    const { n, blocked, clues } = sample.puzzle;
    await board.sync();
    const g = board.grid;
    const forward = M.forwardSides(n, sample.solution);
    const direction = (side) => (g.isVSide(side) ? (forward[side] ? "E" : "W") : forward[side] ? "S" : "N");
    const cycle = M.cycle(n, blocked, sample.solution);

    // Part of the loop: whatever is shown is right, and plenty is shown.
    const part = cycle.slice(0, Math.round(cycle.length * 0.55));
    await board.drag(part);
    let seen = await flows(board);
    for (const [side, dir] of Object.entries(seen)) assert.equal(dir, direction(Number(side)), `side ${side}`);
    assert.ok(Object.keys(seen).length >= part.length / 2, `only ${Object.keys(seen).length} chevrons on ${part.length - 1} segments`);
    assert.equal(await board.count("#l-loop line.seg.wrong"), 0);
    await board.shot(`${device}-flow-${id}`);

    // The whole loop: every segment that was drawn has its chevron. The
    // segment of an arrow has none; the arrow says which way it runs.
    await board.drag([...cycle.slice(part.length - 1), cycle[0]]);
    seen = await flows(board);
    const given = M.givenSides(n, blocked, clues);
    const lines = sample.solution.flatMap((on, side) => (on && !given.includes(side) ? [side] : []));
    assert.deepEqual(sorted(Object.keys(seen).map(Number)), lines);
    for (const side of lines) assert.equal(seen[side], direction(side), `side ${side}`);
    const flow = (await board.derived()).flow;
    for (const side of given) assert.equal(flow[side], forward[side] ? 1 : 2, `the segment of the arrow on side ${side}`);
    assert.equal(await board.count("#l-loop line.seg.wrong, #l-arrows g.arrow.bad"), 0);
  });
}

check("assists: a segment against a one-way side turns red", async (session) => {
  const board = await session.open("fixtures.html", { sample: "fx-one-way" });
  await board.sync();
  const g = board.grid;
  const against = g.vSide(0, 1); // may only be crossed westward, but the frame makes any segment here run east
  const wrong = () => board.numbers("#l-loop line.seg.wrong");

  await board.drag([g.cell(0, 0), g.cell(0, 1)]);
  assert.deepEqual(await wrong(), [], "a segment that follows its one-way side is marked");
  await board.drag([g.cell(0, 1), g.cell(0, 2)]);
  assert.deepEqual(await wrong(), [against]);
  assert.equal((await flows(board))[against], "E");
  assert.equal((await board.derived()).wrong[against], 1);
  const colour = await board.page.$eval(`#l-loop line.seg[data-side="${against}"]`, (node) => getComputedStyle(node).stroke);
  const ink = await board.page.$eval(`#l-loop line.seg[data-side="${g.vSide(0, 0)}"]`, (node) => getComputedStyle(node).stroke);
  assert.notEqual(colour, ink);
  await board.shot("assist-wrong-way");

  // The red belongs to the flow assist.
  await board.press("#t-flow");
  assert.deepEqual(await wrong(), []);
  await board.press("#t-flow");
  assert.deepEqual(await wrong(), [against]);

  // Erased, nothing is left of it.
  await board.tap(against);
  assert.deepEqual(await wrong(), []);
});

check("assists: a line that goes against an arrow turns red, and so does an arrow the lines go against", async (session) => {
  const board = await session.open("fixtures.html", { sample: "fx-arrows" });
  await board.sync();
  const g = board.grid;
  const [v, h] = [(r, c) => g.vSide(r, c), (r, c) => g.hSide(r, c)];
  const wrong = () => board.numbers("#l-loop line.seg.wrong");
  const redArrows = () => board.numbers("#l-arrows g.arrow.bad");

  // The segments of the four arrows are on the board. Which way each runs
  // is known, and nothing is wrong with them.
  assert.deepEqual(await board.sides(SEG), sorted([v(2, 1), v(3, 2), h(0, 1), h(0, 2)]));
  const start = await board.derived();
  assert.deepEqual([start.flow[h(0, 1)], start.flow[h(0, 2)], start.flow[v(2, 1)], start.flow[v(3, 2)]], [1, 2, 1, 2]);
  assert.deepEqual([await wrong(), await redArrows(), await flows(board)], [[], [], {}]);

  // The arrow of (0,1) points south. Coming into its cell from the west is fine.
  await board.drag([g.cell(0, 0), g.cell(0, 1)]);
  assert.deepEqual([await wrong(), await redArrows()], [[], []]);
  assert.deepEqual(await flows(board), { [v(0, 0)]: "E" });

  // Leaving the cell by another side is not. Along the frame a line runs east,
  // so this one leaves (0,1) eastward: it is red. With it, the loop would run
  // up the arrow of (0,1) and against the arrow that comes up into (0,2), and
  // those two are red as well.
  await board.press("#undo");
  await board.drag([g.cell(0, 1), g.cell(0, 2)]);
  assert.deepEqual(await wrong(), [v(0, 1)]);
  assert.deepEqual(await redArrows(), sorted([h(0, 1), h(0, 2)]));
  const [arrowInk, lineInk, plain] = await board.page.evaluate(
    ([bad, good]) => [
      getComputedStyle(document.querySelector(`#l-arrows g.arrow[data-side="${bad}"] .arrow-line`)).stroke,
      getComputedStyle(document.querySelector("#l-loop line.seg.wrong")).stroke,
      getComputedStyle(document.querySelector(`#l-arrows g.arrow[data-side="${good}"] .arrow-line`)).stroke,
    ],
    [h(0, 1), v(2, 1)],
  );
  assert.equal(arrowInk, lineInk, "a red arrow and a red line differ in colour");
  assert.notEqual(arrowInk, plain);
  await board.shot("assist-wrong-way-arrows");

  // The red belongs to the flow assist, for arrows as for lines.
  await board.press("#t-flow");
  assert.deepEqual([await wrong(), await redArrows()], [[], []]);
  await board.press("#t-flow");
  assert.deepEqual(await redArrows(), sorted([h(0, 1), h(0, 2)]));
  await board.press("#reset");
  assert.deepEqual([await wrong(), await redArrows()], [[], []]);

  // The arrows of (0,1) and (1,2) run down and up, and a line that joins
  // (1,1) and (1,2) runs with both of them. Read off the board, nothing is
  // wrong with it, and it shows its direction.
  await board.drag([g.cell(1, 1), g.cell(1, 2)]);
  assert.deepEqual([await wrong(), await redArrows()], [[], []]);
  assert.deepEqual(await flows(board), { [v(1, 1)]: "E" });
  // The arrow of (2,1) runs east below them, and a loop cannot turn both
  // ways. That takes the points inside and outside to see: with them on show
  // the three arrows are red. No line of the player's can be blamed.
  await board.press("#t-points");
  assert.deepEqual(await wrong(), []);
  assert.deepEqual(await redArrows(), sorted([v(2, 1), h(0, 1), h(0, 2)]));
  await board.press("#t-points");
  assert.deepEqual(await redArrows(), []);
  await board.press("#undo");
  assert.deepEqual([await redArrows(), await flows(board)], [[], {}]);
});

check("assists: what an arrow says about the direction is certain, a line on a ledge is judged by it", async (session) => {
  const board = await session.open("fixtures.html", { sample: "fx-arrow-ledge" });
  await board.sync();
  const g = board.grid;
  const [v, h] = [(r, c) => g.vSide(r, c), (r, c) => g.hSide(r, c)];
  const ledge = v(1, 1);
  const red = async () => [await board.numbers("#l-loop line.seg.wrong"), await board.numbers("#l-arrows g.arrow.bad")];

  // A line over the ledge that is joined to nothing runs down the ledge, for
  // all that is read off the board.
  await board.drag([g.cell(1, 1), g.cell(1, 2)]);
  assert.deepEqual(await red(), [[], []]);
  assert.deepEqual(await flows(board), { [ledge]: "E" });

  // The arrow below runs east, so the point above its side is outside the
  // loop. The line ends at that point and so runs west, against the ledge:
  // that is worked out through the points, and shows with them. The line is
  // red; the arrow is right and stays as it is.
  const derived = await board.derived();
  assert.deepEqual([derived.wrong[ledge], derived.wrong[v(2, 1)], derived.flow[v(2, 1)]], [1, 0, 1]);
  assert.deepEqual([derived.label[g.point(2, 2)], derived.label[g.point(3, 2)], derived.label[g.point(1, 2)]], [0, 1, 1]);
  assert.deepEqual([derived.read[ledge], derived.clash[ledge]], [1, 0]);
  await board.press("#t-points");
  assert.deepEqual(await red(), [[ledge], []]);
  assert.deepEqual(await flows(board), { [ledge]: "W" });
  await board.press("#t-points");
  assert.deepEqual([await red(), await flows(board)], [[[], []], { [ledge]: "E" }]);

  // Joined to the arrow, the line has the direction of the arrow: up from
  // its head and west over the ledge, which it goes up. The line on the
  // ledge is red; the arrow and the line between them are not.
  await board.drag([g.cell(2, 2), g.cell(1, 2)]);
  assert.deepEqual(await red(), [[ledge], []]);
  assert.deepEqual(await flows(board), { [ledge]: "W", [h(1, 2)]: "N" });
  await board.shot("assist-ledge-against-arrow");
  // The red belongs to the direction marks.
  await board.press("#t-flow");
  assert.deepEqual([await red(), await flows(board)], [[[], []], {}]);
  await board.press("#t-flow");

  // A line beside the arrow that agrees with it shows its direction.
  await board.press("#undo");
  await board.press("#undo");
  await board.drag([g.cell(1, 1), g.cell(2, 1)]);
  assert.deepEqual(await flows(board), { [h(1, 1)]: "S" });
  assert.equal(await board.count("#l-loop line.seg.wrong, #l-arrows g.arrow.bad"), 0);
});

check("assists: a piece of line that touches nothing shows no direction until it is joined to the frame", async (session) => {
  const board = await session.open("fixtures.html", { sample: "fx-one-way" });
  await board.sync();
  const g = board.grid;
  const [v, h] = [(r, c) => g.vSide(r, c), (r, c) => g.hSide(r, c)];

  // A line along the bottom of the frame runs west. The line above it,
  // beside it and joined to nothing, has to run east: lines side by side run
  // in opposite directions. The page knows that, and leaves it to the player.
  await board.drag([g.cell(3, 3), g.cell(3, 2)]);
  await board.drag([g.cell(2, 2), g.cell(2, 3)]);
  assert.deepEqual(await flows(board), { [v(3, 2)]: "W" });
  let derived = await board.derived();
  assert.deepEqual([derived.flow[v(2, 2)], derived.read[v(2, 2)], derived.read[v(3, 2)]], [1, 0, 2]);
  await board.shot("assist-flow-loose-piece");

  // With the points inside and outside on show, their work shows on the lines as well.
  await board.press("#t-points");
  assert.deepEqual(await flows(board), { [v(3, 2)]: "W", [v(2, 2)]: "E" });
  await board.press("#t-points");
  assert.deepEqual(await flows(board), { [v(3, 2)]: "W" });

  // Joined to the line at the frame, the piece runs the way that line runs.
  await board.drag([g.cell(2, 3), g.cell(3, 3)]);
  assert.deepEqual(await flows(board), { [v(2, 2)]: "E", [h(2, 3)]: "S", [v(3, 2)]: "W" });
  assert.equal(await board.count("#l-loop line.seg.wrong"), 0);

  // The direction does not pass through a cell where three lines meet.
  await board.press("#reset");
  await board.drag([g.cell(3, 3), g.cell(3, 2), g.cell(3, 1)]);
  await board.drag([g.cell(3, 2), g.cell(2, 2), g.cell(1, 2)]);
  assert.deepEqual(await flows(board), { [v(3, 2)]: "W", [v(3, 1)]: "W" });
  derived = await board.derived();
  assert.deepEqual([derived.read[h(2, 2)], derived.read[h(1, 2)]], [0, 0]);
});

check("assists: a chain that runs both ways is red from end to end, and its lines at the frame show what each says", async (session) => {
  const board = await session.open("fixtures.html", { sample: "fx-one-way" });
  await board.sync();
  const g = board.grid;
  const [v, h] = [(r, c) => g.vSide(r, c), (r, c) => g.hSide(r, c)];
  const wrong = () => board.numbers("#l-loop line.seg.wrong");

  // West along the top of the frame, down the board and west along the
  // bottom: the first runs against the clock, or the last does.
  const chain = sorted([v(0, 2), h(0, 2), h(1, 2), h(2, 2), v(3, 1)]);
  await board.drag([g.cell(0, 3), g.cell(0, 2), g.cell(1, 2), g.cell(2, 2), g.cell(3, 2), g.cell(3, 1)]);
  assert.deepEqual(await wrong(), chain);
  assert.deepEqual(await flows(board), { [v(0, 2)]: "E", [v(3, 1)]: "W" });
  const derived = await board.derived();
  assert.deepEqual(chain.map((side) => derived.clash[side]), [1, 1, 1, 1, 1]);
  await board.shot("assist-chain-both-ways");

  // The red belongs to the direction marks.
  await board.press("#t-flow");
  assert.deepEqual(await wrong(), []);
  await board.press("#t-flow");
  assert.deepEqual(await wrong(), chain);

  // Cut in two, each part runs the way of its line at the frame.
  await board.tap(h(1, 2));
  assert.deepEqual(await wrong(), []);
  assert.deepEqual(await flows(board), { [v(0, 2)]: "E", [h(0, 2)]: "N", [h(2, 2)]: "S", [v(3, 1)]: "W" });
});

check("assists: ledges alone give a chain its direction, and two that it cannot both go down make it red", async (session) => {
  const env = session.env;
  const plain = fixture(session, "fx-plain");
  const g = new M.Grid(4);
  const [v, h] = [(r, c) => g.vSide(r, c), (r, c) => g.hSide(r, c)];
  // Two ledges away from the frame that face each other, and a third below.
  const clues = [
    { kind: "one-way", side: v(1, 0), forward: true },
    { kind: "one-way", side: v(1, 1), forward: false },
    { kind: "one-way", side: h(1, 2), forward: true },
  ];
  const doc = {
    version: 2,
    variants: [{ id: "ledges", name: "Ledges", rules: { en: ["Ledges."] } }],
    samples: [{ ...plain, id: "ledges", variant: "ledges", label: "ledges", puzzle: { ...plain.puzzle, clues } }],
  };
  writeFileSync(join(env.outDir, "ledges.html"), buildPage(env.template, doc));
  const board = await session.open("ledges.html");
  await board.sync();
  const wrong = () => board.numbers("#l-loop line.seg.wrong");

  // One line over a ledge, and the line joined to it: both run down the ledge.
  await board.drag([g.cell(1, 3), g.cell(1, 2), g.cell(2, 2)]);
  assert.deepEqual(await flows(board), { [v(1, 2)]: "W", [h(1, 2)]: "S" });
  assert.deepEqual(await wrong(), []);

  // A line through the two ledges that face each other: whichever way it
  // runs, it goes up one of them. All of it is red, and each line on a ledge
  // shows the way down its own.
  await board.press("#reset");
  await board.drag([g.cell(1, 0), g.cell(1, 1), g.cell(1, 2)]);
  assert.deepEqual(await wrong(), sorted([v(1, 0), v(1, 1)]));
  assert.deepEqual(await flows(board), { [v(1, 0)]: "E", [v(1, 1)]: "W" });
  await board.shot("assist-ledges-face-to-face");

  // Without the line on the second ledge, the first runs down its own.
  await board.tap(v(1, 1));
  assert.deepEqual([await wrong(), await flows(board)], [[], { [v(1, 0)]: "E" }]);
});

check("assists: points known to be inside or outside can be shown", async (session) => {
  const board = await session.open("fixtures.html", { sample: "fx-counting" });
  await board.sync();
  const g = board.grid;
  assert.equal(await switchedOn(board, "t-points"), false, "points are on by default");
  await board.press("#t-autoclue");

  // A segment at the top frame: the point below it is inside. An x carries a
  // label along, an automatic one as well: the count of nought in the next
  // row has one on each of its sides, so the point under the first is inside.
  await board.drag([g.cell(0, 0), g.cell(0, 1)]);
  assert.deepEqual(await points(board), {});
  await board.press("#t-points");
  assert.deepEqual(await points(board), { [g.point(1, 1)]: "pt-in", [g.point(2, 1)]: "pt-in" });
  // Without the automatic x the label goes no further, and with an x of the player's it does.
  await board.press("#t-autoclue");
  assert.deepEqual(await points(board), { [g.point(1, 1)]: "pt-in" });
  await board.tap(g.vSide(1, 0));
  assert.deepEqual(await points(board), { [g.point(1, 1)]: "pt-in", [g.point(2, 1)]: "pt-in" });
  await board.press("#t-autoclue");

  // Outside stays outside in the same way.
  await board.tap(g.vSide(0, 2));
  assert.deepEqual(await points(board), {
    [g.point(1, 1)]: "pt-in",
    [g.point(2, 1)]: "pt-in",
    [g.point(1, 3)]: "pt-out",
    [g.point(2, 3)]: "pt-out",
  });
  // A point with a post gets a ring instead of a dot.
  await board.tap(g.vSide(0, 1));
  assert.equal((await points(board))[g.point(1, 2)], "pt-ring-out");
  const labels = (await board.derived()).label;
  assert.deepEqual(
    [g.point(1, 1), g.point(1, 2), g.point(2, 2), g.point(0, 0), g.point(3, 3)].map((point) => labels[point]),
    [1, 0, 0, 0, -1],
  );
  await board.shot("assist-points");

  // Remembered, and switched off again.
  await board.page.reload();
  assert.ok(await switchedOn(board, "t-points"));
  await board.press("#t-points");
  await board.sync();
  await board.drag([g.cell(0, 0), g.cell(0, 1)]);
  assert.deepEqual(await points(board), {});
});

// What the switches are called, in the order they stand in.
const NAMES = {
  ja: { "t-autox": "×を自動でつける", "t-flow": "向きを表示", "t-points": "内側・外側を表示", "t-chains": "線を色分け", "t-checker": "市松模様" },
  en: { "t-autox": "Auto ×", "t-flow": "Show direction", "t-points": "Show inside/outside", "t-chains": "Colour chains", "t-checker": "Checkerboard" },
};
// The longer explanation of a switch, where a check reads it.
const TITLES = {
  ja: {
    checker: "マスを市松模様（濃い・薄い）に塗り分けて表示します",
    numbers: "数字と同じ数の線がそろったら、その数字の残りの辺に、うすい×を自動でつけます",
    lineNumbers: "数字と同じ回数だけ横切った格子線の残りの場所に、うすい×を自動でつけます",
  },
  en: {
    checker: "Shows the cells as a checkerboard of dark and light cells",
    numbers: "Put a light × on the other sides of a number once as many lines cross as it says",
    lineNumbers: "Put a light × on the other places of a grid line once it has been crossed as often as its number says",
  },
};
// The switch for the x of a full clue is named after the clues of the puzzle.
const CLUE_NAMES = {
  ja: { numbers: "数字がそろったら×", lakes: "領域が決まったら×" },
  en: { numbers: "× when a number is met", lakes: "× when a region is settled" },
};
const LEGENDS = {
  ja: {
    autoX: "うすい×は自動でついたものです。線が2本入ったマスの残りの辺につきます。",
    numbers: "数字と同じ数の線がそろうと、その数字の残りの辺に、うすい×がつきます。",
    // Where every number is a line count: such a number has places, not sides.
    lineNumbers: "数字と同じ回数だけ横切った格子線では、残りの場所に、うすい×がつきます。",
    lakes: "色のついた領域に出入りする線が2本そろうと、輪郭の残りの辺に、うすい×がつきます。領域の中のマスがすべてつながると、中の残りの辺にもつきます。",
    // Which lines get a direction mark: for a puzzle with ledges, with
    // arrows, with both; and with the points inside and outside on show too.
    flow: {
      ledges: "向き（矢羽）がつくのは、外枠に沿った線、段差を越えた線と、それらにつながっている線です。向きが合わないところは赤になります。「内側・外側を表示」もオンにすると、さらに多くの食い違いが赤になります。",
      arrows: "向き（矢羽）がつくのは、外枠に沿った線と、それや矢印につながっている線です。向きが合わないところは赤になります。「内側・外側を表示」もオンにすると、さらに多くの食い違いが赤になります。",
      both: "向き（矢羽）がつくのは、外枠に沿った線、段差を越えた線と、それらや矢印につながっている線です。向きが合わないところは赤になります。「内側・外側を表示」もオンにすると、さらに多くの食い違いが赤になります。",
    },
    flowFull: {
      ledges: "向き（矢羽）は、外枠・段差と、内側・外側の印から分かる線すべてにつきます。向きが合わないところは赤になります。",
      arrows: "向き（矢羽）は、外枠・矢印と、内側・外側の印から分かる線すべてにつきます。向きが合わないところは赤になります。",
      both: "向き（矢羽）は、外枠・段差・矢印と、内側・外側の印から分かる線すべてにつきます。向きが合わないところは赤になります。",
    },
    points: "交点：● 輪の内側　○ 輪の外側　となり合う交点で印が違えば、そのあいだに線が通ります。",
    chains: "つながっている線は同じ色です。同じ色の端どうしをつなぐと輪が閉じます。",
    checker: "市松模様：輪は濃いマスと薄いマスを交互に通ります。",
  },
  en: {
    autoX: "The light × marks are automatic: they go on the remaining sides of a cell that has two lines.",
    numbers: "Once as many lines cross as a number says, its other sides get a light ×.",
    lineNumbers: "Once a grid line has been crossed as often as its number says, its other places get a light ×.",
    lakes: "Once two lines cross the outline of a tinted region, the rest of its outline gets a light ×; once all its cells are joined, so do the other sides inside it.",
    flow: {
      ledges: "Direction marks go on lines along the frame, on lines across a ledge and on every line joined to one of them. Where directions clash, the lines turn red; with Show inside/outside on as well, more clashes turn red.",
      arrows: "Direction marks go on lines along the frame and on every line joined to one of them or to an arrow. Where directions clash, the lines turn red; with Show inside/outside on as well, more clashes turn red.",
      both: "Direction marks go on lines along the frame, on lines across a ledge and on every line joined to one of them or to an arrow. Where directions clash, the lines turn red; with Show inside/outside on as well, more clashes turn red.",
    },
    flowFull: {
      ledges: "Direction marks go wherever the frame, the ledges and the inside/outside marks settle the direction. Where directions clash, the lines turn red.",
      arrows: "Direction marks go wherever the frame, the arrows and the inside/outside marks settle the direction. Where directions clash, the lines turn red.",
      both: "Direction marks go wherever the frame, the ledges, the arrows and the inside/outside marks settle the direction. Where directions clash, the lines turn red.",
    },
    points: "Grid points: ● inside the loop  ○ outside the loop  A line passes between two neighbouring grid points of different kinds.",
    chains: "Lines that are joined have one colour. Joining two ends of the same colour closes a loop.",
    checker: "Checkerboard: the loop alternates between dark and light cells.",
  },
};

/** The switches on the page: what they are, what they say and where they are. */
function switches(board) {
  return board.page.$$eval("#toggles label:not([hidden])", (rows) =>
    rows.map((row) => {
      const input = row.querySelector("input");
      const box = row.getBoundingClientRect();
      const name = row.querySelector(".name").getBoundingClientRect();
      return {
        id: input.id,
        type: input.type,
        role: input.getAttribute("role"),
        on: input.checked,
        text: row.textContent,
        tip: row.title,
        left: box.left,
        right: box.right,
        width: box.width,
        height: box.height,
        // A spot on the words of the switch, away from its knob.
        words: [name.left + name.width * 0.7, name.top + name.height / 2],
      };
    }),
  );
}

/** { assist: text } of the legend lines under the switches. */
function legend(board) {
  return board.page.$$eval("#legend p", (lines) => Object.fromEntries(lines.map((line) => [line.dataset.for, line.textContent])));
}

for (const device of ["phone", "desktop"]) {
  check(`assists (${device}): each is a switch of its own that says what it does`, async (session) => {
    const board = await session.open("demo.html", { device, sample: "demo-one-way-6" });
    await board.sync();
    const width = await board.page.evaluate(() => window.innerWidth);

    let seen = await switches(board);
    assert.deepEqual(seen.map((one) => one.id), ["t-autox", "t-flow", "t-points", "t-chains"]);
    for (const one of seen) {
      assert.deepEqual([one.type, one.role], ["checkbox", "switch"], one.id);
      assert.equal(one.text, NAMES.ja[one.id]);
      assert.notEqual(one.tip, "", `${one.id} has no longer explanation`);
      assert.ok(one.height >= 40, `${one.id} is ${one.height} px high`);
      assert.ok(one.left >= 0 && one.right <= width, `${one.id} leaves the screen`);
    }
    assert.equal(await board.count("#toggles [aria-pressed]"), 0, "a switch is still a toggle button");
    assert.equal(await board.page.getAttribute("#toggles", "aria-label"), "補助表示");
    // Each is switched by itself: nothing here is one choice among several.
    assert.deepEqual(seen.map((one) => one.on), [true, true, false, false]);
    await board.press("#t-points");
    assert.deepEqual((await switches(board)).map((one) => one.on), [true, true, true, false]);
    await board.press("#t-autox");
    assert.deepEqual((await switches(board)).map((one) => one.on), [false, true, true, false]);
    await board.press("#t-chains");
    assert.deepEqual((await switches(board)).map((one) => one.on), [false, true, true, true]);

    // The words belong to the switch: a tap on them switches as well.
    seen = await switches(board);
    await board.tapAt(...seen[1].words);
    assert.deepEqual((await switches(board)).map((one) => one.on), [false, false, true, true]);
    await board.tapAt(...seen[1].words);
    assert.deepEqual((await switches(board)).map((one) => one.on), [false, true, true, true]);
    if (device === "desktop") {
      // With the keyboard: the space bar on the switch that has the focus.
      await board.page.focus("#t-autox");
      await board.page.keyboard.press("Space");
      assert.deepEqual((await switches(board)).map((one) => one.on), [true, true, true, true]);
    }
    await board.shot(`${device}-switches`);

    await board.press('#lang button[data-lang="en"]');
    seen = await switches(board);
    assert.deepEqual(seen.map((one) => one.text), ["Auto ×", "Show direction", "Show inside/outside", "Colour chains"]);
    assert.equal(await board.page.getAttribute("#toggles", "aria-label"), "Assists");
    for (const one of seen) assert.ok(one.left >= 0 && one.right <= width && one.height >= 40, `${one.id} in English`);

    // The direction of travel is an assist of one-way puzzles only.
    await board.choose("demo-walls-6");
    assert.deepEqual((await switches(board)).map((one) => one.text), ["Auto ×", "Show inside/outside", "Colour chains"]);
    assert.ok(await board.page.locator("#t-flow").isHidden());
  });
}

check("assists: a line of legend for each assist that is switched on", async (session) => {
  const board = await session.open("demo.html", { device: "phone", sample: "demo-one-way-6" });
  await board.sync();
  const sample = demo(session, "demo-one-way-6");

  // The automatic x and the direction are on from the start, inside/outside
  // and the colours of the chains are not. The line about the direction says
  // which lines get a mark: more of them once the points are on show as well.
  assert.deepEqual(Object.entries(await legend(board)), [
    ["autoX", LEGENDS.ja.autoX],
    ["flow", LEGENDS.ja.flow.ledges],
  ]);
  await board.press("#t-points");
  assert.deepEqual(Object.entries(await legend(board)), [
    ["autoX", LEGENDS.ja.autoX],
    ["flow", LEGENDS.ja.flowFull.ledges],
    ["points", LEGENDS.ja.points],
  ]);
  await board.press("#t-flow");
  assert.deepEqual(await legend(board), { autoX: LEGENDS.ja.autoX, points: LEGENDS.ja.points });
  await board.press("#t-autox");
  assert.deepEqual(await legend(board), { points: LEGENDS.ja.points });
  await board.press("#t-flow");
  await board.press("#t-chains");
  assert.deepEqual(Object.entries(await legend(board)), [
    ["flow", LEGENDS.ja.flowFull.ledges],
    ["points", LEGENDS.ja.points],
    ["chains", LEGENDS.ja.chains],
  ]);

  // The two dots of the legend are the markers of the board.
  const cycle = M.cycle(6, sample.puzzle.blocked, sample.solution);
  await board.drag(cycle.slice(0, Math.round(cycle.length * 0.55)));
  const colours = await board.page.evaluate(() => {
    const style = (selector) => {
      const node = document.querySelector(selector);
      return node ? getComputedStyle(node) : null;
    };
    const [inside, outside, dotIn, dotOut] = ["#l-points .pt-in", "#l-points .pt-out", "#legend .dot-in", "#legend .dot-out"].map(style);
    if (!inside || !outside || !dotIn || !dotOut) return null;
    return {
      inside: inside.fill,
      outside: [outside.fill, outside.stroke],
      dotIn: dotIn.backgroundColor,
      dotOut: [dotOut.backgroundColor, dotOut.borderTopColor],
      glyphs: [dotIn.color, dotOut.color],
      texts: [...document.querySelectorAll("#legend .dot-in, #legend .dot-out")].map((node) => node.textContent),
    };
  });
  assert.ok(colours, "the board shows no marker of each kind, or the legend no dot");
  assert.equal(colours.dotIn, colours.inside);
  assert.deepEqual(colours.dotOut, colours.outside);
  assert.deepEqual(colours.texts, ["●", "○"]);
  assert.deepEqual(colours.glyphs, ["rgba(0, 0, 0, 0)", "rgba(0, 0, 0, 0)"], "a dot is drawn twice, as a shape and as a character");
  await board.shot("phone-legend");

  // In the page language, and within the screen.
  await board.press('#lang button[data-lang="en"]');
  assert.deepEqual(Object.entries(await legend(board)), [
    ["flow", LEGENDS.en.flowFull.ledges],
    ["points", LEGENDS.en.points],
    ["chains", LEGENDS.en.chains],
  ]);
  const box = await board.page.evaluate(() => {
    const rect = document.getElementById("legend").getBoundingClientRect();
    const gaps = getComputedStyle(document.querySelector("#legend p")).whiteSpace;
    return { left: rect.left, right: rect.right, page: document.documentElement.scrollWidth, width: window.innerWidth, gaps };
  });
  assert.ok(box.left >= 0 && box.right <= box.width && box.page <= box.width, "the legend leaves the screen");
  assert.match(box.gaps, /^pre/, "the gaps between the parts of a legend line collapse");
  await board.shot("phone-legend-en");

  // A puzzle without a direction of travel says nothing about direction marks,
  // although that assist is still switched on.
  await board.choose("demo-walls-6");
  assert.deepEqual(await legend(board), { points: LEGENDS.en.points, chains: LEGENDS.en.chains });
  await board.press("#t-points");
  assert.deepEqual(await legend(board), { chains: LEGENDS.en.chains });
  await board.press("#t-chains");
  assert.deepEqual(await legend(board), {});
  assert.equal(await board.page.$eval("#legend", (node) => node.getBoundingClientRect().height), 0);
  await board.choose("demo-one-way-6");
  assert.deepEqual(await legend(board), { flow: LEGENDS.en.flow.ledges });

  // The line names what the puzzle has: ledges, arrows or both.
  for (const [id, kind] of [["demo-arrows-6", "arrows"], ["demo-mixed-6", "both"], ["demo-one-way-10", "ledges"]]) {
    await board.choose(id);
    for (const lang of ["ja", "en"]) {
      await board.press(`#lang button[data-lang="${lang}"]`);
      assert.equal((await legend(board)).flow, LEGENDS[lang].flow[kind], `${id} (${lang})`);
      await board.press("#t-points");
      assert.equal((await legend(board)).flow, LEGENDS[lang].flowFull[kind], `${id} (${lang}), with the points`);
      await board.press("#t-points");
    }
  }
});

/** Switches an assist on or off, whatever it was. */
async function setSwitch(board, id, on) {
  if ((await switchedOn(board, id)) !== on) await board.press(`#${id}`);
}

check("assists: the x of a full clue has a switch of its own, off at first and named after the clues of the puzzle", async (session) => {
  const board = await session.open("fixtures.html", { sample: "fx-counting" });
  await board.sync();
  const g = board.grid;
  const POST = 0;

  // Numbers and a lake: the switch stands behind the one for the cells, and
  // is off. (The line counts bring the checkerboard as well.)
  let seen = await switches(board);
  assert.deepEqual(seen.map((one) => one.id), ["t-autox", "t-autoclue", "t-points", "t-chains", "t-checker"]);
  assert.deepEqual(seen.map((one) => one.on), [true, false, false, false, true]);
  assert.deepEqual([seen[1].type, seen[1].role, seen[1].text], ["checkbox", "switch", CLUE_NAMES.ja.numbers]);
  assert.notEqual(seen[1].tip, "", "the switch has no longer explanation");
  assert.ok(seen[1].height >= 40, `the switch is ${seen[1].height} px high`);

  // Each of the two has its line of legend while it is on. The first says
  // which marks are the automatic ones.
  assert.deepEqual(await legend(board), { autoX: LEGENDS.ja.autoX, checker: LEGENDS.ja.checker });
  await board.press("#t-autoclue");
  assert.deepEqual(Object.entries(await legend(board)), [
    ["autoX", LEGENDS.ja.autoX],
    ["autoClue", LEGENDS.ja.numbers + LEGENDS.ja.lakes],
    ["checker", LEGENDS.ja.checker],
  ]);
  await board.press("#t-autox");
  assert.deepEqual(await legend(board), { autoClue: LEGENDS.ja.numbers + LEGENDS.ja.lakes, checker: LEGENDS.ja.checker });

  // A puzzle whose only such clue is a lake: the switch speaks of regions.
  await board.choose("fx-lake-square");
  seen = await switches(board);
  assert.deepEqual(seen.map((one) => [one.id, one.on]), [["t-autox", false], ["t-autoclue", true], ["t-points", false], ["t-chains", false]]);
  assert.equal(seen[1].text, CLUE_NAMES.ja.lakes);
  assert.deepEqual(await legend(board), { autoClue: LEGENDS.ja.lakes });
  await board.press('#lang button[data-lang="en"]');
  assert.equal((await switches(board))[1].text, CLUE_NAMES.en.lakes);
  assert.deepEqual(await legend(board), { autoClue: LEGENDS.en.lakes });
  await board.choose("fx-counting");
  assert.equal((await switches(board))[1].text, CLUE_NAMES.en.numbers);
  assert.deepEqual(await legend(board), { autoClue: `${LEGENDS.en.numbers} ${LEGENDS.en.lakes}`, checker: LEGENDS.en.checker });

  // Without a number and without a lake there is nothing to switch: no
  // switch and no line of legend, although the choice is still on.
  for (const id of ["fx-plain", "fx-one-way", "fx-walls"]) {
    await board.choose(id);
    assert.ok(await board.page.locator("#t-autoclue").isHidden(), `${id} offers the switch`);
    assert.equal((await legend(board)).autoClue, undefined, id);
  }

  // The choice is remembered.
  await board.choose("fx-counting");
  await board.page.reload();
  await board.sync();
  assert.deepEqual([await switchedOn(board, "t-autox"), await switchedOn(board, "t-autoclue")], [false, true]);

  // Whatever the two switches say, a number that is reached is muted and one
  // that is passed is red.
  const state = async () => {
    const classes = await board.classes(`#board [data-clue="${POST}"]`);
    return classes.includes("bad") ? "bad" : classes.includes("ok") ? "ok" : "";
  };
  for (const [cells, clues] of [[false, true], [false, false], [true, false], [true, true]]) {
    const what = `cells ${cells}, clues ${clues}`;
    await setSwitch(board, "t-autox", cells);
    await setSwitch(board, "t-autoclue", clues);
    assert.equal(await state(), "", what);
    await board.drag([g.cell(0, 1), g.cell(1, 1)]);
    await board.drag([g.cell(0, 2), g.cell(1, 2)]);
    assert.equal(await state(), "ok", what);
    await board.drag([g.cell(0, 1), g.cell(0, 2)]);
    assert.equal(await state(), "bad", what);
    await board.press("#reset");
  }
});

check("assists: the x of a full number speaks of the places of a grid line where every number is a line count", async (session) => {
  const board = await session.open("demo.html", { device: "phone", sample: "demo-line-counts-6" });
  await board.sync();
  await setSwitch(board, "t-autoclue", true);
  const clueSwitch = async () => (await switches(board)).find((one) => one.id === "t-autoclue");
  // A number of line counts belongs to a grid line and has no sides: the
  // automatic x goes on the other places of its line. Numbers on grid
  // points keep the sentence of sides, and so does a puzzle with both
  // kinds, as one with numbers of every kind and lakes.
  const cases = [
    ["demo-line-counts-6", "lineNumbers", ""],
    ["demo-line-counts-10", "lineNumbers", ""],
    ["demo-posts-6", "numbers", ""],
    ["demo-mixed-6", "numbers", "lakes"],
  ];
  for (const lang of ["ja", "en"]) {
    await board.press(`#lang button[data-lang="${lang}"]`);
    for (const [id, numbers, more] of cases) {
      await board.choose(id);
      const want = more ? [LEGENDS[lang][numbers], LEGENDS[lang][more]].join(lang === "ja" ? "" : " ") : LEGENDS[lang][numbers];
      assert.equal((await legend(board)).autoClue, want, `${id} (${lang})`);
      const one = await clueSwitch();
      assert.deepEqual([one.text, one.tip], [CLUE_NAMES[lang].numbers, TITLES[lang][numbers]], `${id} (${lang})`);
    }
  }
  await board.choose("demo-line-counts-6");
  await board.shot("phone-legend-line-counts-en");
});

check("assists (phone): six switches and their legends stay within the screen, in both languages", async (session) => {
  const board = await session.open("demo.html", { device: "phone", sample: "demo-mixed-6" });
  await board.sync();
  const width = await board.page.evaluate(() => window.innerWidth);
  for (const id of ["t-autoclue", "t-points", "t-chains"]) await board.press(`#${id}`);
  for (const lang of ["ja", "en"]) {
    if (lang === "en") await board.press('#lang button[data-lang="en"]');
    const seen = await switches(board);
    assert.deepEqual(seen.map((one) => one.id), ["t-autox", "t-autoclue", "t-flow", "t-points", "t-chains", "t-checker"]);
    assert.ok(seen.every((one) => one.on), "a switch is off");
    // Numbers and lakes: the switch is named after the numbers, and its legend speaks of both.
    assert.equal(seen[1].text, CLUE_NAMES[lang].numbers);
    for (const one of seen) assert.ok(one.left >= 0 && one.right <= width && one.height >= 40, `${one.id} (${lang}): ${one.left} to ${one.right}, ${one.height} px high`);
    const lines = await legend(board);
    assert.deepEqual(Object.keys(lines), ["autoX", "autoClue", "flow", "points", "chains", "checker"]);
    assert.equal(lines.autoClue, lang === "ja" ? LEGENDS.ja.numbers + LEGENDS.ja.lakes : `${LEGENDS.en.numbers} ${LEGENDS.en.lakes}`);
    assert.equal(lines.flow, LEGENDS[lang].flowFull.both);
    assert.equal(lines.checker, LEGENDS[lang].checker);
    const box = await board.page.evaluate(() => {
      const rect = document.getElementById("legend").getBoundingClientRect();
      return { left: rect.left, right: rect.right, page: document.documentElement.scrollWidth };
    });
    assert.ok(box.left >= 0 && box.right <= width && box.page <= width, `the legend leaves the screen (${lang})`);
    await board.shot(`phone-five-switches-${lang}`);
  }
});

for (const device of ["desktop", "phone"]) {
  check(`assists (${device}): the markers of the grid points lie above walls and ledges, each on a light halo`, async (session) => {
    const board = await session.open("fixtures.html", { device, sample: "fx-wall-only" });
    await board.sync();
    const g = board.grid;
    await board.press("#t-points");
    await board.sync();
    // The wall runs from the frame to this point, so the point is outside like the frame.
    const end = g.point(1, 2);
    assert.deepEqual(await points(board), { [end]: "pt-out" });

    const read = () =>
      board.page.evaluate(() => {
        const paint = (node) => {
          const style = getComputedStyle(node);
          return { name: node.getAttribute("class"), r: Number(node.getAttribute("r")), fill: style.fill, fillOpacity: Number(style.fillOpacity), stroke: style.stroke, strokeWidth: parseFloat(style.strokeWidth) };
        };
        return {
          layers: [...document.querySelectorAll("#board > g")].map((node) => node.id),
          circles: [...document.querySelectorAll("#l-points circle")].map(paint),
          coarse: window.matchMedia("(pointer: coarse)").matches,
        };
      });
    let seen = await read();
    // At the end of the wall the marker is on top, with its halo between it
    // and the wall. The frame is under both as well.
    const stack = await board.stackAt(...board.corner(end));
    const [halo, marker, wall] = [stack.indexOf("pt-halo"), stack.indexOf("pt-out"), stack.indexOf("clue wall")];
    assert.ok(wall >= 0 && marker >= 0 && halo >= 0, `at the end of the wall: ${stack.join(", ")}`);
    assert.ok(marker < halo && halo < wall, `the wall is drawn over the marker or its halo: ${stack.join(", ")}`);
    const at = (id) => seen.layers.indexOf(id);
    assert.ok(at("l-points") > Math.max(at("l-bars"), at("l-frame")) && at("l-points") < Math.min(at("l-x"), at("l-loop")), `layers: ${seen.layers.join(", ")}`);

    // A white dot with a ring that stands out from the white of the board
    // and of its halo (4.5 to 1 or more). The halo is light and shows round
    // the dot, so that the dot stays a dot on the dark end of a wall.
    const [under, dot] = seen.circles;
    assert.deepEqual([under.name, dot.name], ["pt-halo", "pt-out"]);
    assert.equal(dot.fill, "rgb(255, 255, 255)");
    const ratio = contrast(dot.stroke, "#ffffff");
    assert.ok(ratio >= 4.5, `the ring of the hollow marker has a contrast of ${ratio.toFixed(2)} to 1 against white`);
    assert.ok(dot.strokeWidth >= 1.4, `the ring is ${dot.strokeWidth} px thick`);
    assert.ok(under.fill === "rgb(255, 255, 255)" && under.fillOpacity >= 0.85, "the halo is not light");
    assert.ok(under.r >= dot.r + dot.strokeWidth / 2 + 1, `a halo of ${under.r} px does not show round a marker of ${dot.r} px`);
    // Where a finger is the pointer, the markers are larger.
    assert.equal(seen.coarse, device === "phone");
    assert.ok(device === "phone" ? dot.r >= 4.5 : dot.r < 4.5, `${device}: a marker of ${dot.r} px`);
    await board.shot(`assist-points-above-wall-${device}`);

    // A marker that is inside: a full dot on its halo. Round a number the
    // marker is a ring with a light edge, in the same layer. (A line from
    // the frame, and an x from the point at its end to the number.)
    await board.choose("fx-counting");
    await board.drag([g.cell(0, 0), g.cell(0, 1)]);
    await board.tap(g.hSide(0, 1));
    assert.deepEqual(await points(board), { [g.point(1, 1)]: "pt-in", [g.point(1, 2)]: "pt-ring-in" });
    seen = await read();
    assert.deepEqual(seen.circles.map((circle) => circle.name), ["pt-halo", "pt-in", "pt-ring-halo", "pt-ring-in"]);
    const [, inside, edge, ring] = seen.circles;
    assert.ok(inside.r >= dot.r, "the full dot is smaller than the hollow one");
    assert.deepEqual([edge.r, edge.stroke, edge.strokeWidth > ring.strokeWidth + 1], [ring.r, "rgb(255, 255, 255)", true]);
    assert.ok(ring.r - edge.strokeWidth / 2 >= board.view.post - 0.5, "the edge of the ring lies on the number");
    await board.shot(`assist-points-ring-${device}`);
  });
}

check("clues: a violated clue turns red, a satisfied post, count or line count is muted", async (session) => {
  const board = await session.open("fixtures.html", { sample: "fx-counting" });
  await board.sync();
  const g = board.grid;
  // Clues of the fixture, by index.
  const [POST, LINE_V, LINE_H, COUNT_ONE, COUNT_NONE, LAKE] = [0, 1, 2, 3, 4, 5];
  const state = async (clue) => {
    const classes = await board.classes(`#board [data-clue="${clue}"]`);
    return classes.includes("bad") ? "bad" : classes.includes("ok") ? "ok" : classes.includes("live") ? "live" : "";
  };
  const tally = (clue) => board.text(`#board text.lc[data-clue="${clue}"]`);
  const draw = (a, b) => board.drag([g.cell(...a), g.cell(...b)]);
  // Automatic marks would close sides behind the scenes; this check does it by hand.
  await board.press("#t-autox");

  assert.deepEqual([await state(POST), await state(LINE_V), await state(COUNT_ONE), await state(LAKE)], ["", "", "", ""]);
  assert.equal(await state(COUNT_NONE), "ok", "a count of zero is not satisfied on an empty board");
  assert.deepEqual([await tally(LINE_V), await tally(LINE_H)], ["2", "4"]);

  // The post at (1,2) wants two of its four sides.
  await draw([0, 1], [1, 1]);
  assert.equal(await state(POST), "");
  await draw([0, 2], [1, 2]);
  assert.equal(await state(POST), "ok");
  assert.deepEqual([await tally(LINE_H), await state(LINE_H)], ["2/4", "live"]);
  await draw([0, 1], [0, 2]);
  assert.equal(await state(POST), "bad");
  await board.shot("clue-states");
  await board.press("#undo");
  assert.equal(await state(POST), "ok");

  // Too few sides left is a violation as well.
  await board.press("#reset");
  for (const side of [g.vSide(0, 1), g.vSide(1, 1), g.hSide(0, 1)]) await board.tap(side);
  assert.equal(await state(POST), "bad");
  assert.equal(await state(LINE_V), "");
  await board.press("#reset");

  // Vertical grid line 2 wants two crossings; the count beside (2,1) wants one of two sides.
  await draw([2, 1], [2, 2]);
  assert.deepEqual([await tally(LINE_V), await state(LINE_V), await state(COUNT_ONE)], ["1/2", "live", "ok"]);
  assert.ok((await board.classes(`#board text.count-n[data-clue="${COUNT_ONE}"]`)).includes("ok"));
  await draw([3, 1], [3, 2]);
  assert.deepEqual([await tally(LINE_V), await state(LINE_V)], ["2/2", "ok"]);
  await draw([1, 1], [1, 2]);
  assert.deepEqual([await tally(LINE_V), await state(LINE_V), await state(COUNT_NONE)], ["3/2", "bad", "bad"]);
  await draw([2, 1], [3, 1]);
  assert.equal(await state(COUNT_ONE), "bad");
  assert.ok((await board.classes(`#board text.count-n[data-clue="${COUNT_ONE}"]`)).includes("bad"));
  await board.press("#reset");

  // The lake may be entered and left once: a third crossing of its shore is one too many.
  await draw([1, 2], [1, 3]);
  await draw([2, 2], [2, 3]);
  assert.equal(await state(LAKE), "");
  await draw([3, 2], [3, 3]);
  assert.equal(await state(LAKE), "bad");
  const shore = await board.page.$eval(`#board g.lake[data-clue="${LAKE}"] path`, (node) => getComputedStyle(node).stroke);
  assert.equal(shore, "rgb(215, 48, 31)");
});

/**
 * The cells tinted as a checkerboard on the board of the page, as
 * { cell: "dark" | "light" }, and the colour each of the two shades gives
 * a white cell, as [r, g, b].
 */
function checkerboard(board) {
  return board.page.evaluate(() => {
    const cells = {};
    for (const node of document.querySelectorAll("#l-shade rect")) cells[node.getAttribute("data-cell")] = node.classList.contains("dark") ? "dark" : node.classList.contains("light") ? "light" : node.getAttribute("class");
    const over = (kind) => {
      const node = document.querySelector(`#l-shade rect.${kind}`);
      if (!node) return null;
      const style = getComputedStyle(node);
      const alpha = Number(style.fillOpacity) * Number(style.opacity);
      return style.fill.match(/[\d.]+/g).slice(0, 3).map((value) => Math.round(255 + (Number(value) - 255) * alpha));
    };
    return { cells, dark: over("dark"), light: over("light") };
  });
}

/** The tints a checkerboard of puzzle `sample` has: every open cell, dark where row and column add up to an even number. */
function expectedCheckerboard(sample) {
  const n = sample.puzzle.n;
  const cells = {};
  sample.puzzle.blocked.forEach((black, cell) => {
    if (!black) cells[cell] = (Math.floor(cell / n) + (cell % n)) % 2 === 0 ? "dark" : "light";
  });
  return cells;
}

for (const device of ["phone", "desktop"]) {
  check(`assists (${device}): on a puzzle with line counts a checkerboard tints every open cell from the first visit, under everything else`, async (session) => {
    const board = await session.open("demo.html", { device, sample: "demo-line-counts-10" });
    await board.sync();
    const sample = demo(session, "demo-line-counts-10");
    assert.ok(sample.puzzle.blocked.includes(true), "the board of this case has no black cell");

    // The last switch, on at a first visit, with its line of legend.
    let seen = await switches(board);
    const last = seen[seen.length - 1];
    assert.deepEqual([last.id, last.on, last.text, last.tip], ["t-checker", true, NAMES.ja["t-checker"], TITLES.ja.checker]);
    assert.equal((await legend(board)).checker, LEGENDS.ja.checker);

    // Every open cell is tinted, dark where row and column add up to an
    // even number, and no black cell.
    let tints = await checkerboard(board);
    assert.deepEqual(tints.cells, expectedCheckerboard(sample));
    // Two faint shades: the dark one darker than the light one, which is
    // not white either; both greys, not the orange of a hint.
    const light = (rgb) => rgb.reduce((sum, value) => sum + value, 0) / 3;
    assert.ok(light(tints.dark) < light(tints.light) && light(tints.light) < 255, `shades ${tints.dark} and ${tints.light}`);
    assert.ok(light(tints.dark) > 220, `the dark shade ${tints.dark} is not faint`);
    // Faint, but far enough apart to tell at a glance on a phone which
    // cells are dark.
    assert.ok(light(tints.light) - light(tints.dark) >= 18, `shades ${tints.dark} and ${tints.light} are too close`);
    for (const rgb of [tints.dark, tints.light]) assert.ok(Math.max(...rgb) - Math.min(...rgb) <= 12, `the shade ${rgb} is no grey`);
    // Under everything else: right above the white of the board. At the
    // centre of a tinted cell only the background lies under its tint.
    const layers = await board.page.$$eval("#board > g", (groups) => groups.map((group) => group.id));
    assert.deepEqual(layers.slice(0, 3), ["l-bg", "l-shade", "l-grid"]);
    const open = Number(Object.keys(tints.cells)[0]);
    const stack = await board.stackAt(...board.center(open));
    const at = stack.findIndex((name) => name && name.startsWith("shade"));
    assert.ok(at > 0 && stack[at + 1] === "bg", `what lies at a tinted cell: ${stack}`);

    // In English.
    await board.press('#lang button[data-lang="en"]');
    seen = await switches(board);
    assert.deepEqual([seen[seen.length - 1].text, seen[seen.length - 1].tip], [NAMES.en["t-checker"], TITLES.en.checker]);
    assert.equal((await legend(board)).checker, LEGENDS.en.checker);
    await board.shot(`${device}-checkerboard`);

    // A puzzle without line counts offers no checkerboard: no switch, no
    // tint, no line of legend, although the choice is still on.
    for (const id of ["demo-walls-6", "demo-lakes-10", "demo-posts-6"]) {
      await board.choose(id);
      assert.ok(await board.page.locator("#t-checker").isHidden(), `${id} offers the checkerboard`);
      assert.equal(await board.count("#l-shade rect"), 0, id);
      assert.equal((await legend(board)).checker, undefined, id);
    }
    // One with line counts among other clues does.
    await board.choose("demo-mixed-6");
    assert.deepEqual((await checkerboard(board)).cells, expectedCheckerboard(demo(session, "demo-mixed-6")));
  });
}

check("assists: the checkerboard goes with its switch, and the choice is kept across a reload, also by a visitor whose stored choices do not name it", async (session) => {
  const board = await session.open("demo.html", { sample: "demo-line-counts-6" });
  await board.sync();
  const sample = demo(session, "demo-line-counts-6");
  // Off: nothing is tinted and the line of legend goes; the other switches
  // keep their lines.
  await board.press("#t-checker");
  assert.deepEqual([await switchedOn(board, "t-checker"), await board.count("#l-shade rect")], [false, 0]);
  assert.deepEqual(Object.keys(await legend(board)), ["autoX"]);
  // Marks come and go on a board without tints.
  await board.drag([board.grid.cell(0, 0), board.grid.cell(0, 1), board.grid.cell(1, 1)]);
  assert.equal(await board.count("#l-shade rect"), 0);
  await board.page.reload();
  await board.sync();
  assert.deepEqual([await switchedOn(board, "t-checker"), await board.count("#l-shade rect")], [false, 0]);
  // On again, with the marks on the board.
  await board.press("#t-checker");
  assert.deepEqual((await checkerboard(board)).cells, expectedCheckerboard(sample));
  assert.deepEqual(Object.keys(await legend(board)), ["autoX", "checker"]);
  await board.page.reload();
  await board.sync();
  assert.ok(await switchedOn(board, "t-checker"));
  assert.deepEqual((await checkerboard(board)).cells, expectedCheckerboard(sample));
  await session.close();

  // Choices stored by a page that had no checkerboard: they are kept, and
  // the checkerboard is on.
  const init = () => localStorage.setItem("loop-player:prefs", JSON.stringify({ autoX: false, autoClue: false, flow: true, points: false, chains: true, folded: "" }));
  const earlier = await session.open("demo.html", { sample: "demo-line-counts-6", init });
  await earlier.sync();
  assert.deepEqual(
    await Promise.all(["t-autox", "t-chains", "t-checker"].map((id) => switchedOn(earlier, id))),
    [false, true, true],
  );
  assert.deepEqual((await checkerboard(earlier)).cells, expectedCheckerboard(sample));
});

check("assists: the cells that a hint tints show the hint's colour over white, and the checkerboard comes back when the hint goes", async (session) => {
  const sample = countingPage(session.env);
  const board = await session.open("counting.html", { device: "phone" });
  await board.sync();
  const all = expectedCheckerboard(sample);
  // The third step counts the colours of three cells: while it is on show,
  // those cells have the two shades of the hint and none of the board.
  for (let k = 0; k < 4; k++) await board.press("#hint");
  await board.press("#hint");
  const step = sample.steps[2];
  const hinted = await board.page.$$eval("#l-hint rect.focus-cell", (nodes) => nodes.map((node) => Number(node.getAttribute("data-cell"))).sort((a, b) => a - b));
  assert.deepEqual(hinted, [...step.focus.cells].sort((a, b) => a - b));
  const rest = Object.fromEntries(Object.entries(all).filter(([cell]) => !step.focus.cells.includes(Number(cell))));
  assert.deepEqual((await checkerboard(board)).cells, rest);
  await board.shot("phone-checkerboard-hint");
  // Put on the board, the hint goes, and the cells are tinted again.
  await board.press("#hint");
  assert.equal(await board.count("#l-hint rect.focus-cell"), 0);
  assert.deepEqual((await checkerboard(board)).cells, all);
});
