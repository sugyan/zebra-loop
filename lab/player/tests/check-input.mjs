// Drawing on the board: strokes, taps, undo and redo, the timer.

import assert from "node:assert/strict";
import { OTHER_LOOP } from "./fixtures.mjs";
import { CROSS, SEG, check } from "./harness.mjs";
import * as M from "./model.mjs";

const fixture = (session, id) => session.env.fixtures.samples.find((sample) => sample.id === id);
const demo = (session, id) => session.env.demo.samples.find((sample) => sample.id === id);
const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
const disabled = (board, id) => board.page.locator(`#${id}`).isDisabled();

/** The cells of the solution in travel order, back to the start. */
function tour(sample) {
  const cycle = M.cycle(sample.puzzle.n, sample.puzzle.blocked, sample.solution);
  return [...cycle, cycle[0]];
}

/** The cells of a path where it starts, turns and ends: a stroke with long straight moves. */
function turns(cells) {
  return cells.filter((cell, i) => i === 0 || i === cells.length - 1 || cells[i + 1] - cell !== cell - cells[i - 1]);
}

async function expectSolved(board, sample) {
  const where = `${sample.id}:`;
  const drawn = await board.sides(SEG);
  const missing = sample.solution.flatMap((on, side) => (on && !drawn.includes(side) ? [side] : []));
  const extra = drawn.filter((side) => !sample.solution[side]);
  assert.deepEqual({ missing, extra }, { missing: [], extra: [] }, `${where} the segments are not the solution`);
  assert.deepEqual(await board.sides(CROSS), [], `${where} x marks appeared`);
  const run = await board.run();
  assert.equal(run.complete, "solution", where);
  assert.equal(run.finished, "solved", where);
  assert.equal(run.running, false, `${where} the timer still runs`);
  assert.ok((await board.classes("#board")).includes("solved"), `${where} the board does not look solved`);
  assert.ok((await board.classes("#timer")).includes("done"), `${where} the timer does not look stopped`);
  assert.ok((await board.classes("#message")).includes("solved"), `${where} no solved message`);
  // The time shows once: on the clock, not in the message as well.
  assert.match(await board.text("#message"), /^クリア！/, where);
  assert.match(await board.text("#timer"), /^\d+:\d\d$/, where);
  const times = (await board.page.evaluate(() => document.getElementById("app").innerText)).match(/\d+:\d\d/g);
  assert.equal(times.length, 1, `${where} the page shows a time ${times.length} times`);
}

check("play (desktop): one mouse stroke along the solution solves every demo sample", async (session) => {
  const board = await session.open("demo.html");
  for (const sample of session.env.demo.samples) {
    await board.choose(sample.id);
    assert.equal((await board.run()).complete, "", `${sample.id}: solved before the first move`);
    // Cell by cell on two boards; elsewhere the pointer only stops where the loop turns.
    if (["demo-walls-6", "demo-mixed-10"].includes(sample.id)) await board.drag(tour(sample));
    else await board.drag(turns(tour(sample)), 1);
    await expectSolved(board, sample);
    if (sample.id === "demo-mixed-10") await board.shot("desktop-solved-demo-mixed-10");
  }
});

check("play (phone): touch strokes along the solution solve the puzzle", async (session) => {
  const board = await session.open("demo.html", { device: "phone" });
  for (const id of ["demo-mixed-6", "demo-one-way-10", "demo-lakes-10"]) {
    const sample = demo(session, id);
    await board.choose(id);
    if (id === "demo-mixed-6") await board.drag(tour(sample), 3);
    else await board.drag(turns(tour(sample)), 1);
    await expectSolved(board, sample);
    await board.shot(`phone-solved-${id}`);
  }

  // The same in many short strokes, lifting the finger every few cells.
  const sample = demo(session, "demo-posts-6");
  await board.choose(sample.id);
  const cells = tour(sample);
  for (let at = 0; at + 1 < cells.length; at += 4) await board.drag(cells.slice(at, at + 5));
  await expectSolved(board, sample);
});

