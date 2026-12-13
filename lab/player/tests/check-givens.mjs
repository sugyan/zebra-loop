// Arrows as givens: the segment of an arrow is on the board from the start,
// counts as a line everywhere, and nothing takes it away.

import assert from "node:assert/strict";
import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { buildPage } from "../build.mjs";
import { CROSS, SEG, check } from "./harness.mjs";
import * as M from "./model.mjs";

const fixture = (session, id) => session.env.fixtures.samples.find((sample) => sample.id === id);
const sorted = (list) => [...list].sort((a, b) => a - b);
const disabled = (board, id) => board.page.locator(`#${id}`).isDisabled();
const hinted = (board) => board.numbers("#l-ghost .hint");
const lines = (sample) => sample.solution.flatMap((on, side) => (on ? [side] : []));

for (const device of ["desktop", "phone"]) {
  check(`givens (${device}): the segment of an arrow is there from the start, and no move takes it away`, async (session) => {
    const board = await session.open("fixtures.html", { device, sample: "fx-arrows" });
    await board.sync();
    const g = board.grid;
    const [v, h] = [(r, c) => g.vSide(r, c), (r, c) => g.hSide(r, c)];
    const given = sorted([v(2, 1), v(3, 2), h(0, 1), h(0, 2)]);
    const start = await board.marks();
    assert.deepEqual(await board.sides(SEG), given);

    // Nothing of the player's is on the board: nothing to undo or to reset, and the clock waits.
    assert.deepEqual([await disabled(board, "undo"), await disabled(board, "redo"), await disabled(board, "reset")], [true, true, true]);
    assert.equal((await board.run()).running, false);

    // A tap, a right-click, a stroke along the arrow forth or back: the
    // segment stays, no x comes, and none of them is a move.
    await board.tap(h(0, 1));
    if (!board.touch) await board.rightClick(h(0, 1));
    await board.drag([g.cell(0, 1), g.cell(1, 1)]);
    await board.drag([g.cell(1, 1), g.cell(0, 1)]);
    assert.deepEqual(await board.marks(), start);
    assert.equal(await board.count("#l-x path.x"), 0);
    assert.deepEqual([await disabled(board, "undo"), await disabled(board, "reset")], [true, true]);
    assert.equal((await board.run()).running, false, "a move that changed nothing started the clock");

    // A stroke that retraces a line of the player's and the arrow behind it
    // erases the line and leaves the arrow, from either end.
    await board.drag([g.cell(0, 0), g.cell(0, 1)]);
    assert.deepEqual(await board.sides(SEG), sorted([...given, v(0, 0)]));
    await board.drag([g.cell(0, 0), g.cell(0, 1), g.cell(1, 1)]);
    assert.deepEqual(await board.sides(SEG), given);
    await board.press("#undo");
    await board.drag([g.cell(1, 1), g.cell(0, 1), g.cell(0, 0)]);
    assert.deepEqual(await board.sides(SEG), given);
    // Running on over an empty side, it draws, and what it erased is back.
    await board.press("#undo");
    await board.drag([g.cell(0, 0), g.cell(0, 1), g.cell(1, 1), g.cell(2, 1)]);
    assert.deepEqual(await board.sides(SEG), sorted([...given, v(0, 0), h(1, 1)]));

    // Undo and redo move the lines of the player; the arrows stay through both.
    await board.press("#undo");
    assert.deepEqual(await board.sides(SEG), sorted([...given, v(0, 0)]));
    await board.press("#redo");
    assert.deepEqual(await board.sides(SEG), sorted([...given, v(0, 0), h(1, 1)]));
    await board.shot(`${device}-givens`);

    // Reset clears what the player put there and leaves the arrows; undone, all is back.
    await board.tap(v(1, 2));
    assert.deepEqual(await board.sides(CROSS), [v(1, 2)]);
    await board.press("#reset");
    assert.deepEqual(await board.marks(), start);
    await board.press("#undo");
    assert.deepEqual(await board.sides(SEG), sorted([...given, v(0, 0), h(1, 1)]));
    assert.deepEqual(await board.sides(CROSS), [v(1, 2)]);
    // All the way back there are the arrows alone, and nothing left to reset.
    for (let k = 0; k < 8 && !(await disabled(board, "undo")); k++) await board.press("#undo");
    assert.deepEqual(await board.marks(), start);
    assert.ok(await disabled(board, "reset"));
  });
}

