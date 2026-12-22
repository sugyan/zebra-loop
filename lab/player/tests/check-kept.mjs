// A board is never lost: every puzzle keeps its marks, its time, its hints
// and what became of it, while another puzzle is on screen and across a
// reload, and gets them back only if it is still the same puzzle.

import assert from "node:assert/strict";
import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { buildPage } from "../build.mjs";
import { CROSS, NONE, SEG, check } from "./harness.mjs";
import * as M from "./model.mjs";

const fixture = (session, id) => session.env.fixtures.samples.find((sample) => sample.id === id);
const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
const sorted = (list) => [...list].sort((a, b) => a - b);
const disabled = (board, id) => board.page.locator(`#${id}`).isDisabled();
const hinted = (board) => board.numbers("#l-ghost .hint");
const current = (board) => board.page.evaluate(() => window.loopPlayer.sample());
// What the status line says while there is nothing else to say: with a mouse, and where a finger is the pointer.
const IDLE = "ドラッグで線を引きます。辺をタップ（クリック）すると×。もう一度なぞるかタップすると消えます。";
const IDLE_TOUCH = "なぞって線を引きます。辺をタップすると×がつきます。もう一度なぞるかタップすると消えます。";
const WARNING = "rgb(215, 48, 31)";

/** The entry that storage holds for a puzzle, as text, or null. */
const KEY = (id) => `loop-player:board:${id}`;
const stored = (board, id) => board.page.evaluate((key) => localStorage.getItem(key), KEY(id));
const store = (board, id, text) => board.page.evaluate(([key, value]) => localStorage.setItem(key, value), [KEY(id), text]);

/** A name in the selector that has a mark behind it: a star for a solve without hints, a tick for one with. */
const MARKED = / [★✓]$/;

/** The names of the puzzles in the selector, by id. */
const names = (board) => board.page.$$eval("#puzzle option", (nodes) => Object.fromEntries(nodes.map((node) => [node.value, node.textContent])));

/** Loads the page again, as a reload does, and finds the board on it. */
async function reload(board) {
  await board.page.reload();
  await board.page.waitForSelector("#app:not([hidden])");
  await board.sync();
}

/**
 * Whether the board on the page holds `marks`, as an assertion. When it does
 * not, the message says what storage holds for the puzzle and what it held
 * before (`held`): a board that did not come back was lost on the way into
 * storage, in it, or on the way out.
 */
async function cameBack(board, id, marks, held) {
  const now = await board.marks();
  if (JSON.stringify(now) === JSON.stringify(marks)) return;
  assert.fail(
    `the board of ${id} did not come back: it holds ${JSON.stringify(now)} instead of ${JSON.stringify(marks)}; ` +
      `storage held ${held} before the page was loaded again and holds ${await stored(board, id)} now; the run is ${JSON.stringify(await board.run())}`,
  );
}

/** One stroke along the whole loop of a sample. */
async function solve(board, sample) {
  const cycle = M.cycle(sample.puzzle.n, sample.puzzle.blocked, sample.solution);
  await board.drag([...cycle, cycle[0]]);
}

check("kept: a puzzle left for another keeps its board, its history and its time", async (session) => {
  const board = await session.open("fixtures.html", { sample: "fx-traced" });
  await board.sync();
  const g = board.grid;
  const [v, h] = [(r, c) => g.vSide(r, c), (r, c) => g.hSide(r, c)];
  const armed = async () => (await board.classes("#hint")).includes("armed");

  // A line, an x, a hint put on the board, and a second hint on show.
  await board.drag(g.sideCells(v(3, 0)));
  await board.tap(v(1, 0));
  await board.press("#hint");
  await board.press("#hint");
  await board.press("#hint");
  assert.deepEqual([(await hinted(board)).length > 0, await armed()], [true, true]);
  const left = await board.marks();
  assert.deepEqual(await board.sides(SEG), sorted([v(0, 0), v(3, 0), h(0, 0)]));
  assert.deepEqual(await board.sides(CROSS), [v(1, 0)]);
  await sleep(300);
  const before = await board.run();
  assert.deepEqual([before.hints, before.running], [2, true]);

  // Another puzzle of the variant: its own empty board, its own clock.
  await board.choose("fx-plain");
  assert.equal(await current(board), "fx-plain");
  assert.equal((await board.sides(SEG)).length + (await board.sides(CROSS)).length, 0);
  assert.deepEqual([(await board.run()).elapsed, await board.text("#timer"), await hinted(board)], [0, "0:00", []]);
  await board.drag(g.sideCells(h(1, 2)));
  await sleep(1000);

  // Back: every mark is there. What was only on show is gone, and the clock
  // stands where it stood when the puzzle was left.
  await board.choose("fx-traced");
  assert.deepEqual(await board.marks(), left);
  assert.deepEqual([await hinted(board), await armed()], [[], false]);
  assert.equal(await board.text("#message"), IDLE);
  let run = await board.run();
  assert.deepEqual([run.hints, run.running, run.finished], [2, false, ""]);
  assert.ok(run.elapsed >= before.elapsed && run.elapsed < before.elapsed + 500, `the clock went from ${before.elapsed} to ${run.elapsed} ms while the puzzle was away`);
  await sleep(200);
  assert.equal((await board.run()).elapsed, run.elapsed, "the clock runs before a move was made");

  // The history is there as well, in both directions.
  await board.press("#undo");
  assert.deepEqual(await board.sides(SEG), [v(3, 0)]);
  await board.press("#undo");
  assert.deepEqual(await board.sides(CROSS), []);
  await board.press("#redo");
  await board.press("#redo");
  assert.deepEqual(await board.marks(), left);
  assert.equal(await disabled(board, "redo"), true);

  // The next move starts the clock again, from where it stood.
  await board.drag(g.sideCells(h(2, 0)));
  run = await board.run();
  assert.equal(run.running, true);
  assert.ok(run.elapsed >= before.elapsed);

  // The other puzzle has kept its line; so has this one when the variant
  // changes and when a link changes the fragment of the address.
  await board.choose("fx-plain");
  assert.deepEqual(await board.sides(SEG), [h(1, 2)]);
  await board.choose("fx-walls");
  assert.equal((await board.sides(SEG)).length, 0);
  await board.page.evaluate(() => {
    location.hash = "#fx-traced";
  });
  await board.page.waitForFunction(() => window.loopPlayer.sample() === "fx-traced");
  assert.deepEqual(await board.sides(SEG), sorted([v(0, 0), v(3, 0), h(0, 0), h(2, 0)]));
  assert.deepEqual(await board.sides(CROSS), [v(1, 0)]);
  assert.equal(await disabled(board, "undo"), false);
});