check("play: every action is one undo step; undo and redo by button and by keyboard", async (session) => {
  const board = await session.open("fixtures.html", { sample: "fx-plain" });
  await board.sync();
  const g = board.grid;
  const count = (marks, kind) => marks.filter((mark) => mark === kind).length;
  for (const id of ["undo", "redo", "reset"]) assert.ok(await disabled(board, id), `${id} is enabled on an empty board`);
  const empty = await board.marks();

  // A stroke of three segments, a stroke of two, an x.
  await board.drag([g.cell(0, 0), g.cell(0, 1), g.cell(1, 1), g.cell(2, 1)]);
  const one = await board.marks();
  await board.drag([g.cell(3, 0), g.cell(3, 1), g.cell(3, 2)]);
  const two = await board.marks();
  await board.tap(g.vSide(1, 1));
  const three = await board.marks();
  assert.deepEqual([count(one, SEG), count(two, SEG), count(three, SEG), count(three, CROSS)], [3, 5, 5, 1]);
  assert.ok(await disabled(board, "redo"));

  await board.press("#undo");
  assert.deepEqual(await board.marks(), two);
  await board.press("#undo");
  assert.deepEqual(await board.marks(), one);
  await board.press("#redo");
  assert.deepEqual(await board.marks(), two);

  const keys = async (combination, expected, what) => {
    await board.page.keyboard.press(combination);
    assert.deepEqual(await board.marks(), expected, what);
  };
  await keys("Control+z", one, "Ctrl+Z undoes");
  await keys("Control+z", empty, "Ctrl+Z undoes the first stroke as a whole");
  assert.ok(await disabled(board, "undo"));
  await keys("Control+z", empty, "Ctrl+Z on an empty history does nothing");
  await keys("Control+Shift+Z", one, "Shift+Ctrl+Z redoes");
  await keys("Control+y", two, "Ctrl+Y redoes");
  await keys("Meta+z", one, "Cmd+Z undoes");
  await keys("Meta+Shift+Z", two, "Shift+Cmd+Z redoes");
  await keys("Control+y", three, "Ctrl+Y redoes the x");
  assert.ok(await disabled(board, "redo"));
  await keys("z", three, "a plain key does nothing");

  // A new action forgets what was undone.
  await board.press("#undo");
  await board.tap(g.hSide(1, 2));
  assert.ok(await disabled(board, "redo"));
  const four = await board.marks();
  assert.equal(count(four, CROSS), 1);

  // Reset is a step of its own.
  await board.press("#reset");
  assert.deepEqual(await board.marks(), empty);
  assert.ok(!(await disabled(board, "undo")));
  await board.press("#undo");
  assert.deepEqual(await board.marks(), four);
  await board.press("#redo");
  assert.deepEqual(await board.marks(), empty);
});

for (const device of ["desktop", "phone"]) {
  check(`play (${device}): a stroke erases while it only retraces segments, and draws from its first empty side on`, async (session) => {
    const board = await session.open("fixtures.html", { device, sample: "fx-plain" });
    await board.sync();
    const g = board.grid;
    const [v, h] = [(r, c) => g.vSide(r, c), (r, c) => g.hSide(r, c)];
    const sorted = (list) => [...list].sort((a, b) => a - b);
    const segments = async () => board.sides(SEG);
    const row = [g.cell(1, 0), g.cell(1, 1), g.cell(1, 2), g.cell(1, 3)];

    await board.drag(row);
    assert.deepEqual(await segments(), [v(1, 0), v(1, 1), v(1, 2)]);

    // A stroke that only runs along segments erases them, whichever way it runs.
    await board.drag([g.cell(1, 3), g.cell(1, 2), g.cell(1, 1)]);
    assert.deepEqual(await segments(), [v(1, 0)]);

    // Extending a line from one cell back: the segment the stroke starts on stays.
    await board.drag(row);
    assert.deepEqual(await segments(), [v(1, 0), v(1, 1), v(1, 2)]);
    // That was one step of the history, and it never held the erasure.
    await board.press("#undo");
    assert.deepEqual(await segments(), [v(1, 0)]);
    await board.press("#redo");
    assert.deepEqual(await segments(), [v(1, 0), v(1, 1), v(1, 2)]);

    // Retracing the whole line and going on round a corner draws the corner and keeps the line.
    await board.drag([...row, g.cell(2, 3)]);
    assert.deepEqual(await segments(), sorted([v(1, 0), v(1, 1), v(1, 2), h(1, 3)]));
    await board.press("#undo");
    assert.deepEqual(await segments(), [v(1, 0), v(1, 1), v(1, 2)]);

    // Back and forth over one segment is still nothing but retracing: it erases.
    await board.drag([g.cell(1, 2), g.cell(1, 3), g.cell(1, 2)]);
    assert.deepEqual(await segments(), [v(1, 0), v(1, 1)]);
    // Back and forth, and then on to an empty side: it draws, and nothing is lost.
    await board.drag([g.cell(1, 1), g.cell(1, 2), g.cell(1, 1), g.cell(2, 1)]);
    assert.deepEqual(await segments(), sorted([v(1, 0), v(1, 1), h(1, 1)]));
    await board.press("#undo");
    assert.deepEqual(await segments(), [v(1, 0), v(1, 1)]);

    // Starting with a new segment draws, and keeps the segments it passes over.
    await board.drag([g.cell(0, 1), g.cell(1, 1), g.cell(1, 0), g.cell(2, 0)]);
    assert.deepEqual(await segments(), sorted([v(1, 0), v(1, 1), h(0, 1), h(1, 0)]));

    // An x is a side without a segment: a stroke that meets one draws over it,
    // and the segment it retraced before comes back.
    await board.tap(v(2, 0));
    assert.deepEqual(await board.sides(CROSS), [v(2, 0)]);
    await board.drag([g.cell(1, 0), g.cell(2, 0), g.cell(2, 1)]);
    assert.deepEqual(await segments(), sorted([v(1, 0), v(1, 1), v(2, 0), h(0, 1), h(1, 0)]));
    assert.deepEqual(await board.sides(CROSS), []);
    // One undo brings the x back and leaves the segment.
    await board.press("#undo");
    assert.deepEqual(await segments(), sorted([v(1, 0), v(1, 1), h(0, 1), h(1, 0)]));
    assert.deepEqual(await board.sides(CROSS), [v(2, 0)]);
    await board.shot(`${device}-stroke-extended`);
  });
}

