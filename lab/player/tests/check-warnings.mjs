// What breaks the base rule shows at once, in the warning colour: the lines
// of a cell where three or more meet, and a closed loop that leaves cells out.

import assert from "node:assert/strict";
import { OTHER_LOOP } from "./fixtures.mjs";
import { SEG, check } from "./harness.mjs";
import * as M from "./model.mjs";

const fixture = (session, id) => session.env.fixtures.samples.find((sample) => sample.id === id);
const sorted = (list) => [...list].sort((a, b) => a - b);
const WARNING = "rgb(215, 48, 31)";

/** The sides whose line is drawn as a warning, and those whose arrow is. */
const redLines = (board) => board.numbers("#l-loop line.seg.wrong");
const redArrows = (board) => board.numbers("#l-arrows g.arrow.bad");

/** What the page's bookkeeping calls broken. */
const broken = async (board) => (await board.derived()).broken.flatMap((on, side) => (on ? [side] : []));

/** What the model calls broken for the lines that are on the board. */
async function expected(board, sample) {
  const marks = await board.marks();
  return M.brokenSides(sample.puzzle.n, sample.puzzle.blocked, marks.map((mark) => mark === SEG));
}

const strokeOf = (board, selector) => board.page.$eval(selector, (node) => getComputedStyle(node).stroke);

for (const device of ["desktop", "phone"]) {
  check(`warnings (${device}): three lines at a cell and a loop closed too early are red at once`, async (session) => {
    const board = await session.open("fixtures.html", { device, sample: "fx-plain" });
    const sample = fixture(session, "fx-plain");
    await board.sync();
    const g = board.grid;
    const [v, h] = [(r, c) => g.vSide(r, c), (r, c) => g.hSide(r, c)];

    // Two lines at (1,1) are in order.
    await board.drag([g.cell(0, 1), g.cell(1, 1), g.cell(1, 2)]);
    assert.deepEqual([await redLines(board), await broken(board)], [[], []]);
    const ink = await strokeOf(board, `#l-loop line.seg[data-side="${h(0, 1)}"]`);

    // The third is one too many: the three are red, with no assist to thank for it.
    await board.drag([g.cell(2, 1), g.cell(1, 1)]);
    const three = sorted([h(0, 1), v(1, 1), h(1, 1)]);
    assert.deepEqual(await redLines(board), three);
    assert.deepEqual(await broken(board), three);
    assert.deepEqual(await expected(board, sample), three);
    for (const side of three) assert.equal(await strokeOf(board, `#l-loop line.seg[data-side="${side}"]`), WARNING);
    assert.notEqual(ink, WARNING);
    await board.press("#t-autox");
    assert.deepEqual(await redLines(board), three);
    await board.press("#t-autox");

    // A line that leads on from there is as good as any other.
    await board.drag([g.cell(1, 2), g.cell(1, 3)]);
    assert.deepEqual(await redLines(board), three);
    assert.equal(await strokeOf(board, `#l-loop line.seg[data-side="${v(1, 2)}"]`), ink);
    await board.shot(`warning-${device}-three-lines`);

    // Undo and redo take the red with them, and so does a tap on one of the three.
    await board.press("#undo");
    await board.press("#undo");
    assert.deepEqual(await redLines(board), []);
    await board.press("#redo");
    assert.deepEqual(await redLines(board), three);
    await board.tap(h(1, 1));
    assert.deepEqual([await redLines(board), await broken(board)], [[], []]);

    // A ring round a grid point: with its last side it is closed, and red.
    await board.press("#reset");
    await board.drag([g.cell(0, 0), g.cell(0, 1), g.cell(1, 1), g.cell(1, 0)]);
    assert.deepEqual(await redLines(board), []);
    await board.drag([g.cell(1, 0), g.cell(0, 0)]);
    const ring = sorted([v(0, 0), h(0, 1), v(1, 0), h(0, 0)]);
    assert.deepEqual(await redLines(board), ring);
    assert.deepEqual(await expected(board, sample), ring);
    assert.equal((await board.run()).complete, "");
    await board.shot(`warning-${device}-small-loop`);

    // Opened again, it is a line like any other.
    await board.tap(v(1, 0));
    assert.deepEqual([await redLines(board), await broken(board)], [[], []]);
  });
}