for (const device of ["desktop", "phone"]) {
  check(`kept (${device}): a reload brings the board back, with its time and its hints`, async (session) => {
    const board = await session.open("fixtures.html", { device, sample: "fx-traced" });
    await board.sync();
    const g = board.grid;
    const [v, h] = [(r, c) => g.vSide(r, c), (r, c) => g.hSide(r, c)];

    await board.drag(g.sideCells(v(3, 0)));
    await board.drag(g.sideCells(h(0, 1)));
    await board.tap(v(1, 0));
    await board.press("#hint");
    await board.press("#hint");
    // A hint that was only looked at counts as well.
    await board.press("#hint");
    const marks = await board.marks();
    // Time passes without a move: the page keeps the clock as it stands when it goes.
    await sleep(1200);
    const before = await board.run();
    assert.ok(before.elapsed >= 1200);

    const held = await stored(board, "fx-traced");
    await reload(board);
    assert.equal(await current(board), "fx-traced");
    await cameBack(board, "fx-traced", marks, held);
    assert.deepEqual(await board.sides(SEG), sorted([v(0, 0), v(3, 0), h(0, 0), h(0, 1)]));
    // The x of the player is an x of the player; the automatic one is worked out anew.
    assert.deepEqual(await board.numbers("#l-x path.x:not(.auto)"), [v(1, 0)]);
    assert.deepEqual(await board.numbers("#l-x path.x.auto"), [v(0, 1)]);
    let run = await board.run();
    assert.deepEqual([run.hints, run.running, run.finished, run.complete], [2, false, "", ""]);
    assert.ok(run.elapsed >= before.elapsed && run.elapsed < before.elapsed + 1000, `the clock went from ${before.elapsed} to ${run.elapsed} ms over the reload`);
    assert.match(await board.text("#timer"), /^0:0[1-4]$/);
    assert.equal(await board.text("#message"), device === "phone" ? IDLE_TOUCH : IDLE);
    assert.equal(await hinted(board).then((list) => list.length), 0);
    // The history went with the old page; Reset is there for a board with marks.
    assert.deepEqual([await disabled(board, "undo"), await disabled(board, "redo"), await disabled(board, "reset")], [true, true, false]);
    await board.shot(`${device}-kept-after-reload`);

    // The clock waits for the next move and goes on from where it stood.
    await sleep(300);
    assert.equal((await board.run()).elapsed, run.elapsed);
    await board.drag(g.sideCells(h(2, 0)));
    run = await board.run();
    assert.equal(run.running, true);
    assert.ok(run.elapsed >= before.elapsed);
    assert.equal(await disabled(board, "undo"), false);

    // A second reload, with another puzzle looked at in between.
    await board.choose("fx-plain");
    await board.choose("fx-traced");
    await reload(board);
    assert.deepEqual(await board.sides(SEG), sorted([v(0, 0), v(3, 0), h(0, 0), h(0, 1), h(2, 0)]));
    assert.equal((await board.run()).hints, 2);
  });
}

check("kept: a reload brings back all that the page works out from the marks, and forgets what Check had found", async (session) => {
  // An arrow with a number at a grid point, two counts and a lake round it.
  const sample = fixture(session, "fx-arrow-counting");
  const board = await session.open("fixtures.html", { sample: sample.id });
  await board.sync();
  const g = board.grid;
  const [v, h] = [(r, c) => g.vSide(r, c), (r, c) => g.hSide(r, c)];
  const state = async (kind, n) => (await board.derived()).state[sample.puzzle.clues.findIndex((clue) => clue.kind === kind && clue.n === n)];
  await board.press("#t-chains");
  // The x of a full clue is worked out as well, once its switch is on.
  await board.press("#t-autoclue");

  // A ring of four cells that begins and ends on the arrow, a line far from
  // it, and an x of the player on a side of the solution.
  const ring = [h(2, 2), v(3, 1), h(2, 1)];
  await board.drag([g.cell(2, 2), g.cell(3, 2), g.cell(3, 1), g.cell(2, 1)]);
  await board.drag(g.sideCells(v(0, 2)));
  await board.tap(v(0, 0));
  const marks = await board.marks();
  assert.deepEqual(await board.sides(SEG), sorted([v(2, 1), v(0, 2), ...ring]));

  /** All that is on the board without being a mark. */
  const look = async () => ({
    derived: await board.derived(),
    redLines: await board.numbers("#l-loop line.seg.wrong"),
    redArrows: await board.numbers("#l-arrows g.arrow.bad"),
    crossed: await board.numbers("#l-x path.x.auto"),
    own: await board.numbers("#l-x path.x:not(.auto)"),
    found: [await board.numbers("#l-loop line.seg.bad"), await board.numbers("#l-x path.x.bad")],
  });
  /** The colours on the board: red for the ring, the colour of its chain for the far line. */
  const colours = async () => {
    const [ink, chains] = await board.page.evaluate(() => [
      Object.fromEntries([...document.querySelectorAll("#l-loop line.seg")].map((node) => [node.getAttribute("data-side"), getComputedStyle(node).stroke])),
      window.loopPlayer.chains(),
    ]);
    const rgb = (hex) => `rgb(${[1, 3, 5].map((at) => parseInt(hex.slice(at, at + 2), 16)).join(", ")})`;
    for (const side of ring) assert.equal(ink[side], WARNING, `the line on side ${side} of the ring`);
    assert.notEqual(chains.colour[v(0, 2)], chains.colour[v(2, 1)], "two chains, two colours");
    assert.equal(ink[v(0, 2)], rgb(chains.colours[chains.colour[v(0, 2)]]));
    assert.equal(await board.page.$eval(`#l-arrows g.arrow[data-side="${v(2, 1)}"] .arrow-line`, (node) => getComputedStyle(node).stroke), WARNING);
  };
  const before = await look();
  // The ring is red, arrow included, and so is the count that it fills twice
  // over. The grid line with two crossings is full and crosses out its other
  // two sides; with those and the shore of the lake closed, the number at the
  // grid point cannot be reached any more. The far line has the colour of a
  // chain, and what is red has not.
  assert.deepEqual(before.redLines, sorted(ring));
  assert.deepEqual(before.redArrows, [v(2, 1)]);
  assert.deepEqual(sorted([...before.redLines, ...before.redArrows]), M.brokenSides(4, sample.puzzle.blocked, marks.map((mark) => mark === SEG)));
  for (const side of [v(0, 1), v(1, 1)]) assert.ok(before.crossed.includes(side), `side ${side} of the full grid line is crossed out`);
  assert.deepEqual([await state("line-count", 2), await state("count", 1), await state("post", 3)], ["ok", "bad", "bad"]);
  assert.deepEqual(before.own, [v(0, 0)]);
  assert.deepEqual(before.found, [[], []]);
  await colours();

  // Check finds the two lines and the x that contradict the solution.
  await board.press("#check");
  const found = [sorted([h(2, 1), h(2, 2)]), [v(0, 0)]];
  assert.deepEqual((await look()).found, found);

  // The page anew: the same marks, and the same again of everything that
  // follows from them. What Check had found is not on it, nor is the message.
  await reload(board);
  assert.deepEqual(await board.marks(), marks);
  assert.deepEqual(await look(), before);
  // The page says how to draw, and under that what it says of the red ring and the red numbers.
  assert.deepEqual(await board.status(), { said: IDLE, alarm: "赤いところはルールに合っていません。すべてのマスを通る前に輪が閉じています。数字に合わなくなっています。" });
  assert.equal(await board.page.locator("#t-chains").isChecked(), true);
  await colours();
  await board.shot("kept-looks-after-reload");

  // A hint finds the wrong marks again before it shows a step, and is not counted.
  await board.press("#hint");
  assert.equal((await board.status()).said, "盤面にまちがった線や×が 3 か所あります（点線で表示）。先にそれを直しましょう。");
  assert.deepEqual((await look()).found, found);
  assert.equal(await hinted(board).then((list) => list.length), 0);
  assert.equal((await board.run()).hints, 0);

  // Reset leaves the arrow alone on the restored board, and Undo brings all of it back.
  await board.press("#reset");
  assert.deepEqual(await board.sides(SEG), [v(2, 1)]);
  const cleared = await look();
  assert.deepEqual([cleared.redLines, cleared.redArrows, cleared.own], [[], [], []]);
  await board.press("#undo");
  assert.deepEqual(await board.marks(), marks);
  assert.deepEqual(await look(), before);
});