check("play: what a stroke erased is gone while it only retraces, and back the moment it draws", async (session) => {
  const board = await session.open("fixtures.html", { sample: "fx-plain" });
  await board.sync();
  const g = board.grid;
  const [v, h] = [(r, c) => g.vSide(r, c), (r, c) => g.hSide(r, c)];
  const sorted = (list) => [...list].sort((a, b) => a - b);
  const segments = async () => board.sides(SEG);
  const shown = () => board.numbers("#l-loop line.seg");
  const to = (r, c) => board.page.mouse.move(...board.center(g.cell(r, c)), { steps: 2 });

  await board.drag([g.cell(1, 0), g.cell(1, 1), g.cell(1, 2)]);
  await board.drag([g.cell(3, 0), g.cell(3, 1)]);
  const start = sorted([v(1, 0), v(1, 1), v(3, 0)]);
  assert.deepEqual(await segments(), start);

  // One stroke, looked at after every step.
  await board.page.mouse.move(...board.center(g.cell(1, 0)));
  await board.page.mouse.down();
  await to(1, 1);
  assert.deepEqual(await shown(), sorted([v(1, 1), v(3, 0)]), "the first retraced segment is still drawn");
  await to(1, 2);
  assert.deepEqual(await shown(), [v(3, 0)], "the second retraced segment is still drawn");
  await to(1, 3);
  assert.deepEqual(await shown(), sorted([v(1, 0), v(1, 1), v(1, 2), v(3, 0)]), "the erased segments did not come back with the first new one");
  await to(2, 3);
  await board.page.mouse.up();
  assert.deepEqual(await segments(), sorted([v(1, 0), v(1, 1), v(1, 2), v(3, 0), h(1, 3)]));

  // The whole stroke is one step: undo gives the board as it was before the stroke.
  await board.press("#undo");
  assert.deepEqual(await segments(), start);
  await board.press("#redo");
  assert.deepEqual(await segments(), sorted([v(1, 0), v(1, 1), v(1, 2), v(3, 0), h(1, 3)]));
  await board.press("#undo");

  // Once it draws, a stroke erases nothing: not the side it has just drawn
  // when it comes back over it, and not a segment that was there before.
  await board.page.mouse.move(...board.center(g.cell(3, 0)));
  await board.page.mouse.down();
  await to(3, 1);
  assert.deepEqual(await shown(), sorted([v(1, 0), v(1, 1)]));
  await to(2, 1);
  await to(3, 1);
  await to(3, 0);
  await board.page.mouse.up();
  assert.deepEqual(await segments(), sorted([v(1, 0), v(1, 1), v(3, 0), h(2, 1)]));
  await board.press("#undo");
  assert.deepEqual(await segments(), start);

  // A pointer that jumps several cells at once still draws every segment on its way.
  await board.page.mouse.move(...board.center(g.cell(3, 0)));
  await board.page.mouse.down();
  await board.page.mouse.move(...board.center(g.cell(3, 3)));
  await board.page.mouse.up();
  assert.deepEqual(await segments(), sorted([v(1, 0), v(1, 1), v(3, 0), v(3, 1), v(3, 2)]));
  // And one that jumps along a drawn line erases all of it.
  await board.page.mouse.move(...board.center(g.cell(3, 3)));
  await board.page.mouse.down();
  await board.page.mouse.move(...board.center(g.cell(3, 0)));
  await board.page.mouse.up();
  assert.deepEqual(await segments(), sorted([v(1, 0), v(1, 1)]));

  // A stroke that ends where it began without leaving the cell is no stroke.
  const before = await board.marks();
  const [x, y] = board.center(g.cell(0, 3));
  await board.stroke([[x, y], [x + 3, y + 2], [x, y]]);
  assert.deepEqual(await board.marks(), before);
});