check("warnings: the loop through every open cell is never red, loops that share the cells are", async (session) => {
  const board = await session.open("fixtures.html", { sample: "fx-plain" });
  const sample = fixture(session, "fx-plain");
  await board.sync();
  const g = board.grid;

  // Two rings that have the sixteen cells between them.
  const upper = [g.cell(0, 0), g.cell(0, 1), g.cell(0, 2), g.cell(0, 3), g.cell(1, 3), g.cell(1, 2), g.cell(1, 1), g.cell(1, 0)];
  const lower = upper.map((cell) => cell + 2 * g.n);
  await board.drag([...upper, upper[0]]);
  await board.drag([...lower, lower[0]]);
  const all = await board.sides(SEG);
  assert.equal(all.length, 16);
  assert.deepEqual(await redLines(board), all);
  assert.deepEqual(await expected(board, sample), all);
  assert.equal((await board.run()).complete, "");
  assert.equal(await board.page.locator("#board.solved").count(), 0);

  // The stored loop, and the other loop that fits this board.
  for (const lines of [sample.solution, M.fromAscii(OTHER_LOOP).lines]) {
    await board.press("#reset");
    const cycle = M.cycle(g.n, sample.puzzle.blocked, lines);
    // Up to its last side the loop is an open line.
    await board.drag(cycle);
    assert.deepEqual(await redLines(board), []);
    await board.drag([cycle[cycle.length - 1], cycle[0]]);
    assert.deepEqual([await redLines(board), await broken(board)], [[], []]);
    assert.equal((await board.run()).finished, "solved");
    assert.notEqual(await strokeOf(board, "#l-loop line.seg"), WARNING);
  }

  // With black cells the loop through every other cell is whole as well, and
  // a ring that leaves some of them out is not.
  await board.choose("fx-blocked-only");
  await board.sync();
  const holed = fixture(session, "fx-blocked-only");
  const small = [g.cell(2, 1), g.cell(2, 2), g.cell(3, 2), g.cell(3, 1)];
  await board.drag([...small, small[0]]);
  assert.equal((await redLines(board)).length, 4);
  assert.deepEqual(await redLines(board), await expected(board, holed));
  await board.press("#reset");
  const cycle = M.cycle(g.n, holed.puzzle.blocked, holed.solution);
  assert.equal(cycle.length, 14);
  await board.drag([...cycle, cycle[0]]);
  assert.deepEqual([await redLines(board), await broken(board)], [[], []]);
  assert.equal((await board.run()).complete, "solution");
});