check("kept: the time on the clock is written down when the page is hidden and when it goes", async (session) => {
  const board = await session.open("fixtures.html", { sample: "fx-plain" });
  await board.sync();
  const g = board.grid;
  const kept = async () => JSON.parse(await stored(board, "fx-plain")).ms;

  // A move writes the board down, with the clock as it stands then.
  await board.drag(g.sideCells(g.vSide(0, 0)));
  const atMove = await kept();
  await sleep(400);
  assert.equal(await kept(), atMove, "the entry changed without a move");

  // The page goes: the time that has passed since is written down.
  await board.page.evaluate(() => window.dispatchEvent(new Event("pagehide")));
  const atLeave = await kept();
  assert.ok(atLeave >= atMove + 400, `${atLeave} ms after ${atMove} ms and a wait of 400 ms`);

  // The page is hidden, as a tab in the background or a phone that is put away.
  await sleep(300);
  await board.page.evaluate(() => {
    Object.defineProperty(document, "visibilityState", { value: "hidden", configurable: true });
    document.dispatchEvent(new Event("visibilitychange"));
  });
  const atHide = await kept();
  assert.ok(atHide >= atLeave + 300, `${atHide} ms after ${atLeave} ms and a wait of 300 ms`);

  // Shown again, nothing is written: the next move does that.
  await sleep(200);
  await board.page.evaluate(() => {
    Object.defineProperty(document, "visibilityState", { value: "visible", configurable: true });
    document.dispatchEvent(new Event("visibilitychange"));
  });
  assert.equal(await kept(), atHide);
  assert.equal((await board.run()).running, true);
});

check("kept: a system clock that is set back takes no board away and leaves a time on the clock", async (session) => {
  const board = await session.open("fixtures.html", { sample: "fx-plain" });
  await board.sync();
  const g = board.grid;
  const kept = async () => JSON.parse(await stored(board, "fx-plain")).ms;
  const setBack = (ms) =>
    board.page.evaluate((by) => {
      const now = Date.now.bind(Date);
      Date.now = () => now() - by;
    }, ms);

  await board.drag(g.sideCells(g.vSide(0, 0)));
  await sleep(600);
  // By less than the puzzle has been played: the clock loses that much.
  await setBack(200);
  await board.tap(g.vSide(1, 1));
  assert.ok((await kept()) >= 300, `${await kept()} ms are written down`);

  // By an hour: the time is not below zero, on the clock and in what is written down.
  await setBack(3_600_000);
  await board.tap(g.vSide(2, 1));
  const marks = await board.marks();
  assert.equal(await kept(), 0);
  // The clock is drawn four times a second.
  await sleep(300);
  assert.equal(await board.text("#timer"), "0:00");
  let run = await board.run();
  assert.deepEqual([run.running, run.elapsed], [true, 0]);
  // Nor is it when the clock is stopped, here by leaving the puzzle.
  await board.choose("fx-traced");
  await board.choose("fx-plain");
  run = await board.run();
  assert.deepEqual([run.running, run.elapsed], [false, 0]);
  assert.equal(await kept(), 0);

  // What was written down is an entry that a reload takes: the board is back.
  await reload(board);
  assert.deepEqual(await board.marks(), marks);
  assert.deepEqual(await board.sides(CROSS), sorted([g.vSide(1, 1), g.vSide(2, 1)]));
  assert.equal(await board.text("#timer"), "0:00");
  // The next move starts the clock, and it runs forward.
  await board.tap(g.vSide(3, 1));
  await sleep(300);
  run = await board.run();
  assert.ok(run.running && run.elapsed >= 300, `the clock stands at ${run.elapsed} ms`);
});