check("play: Undo or Reset in the middle of a stroke settles what the stroke has done so far, and the stroke goes on", async (session) => {
  const board = await session.open("fixtures.html", { sample: "fx-plain" });
  await board.sync();
  const g = board.grid;
  const v = (r, c) => g.vSide(r, c);
  const segments = () => board.sides(SEG);
  const to = (r, c) => board.page.mouse.move(...board.center(g.cell(r, c)), { steps: 2 });
  const history = async () => [await board.page.locator("#undo").isDisabled(), await board.page.locator("#redo").isDisabled()];

  await board.drag([g.cell(1, 0), g.cell(1, 1), g.cell(1, 2)]);
  const line = [v(1, 0), v(1, 1)];

  // The stroke has erased the line when the key is pressed: the line is back,
  // as after any erasing stroke that is undone.
  await board.page.mouse.move(...board.center(g.cell(1, 0)));
  await board.page.mouse.down();
  await to(1, 1);
  await to(1, 2);
  assert.deepEqual(await segments(), []);
  await board.page.keyboard.press("Control+z");
  assert.deepEqual(await segments(), line);
  assert.deepEqual(await history(), [false, false]);
  // It goes on and steps over a side without a line: it draws there, and
  // has nothing of its own left to bring back.
  await to(1, 3);
  assert.deepEqual(await segments(), [...line, v(1, 2)]);
  await board.page.mouse.up();
  assert.deepEqual(await segments(), [...line, v(1, 2)]);
  // The rest of the stroke is a step of its own, and the erasing that was
  // undone cannot be done again after it.
  assert.deepEqual(await history(), [false, true]);
  await board.press("#undo");
  assert.deepEqual(await segments(), line);
  await board.press("#undo");
  assert.deepEqual(await segments(), []);
  assert.deepEqual(await history(), [true, false]);
  await board.press("#redo");
  await board.press("#redo");
  assert.deepEqual(await segments(), [...line, v(1, 2)]);

  // The same with a stroke that draws: what it has drawn so far goes, and it draws on.
  await board.press("#reset");
  await board.page.mouse.move(...board.center(g.cell(3, 0)));
  await board.page.mouse.down();
  await to(3, 1);
  await to(3, 2);
  assert.deepEqual(await segments(), [v(3, 0), v(3, 1)]);
  await board.page.keyboard.press("Control+z");
  assert.deepEqual(await segments(), []);
  await to(3, 3);
  await board.page.mouse.up();
  assert.deepEqual(await segments(), [v(3, 2)]);
  await board.press("#undo");
  assert.deepEqual(await segments(), []);
  // The step under it is the Reset: undone, the first line and its end are back.
  await board.press("#undo");
  assert.deepEqual(await segments(), [...line, v(1, 2)]);

  // Reset, as a second finger can tap it while the first is on the board:
  // the stroke has erased one segment by then. The board is empty, and when
  // the stroke steps on over the sides that Reset has cleared it draws there;
  // the segment it had erased is not its own to bring back any more.
  await board.page.mouse.move(...board.center(g.cell(1, 0)));
  await board.page.mouse.down();
  await to(1, 1);
  assert.deepEqual(await segments(), [v(1, 1), v(1, 2)]);
  await board.page.evaluate(() => document.getElementById("reset").click());
  assert.deepEqual(await segments(), []);
  await to(1, 2);
  await to(1, 3);
  await board.page.mouse.up();
  assert.deepEqual(await segments(), [v(1, 1), v(1, 2)]);
  // Three steps: what the stroke drew, the Reset, what the stroke had erased.
  await board.press("#undo");
  assert.deepEqual(await segments(), []);
  await board.press("#undo");
  assert.deepEqual(await segments(), [v(1, 1), v(1, 2)]);
  await board.press("#undo");
  assert.deepEqual(await segments(), [...line, v(1, 2)]);
});