check("givens: the segment of an arrow counts for the automatic x, the numbers and the lake", async (session) => {
  const board = await session.open("fixtures.html", { sample: "fx-arrow-counting" });
  await board.sync();
  const g = board.grid;
  const [v, h] = [(r, c) => g.vSide(r, c), (r, c) => g.hSide(r, c)];
  // Clues of the fixture, by index.
  const [ARROW, POST, LINE, COUNT, LAKE] = [0, 1, 2, 3, 4];
  const look = async (clue) => {
    const classes = await board.classes(`#board [data-clue="${clue}"]`);
    return classes.includes("bad") ? "bad" : classes.includes("ok") ? "ok" : classes.includes("live") ? "live" : "";
  };

  // Before anything is drawn the arrow's segment is counted: it is one of the
  // three lines at the point and one of the two crossings of the grid line,
  // and the count of one is full, so that its other side has an automatic x
  // (with the switch for the x of a full clue on).
  await board.press("#t-autoclue");
  assert.deepEqual(await board.sides(SEG), [v(2, 1)]);
  let derived = await board.derived();
  assert.deepEqual([derived.tally[POST], derived.tally[LINE], derived.tally[COUNT]], [1, 1, 1]);
  assert.deepEqual([ARROW, POST, LINE, COUNT, LAKE].map((clue) => derived.state[clue]), ["ok", "", "", "ok", ""]);
  assert.deepEqual(derived.auto.flatMap((on, side) => (on ? [side] : [])), [h(2, 1)]);
  assert.deepEqual(await board.numbers("#l-x path.x.auto"), [h(2, 1)]);
  assert.equal(await board.text(`#board text.lc[data-clue="${LINE}"]`), "1/2");
  assert.deepEqual([await look(POST), await look(LINE), await look(COUNT), await look(ARROW)], ["", "live", "ok", ""]);
  await board.shot("givens-counting");

  // A line into the cell of the arrow is the second line there: the cell is full.
  await board.drag([g.cell(1, 1), g.cell(2, 1)]);
  for (const side of [v(2, 0), h(2, 1)]) assert.equal((await board.derived()).auto[side], 1, `no automatic x on side ${side}`);
  // A second line on the count would be one too many, with the arrow's.
  await board.press("#undo");
  await board.drag([g.cell(2, 1), g.cell(3, 1)]);
  derived = await board.derived();
  assert.deepEqual([derived.tally[COUNT], derived.state[COUNT], await look(COUNT)], [2, "bad", "bad"]);
  await board.press("#undo");

  // The other crossing of the grid line fills it; a third is one too many.
  await board.drag([g.cell(3, 1), g.cell(3, 2)]);
  assert.equal(await board.text(`#board text.lc[data-clue="${LINE}"]`), "2/2");
  assert.equal(await look(LINE), "ok");
  await board.drag([g.cell(0, 1), g.cell(0, 2)]);
  assert.equal(await board.text(`#board text.lc[data-clue="${LINE}"]`), "3/2");
  assert.equal(await look(LINE), "bad");
  await board.press("#undo");

  // The lake has the arrow as the one line inside it. Its shore is crossed
  // twice by the loop; a third crossing breaks it.
  await board.drag([g.cell(1, 1), g.cell(2, 1)]);
  await board.drag([g.cell(1, 2), g.cell(2, 2)]);
  assert.equal(await look(LAKE), "");
  await board.press("#t-autox");
  await board.drag([g.cell(2, 2), g.cell(2, 3)]);
  assert.equal(await look(LAKE), "bad");
});