check("kept: what became of a puzzle is kept: solved by the player, or its solution shown", async (session) => {
  const board = await session.open("fixtures.html", { sample: "fx-plain", lang: "en" });
  const plain = fixture(session, "fx-plain");
  await board.sync();
  const g = board.grid;

  // One puzzle solved by hand, one given up on, one solved with nothing but hints.
  await solve(board, plain);
  assert.equal((await board.run()).finished, "solved");
  const solvedAt = (await board.run()).elapsed;
  await board.choose("fx-traced");
  await board.drag(g.sideCells(g.vSide(1, 1)));
  await board.press("#solution");
  await board.press("#confirm-yes");
  assert.equal(await board.text("#message"), "Solution shown.");
  await board.choose("fx-focus");
  let presses = 0;
  while ((await board.run()).complete === "") {
    assert.ok(presses++ < 60, "the hints do not come to an end");
    await board.press("#hint");
  }
  const hints = (await board.run()).hints;
  assert.ok(hints > 2);

  // Looked at again on this visit, they are what they were.
  await board.choose("fx-traced");
  assert.equal(await board.text("#message"), "Solution shown.");
  await board.choose("fx-plain");
  assert.match(await board.text("#message"), /^Solved!/);

  // And on the next visit: the loop, the state, the clock, the count of hints.
  await reload(board);
  assert.equal(await current(board), "fx-plain");
  let run = await board.run();
  assert.deepEqual([run.finished, run.complete, run.running, run.elapsed], ["solved", "solution", false, solvedAt]);
  assert.deepEqual(await board.sides(SEG), plain.solution.flatMap((on, side) => (on ? [side] : [])));
  assert.ok((await board.classes("#board")).includes("solved"));
  assert.ok((await board.classes("#timer")).includes("done"));
  assert.match(await board.text("#message"), /^Solved!/);
  assert.deepEqual([await disabled(board, "check"), await disabled(board, "hint"), await disabled(board, "solution")], [true, true, true]);
  // A finished board takes no marks.
  const finished = await board.marks();
  await board.tap(g.vSide(1, 1));
  await board.drag(g.sideCells(g.vSide(0, 0)));
  assert.deepEqual(await board.marks(), finished);

  await board.choose("fx-traced");
  run = await board.run();
  assert.deepEqual([run.finished, run.complete, run.running], ["revealed", "solution", false]);
  assert.equal(await board.text("#message"), "Complete (after the solution was shown)");
  assert.ok(!(await board.classes("#board")).includes("solved"), "a revealed loop is shown as solved");
  assert.equal(await disabled(board, "hint"), true);

  await board.choose("fx-focus");
  run = await board.run();
  assert.deepEqual([run.finished, run.complete, run.hints], ["solved", "solution", hints]);
  assert.match(await board.text("#message"), new RegExp(`^Solved!.*${hints} hints`));
});

check("kept: a puzzle that the player has solved has a mark behind its name in the selector", async (session) => {
  const board = await session.open("fixtures.html", { sample: "fx-plain" });
  const plain = fixture(session, "fx-plain");
  await board.sync();
  const g = board.grid;
  // A puzzle solved without a hint has a star, as all of these but the last.
  const marked = async () => Object.entries(await names(board)).flatMap(([id, name]) => (MARKED.test(name) ? [id] : []));
  const label = (id, lang) => fixture(session, id).label[lang];

  assert.deepEqual(await marked(), []);
  // A loop that is not closed yet earns nothing.
  const cycle = M.cycle(g.n, plain.puzzle.blocked, plain.solution);
  await board.drag(cycle);
  assert.deepEqual(await marked(), []);
  await board.drag([cycle[cycle.length - 1], cycle[0]]);
  assert.deepEqual(await marked(), ["fx-plain"]);
  assert.equal((await names(board))["fx-plain"], `${label("fx-plain", "ja")} ★`);
  assert.equal(await board.text("#puzzle option:checked"), `${label("fx-plain", "ja")} ★`);
  assert.equal((await names(board))["fx-traced"], label("fx-traced", "ja"));
  await board.shot("kept-solved-mark");

  // In the other language, and while another puzzle of the variant is on screen.
  await board.press('#lang button[data-lang="en"]');
  assert.equal((await names(board))["fx-plain"], `${label("fx-plain", "en")} ★`);
  await board.choose("fx-traced");
  assert.deepEqual(await marked(), ["fx-plain"]);

  // A solution that was shown is not a puzzle solved.
  await board.press("#solution");
  await board.press("#confirm-yes");
  assert.equal((await board.run()).complete, "solution");
  assert.deepEqual(await marked(), ["fx-plain"]);

  // The mark is there on the next visit, whichever puzzle the page opens with.
  await reload(board);
  assert.equal(await current(board), "fx-traced");
  assert.deepEqual(await marked(), ["fx-plain"]);
  await board.choose("fx-walls");
  assert.deepEqual(await marked(), []);
  await board.choose("fx-plain");
  assert.deepEqual(await marked(), ["fx-plain"]);

  // Reset gives the puzzle a new run and an empty board. What was earned
  // stays earned, and the page says how to get the marks back.
  const loop = await board.marks();
  await board.press("#reset");
  assert.equal(await board.text("#message"), "Board reset. Undo brings the lines and × marks back.");
  let run = await board.run();
  assert.deepEqual([run.finished, run.complete, run.elapsed, run.hints, run.best], ["", "", 0, 0, 2]);
  assert.equal((await board.sides(SEG)).length, 0);
  assert.deepEqual(await marked(), ["fx-plain"]);
  assert.equal(await board.text("#puzzle option:checked"), `${label("fx-plain", "en")} ★`);
  // Storage keeps the mark with the empty board, for the next visit.
  let entry = JSON.parse(await stored(board, "fx-plain"));
  assert.deepEqual([/^0+$/.test(entry.marks), entry.ms, entry.hints, entry.finished, entry.best], [true, 0, 0, "", 2]);
  await reload(board);
  assert.deepEqual([await marked(), (await board.sides(SEG)).length], [["fx-plain"], 0]);
  assert.equal(await board.text("#message"), "Drag to draw a line; tap (click) a side for ×. Drag or tap again to erase.");
  // Before the page went, Undo would have brought the loop back, and does so after another Reset.
  await solve(board, plain);
  await board.press("#reset");
  await board.press("#undo");
  assert.deepEqual(await board.marks(), loop);
  run = await board.run();
  assert.deepEqual([run.finished, run.complete, run.best], ["solved", "solution", 2]);
  assert.deepEqual(await marked(), ["fx-plain"]);
  // In Japanese the line after a Reset says the same.
  await board.press('#lang button[data-lang="ja"]');
  await board.press("#reset");
  assert.equal(await board.text("#message"), "盤面をリセットしました。「元に戻す」を押すと、線と×が戻ります。");

  // An entry of an earlier page, which did not keep what was earned apart
  // from the run: a run that the player solved has earned the mark.
  entry = JSON.parse(await stored(board, "fx-plain"));
  await store(board, "fx-focus", JSON.stringify({ print: entry.print, marks: entry.marks, ms: 5000, hints: 4, finished: "solved" }));
  await store(board, "fx-bilingual", JSON.stringify({ print: entry.print, marks: entry.marks, ms: 5000, hints: 4, finished: "revealed" }));
  await reload(board);
  assert.deepEqual(await marked(), ["fx-plain", "fx-focus"]);
  assert.equal((await names(board))["fx-focus"], `${label("fx-focus", "ja")} ✓`);
});