check("play: walls and blocked cells refuse the stroke and take no x", async (session) => {
  const board = await session.open("fixtures.html", { sample: "fx-walls" });
  await board.sync();
  const g = board.grid;
  const [v, h] = [(r, c) => g.vSide(r, c), (r, c) => g.hSide(r, c)];

  // Across the wall between (2,0) and (2,1), then on to (2,2).
  await board.drag([g.cell(2, 0), g.cell(2, 1), g.cell(2, 2)]);
  assert.deepEqual(await board.sides(SEG), [v(2, 1)]);

  // Into a blocked cell, through its neighbour, and out again.
  await board.drag([g.cell(0, 1), g.cell(1, 1), g.cell(1, 2), g.cell(0, 2)]);
  await board.drag([g.cell(1, 0), g.cell(1, 1)]);
  assert.deepEqual(await board.sides(SEG), [v(2, 1)]);

  // No x on a wall or beside a blocked cell.
  await board.tap(v(2, 0));
  await board.tap(h(0, 1));
  await board.tap(v(1, 1));
  await board.rightClick(v(3, 1));
  await board.rightClick(v(1, 0));
  assert.deepEqual(await board.sides(CROSS), []);

  // Only the one segment made it into the history.
  await board.press("#undo");
  assert.deepEqual(await board.sides(SEG), []);
  assert.ok(await disabled(board, "undo"));

  // A wall on the way does not make a retracing stroke a drawing one: the
  // stroke along the bottom row draws on both sides of the wall, and erases both.
  const bottom = [g.cell(3, 0), g.cell(3, 1), g.cell(3, 2), g.cell(3, 3)];
  await board.drag(bottom);
  assert.deepEqual(await board.sides(SEG), [v(3, 0), v(3, 2)]);
  await board.drag(bottom);
  assert.deepEqual(await board.sides(SEG), []);
  // Nor does it stop one that draws.
  await board.drag([g.cell(3, 2), g.cell(3, 3)]);
  await board.drag([g.cell(3, 3), g.cell(3, 2), g.cell(3, 1), g.cell(3, 0)]);
  assert.deepEqual(await board.sides(SEG), [v(3, 0), v(3, 2)]);
});

for (const device of ["desktop", "phone"]) {
  check(`play (${device}): a wall or a black cell that refuses a stroke lights up for a moment`, async (session) => {
    const WARNING = "rgb(215, 48, 31)";
    const board = await session.open("fixtures.html", { device, sample: "fx-walls" });
    await board.sync();
    const g = board.grid;
    const [v, h] = [(r, c) => g.vSide(r, c), (r, c) => g.hSide(r, c)];
    // Everything that lights up is written down as it comes and as it goes,
    // so that nothing depends on looking at the right moment.
    await board.page.evaluate(() => {
      window.lit = [];
      new MutationObserver((records) => {
        for (const record of records) {
          for (const node of record.addedNodes) {
            const box = node.getBoundingClientRect();
            const style = getComputedStyle(node);
            window.lit.push({
              at: node.dataset.at,
              tag: node.tagName,
              box: [box.left, box.top, box.right, box.bottom],
              paint: node.tagName === "line" ? style.stroke : style.fill,
              width: parseFloat(style.strokeWidth),
              pointer: style.pointerEvents,
              animated: style.animationName !== "none",
              opacity: Number(style.opacity),
              came: performance.now(),
              went: 0,
            });
          }
          for (const node of record.removedNodes) window.lit.find((one) => one.at === node.dataset.at && one.went === 0).went = performance.now();
        }
      }).observe(document.getElementById("l-flash"), { childList: true });
    });
    const lit = () => board.page.evaluate(() => window.lit);
    const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
    const near = (a, b, tolerance) => Math.abs(a - b) <= tolerance;

    // A stroke that keeps to open sides lights nothing.
    await board.drag([g.cell(0, 0), g.cell(0, 1)]);
    assert.deepEqual(await lit(), []);

    // Across the wall between (2,0) and (2,1): nothing is drawn, and the
    // wall lights up from end to end, a little wider than itself.
    await board.drag([g.cell(2, 0), g.cell(2, 1)]);
    assert.deepEqual(await board.sides(SEG), [v(0, 0)]);
    let seen = await lit();
    assert.deepEqual(seen.map((one) => [one.at, one.tag]), [[`side-${v(2, 0)}`, "line"]]);
    const [wall] = seen;
    const [mx, my] = board.mid(v(2, 0));
    const wallWidth = await board.page.$eval("#l-bars .wall", (node) => parseFloat(getComputedStyle(node).strokeWidth));
    assert.ok(near((wall.box[0] + wall.box[2]) / 2, mx, 1) && near((wall.box[1] + wall.box[3]) / 2, my, 1), "what lights up is not on the wall");
    assert.ok(wall.box[3] - wall.box[1] >= board.view.cell - 1, "the wall lights up in part");
    assert.ok(wall.width >= wallWidth + 3, `a light of ${wall.width} px on a wall of ${wallWidth} px`);
    assert.deepEqual([wall.paint, wall.pointer, wall.animated], [WARNING, "none", true]);
    assert.ok(wall.opacity >= 0.5, `it comes at an opacity of ${wall.opacity}`);
    // It lies over everything on the board, and under what takes the pointer.
    const order = await board.page.$$eval("#board > *", (nodes) => nodes.map((node) => node.id));
    assert.deepEqual(order.slice(-2), ["l-flash", "board-touch"]);
    // (A picture may lay the board out anew, which takes what is lit with it:
    // how long a light lasts is measured on those that come after this one.)
    await board.shot(`input-${device}-wall-lit`);
    await sleep(700);
    const pictured = (await lit()).length;

    // Into a black cell, through the one beside it, and out: each lights up
    // once, the whole cell, and still nothing is drawn.
    await board.drag([g.cell(0, 1), g.cell(1, 1), g.cell(1, 2), g.cell(0, 2)]);
    assert.deepEqual(await board.sides(SEG), [v(0, 0)]);
    seen = await lit();
    assert.deepEqual(seen.slice(pictured).map((one) => [one.at, one.tag]), [[`cell-${g.cell(1, 1)}`, "rect"], [`cell-${g.cell(1, 2)}`, "rect"]]);
    for (const one of seen.slice(pictured)) {
      const [cx, cy] = board.center(Number(one.at.split("-")[1]));
      const half = board.view.cell / 2;
      assert.ok([cx - half, cy - half, cx + half, cy + half].every((edge, k) => near(edge, one.box[k], 1)), `${one.at} does not light up as a whole`);
      assert.deepEqual([one.paint, one.pointer], [WARNING, "none"]);
    }
    // The board takes the next stroke while they are lit.
    await board.drag([g.cell(0, 2), g.cell(0, 3)]);
    assert.deepEqual(await board.sides(SEG), [v(0, 0), v(0, 2)]);

    // The wall again, in the same stroke as a line beside it.
    await board.drag([g.cell(2, 0), g.cell(2, 1), g.cell(2, 2)]);
    assert.deepEqual(await board.sides(SEG), [v(0, 0), v(0, 2), v(2, 1)]);
    // After a moment all of it is gone again, and was there long enough to see.
    await sleep(900);
    seen = (await lit()).slice(pictured);
    assert.deepEqual(seen.map((one) => one.at), [`cell-${g.cell(1, 1)}`, `cell-${g.cell(1, 2)}`, `side-${v(2, 0)}`]);
    assert.equal(await board.count("#l-flash *"), 0);
    for (const one of seen) assert.ok(one.went - one.came >= 350 && one.went - one.came <= 1500, `${one.at} was lit for ${Math.round(one.went - one.came)} ms`);

    // Where motion is not wanted it does not fade: it shows, and goes.
    await board.page.emulateMedia({ reducedMotion: "reduce" });
    await board.drag([g.cell(3, 1), g.cell(3, 2)]);
    seen = await lit();
    const still = seen[seen.length - 1];
    assert.deepEqual([still.at, still.animated, still.paint], [`side-${v(3, 1)}`, false, WARNING]);
    assert.ok(still.opacity >= 0.4 && still.opacity < 1);
    // The board laid out anew takes what is lit with it.
    await board.press('#lang button[data-lang="en"]');
    assert.equal(await board.count("#l-flash *"), 0);
    assert.deepEqual(await board.sides(SEG), [v(0, 0), v(0, 2), v(2, 1)]);
  });
}