check("givens: the loop closes through the arrows, which keep their colour", async (session) => {
  const board = await session.open("fixtures.html", { sample: "fx-arrows" });
  const sample = fixture(session, "fx-arrows");
  const { n, blocked, clues } = sample.puzzle;
  await board.sync();
  const g = board.grid;
  const given = M.givenSides(n, blocked, clues);
  const arrowInk = () => board.page.$$eval("#l-arrows .arrow-line", (nodes) => nodes.map((node) => getComputedStyle(node).stroke));
  const before = await arrowInk();

  // Side by side, everything but the sides of the arrows: the last one closes the loop.
  const rest = lines(sample).filter((side) => !given.includes(side));
  assert.equal(rest.length, lines(sample).length - 4);
  for (const side of rest) {
    assert.equal((await board.run()).complete, "", `complete before side ${side} was drawn`);
    await board.drag(g.sideCells(side));
  }
  const run = await board.run();
  assert.deepEqual([run.complete, run.finished, run.running], ["solution", "solved", false]);
  assert.deepEqual(await board.sides(SEG), lines(sample));
  assert.ok((await board.classes("#board")).includes("solved"));

  // The lines of the player take the colour of a solved loop; the arrows stay as they were.
  assert.deepEqual(await board.numbers("#l-loop line.seg"), rest);
  const ink = await board.page.$$eval("#l-loop line.seg", (nodes) => [...new Set(nodes.map((node) => getComputedStyle(node).stroke))]);
  assert.equal(ink.length, 1);
  assert.deepEqual(await arrowInk(), before);
  assert.ok(!before.includes(ink[0]));
  assert.equal(await board.count("#l-arrows g.arrow.bad"), 0);
  await board.shot("givens-solved");

  // One stroke round the loop does the same, begun on an arrow or anywhere else.
  await board.press("#reset");
  const cycle = M.cycle(n, blocked, sample.solution);
  const from = cycle.indexOf(clues[0].cell);
  await board.drag([...cycle.slice(from), ...cycle.slice(0, from + 1)], 1);
  assert.equal((await board.run()).complete, "solution");
});

check("givens: Check, Hint and Solution leave the segments of the arrows alone", async (session) => {
  const board = await session.open("fixtures.html", { sample: "fx-arrows-traced", lang: "en" });
  const sample = fixture(session, "fx-arrows-traced");
  await board.sync();
  const g = board.grid;
  const [v, h] = [(r, c) => g.vSide(r, c), (r, c) => g.hSide(r, c)];
  const given = sorted([v(2, 1), h(0, 1)]);
  assert.deepEqual(await board.sides(SEG), given);

  // Check has nothing to say about the arrows.
  await board.press("#check");
  assert.equal(await board.text("#message"), "No segment or × on the board contradicts the solution.");
  assert.equal(await board.count("#board .bad"), 0);

  // The first step of the trace is the side of an arrow and nothing else: it
  // is passed over. Of the second, only the side that is not given shows.
  await board.press("#hint");
  assert.deepEqual(await hinted(board), [v(0, 0)]);
  await board.press("#hint");
  assert.deepEqual(await board.sides(SEG), sorted([...given, v(0, 0)]));
  // The same for the third.
  await board.press("#hint");
  assert.deepEqual(await hinted(board), [h(1, 1)]);
  await board.press("#hint");
  assert.deepEqual(await board.sides(SEG), sorted([...given, v(0, 0), h(1, 1)]));
  assert.deepEqual(await board.sides(CROSS), []);

  // The rest comes side by side, and never the side of an arrow.
  let shownAfter = 0;
  while ((await board.run()).complete === "") {
    assert.ok(shownAfter < 20, "the hints do not come to an end");
    await board.press("#hint");
    const shown = await hinted(board);
    assert.equal(shown.length, 1);
    assert.ok(!given.includes(shown[0]), `a hint offers the side of an arrow (${shown[0]})`);
    await board.press("#hint");
    shownAfter++;
  }
  assert.equal(shownAfter, lines(sample).length - given.length - 2);
  const run = await board.run();
  assert.deepEqual([run.complete, run.finished, run.hints], ["solution", "solved", 2 + shownAfter]);

  // Solution: the arrows stay where they are, and Undo brings back what was there before.
  await board.press("#reset");
  const stray = v(1, 1);
  assert.equal(sample.solution[stray], false);
  await board.drag(g.sideCells(stray));
  const before = await board.marks();
  await board.press("#check");
  assert.deepEqual(await board.numbers("#l-loop line.seg.bad"), [stray]);
  await board.press("#solution");
  await board.press("#confirm-yes");
  assert.deepEqual(await board.sides(SEG), lines(sample));
  assert.equal((await board.run()).complete, "solution");
  await board.press("#undo");
  assert.deepEqual(await board.marks(), before);
});