check("kept: a solve with hints has another mark than one without, the better of the two stays, and a line under the selectors says what they mean", async (session) => {
  const TITLE = { ja: "★ ヒントなしでクリア　✓ ヒントを使ってクリア", en: "★ solved without hints  ✓ solved with hints" };
  // The line under a solved message that says the same in a whole sentence.
  const LIST = { ja: "問題一覧の ★ はヒントなしで、✓ はヒントを使ってクリアした問題です。よいほうの印が残ります。", en: "In the list of puzzles, ★ marks a puzzle solved without hints and ✓ one solved with hints. The better mark stays." };
  /** The entries of the list of puzzles that cannot be chosen: there are none, the list holds puzzles only. */
  const key = () => board.page.$$eval("#puzzle option", (nodes) => nodes.filter((node) => node.disabled || !node.value).map((node) => node.textContent));
  /** What the line under the two selectors says, and whether it stands under both, whole and inside the window. */
  const line = () =>
    board.page.evaluate(() => {
      const node = document.getElementById("list-key");
      const box = node.getBoundingClientRect();
      const under = ["variant", "puzzle"].every((id) => box.top >= document.getElementById(id).getBoundingClientRect().bottom - 0.5);
      const whole = node.scrollWidth <= node.clientWidth + 1 && box.left >= 0 && box.right <= window.innerWidth;
      return { text: node.textContent, under, whole, height: box.height, title: document.getElementById("puzzle").title };
    });
  const board = await session.open("fixtures.html", { device: "phone", sample: "fx-traced" });
  const plain = fixture(session, "fx-plain");
  await board.sync();
  const label = (id) => fixture(session, id).label.ja;
  const name = async (id) => (await names(board))[id];
  const byHints = async () => {
    for (let presses = 0; (await board.run()).complete === ""; presses++) {
      assert.ok(presses < 80, "the hints do not come to an end");
      await board.press("#hint");
    }
    return (await board.run()).hints;
  };

  // Nothing solved: no mark, and the line under the selectors says nothing
  // yet, but has its room. The selector has no title: the line says it on
  // every screen.
  assert.deepEqual([await name("fx-traced"), await name("fx-plain")], [label("fx-traced"), label("fx-plain")]);
  let seen = await line();
  assert.deepEqual([seen.text, seen.title, seen.under], ["", "", true]);
  assert.ok(seen.height >= 15, `the line has ${seen.height} px of room`);
  const room = seen.height;
  assert.deepEqual(await key(), []);

  // Solved with hints: a tick, and the line that says so shows the same mark.
  let hints = await byHints();
  assert.ok(hints > 0);
  assert.equal(await name("fx-traced"), `${label("fx-traced")} ✓`);
  assert.equal(await board.text("#message"), `クリア！✓ ヒント ${hints} 回${LIST.ja}`);
  assert.equal((await board.run()).best, 1);
  // The line under the selectors now says what the marks mean, in the room
  // it had, and the list holds puzzles only; the solved message has a line
  // that says so, in the window of the phone.
  seen = await line();
  assert.deepEqual([seen.text, seen.under, seen.whole, seen.height], [TITLE.ja, true, true, room]);
  assert.deepEqual(await key(), []);
  const box = await board.page.evaluate(() => document.getElementById("message").getBoundingClientRect().bottom);
  assert.ok(box <= 664, `the solved message ends at ${box} px`);
  // Solved without one: a star.
  await board.choose("fx-plain");
  await solve(board, plain);
  assert.equal(await name("fx-plain"), `${label("fx-plain")} ★`);
  assert.equal(await board.text("#message"), `クリア！★ ヒントなし${LIST.ja}`);
  assert.equal((await board.run()).best, 2);
  await board.shot("kept-marks-of-two-kinds");
  await board.press('#lang button[data-lang="en"]');
  assert.equal(await board.text("#message"), `Solved!★ no hints${LIST.en}`);
  seen = await line();
  assert.deepEqual([seen.text, seen.whole, seen.title], [TITLE.en, true, ""]);
  assert.deepEqual(await key(), []);
  await board.press('#lang button[data-lang="ja"]');

  // The star stays when the puzzle is solved again with hints: the line
  // speaks of this run, the list of the better one.
  await board.press("#reset");
  hints = await byHints();
  assert.equal(await board.text("#message"), `クリア！✓ ヒント ${hints} 回${LIST.ja}`);
  assert.deepEqual([(await board.run()).best, await name("fx-plain")], [2, `${label("fx-plain")} ★`]);
  // The tick becomes a star when the puzzle is solved again without one.
  await board.choose("fx-traced");
  await board.press("#reset");
  assert.equal(await name("fx-traced"), `${label("fx-traced")} ✓`);
  await solve(board, plain);
  assert.equal(await board.text("#message"), `クリア！★ ヒントなし${LIST.ja}`);
  assert.deepEqual([(await board.run()).best, await name("fx-traced")], [2, `${label("fx-traced")} ★`]);
  // A solution that is shown earns nothing and takes nothing away.
  await board.press("#reset");
  await board.press("#solution");
  await board.press("#confirm-yes");
  assert.deepEqual([(await board.run()).finished, (await board.run()).best, await name("fx-traced")], ["revealed", 2, `${label("fx-traced")} ★`]);

  // On the next visit the marks are as they were.
  await reload(board);
  assert.deepEqual([await name("fx-traced"), await name("fx-plain"), await name("fx-focus")], [`${label("fx-traced")} ★`, `${label("fx-plain")} ★`, label("fx-focus")]);
  assert.deepEqual([JSON.parse(await stored(board, "fx-traced")).best, JSON.parse(await stored(board, "fx-plain")).best], [2, 2]);
  assert.equal((await line()).text, TITLE.ja);
  assert.deepEqual(await key(), []);
  // A mark of any puzzle of the page counts: on a puzzle of another variant
  // the line is there as well.
  await board.choose("fx-one-way");
  assert.equal((await line()).text, TITLE.ja);
});