check("play: a tap toggles an x, a tap on a segment removes it, a right-click toggles an x", async (session) => {
  const board = await session.open("fixtures.html", { sample: "fx-plain" });
  await board.sync();
  const g = board.grid;
  const side = g.vSide(1, 1);
  const top = g.vSide(0, 0);
  const state = async () => [await board.sides(SEG), await board.sides(CROSS)];

  // The middle of a cell and the surroundings of a grid point belong to no side.
  await board.tapAt(...board.center(g.cell(2, 2)));
  const [px, py] = board.corner(g.point(2, 2));
  await board.tapAt(px + 3, py + 2);
  await board.tapAt(px + board.view.cell * 0.08, py);
  // Outside the frame there is nothing either.
  await board.tapAt(board.view.left - 6, board.view.top + board.view.cell / 2);
  assert.deepEqual(await state(), [[], []]);
  assert.ok(await disabled(board, "undo"), "a tap that changed nothing became an undo step");
  assert.equal((await board.run()).running, false, "a tap that changed nothing started the timer");

  await board.tap(side);
  assert.deepEqual(await state(), [[], [side]]);
  assert.deepEqual(await board.numbers("#l-x path.x"), [side]);
  await board.tap(side);
  assert.deepEqual(await state(), [[], []]);
  assert.equal(await board.count("#l-x path.x"), 0);

  // A little off the middle of the side still counts.
  const [mx, my] = board.mid(side);
  await board.tapAt(mx + board.view.cell * 0.2, my + board.view.cell * 0.25);
  assert.deepEqual(await state(), [[], [side]]);
  await board.tap(side);

  await board.drag([g.cell(0, 0), g.cell(0, 1)]);
  assert.deepEqual(await state(), [[top], []]);
  await board.tap(top);
  assert.deepEqual(await state(), [[], []]);

  await board.rightClick(side);
  assert.deepEqual(await state(), [[], [side]]);
  await board.rightClick(side);
  assert.deepEqual(await state(), [[], []]);
  await board.drag([g.cell(0, 0), g.cell(0, 1)]);
  await board.rightClick(top);
  assert.deepEqual(await state(), [[], [top]]);

  // Drawing over an x replaces it.
  await board.drag([g.cell(0, 0), g.cell(0, 1)]);
  assert.deepEqual(await state(), [[top], []]);
});

