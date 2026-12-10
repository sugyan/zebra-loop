// The assists: automatic x marks, flow chevrons, inside/outside points, and
// the live state of the clues. All of them are bookkeeping on what is drawn.

import assert from "node:assert/strict";
import { CROSS, check } from "./harness.mjs";
import * as M from "./model.mjs";

const demo = (session, id) => session.env.demo.samples.find((sample) => sample.id === id);
const pressed = async (board, id) => (await board.page.locator(`#${id}`).getAttribute("aria-pressed")) === "true";
const sorted = (list) => [...list].sort((a, b) => a - b);

/** { side: direction } of the chevrons on the board. */
function flows(board) {
  return board.page.$$eval("#l-loop path.flow", (nodes) =>
    Object.fromEntries(nodes.map((node) => [node.getAttribute("data-side"), node.getAttribute("data-dir")])),
  );
}

/** { point: class } of the marked points. */
function points(board) {
  return board.page.$$eval("#l-points circle", (nodes) =>
    Object.fromEntries(nodes.map((node) => [node.getAttribute("data-point"), node.getAttribute("class")])),
  );
}

check("assists: automatic x marks surround a cell with two segments and are never stored", async (session) => {
  const board = await session.open("fixtures.html", { sample: "fx-plain" });
  await board.sync();
  const g = board.grid;
  assert.ok(await pressed(board, "t-autox"), "auto x is not on by default");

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

  // Switched off, only the user's marks remain; the choice survives a reload.
  await board.press("#t-autox");
  assert.equal(await pressed(board, "t-autox"), false);
  assert.equal(await board.count("#l-x path.x.auto"), 0);
  assert.equal(await board.count("#l-x path.x"), 1);
  await board.page.reload();
  await board.sync();
  assert.equal(await pressed(board, "t-autox"), false);
  await board.drag([g.cell(1, 0), g.cell(1, 1), g.cell(2, 1)]);
  assert.equal(await board.count("#l-x path.x"), 0);
  await board.press("#t-autox");
  assert.deepEqual(await board.numbers("#l-x path.x.auto"), expected);

  // Taking a segment away takes the automatic marks away.
  await board.tap(g.vSide(1, 0));
  assert.equal(await board.count("#l-x path.x"), 0);
});

check("assists: flow chevrons appear where the direction of travel is known", async (session) => {
  const board = await session.open("fixtures.html", { sample: "fx-one-way" });
  await board.sync();
  const g = board.grid;
  const [v, h] = [(r, c) => g.vSide(r, c), (r, c) => g.hSide(r, c)];
  assert.ok(await board.page.locator("#t-flow").isVisible());
  assert.ok(await pressed(board, "t-flow"), "flow is not on by default");

  // A segment in the middle of the board: nothing says which way it runs.
  await board.drag([g.cell(1, 1), g.cell(2, 1)]);
  assert.deepEqual(await flows(board), {});

  // A segment on a one-way side fixes its end points, and with them its neighbour.
  await board.drag([g.cell(2, 1), g.cell(2, 2)]);
  assert.deepEqual(await flows(board), { [v(2, 1)]: "E", [h(1, 1)]: "S" });

  // At the frame the direction is known at once: the frame is outside.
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
    const { n, blocked } = sample.puzzle;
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

    // The whole loop: every segment has its chevron.
    await board.drag([...cycle.slice(part.length - 1), cycle[0]]);
    seen = await flows(board);
    const lines = sample.solution.flatMap((on, side) => (on ? [side] : []));
    assert.deepEqual(sorted(Object.keys(seen).map(Number)), lines);
    for (const side of lines) assert.equal(seen[side], direction(side), `side ${side}`);
    assert.equal(await board.count("#l-loop line.seg.wrong"), 0);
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

check("assists: a segment that leaves an arrow cell the wrong way turns red", async (session) => {
  const board = await session.open("fixtures.html", { sample: "fx-arrows" });
  await board.sync();
  const g = board.grid;
  const [v, h] = [(r, c) => g.vSide(r, c), (r, c) => g.hSide(r, c)];
  const wrong = () => board.numbers("#l-loop line.seg.wrong");

  // The arrow of (0,1) points south. Entering from the west and leaving south is fine.
  await board.drag([g.cell(0, 0), g.cell(0, 1), g.cell(1, 1)]);
  assert.deepEqual(await wrong(), []);
  assert.deepEqual(await flows(board), { [v(0, 0)]: "E", [h(0, 1)]: "S" });

  // Leaving it eastward is not.
  await board.press("#undo");
  await board.drag([g.cell(0, 1), g.cell(0, 2)]);
  assert.deepEqual(await wrong(), [v(0, 1)]);
  await board.press("#reset");

  // Two arrows whose segments contradict each other, with nothing else known:
  // (2,1) leaves east, (1,2) leaves north, and a segment joins their end points.
  await board.press("#t-autox");
  await board.drag([g.cell(2, 1), g.cell(2, 2)]);
  await board.drag([g.cell(1, 2), g.cell(0, 2)]);
  assert.deepEqual(await wrong(), []);
  assert.deepEqual(await flows(board), { [v(2, 1)]: "E", [h(0, 2)]: "N" });
  await board.drag([g.cell(1, 1), g.cell(1, 2)]);
  assert.deepEqual(await wrong(), sorted([v(2, 1), h(0, 2)]));
  assert.deepEqual(await flows(board), {});
});

check("assists: points known to be inside or outside can be shown", async (session) => {
  const board = await session.open("fixtures.html", { sample: "fx-counting" });
  await board.sync();
  const g = board.grid;
  assert.equal(await pressed(board, "t-points"), false, "points are on by default");

  // A segment at the top frame: the point below it is inside.
  await board.drag([g.cell(0, 0), g.cell(0, 1)]);
  assert.deepEqual(await points(board), {});
  await board.press("#t-points");
  assert.deepEqual(await points(board), { [g.point(1, 1)]: "pt-in" });

  // An x carries a label along: inside stays inside, outside stays outside.
  await board.tap(g.vSide(1, 0));
  await board.tap(g.vSide(0, 2));
  assert.deepEqual(await points(board), {
    [g.point(1, 1)]: "pt-in",
    [g.point(2, 1)]: "pt-in",
    [g.point(1, 3)]: "pt-out",
  });
  // A point with a post gets a ring instead of a dot.
  await board.tap(g.vSide(0, 1));
  assert.equal((await points(board))[g.point(1, 2)], "pt-ring-out");
  const labels = (await board.derived()).label;
  assert.deepEqual([labels[g.point(1, 1)], labels[g.point(1, 2)], labels[g.point(2, 2)], labels[g.point(0, 0)]], [1, 0, -1, 0]);
  await board.shot("assist-points");

  // Remembered, and switched off again.
  await board.page.reload();
  assert.ok(await pressed(board, "t-points"));
  await board.press("#t-points");
  await board.sync();
  await board.drag([g.cell(0, 0), g.cell(0, 1)]);
  assert.deepEqual(await points(board), {});
});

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
  assert.deepEqual([await tally(LINE_V), await tally(LINE_H)], ["0/2", "0/4"]);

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