for (const device of ["phone", "desktop"]) {
  check(`kept (${device}): the line about the marks stands under the selectors in both languages, and not before a puzzle has a mark`, async (session) => {
    const options = device === "phone" ? { device } : { viewport: { width: 1280, height: 900 } };
    const board = await session.open("fixtures.html", { ...options, sample: "fx-plain", lang: "en" });
    await board.sync();
    const text = () => board.page.$eval("#list-key", (node) => node.textContent);
    assert.equal(await text(), "");
    await solve(board, fixture(session, "fx-plain"));
    assert.equal((await board.run()).best, 2);
    for (const [lang, want] of [["en", "★ solved without hints  ✓ solved with hints"], ["ja", "★ ヒントなしでクリア　✓ ヒントを使ってクリア"]]) {
      await board.press(`#lang button[data-lang="${lang}"]`);
      assert.equal(await text(), want, lang);
      const seen = await board.page.evaluate(() => {
        const node = document.getElementById("list-key");
        const box = node.getBoundingClientRect();
        const below = (id) => box.top >= document.getElementById(id).getBoundingClientRect().bottom - 0.5;
        return {
          under: below("variant") && below("puzzle"),
          above: box.bottom <= document.getElementById("rules").getBoundingClientRect().top + 0.5,
          whole: node.scrollWidth <= node.clientWidth + 1 && box.left >= 0 && box.right <= window.innerWidth,
          small: parseFloat(getComputedStyle(node).fontSize) < parseFloat(getComputedStyle(document.getElementById("puzzle")).fontSize),
        };
      });
      assert.deepEqual(seen, { under: true, above: true, whole: true, small: true }, `${device} (${lang})`);
    }
    await board.shot(`kept-${device}-list-key`);
  });
}

check("kept: Reset clears what is kept of a puzzle that has earned nothing, and Undo brings it back", async (session) => {
  const board = await session.open("fixtures.html", { sample: "fx-traced" });
  await board.sync();
  const g = board.grid;
  assert.equal(await stored(board, "fx-traced"), null, "an untouched board has an entry in storage");

  await board.drag(g.sideCells(g.vSide(0, 0)));
  await board.tap(g.vSide(1, 0));
  await board.press("#hint");
  const marks = await board.marks();
  const entry = JSON.parse(await stored(board, "fx-traced"));
  assert.deepEqual(Object.keys(entry).sort(), ["best", "finished", "hints", "marks", "ms", "print"]);
  assert.deepEqual([entry.marks, entry.hints, entry.finished, entry.best], [marks.join(""), 1, "", 0]);

  // Reset: the board, the clock and the count of hints are those of a new puzzle, here and in storage.
  await board.press("#reset");
  assert.equal(await stored(board, "fx-traced"), null);
  await reload(board);
  assert.equal((await board.sides(SEG)).length + (await board.sides(CROSS)).length, 0);
  let run = await board.run();
  assert.deepEqual([run.elapsed, run.hints, run.finished], [0, 0, ""]);
  assert.equal(await board.text("#timer"), "0:00");
  assert.deepEqual([await disabled(board, "undo"), await disabled(board, "reset")], [true, true]);

  // Undone before the page goes, a reset has cleared nothing.
  await board.drag(g.sideCells(g.vSide(0, 0)));
  await board.tap(g.vSide(1, 0));
  await board.press("#hint");
  await board.press("#reset");
  assert.equal(await stored(board, "fx-traced"), null);
  await board.press("#undo");
  assert.deepEqual(await board.marks(), marks);
  assert.notEqual(await stored(board, "fx-traced"), null);
  await reload(board);
  assert.deepEqual(await board.marks(), marks);
  run = await board.run();
  assert.deepEqual([run.hints, run.finished], [1, ""]);

  // Marks drawn and taken away again leave the time they took.
  await board.choose("fx-plain");
  await board.drag(g.sideCells(g.vSide(0, 0)));
  await sleep(50);
  await board.tap(g.vSide(0, 0));
  assert.equal((await board.sides(SEG)).length, 0);
  await reload(board);
  run = await board.run();
  assert.ok(run.elapsed > 0 && !run.running, `the clock shows ${run.elapsed} ms`);
});