check("warnings: a loop through every open cell that breaks a clue is called that, and what it breaks is red", async (session) => {
  const CLOSED = {
    ja: "輪はできていますが、ルールに合わないところがあります（赤で表示）。",
    en: "The loop is closed, but it breaks a rule (shown in red).",
  };
  const other = M.fromAscii(OTHER_LOOP);
  /** How every clue of the board is drawn: "bad" where it is in the warning colour. */
  const looks = (board, clues) =>
    board.page.evaluate(
      (count) => Array.from({ length: count }, (_, i) => [...document.querySelectorAll(`#board [data-clue="${i}"]`)].some((node) => node.classList.contains("bad"))),
      clues.length,
    );
  const said = async (board) => [await board.text("#message"), (await board.classes("#message")).includes("bad")];

  // Numbers, a count of nought and a tinted region. The other loop of this
  // board passes through every cell as well; it breaks two of the clues.
  const board = await session.open("fixtures.html", { sample: "fx-counting" });
  const sample = fixture(session, "fx-counting");
  await board.sync();
  const g = board.grid;
  const broken = sample.puzzle.clues.map((clue) => !M.satisfies(g.n, other.lines, clue));
  assert.deepEqual(broken, [false, false, true, false, true, false]);
  // Without an automatic x nothing but the lines says that no more can come.
  await board.press("#t-autox");
  const idle = await board.text("#message");
  const cycle = M.cycle(g.n, other.blocked, other.lines);
  // Up to its last side the loop is an open line: no clue is broken yet
  // that a line could not still mend, but for the count of nought.
  await board.drag(cycle);
  assert.deepEqual(await looks(board, sample.puzzle.clues), [false, false, false, false, true, false]);
  assert.deepEqual(await said(board), [idle, false]);
  assert.equal((await board.derived()).loop, false);
  await board.drag([cycle[cycle.length - 1], cycle[0]]);
  let run = await board.run();
  assert.deepEqual([run.complete, run.finished, run.running, (await board.derived()).loop], ["", "", true, true]);
  assert.deepEqual(await said(board), [CLOSED.ja, true]);
  assert.deepEqual(await looks(board, sample.puzzle.clues), broken);
  // The lines themselves break no rule, and the board is not shown as solved.
  assert.deepEqual([await redLines(board), await board.page.locator("#board.solved").count()], [[], 0]);
  await board.shot("warning-closed-loop-breaks-a-clue");
  await board.press('#lang button[data-lang="en"]');
  assert.deepEqual(await said(board), [CLOSED.en, true]);
  // Check and Hint have their say as before; after them the line is back
  // with the next move that leaves the loop closed.
  await board.press("#check");
  assert.match(await board.text("#message"), /^\d+ marks on the board contradict the solution/);
  await board.tap(g.vSide(1, 0));
  assert.deepEqual(await said(board), [CLOSED.en, true]);
  await board.tap(g.vSide(1, 0));
  // A line taken away: the loop is open, and the page says how to draw.
  await board.tap(g.sideBetween(cycle[0], cycle[1]));
  assert.equal((await board.derived()).loop, false);
  assert.equal((await said(board))[1], false);
  assert.match(await board.text("#message"), /^Drag to draw a line/);
  await session.close();

  // Ledges, with the direction marks switched off: the other loop crosses
  // one of them against its teeth, and that line is red all the same.
  const ledges = await session.open("fixtures.html", { sample: "fx-one-way", lang: "en" });
  const oneWay = fixture(session, "fx-one-way");
  await ledges.press("#t-flow");
  assert.equal(await ledges.page.locator("#t-flow").isChecked(), false);
  const forward = M.forwardSides(g.n, other.lines);
  const against = oneWay.puzzle.clues.filter((clue) => other.lines[clue.side] && forward[clue.side] !== clue.forward).map((clue) => clue.side);
  assert.deepEqual(against, [g.vSide(0, 1)]);
  await ledges.drag(cycle);
  assert.deepEqual(await redLines(ledges), []);
  await ledges.drag([cycle[cycle.length - 1], cycle[0]]);
  assert.deepEqual(await redLines(ledges), against);
  assert.deepEqual(await said(ledges), [CLOSED.en, true]);
  assert.equal((await ledges.run()).complete, "");
  await ledges.shot("warning-closed-loop-against-a-ledge");
  // The stored loop is the one that goes down every ledge it crosses.
  await ledges.press("#reset");
  const right = M.cycle(g.n, oneWay.puzzle.blocked, oneWay.solution);
  await ledges.drag([...right, right[0]]);
  assert.deepEqual([await redLines(ledges), (await ledges.run()).complete], [[], "solution"]);
});

check("warnings: a closed loop stays red when lines lead away from it; a line between two loops is not", async (session) => {
  const board = await session.open("fixtures.html", { sample: "fx-plain" });
  const sample = fixture(session, "fx-plain");
  await board.sync();
  const g = board.grid;
  const [v, h] = [(r, c) => g.vSide(r, c), (r, c) => g.hSide(r, c)];
  const ring = sorted([v(0, 0), h(0, 1), v(1, 0), h(0, 0)]);

  // A ring, and a line that leaves it at (1,1): the cell is crowded, and
  // the ring is as closed as before.
  await board.drag([g.cell(0, 0), g.cell(0, 1), g.cell(1, 1), g.cell(1, 0), g.cell(0, 0)]);
  await board.drag([g.cell(1, 1), g.cell(2, 1), g.cell(3, 1), g.cell(3, 2)]);
  assert.deepEqual(await redLines(board), sorted([...ring, h(1, 1)]));
  assert.deepEqual(await expected(board, sample), sorted([...ring, h(1, 1)]));

  // A second ring at the far end of that line. Where the line touches the
  // rings it is red with the crowded cells; between them it is not.
  await board.drag([g.cell(3, 2), g.cell(3, 3), g.cell(2, 3), g.cell(2, 2), g.cell(3, 2)]);
  const second = sorted([v(3, 2), h(2, 3), v(2, 2), h(2, 2)]);
  const red = sorted([...ring, h(1, 1), v(3, 1), ...second]);
  assert.deepEqual(await redLines(board), red);
  assert.deepEqual(await broken(board), red);
  assert.deepEqual(await expected(board, sample), red);
  assert.equal((await board.sides(SEG)).includes(h(2, 1)), true);
  await board.shot("warning-two-loops");

  // The first ring opened: three lines still meet at (1,1), and the other
  // ring is as closed as before.
  await board.tap(v(0, 0));
  assert.deepEqual(await redLines(board), sorted([h(0, 1), v(1, 0), h(1, 1), v(3, 1), ...second]));
  // Opened at (1,1) instead, nothing of it is red.
  await board.press("#undo");
  await board.tap(h(0, 1));
  assert.deepEqual(await redLines(board), sorted([v(3, 1), ...second]));
});