check("play (phone): taps toggle x marks and remove segments", async (session) => {
  const board = await session.open("fixtures.html", { device: "phone", sample: "fx-plain" });
  await board.sync();
  const g = board.grid;
  const side = g.hSide(1, 2);
  await board.tap(side);
  assert.deepEqual(await board.sides(CROSS), [side]);
  await board.tap(side);
  assert.deepEqual(await board.sides(CROSS), []);
  await board.drag([g.cell(1, 2), g.cell(2, 2), g.cell(2, 3)]);
  assert.deepEqual(await board.sides(SEG), [g.vSide(2, 2), side].sort((a, b) => a - b));
  await board.tap(side);
  assert.deepEqual(await board.sides(SEG), [g.vSide(2, 2)]);
  assert.deepEqual(await board.sides(CROSS), []);
});

check("play (phone): the tap that follows a stroke begun on a drawn line is not lost", async (session) => {
  const board = await session.open("fixtures.html", { device: "phone", sample: "fx-plain" });
  await board.sync();
  const g = board.grid;
  const [v, h] = [(r, c) => g.vSide(r, c), (r, c) => g.hSide(r, c)];
  await board.drag([g.cell(1, 0), g.cell(1, 1), g.cell(1, 2)]);
  // The finger goes down on the line, and the stroke has the line drawn anew
  // under it. No element of the line is the target of the touch: the one
  // element that lies over the board is.
  const target = await board.page.evaluate(([x, y]) => {
    const node = document.elementFromPoint(x, y);
    return (node.closest("g[id]") || node).id;
  }, board.center(g.cell(1, 2)));
  assert.equal(target, "board-touch");
  // A button pressed right after such a stroke answers, whether the stroke erased or drew.
  await board.drag([g.cell(1, 2), g.cell(1, 1)]);
  assert.deepEqual(await board.sides(SEG), [v(1, 0)]);
  await board.press("#undo");
  assert.deepEqual(await board.sides(SEG), [v(1, 0), v(1, 1)]);
  await board.drag([g.cell(1, 2), g.cell(1, 1), g.cell(1, 0)]);
  assert.deepEqual(await board.sides(SEG), []);
  await board.press("#undo");
  assert.deepEqual(await board.sides(SEG), [v(1, 0), v(1, 1)]);
  await board.drag([g.cell(1, 2), g.cell(2, 2)]);
  assert.deepEqual(await board.sides(SEG), [v(1, 0), v(1, 1), h(1, 2)].sort((a, b) => a - b));
  await board.press("#reset");
  assert.deepEqual(await board.sides(SEG), []);
});

check("play (phone): the tap that follows a stroke during which the board was laid out anew is not lost", async (session) => {
  const board = await session.open("fixtures.html", { device: "phone", sample: "fx-plain" });
  await board.sync();
  const g = board.grid;
  const v = (r, c) => g.vSide(r, c);
  const client = await board.context.newCDPSession(board.page);
  const finger = (type, cell) => {
    const at = cell === undefined ? [] : [board.center(cell)].map(([x, y]) => ({ x, y, id: 1 }));
    return client.send("Input.dispatchTouchEvent", { type, touchPoints: at });
  };

  // What lays the board out anew: the other language, the rules folded away.
  // A second finger can press either while the first one draws; here the
  // page is told so while the finger is down.
  for (const [control, row] of [
    ['#lang button[data-lang="en"]', 1],
    ["#rules-toggle", 2],
  ]) {
    await board.sync();
    await finger("touchStart", g.cell(row, 0));
    await finger("touchMove", g.cell(row, 1));
    assert.deepEqual(await board.sides(SEG), [v(row, 0)], control);
    await board.page.$eval("#l-bg rect", (node) => node.setAttribute("data-old", ""));
    await board.page.$eval(control, (node) => node.click());
    assert.equal(await board.count("#l-bg [data-old]"), 0, `${control} did not have the board drawn anew`);
    // The stroke goes on where the board is now, and ends.
    await board.sync();
    await finger("touchMove", g.cell(row, 2));
    await finger("touchMove", g.cell(row, 3));
    await finger("touchEnd");
    assert.deepEqual(await board.sides(SEG), [v(row, 0), v(row, 1), v(row, 2)], control);
    // The very next tap is answered: the whole stroke is undone.
    await board.press("#undo");
    assert.deepEqual(await board.sides(SEG), [], control);
    assert.equal(await board.page.locator("#undo").isDisabled(), true, control);
  }
});