check("givens: an arrow that cannot be crossed, or that the stored solution does not follow, breaks nothing", async (session) => {
  const env = session.env;
  const plain = fixture(session, "fx-plain");
  const holed = fixture(session, "fx-blocked-only");
  const g = new M.Grid(4);
  const [v, h] = [(r, c) => g.vSide(r, c), (r, c) => g.hSide(r, c)];
  const arrow = (r, c, dir) => ({ kind: "arrow", cell: g.cell(r, c), dir });
  const variant = { id: "odd", name: "Odd arrows", rules: { en: ["Arrows."] } };
  const make = (id, base, clues) => ({ ...base, id, variant: "odd", label: id, puzzle: { ...base.puzzle, clues } });
  const doc = {
    version: 2,
    variants: [variant],
    samples: [
      // Into a wall, off the board, into a black cell: no segment can be given.
      make("into-wall", plain, [{ kind: "wall", side: v(1, 1) }, arrow(1, 1, "E")]),
      make("off-board", plain, [arrow(0, 0, "N")]),
      make("into-black", holed, [arrow(0, 1, "S")]),
      // Two arrows that point at each other share their side.
      make("face-to-face", plain, [arrow(2, 1, "E"), arrow(2, 2, "W")]),
      // An arrow over a side that the stored solution does not cross.
      make("not-in-solution", plain, [arrow(1, 1, "E")]),
      // A trace that wants an x on the side of an arrow.
      { ...make("crossed-out", plain, [arrow(2, 1, "E")]), steps: [{ marks: [[v(2, 1), "cross"], [h(1, 1), "line"]] }] },
    ],
  };
  writeFileSync(join(env.outDir, "odd-arrows.html"), buildPage(env.template, doc));
  const board = await session.open("odd-arrows.html", { lang: "en" });
  const givenOnPage = () => board.page.evaluate(() => window.loopPlayer.given().flatMap((on, side) => (on ? [side] : [])));
  const redArrows = () => board.count("#l-arrows g.arrow.bad");

  const expected = {
    "into-wall": [],
    "off-board": [],
    "into-black": [],
    "face-to-face": [v(2, 1)],
    "not-in-solution": [v(1, 1)],
    "crossed-out": [v(2, 1)],
  };
  for (const sample of doc.samples) {
    await board.choose(sample.id);
    const { n, blocked, clues } = sample.puzzle;
    assert.deepEqual(M.givenSides(n, blocked, clues), expected[sample.id], sample.id);
    assert.deepEqual(await givenOnPage(), expected[sample.id], sample.id);
    assert.deepEqual(await board.sides(SEG), expected[sample.id], sample.id);
    assert.equal(await board.count("#l-arrows g.arrow"), clues.filter((clue) => clue.kind === "arrow").length, sample.id);
    // All but the last are at odds with their stored solution, and the page says so.
    assert.equal(await board.page.locator("#fault").isVisible(), sample.id !== "crossed-out", `${sample.id}: what the page says about the stored solution`);
  }

  // An arrow without a segment can never be satisfied and is red from the start.
  for (const id of ["into-wall", "off-board", "into-black"]) {
    await board.choose(id);
    assert.equal(await redArrows(), 1, id);
    // A stroke along it draws nothing.
    const clue = doc.samples.find((sample) => sample.id === id).puzzle.clues.find((entry) => entry.kind === "arrow");
    const next = g.neighbor(clue.cell, clue.dir);
    if (next !== null) await board.drag([clue.cell, next]);
    assert.deepEqual(await board.sides(SEG), [], id);
  }

  // Two arrows on one side run against each other: both are red, the side holds one segment.
  await board.choose("face-to-face");
  assert.equal(await redArrows(), 2);
  await board.press("#t-flow");
  assert.equal(await redArrows(), 0);
  await board.press("#t-flow");

  // Where the stored solution does not cross the side of an arrow, the given
  // segment is still no mark of the player's: Check does not count it, Hint
  // does not take it away, and Solution leaves it standing beside the loop.
  await board.choose("not-in-solution");
  await board.press("#check");
  assert.equal(await board.text("#message"), "No segment or × on the board contradicts the solution.");
  await board.press("#hint");
  const [first] = await hinted(board);
  assert.ok(plain.solution[first] && first !== v(1, 1));
  await board.press("#solution");
  await board.press("#confirm-yes");
  assert.deepEqual(await board.sides(SEG), sorted([...lines(plain), v(1, 1)]));
  const run = await board.run();
  assert.deepEqual([run.complete, run.finished], ["", "revealed"]);
  await board.press("#undo");
  assert.deepEqual(await board.sides(SEG), [v(1, 1)]);

  // A step of a trace that wants an x on the side of an arrow shows without it.
  await board.choose("crossed-out");
  await board.press("#hint");
  assert.deepEqual(await hinted(board), [h(1, 1)]);
  assert.equal(await board.count("#l-ghost .hint-cross"), 0);
  await board.press("#hint");
  assert.deepEqual([await board.sides(SEG), await board.sides(CROSS)], [sorted([v(2, 1), h(1, 1)]), []]);
});