check("warnings: an arrow is red with the closed loop or the crowded cell it is part of", async (session) => {
  const board = await session.open("fixtures.html", { sample: "fx-arrows" });
  const sample = fixture(session, "fx-arrows");
  await board.sync();
  const g = board.grid;
  const [v, h] = [(r, c) => g.vSide(r, c), (r, c) => g.hSide(r, c)];
  // Which way a line runs is another matter, with a switch of its own.
  await board.press("#t-flow");
  assert.equal(await board.page.locator("#t-flow").isChecked(), false);
  assert.deepEqual([await redLines(board), await redArrows(board)], [[], []]);

  // The arrows of (0,1) and (1,2) and two lines make a ring of four cells.
  await board.drag([g.cell(0, 1), g.cell(0, 2)]);
  assert.deepEqual([await redLines(board), await redArrows(board)], [[], []]);
  await board.drag([g.cell(1, 1), g.cell(1, 2)]);
  assert.deepEqual(await redLines(board), sorted([v(0, 1), v(1, 1)]));
  assert.deepEqual(await redArrows(board), sorted([h(0, 1), h(0, 2)]));
  assert.deepEqual(await expected(board, sample), sorted([v(0, 1), v(1, 1), h(0, 1), h(0, 2)]));
  assert.equal(await strokeOf(board, `#l-arrows g.arrow[data-side="${h(0, 1)}"] .arrow-line`), WARNING);
  assert.notEqual(await strokeOf(board, `#l-arrows g.arrow[data-side="${v(2, 1)}"] .arrow-line`), WARNING);
  await board.shot("warning-arrows-in-a-loop");
  await board.press("#undo");
  assert.deepEqual([await redLines(board), await redArrows(board)], [[], []]);

  // Two lines into the cell of the arrow of (2,1), which leaves it by its own.
  await board.press("#reset");
  await board.drag([g.cell(1, 1), g.cell(2, 1), g.cell(3, 1)]);
  assert.deepEqual(await redLines(board), sorted([h(1, 1), h(2, 1)]));
  assert.deepEqual(await redArrows(board), [v(2, 1)]);
  assert.deepEqual(await expected(board, sample), sorted([h(1, 1), h(2, 1), v(2, 1)]));

  // Reset leaves the arrows, and nothing red.
  await board.press("#reset");
  assert.deepEqual([await redLines(board), await redArrows(board), await broken(board)], [[], [], []]);
});

check("warnings: on any drawing, what is red is what the model calls broken", async (session) => {
  const board = await session.open("fixtures.html", { sample: "fx-blocked-only" });
  await board.sync();
  const g = board.grid;
  // A generator of numbers that gives the same drawings on every run.
  let seed = 20240917;
  const random = () => {
    seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0;
    return seed / 2 ** 32;
  };
  let reds = 0;
  for (const id of ["fx-blocked-only", "fx-arrows", "fx-plain"]) {
    await board.choose(id);
    await board.sync();
    // Which way a line runs is not the matter here.
    const flow = board.page.locator("#t-flow");
    if ((await flow.isVisible()) && (await flow.isChecked())) await board.press("#t-flow");
    const sample = fixture(session, id);
    const given = new Set(M.givenSides(g.n, sample.puzzle.blocked, sample.puzzle.clues));
    const free = [];
    for (let side = 0; side < g.nSides; side++) {
      if (!given.has(side) && g.sideCells(side).every((cell) => !sample.puzzle.blocked[cell])) free.push(side);
    }
    for (let round = 0; round < 6; round++) {
      if (round > 0) await board.press("#reset");
      // More and more lines, some of them taken away again.
      const pool = [...free];
      const count = 8 + Math.floor(random() * 8);
      for (let k = 0; k < count && pool.length; k++) {
        const [side] = pool.splice(Math.floor(random() * pool.length), 1);
        await board.drag(g.sideCells(side));
        const want = await expected(board, sample);
        const got = sorted([...(await redLines(board)), ...(await redArrows(board))]);
        assert.deepEqual(got, want, `${id}, round ${round}, after the line on side ${side}`);
        assert.deepEqual(await broken(board), want);
        reds += want.length;
      }
    }
  }
  assert.ok(reds > 100, `the drawings were too tame to say much: ${reds} red lines in all`);
});