check("play (phone): a drag on the board draws and does not scroll the page", async (session) => {
  const board = await session.open("demo.html", { device: "phone", sample: "demo-mixed-10" });
  const page = board.page;
  const scrollY = () => page.evaluate(() => window.scrollY);
  const room = await page.evaluate(() => document.documentElement.scrollHeight - window.innerHeight);
  assert.ok(room > 150, `the page is too short to scroll (${room} px)`);
  await board.sync();
  const g = board.grid;
  const start = await scrollY();
  assert.ok(start > 0 && start < room, "the page is not somewhere in the middle of its range");

  // Long swipes up and down a column, then along a row.
  await board.drag([g.cell(8, 3), g.cell(1, 3)]);
  await board.drag([g.cell(1, 6), g.cell(8, 6)]);
  await board.drag([g.cell(4, 1), g.cell(4, 8)]);
  assert.equal(await scrollY(), start, "the page moved under the stroke");
  assert.ok((await board.sides(SEG)).length >= 6, "the strokes drew nothing");

  // The same swipe beside the board does scroll, so the emulated finger is a real one.
  const top = (await page.locator("#board").boundingBox()).y;
  assert.ok(top > 120, "no room above the board for the comparison");
  await board.stroke([[195, top - 20], [195, top - 110]]);
  await page.waitForFunction((y) => window.scrollY !== y, start);
});

check("play: the timer starts with the first move and stops when the puzzle is solved", async (session) => {
  const board = await session.open("fixtures.html", { sample: "fx-plain" });
  await board.sync();
  const g = board.grid;
  const sample = fixture(session, "fx-plain");

  await sleep(300);
  let run = await board.run();
  assert.deepEqual([run.running, run.elapsed, run.finished], [false, 0, ""]);
  assert.equal(await board.text("#timer"), "0:00");
  assert.ok((await board.classes("#timer")).includes("idle"));

  // Looking at hints or the question about the solution is not a move.
  await board.press("#solution");
  await board.press("#confirm-no");
  assert.equal((await board.run()).running, false);

  await board.tap(g.vSide(1, 1));
  run = await board.run();
  assert.equal(run.running, true, "an x did not start the timer");
  await board.page.waitForFunction(() => document.getElementById("timer").textContent === "0:01");
  assert.ok(!(await board.classes("#timer")).includes("idle"));

  await board.drag(tour(sample));
  run = await board.run();
  assert.deepEqual([run.running, run.finished, run.complete], [false, "solved", "solution"]);
  assert.ok(run.elapsed >= 1000);
  const shown = await board.text("#timer");
  await sleep(1200);
  assert.equal((await board.run()).elapsed, run.elapsed, "the timer went on after the puzzle was solved");
  assert.equal(await board.text("#timer"), shown);
  assert.equal(await board.text("#message"), "クリア！★ ヒントなし問題一覧の ★ はヒントなしで、✓ はヒントを使ってクリアした問題です。よいほうの印が残ります。", "the solved message says more than that the puzzle is solved, what that earned and what the marks of the list mean");
  // The clock stands beside the message, in the same row.
  const [message, timer] = [await board.page.locator("#message").boundingBox(), await board.page.locator("#timer").boundingBox()];
  assert.ok(timer.x >= message.x + message.width - 1 && timer.y < message.y + message.height && timer.y + timer.height > message.y, "the clock is not beside the message");

  // A solved board is finished: it takes no more input.
  const marks = await board.marks();
  await board.drag([g.cell(1, 0), g.cell(1, 1)]);
  await board.tap(g.vSide(1, 0));
  await board.rightClick(g.vSide(0, 0));
  assert.deepEqual(await board.marks(), marks);
  for (const id of ["check", "hint", "solution"]) assert.ok(await disabled(board, id), `${id} is enabled on a solved board`);
  await board.shot("desktop-solved-fixture");

  // Reset starts a new run.
  await board.press("#reset");
  run = await board.run();
  assert.deepEqual([run.running, run.elapsed, run.finished, run.complete], [false, 0, "", ""]);
  assert.equal(await board.text("#timer"), "0:00");
});

check("play: another loop that satisfies every clue counts as solved", async (session) => {
  const board = await session.open("fixtures.html", { sample: "fx-plain", lang: "en" });
  const sample = fixture(session, "fx-plain");
  const other = M.fromAscii(OTHER_LOOP);
  assert.notDeepEqual(other.lines, sample.solution);
  const cycle = M.cycle(4, other.blocked, other.lines);
  await board.drag([...cycle, cycle[0]]);
  const run = await board.run();
  assert.deepEqual([run.complete, run.finished], ["other", "solved"]);
  assert.match(await board.text("#message"), /^Solved!/);
  assert.doesNotMatch(await board.text("#message"), /\d:\d\d/);
  assert.match(await board.text("#message"), /differs from the stored solution/);
});