check("kept: a rebuilt page gives a board back to the same puzzle only", async (session) => {
  const env = session.env;
  const plain = fixture(session, "fx-plain");
  const g = new M.Grid(4);
  const [v, h] = [(r, c) => g.vSide(r, c), (r, c) => g.hSide(r, c)];
  const big = env.demo.samples.find((sample) => sample.puzzle.n === 6);
  const variant = { id: "kept", name: "Kept", rules: { en: ["A rule."] } };
  const make = (id, base, clues, extra = {}) => ({ ...base, id, variant: "kept", label: id, puzzle: { ...base.puzzle, clues }, ...extra });
  const page = (samples) => writeFileSync(join(env.outDir, "kept.html"), buildPage(env.template, { version: 2, variants: [variant], samples }));
  const first = [
    make("same", plain, []),
    make("other-clues", plain, [{ kind: "wall", side: v(0, 1) }]),
    make("other-size", plain, []),
    make("gone", plain, []),
  ];
  // Built again: one puzzle as it was, under another name and with a trace
  // and a note; one with its wall on another side; one of another size; one
  // left out; and a new one.
  const second = [
    make("same", plain, [], { label: { en: "The same again", ja: "もう一度" }, steps: [{ marks: [[v(0, 0), "line"]] }], meta: { built: "again" } }),
    make("other-clues", plain, [{ kind: "wall", side: v(1, 1) }]),
    { ...big, id: "other-size", variant: "kept", label: "other-size" },
    make("new", plain, []),
  ];

  page(first);
  const board = await session.open("kept.html", { sample: "same", lang: "en" });
  await board.sync();
  const drawn = sorted([v(0, 0), h(0, 0)]);
  for (const id of ["same", "other-clues", "other-size", "gone"]) {
    await board.choose(id);
    await board.drag([g.cell(1, 0), g.cell(0, 0), g.cell(0, 1)]);
    await board.tap(v(1, 0));
    assert.deepEqual(await board.sides(SEG), drawn);
  }
  await board.choose("same");
  await solve(board, plain);
  const solved = await board.marks();
  const entries = {};
  for (const id of ["same", "other-clues", "other-size", "gone"]) entries[id] = await stored(board, id);

  page(second);
  await reload(board);
  assert.deepEqual(await board.page.evaluate(() => window.loopPlayer.samples()), ["same", "other-clues", "other-size", "new"]);
  // The same puzzle has its board, whatever else was built round it.
  assert.equal(await current(board), "same");
  assert.deepEqual(await board.marks(), solved);
  assert.equal((await board.run()).finished, "solved");
  assert.equal(await board.text("#puzzle option:checked"), "The same again ★");
  // Another puzzle under an old id starts empty, with no time on its clock and no mark by its name.
  for (const id of ["other-clues", "other-size", "new"]) {
    await board.choose(id);
    await board.sync();
    assert.equal((await board.sides(SEG)).length + (await board.sides(CROSS)).length, 0, id);
    const run = await board.run();
    assert.deepEqual([run.elapsed, run.hints, run.finished], [0, 0, ""], id);
    assert.equal(await board.text("#puzzle option:checked"), id);
  }
  // Looking at it has not touched what the old puzzle left behind.
  await board.choose("same");
  for (const id of ["other-clues", "other-size", "gone"]) assert.equal(await stored(board, id), entries[id], id);

  // The page as it was first: everything is back.
  page(first);
  await reload(board);
  for (const id of ["other-clues", "other-size", "gone"]) {
    await board.choose(id);
    await board.sync();
    assert.deepEqual(await board.sides(SEG), drawn, id);
    assert.deepEqual(await board.sides(CROSS), [v(1, 0)], id);
  }

  // A mark set on the new puzzle makes the entry its own.
  page(second);
  await reload(board);
  await board.choose("other-clues");
  await board.sync();
  await board.drag([g.cell(3, 3), g.cell(3, 2)]);
  assert.notEqual(await stored(board, "other-clues"), entries["other-clues"]);
  page(first);
  await reload(board);
  assert.equal(await current(board), "other-clues");
  assert.equal((await board.sides(SEG)).length + (await board.sides(CROSS)).length, 0);
});

check("kept: a damaged entry counts for nothing; marks never land on a wall or take an arrow away", async (session) => {
  const board = await session.open("fixtures.html", { sample: "fx-plain" });
  await board.sync();
  const g = board.grid;
  const empty = async () => (await board.sides(SEG)).length + (await board.sides(CROSS)).length === 0;

  // An entry as the page writes it, to start from. After Reset the page has
  // nothing to keep, and leaves what it finds in storage alone as it goes.
  await board.drag(g.sideCells(g.vSide(0, 0)));
  const good = JSON.parse(await stored(board, "fx-plain"));
  assert.equal(good.marks.length, g.nSides);
  await board.press("#reset");
  assert.equal(await stored(board, "fx-plain"), null);
  const damaged = [
    "",
    "not json",
    "null",
    "[]",
    "7",
    JSON.stringify({ ...good, print: undefined }),
    JSON.stringify({ ...good, print: `${good.print}x` }),
    JSON.stringify({ ...good, marks: good.marks.slice(1) }),
    JSON.stringify({ ...good, marks: `${good.marks}0` }),
    JSON.stringify({ ...good, marks: good.marks.replace("1", "3") }),
    JSON.stringify({ ...good, marks: Array.from(good.marks, Number) }),
    JSON.stringify({ ...good, ms: -1 }),
    JSON.stringify({ ...good, ms: "12" }),
    JSON.stringify({ ...good, ms: null }),
    JSON.stringify({ ...good, hints: 1.5 }),
    JSON.stringify({ ...good, hints: -1 }),
    JSON.stringify({ ...good, finished: "yes" }),
    JSON.stringify({ ...good, finished: true }),
  ];
  for (const text of damaged) {
    await store(board, "fx-plain", text);
    await reload(board);
    assert.equal(await stored(board, "fx-plain"), text, "the page wrote over an entry that was not its own");
    assert.ok(await empty(), `restored from ${text}`);
    const run = await board.run();
    assert.deepEqual([run.elapsed, run.hints, run.finished], [0, 0, ""], text);
    assert.equal(MARKED.test((await names(board))["fx-plain"]), false, text);
    // The next move writes a good entry over it.
    await board.drag(g.sideCells(g.vSide(0, 0)));
    assert.equal(JSON.parse(await stored(board, "fx-plain")).marks, good.marks, text);
    await board.press("#reset");
  }

  // The good entry itself comes back, with whatever fields it has besides.
  await store(board, "fx-plain", JSON.stringify({ ...good, ms: 61_000, hints: 3, later: "field" }));
  await reload(board);
  assert.deepEqual(await board.sides(SEG), [g.vSide(0, 0)]);
  let run = await board.run();
  assert.deepEqual([run.elapsed, run.hints, run.running], [61_000, 3, false]);
  assert.equal(await board.text("#timer"), "1:01");

  // An entry that claims a line on every side: none comes on a wall or
  // beside a black cell.
  await board.choose("fx-walls");
  await board.sync();
  const walls = fixture(session, "fx-walls");
  await board.drag([g.cell(0, 0), g.cell(0, 1)]);
  const wallEntry = JSON.parse(await stored(board, "fx-walls"));
  await board.press("#reset");
  await store(board, "fx-walls", JSON.stringify({ ...wallEntry, marks: "1".repeat(g.nSides) }));
  await reload(board);
  assert.equal(await current(board), "fx-walls");
  const dead = new Set(walls.puzzle.clues.filter((clue) => clue.kind === "wall").map((clue) => clue.side));
  for (let side = 0; side < g.nSides; side++) if (g.sideCells(side).some((cell) => walls.puzzle.blocked[cell])) dead.add(side);
  assert.ok(dead.size > 2);
  const marks = await board.marks();
  marks.forEach((mark, side) => assert.equal(mark, dead.has(side) ? NONE : SEG, `side ${side}`));

  // An entry that claims an x on every side: the arrows keep their segments.
  await board.choose("fx-arrows");
  await board.sync();
  const arrows = fixture(session, "fx-arrows");
  const given = M.givenSides(g.n, arrows.puzzle.blocked, arrows.puzzle.clues);
  assert.equal(given.length, 4);
  await board.drag([g.cell(0, 0), g.cell(0, 1)]);
  const arrowEntry = JSON.parse(await stored(board, "fx-arrows"));
  assert.deepEqual(sorted([...arrowEntry.marks].flatMap((mark, side) => (mark === "1" ? [side] : []))), sorted([...given, g.vSide(0, 0)]));
  await board.press("#reset");
  await store(board, "fx-arrows", JSON.stringify({ ...arrowEntry, marks: "2".repeat(g.nSides) }));
  await reload(board);
  assert.equal(await current(board), "fx-arrows");
  assert.deepEqual(await board.sides(SEG), given);
  assert.equal((await board.sides(CROSS)).length, g.nSides - given.length);
  // Reset clears the x marks, and leaves the arrows as ever.
  await board.press("#reset");
  assert.deepEqual([await board.sides(SEG), await board.sides(CROSS)], [given, []]);

  // An entry with the whole loop on it and no word about the end: the page
  // takes the puzzle for solved, as it would on the last stroke.
  const plain = fixture(session, "fx-plain");
  await store(board, "fx-plain", JSON.stringify({ ...good, marks: plain.solution.map((on) => (on ? "1" : "0")).join(""), finished: "" }));
  await board.choose("fx-plain");
  await board.sync();
  run = await board.run();
  assert.deepEqual([run.complete, run.finished, run.running], ["solution", "solved", false]);
  assert.ok((await names(board))["fx-plain"].endsWith(" ★"));
  await reload(board);
  assert.equal((await board.run()).finished, "solved");
});

check("kept: without localStorage a board is kept for the visit", async (session) => {
  for (const init of [
    () => Object.defineProperty(window, "localStorage", { get: () => { throw new DOMException("denied", "SecurityError"); } }),
    () => { Storage.prototype.setItem = () => { throw new DOMException("full", "QuotaExceededError"); }; },
  ]) {
    const board = await session.open("fixtures.html", { sample: "fx-plain", init });
    const plain = fixture(session, "fx-plain");
    await board.sync();
    const g = board.grid;
    await solve(board, plain);
    await board.choose("fx-traced");
    await board.drag(g.sideCells(g.vSide(0, 0)));
    await board.tap(g.vSide(1, 0));
    const marks = await board.marks();

    // Kept while the page lives, mark in the selector included.
    await board.choose("fx-plain");
    assert.equal((await board.run()).finished, "solved");
    assert.ok((await names(board))["fx-plain"].endsWith(" ★"));
    await board.choose("fx-traced");
    assert.deepEqual(await board.marks(), marks);
    assert.equal(await disabled(board, "undo"), false);

    // And gone with it, without a word.
    await reload(board);
    assert.equal((await board.sides(SEG)).length + (await board.sides(CROSS)).length, 0);
    assert.equal(Object.values(await names(board)).some((name) => MARKED.test(name)), false);
    await session.close();
  }
});

check("kept: a storage that takes nothing more still gives back what it holds", async (session) => {
  // Once the window carries the name, every write is refused, as by a storage
  // that has filled up; what it holds can still be read and taken away.
  const init = () => {
    if (window.name === "full") Storage.prototype.setItem = () => { throw new DOMException("full", "QuotaExceededError"); };
  };
  const board = await session.open("fixtures.html", { sample: "fx-plain", init });
  const plain = fixture(session, "fx-plain");
  await board.sync();
  const g = board.grid;

  // A puzzle solved, another begun, an assist switched on: all of it written down.
  await solve(board, plain);
  await board.choose("fx-traced");
  await board.drag(g.sideCells(g.vSide(0, 0)));
  await board.tap(g.vSide(1, 0));
  await board.press("#t-chains");
  const marks = await board.marks();
  assert.equal(JSON.parse(await stored(board, "fx-traced")).marks, marks.join(""));
  await board.page.evaluate(() => { window.name = "full"; });

  // The next visit finds all of it, although nothing more can be written.
  await reload(board);
  assert.equal(await current(board), "fx-traced");
  assert.deepEqual(await board.marks(), marks);
  assert.ok((await names(board))["fx-plain"].endsWith(" ★"));
  assert.equal(await board.page.locator("#t-chains").isChecked(), true);
  const entry = await stored(board, "fx-traced");
  assert.equal(JSON.parse(entry).marks, marks.join(""));

  // The page works as ever: a new mark holds for the visit, the entry stays what it was.
  await board.drag(g.sideCells(g.vSide(3, 0)));
  const more = await board.marks();
  assert.equal((await board.sides(SEG)).length, marks.filter((mark) => mark === SEG).length + 1);
  await board.choose("fx-plain");
  assert.equal((await board.run()).finished, "solved");
  await board.choose("fx-traced");
  assert.deepEqual(await board.marks(), more);
  assert.equal(await stored(board, "fx-traced"), entry);

  // The mark that could not be written goes with the page, the others are back once more.
  await reload(board);
  assert.deepEqual(await board.marks(), marks);

  // Reset clears the entry even so, and the board stays empty.
  await board.press("#reset");
  assert.equal(await stored(board, "fx-traced"), null);
  await reload(board);
  assert.equal((await board.sides(SEG)).length + (await board.sides(CROSS)).length, 0);
});
