// The chains in colours: with the assist on, every chain of joined lines has a
// colour of its own, which it keeps while it grows and which no other chain on
// the board has. The warning colour and the colour of the finished loop come
// before it.

import assert from "node:assert/strict";
import { OTHER_LOOP } from "./fixtures.mjs";
import { SEG, check } from "./harness.mjs";
import * as M from "./model.mjs";

const fixture = (session, id) => session.env.fixtures.samples.find((sample) => sample.id === id);
const sorted = (list) => [...list].sort((a, b) => a - b);

// What the other colours of a line say.
const INK = "rgb(33, 96, 212)";
const GIVEN = "rgb(22, 48, 106)";
const WARNING = "rgb(215, 48, 31)";
const SOLVED = "rgb(22, 134, 74)";
const HINT = "rgb(242, 160, 7)";
// The colours picked by hand; a board with more chains has generated ones.
const PICKED = 12;

const LEGEND = {
  ja: "つながっている線は同じ色です。同じ色の端どうしをつなぐと輪が閉じます。",
  en: "Lines that are joined have one colour. Joining two ends of the same colour closes a loop.",
};

const rgb = (hex) => `rgb(${[1, 3, 5].map((at) => parseInt(hex.slice(at, at + 2), 16)).join(", ")})`;
const switchedOn = (board) => board.page.locator("#t-chains").isChecked();
const legend = (board) => board.page.$$eval('#legend p[data-for="chains"]', (lines) => lines.map((line) => line.textContent));

/**
 * The colour every line on the board is painted in, per side. An arrow is the
 * line of the side it crosses; its shaft and its head have one colour.
 */
function paint(board) {
  return board.page.evaluate(() => {
    const out = {};
    for (const node of document.querySelectorAll("#l-loop line.seg")) out[node.dataset.side] = getComputedStyle(node).stroke;
    for (const node of document.querySelectorAll("#l-arrows g.arrow")) {
      const shaft = getComputedStyle(node.querySelector(".arrow-line")).stroke;
      const head = getComputedStyle(node.querySelector(".arrow-head")).fill;
      out[node.dataset.side] = shaft === head ? shaft : `${shaft} with a head in ${head}`;
    }
    return out;
  });
}

/** The lines on the board, all painted in one colour, as `paint` reports them. */
const allIn = (sides, colour) => Object.fromEntries(sides.map((side) => [side, colour]));

/**
 * Reads a board with the colours on and returns its chains, the chain of the
 * lowest side first, as { sides, colour }. On the way it makes sure of what
 * holds for any board: what the page takes for a chain is what the model
 * takes for one; all lines of a chain are painted in its colour, which is one
 * of the colours for chains, except the lines listed in `red`, which have the
 * warning colour; and no two chains have one colour.
 */
async function coloured(board, red = []) {
  const g = board.grid;
  const painted = await paint(board);
  const account = await board.page.evaluate(() => window.loopPlayer.chains());
  const palette = account.colours.map(rgb);
  const of = M.chainOf(g.n, (await board.marks()).map((mark) => mark === SEG));
  const groups = new Map();
  of.forEach((first, side) => {
    if (first >= 0) groups.set(first, [...(groups.get(first) || []), side]);
  });
  const chains = [];
  const numbers = new Set();
  for (const sides of groups.values()) {
    const number = account.of[sides[0]];
    assert.ok(number >= 0 && !numbers.has(number), `the chain of side ${sides[0]} has no number of its own`);
    numbers.add(number);
    const colour = palette[account.colour[sides[0]]];
    assert.ok(colour, `the chain of side ${sides[0]} has no colour`);
    for (const side of sides) {
      assert.equal(account.of[side], number, `side ${side} is not in the chain of side ${sides[0]}`);
      assert.equal(painted[side], red.includes(side) ? WARNING : colour, `the colour of the line on side ${side}`);
    }
    chains.push({ sides, colour });
  }
  assert.deepEqual(sorted(Object.keys(painted).map(Number)), sorted(chains.flatMap((chain) => chain.sides)), "what is painted is not what is drawn");
  for (const [k, a] of chains.entries()) {
    for (const b of chains.slice(k + 1)) assert.notEqual(a.colour, b.colour, `the chains of sides ${a.sides[0]} and ${b.sides[0]} have one colour`);
  }
  return chains;
}

/** The colour of the chain that the line on a side belongs to. */
const colourOf = (chains, side) => chains.find((chain) => chain.sides.includes(side)).colour;

for (const [device, lang] of [["phone", "ja"], ["desktop", "en"]]) {
  check(`chains (${device}): off until they are asked for, then every chain has a colour of its own`, async (session) => {
    const board = await session.open("fixtures.html", { device, sample: "fx-plain", lang });
    await board.sync();
    const g = board.grid;
    const [v, h] = [(r, c) => g.vSide(r, c), (r, c) => g.hSide(r, c)];

    // Three chains. Without the assist every line has the colour of a line.
    await board.drag([g.cell(0, 0), g.cell(0, 1), g.cell(1, 1)]);
    await board.drag([g.cell(0, 3), g.cell(1, 3)]);
    await board.drag([g.cell(3, 0), g.cell(3, 1), g.cell(3, 2)]);
    const lines = sorted([v(0, 0), h(0, 1), h(0, 3), v(3, 0), v(3, 1)]);
    assert.deepEqual(await board.sides(SEG), lines);
    assert.equal(await switchedOn(board), false, "the colours are on by default");
    assert.deepEqual(await paint(board), allIn(lines, INK));
    assert.equal(await board.count("#board .chain"), 0);
    assert.deepEqual(await legend(board), []);

    // Switched on: three colours, and a line under the switches that says how to read them.
    await board.press("#t-chains");
    assert.deepEqual(await legend(board), [LEGEND[lang]]);
    const chains = await coloured(board);
    assert.deepEqual(chains.map((chain) => chain.sides), [sorted([v(0, 0), h(0, 1)]), [v(3, 0), v(3, 1)], [h(0, 3)]]);
    assert.equal(new Set(chains.map((chain) => chain.colour)).size, 3);
    // The example figures beside the rules are no board of the player's.
    assert.ok((await board.count("#figures line.seg")) > 0, "no figure with a line to look at");
    assert.equal(await board.count("#figures .chain"), 0);
    await board.shot(`${device}-chains`);

    // Switched off they are gone; switched on again, and after a look at
    // another puzzle, every chain has the colour it had.
    await board.press("#t-chains");
    assert.deepEqual(await paint(board), allIn(lines, INK));
    assert.deepEqual(await legend(board), []);
    await board.press("#t-chains");
    assert.deepEqual(await coloured(board), chains);
    await board.choose("fx-traced");
    assert.deepEqual(await coloured(board), []);
    await board.choose("fx-plain");
    assert.deepEqual(await coloured(board), chains);

    // The switch is remembered, and a board that comes back with the page has its colours.
    await board.page.reload();
    await board.sync();
    assert.ok(await switchedOn(board), "the switch was forgotten");
    assert.deepEqual(await legend(board), [LEGEND[lang]]);
    const back = await coloured(board);
    assert.deepEqual(back.map((chain) => chain.sides), chains.map((chain) => chain.sides));
    assert.equal(new Set(back.map((chain) => chain.colour)).size, 3);
  });
}

check("chains: a chain keeps its colour while it grows, takes a smaller one in, and passes it to the bigger part when it is cut", async (session) => {
  const board = await session.open("fixtures.html", { sample: "fx-plain" });
  await board.sync();
  const g = board.grid;
  const [v, h] = [(r, c) => g.vSide(r, c), (r, c) => g.hSide(r, c)];
  await board.press("#t-chains");

  // One line in the top row, two in the bottom row. A line drawn before them
  // is taken away again: its colour is free, and nothing below may come by
  // the colour it should have just because that is the next one in line.
  await board.drag([g.cell(2, 0), g.cell(2, 1)]);
  await board.drag([g.cell(0, 0), g.cell(0, 1)]);
  await board.drag([g.cell(3, 1), g.cell(3, 2), g.cell(3, 3)]);
  await board.tap(v(2, 0));
  let chains = await coloured(board);
  assert.equal(chains.length, 2);
  const [top, bottom] = [colourOf(chains, v(0, 0)), colourOf(chains, v(3, 1))];
  assert.notEqual(top, bottom);

  // The top chain grows by a line at a time, along the row and down the last
  // column. Neither chain changes its colour, however near they come.
  for (const [from, to] of [
    [g.cell(0, 1), g.cell(0, 2)],
    [g.cell(0, 2), g.cell(0, 3)],
    [g.cell(0, 3), g.cell(1, 3)],
    [g.cell(1, 3), g.cell(2, 3)],
  ]) {
    await board.drag([from, to]);
    chains = await coloured(board);
    assert.deepEqual([chains.length, colourOf(chains, v(0, 0)), colourOf(chains, v(3, 1))], [2, top, bottom]);
  }
  // Undo and redo of a line leave the colours alone as well.
  await board.press("#undo");
  await board.press("#redo");
  chains = await coloured(board);
  assert.deepEqual([colourOf(chains, v(0, 0)), colourOf(chains, v(3, 1))], [top, bottom]);

  // The top chain, five lines by now, reaches the bottom chain of two: one
  // chain in the colour of the bigger.
  await board.drag([g.cell(2, 3), g.cell(3, 3)]);
  assert.deepEqual(await coloured(board), [{ sides: await board.sides(SEG), colour: top }]);

  // Undo parts them, each in the colour it had; Redo joins them again. And
  // so a second time: the history holds the colours of both sides of a step.
  for (let time = 0; time < 2; time++) {
    await board.press("#undo");
    chains = await coloured(board);
    assert.deepEqual([chains.length, colourOf(chains, v(0, 0)), colourOf(chains, v(3, 1))], [2, top, bottom]);
    await board.press("#redo");
    assert.deepEqual(await coloured(board), [{ sides: await board.sides(SEG), colour: top }]);
  }

  // A line taken out near one end cuts the chain: the part of six lines keeps
  // the colour, the single line takes another.
  await board.tap(v(0, 1));
  chains = await coloured(board);
  assert.deepEqual(chains.map((chain) => chain.sides.length), [1, 6]);
  assert.equal(chains[1].colour, top);
  const left = chains[0].colour;
  assert.notEqual(left, top);

  // The small part grows on in its new colour, and is taken in when the gap is closed.
  await board.drag([g.cell(0, 0), g.cell(1, 0)]);
  chains = await coloured(board);
  assert.deepEqual([colourOf(chains, v(0, 0)), colourOf(chains, h(0, 0)), colourOf(chains, v(0, 2))], [left, left, top]);
  await board.drag([g.cell(0, 1), g.cell(0, 2)]);
  assert.deepEqual(await coloured(board), [{ sides: await board.sides(SEG), colour: top }]);

  // Reset clears the board; Undo brings the chain back as it was.
  await board.press("#reset");
  assert.deepEqual(await coloured(board), []);
  await board.press("#undo");
  assert.deepEqual(await coloured(board), [{ sides: await board.sides(SEG), colour: top }]);
});

check("chains: a stroke that runs along a chain and then draws gives the chain back in its colour", async (session) => {
  const board = await session.open("fixtures.html", { sample: "fx-plain" });
  await board.sync();
  const g = board.grid;
  const [v, h] = [(r, c) => g.vSide(r, c), (r, c) => g.hSide(r, c)];
  await board.press("#t-chains");

  // Three chains of one line each; the first is taken away again, so that
  // its colour is free for whatever chain comes next.
  await board.drag([g.cell(0, 0), g.cell(0, 1)]);
  await board.drag([g.cell(3, 0), g.cell(3, 1)]);
  await board.drag([g.cell(1, 2), g.cell(1, 3)]);
  let chains = await coloured(board);
  const [first, third] = [colourOf(chains, v(0, 0)), colourOf(chains, v(1, 2))];
  await board.tap(v(0, 0));
  assert.equal((await coloured(board)).length, 2);

  // A stroke along the third chain erases its line on the way, and gives it
  // back when it turns to drawing: the chain is the one it was, a line longer.
  await board.drag([g.cell(1, 2), g.cell(1, 3), g.cell(2, 3)]);
  assert.deepEqual(await board.sides(SEG), sorted([v(1, 2), v(3, 0), h(1, 3)]));
  chains = await coloured(board);
  assert.deepEqual([colourOf(chains, v(1, 2)), colourOf(chains, h(1, 3))], [third, third]);
  assert.notEqual(third, first);

  // The stroke is one step: Undo leaves the chain as it was before, colour and all.
  await board.press("#undo");
  assert.deepEqual(await board.sides(SEG), sorted([v(1, 2), v(3, 0)]));
  assert.equal(colourOf(await coloured(board), v(1, 2)), third);

  // A stroke that only runs along the chain erases it, and Undo gives it back.
  await board.drag([g.cell(1, 2), g.cell(1, 3)]);
  assert.deepEqual(await board.sides(SEG), [v(3, 0)]);
  assert.equal((await coloured(board)).length, 1);
  await board.press("#undo");
  assert.equal(colourOf(await coloured(board), v(1, 2)), third);
});

check("chains: a stroke that begins along an arrow and then draws leaves the other chains their colours", async (session) => {
  const board = await session.open("fixtures.html", { sample: "fx-arrows" });
  await board.sync();
  const g = board.grid;
  const [v, h] = [(r, c) => g.vSide(r, c), (r, c) => g.hSide(r, c)];
  await board.press("#t-chains");

  // Four arrows, and a chain of two lines up the first column. It is the
  // biggest chain and the last to get a colour, so a page that worked the
  // colours out from nothing would give it another one.
  await board.drag([g.cell(2, 0), g.cell(1, 0), g.cell(0, 0)]);
  const before = await coloured(board);
  assert.equal(before.length, 5);
  assert.equal(new Set(before.map((chain) => chain.colour)).size, 5);

  // The stroke runs along the arrow of (2,1), which stays, and draws on to
  // the cell of the arrow of (1,2): the two arrows and the new line are one
  // chain, in the colour of one of the arrows.
  await board.drag([g.cell(2, 1), g.cell(2, 2), g.cell(1, 2)]);
  const joined = sorted([v(2, 1), h(1, 2), h(0, 2)]);
  const after = await coloured(board);
  assert.deepEqual(after.find((chain) => chain.sides.includes(h(1, 2))).sides, joined);
  assert.ok([colourOf(before, v(2, 1)), colourOf(before, h(0, 2))].includes(colourOf(after, h(1, 2))));
  // The chains that the stroke did not touch are as they were.
  for (const side of [h(0, 0), h(1, 0), h(0, 1), v(3, 2)]) assert.equal(colourOf(after, side), colourOf(before, side), `the chain of side ${side}`);

  // One step: Undo takes the new line away and gives every chain its colour back.
  await board.press("#undo");
  assert.deepEqual(await coloured(board), before);
  await board.press("#redo");
  assert.deepEqual(await coloured(board), after);
});

for (const [device, lang] of [["desktop", "en"], ["phone", "ja"]]) {
  check(`chains (${device}): twelve chains have the twelve colours picked by hand, and thirty have thirty colours`, async (session) => {
    const board = await session.open("fixtures.html", { device, sample: "fx-open", lang });
    await board.sync();
    const g = board.grid;
    const [v, h] = [(r, c) => g.vSide(r, c), (r, c) => g.hSide(r, c)];
    await board.press("#t-chains");
    const picked = (await board.page.evaluate(() => window.loopPlayer.chains().colours)).map(rgb);
    assert.equal(picked.length, PICKED);
    assert.equal(new Set(picked).size, PICKED);

    // Chains of one line each, five to a row. Each takes the first colour that
    // no chain has: the twelve picked by hand in their order, then generated ones.
    const lines = [];
    for (let r = 0; r < 6; r++) for (let c = 0; c < 10; c += 2) lines.push(v(r, c));
    let chains = [];
    for (const [k, side] of lines.entries()) {
      await board.drag(g.sideCells(side));
      if (k + 1 === PICKED) {
        chains = await coloured(board);
        assert.deepEqual(lines.slice(0, PICKED).map((line) => colourOf(chains, line)), picked);
        await board.shot(`${device}-chains-twelve`);
      }
    }
    chains = await coloured(board);
    assert.equal(chains.length, 30);
    const thirty = lines.map((line) => colourOf(chains, line));
    assert.equal(new Set(thirty).size, 30);
    assert.deepEqual(thirty.slice(0, PICKED), picked);
    const all = (await board.page.evaluate(() => window.loopPlayer.chains().colours)).map(rgb);
    assert.deepEqual(thirty, all);
    assert.deepEqual(await legend(board), [LEGEND[lang]]);
    await board.shot(`${device}-chains-thirty`);

    // A chain that is taken away leaves its colour free, and the next new
    // chain takes it. All the others keep theirs.
    await board.tap(lines[4]);
    await board.drag([g.cell(8, 4), g.cell(8, 5)]);
    chains = await coloured(board);
    assert.equal(colourOf(chains, v(8, 4)), thirty[4]);
    for (const [k, line] of lines.entries()) if (k !== 4) assert.equal(colourOf(chains, line), thirty[k], `the chain of side ${line}`);

    // A chain grows on in its colour, and takes a smaller one in: the colour
    // of the smaller is free again.
    const [grows, small] = [lines[25], lines[26]];
    await board.drag([g.cell(5, 0), g.cell(6, 0), g.cell(6, 1), g.cell(6, 2)]);
    chains = await coloured(board);
    assert.deepEqual([chains.length, colourOf(chains, h(5, 0)), colourOf(chains, small)], [30, thirty[25], thirty[26]]);
    await board.drag([g.cell(6, 2), g.cell(5, 2)]);
    chains = await coloured(board);
    assert.deepEqual([chains.length, colourOf(chains, grows), colourOf(chains, small)], [29, thirty[25], thirty[25]]);
    await board.drag([g.cell(9, 8), g.cell(9, 9)]);
    assert.equal(colourOf(await coloured(board), v(9, 8)), thirty[26]);

    // Undo brings every chain back in the colour it had.
    await board.press("#undo");
    await board.press("#undo");
    chains = await coloured(board);
    assert.deepEqual([chains.length, colourOf(chains, grows), colourOf(chains, small)], [30, thirty[25], thirty[26]]);
  });
}

check("chains: a line that breaks a rule is red and the rest of its chain keeps the colour; one that contradicts the solution is dashed in the colour of its chain", async (session) => {
  const board = await session.open("fixtures.html", { sample: "fx-plain" });
  const sample = fixture(session, "fx-plain");
  await board.sync();
  const g = board.grid;
  const [v, h] = [(r, c) => g.vSide(r, c), (r, c) => g.hSide(r, c)];
  await board.press("#t-chains");
  const redLines = () => board.numbers("#l-loop line.seg.wrong");
  const dashedLines = () =>
    board.page.$$eval("#l-loop line.seg", (nodes) => nodes.filter((node) => getComputedStyle(node).strokeDasharray !== "none").map((node) => Number(node.getAttribute("data-side"))).sort((a, b) => a - b));

  // A chain of three lines through (1,1).
  await board.drag([g.cell(0, 1), g.cell(1, 1), g.cell(1, 2), g.cell(1, 3)]);
  const [chain] = await coloured(board);
  assert.deepEqual(chain.sides, sorted([h(0, 1), v(1, 1), v(1, 2)]));

  // A third line at (1,1): the three lines of that cell are red, the fourth
  // line of the chain keeps the colour of the chain.
  await board.drag([g.cell(2, 1), g.cell(1, 1)]);
  const three = sorted([h(0, 1), v(1, 1), h(1, 1)]);
  assert.deepEqual(await redLines(), three);
  assert.deepEqual(await coloured(board, three), [{ sides: sorted([...three, v(1, 2)]), colour: chain.colour }]);
  await board.shot("chains-with-warning");
  await board.press("#undo");
  assert.deepEqual(await redLines(), []);
  assert.deepEqual(await coloured(board), [chain]);

  // A loop round four cells leaves the others out: red all round. Opened, it
  // is a chain in the colour that was its own under the red.
  await board.drag([g.cell(2, 2), g.cell(2, 3), g.cell(3, 3), g.cell(3, 2), g.cell(2, 2)]);
  const ring = sorted([v(2, 2), h(2, 3), v(3, 2), h(2, 2)]);
  assert.deepEqual(await redLines(), ring);
  let chains = await coloured(board, ring);
  assert.deepEqual([chains.length, colourOf(chains, h(0, 1))], [2, chain.colour]);
  const under = colourOf(chains, v(2, 2));
  assert.notEqual(under, chain.colour);
  await board.tap(h(2, 2));
  assert.deepEqual(await redLines(), []);
  chains = await coloured(board);
  assert.deepEqual([colourOf(chains, h(0, 1)), colourOf(chains, v(2, 2))], [chain.colour, under]);

  // Check, and Hint after it, point at the lines that contradict the
  // solution: those are dashed, and every line keeps the colour of its
  // chain, as none of them breaks a rule.
  const lines = await board.sides(SEG);
  const wrong = lines.filter((side) => !sample.solution[side]);
  assert.ok(wrong.length > 0 && wrong.length < lines.length);
  assert.deepEqual(await dashedLines(), []);
  for (const button of ["#check", "#hint"]) {
    await board.press(button);
    assert.deepEqual([await dashedLines(), await board.numbers("#l-loop line.seg.bad"), await redLines()], [wrong, wrong, []]);
    chains = await coloured(board);
    assert.deepEqual([colourOf(chains, h(0, 1)), colourOf(chains, v(2, 2))], [chain.colour, under]);
  }
  await board.shot("chains-with-wrong-marks");
});

check("chains: an arrow has the colour of the chain it is a piece of, and the warning colour before that", async (session) => {
  const board = await session.open("fixtures.html", { sample: "fx-arrows" });
  const sample = fixture(session, "fx-arrows");
  await board.sync();
  const g = board.grid;
  const [v, h] = [(r, c) => g.vSide(r, c), (r, c) => g.hSide(r, c)];
  const given = sorted([v(2, 1), v(3, 2), h(0, 1), h(0, 2)]);
  const redArrows = () => board.numbers("#l-arrows g.arrow.bad");

  // Without the assist an arrow has the colour of what is given.
  assert.deepEqual(await paint(board), allIn(given, GIVEN));

  // With it, the four arrows are four chains before a line is drawn.
  await board.press("#t-chains");
  const start = await coloured(board);
  assert.deepEqual(start.map((chain) => chain.sides), given.map((side) => [side]));
  assert.equal(new Set(start.map((chain) => chain.colour)).size, 4);
  await board.shot("chains-arrows");

  // A line that runs against two arrows: with the direction on show the
  // line and the two arrows are red, the other arrows keep their colours.
  await board.drag([g.cell(0, 1), g.cell(0, 2)]);
  const against = sorted([v(0, 1), h(0, 1), h(0, 2)]);
  assert.deepEqual(await redArrows(), sorted([h(0, 1), h(0, 2)]));
  let chains = await coloured(board, against);
  assert.deepEqual(chains.map((chain) => chain.sides), [against, [v(2, 1)], [v(3, 2)]]);
  assert.deepEqual([colourOf(chains, v(2, 1)), colourOf(chains, v(3, 2))], [colourOf(start, v(2, 1)), colourOf(start, v(3, 2))]);
  // Without the direction nothing is wrong with them: one chain, one colour,
  // which one of its two arrows had before.
  await board.press("#t-flow");
  chains = await coloured(board);
  assert.equal(chains.length, 3);
  assert.ok([colourOf(start, h(0, 1)), colourOf(start, h(0, 2))].includes(chains[0].colour));
  await board.press("#t-flow");
  assert.deepEqual(await redArrows(), sorted([h(0, 1), h(0, 2)]));
  await board.press("#undo");
  assert.deepEqual(await coloured(board), start);

  // A line from the arrow of (0,1) to the arrow of (2,1) makes one chain of the three.
  await board.drag([g.cell(1, 1), g.cell(2, 1)]);
  chains = await coloured(board);
  assert.deepEqual(chains.map((chain) => chain.sides), [sorted([v(2, 1), h(0, 1), h(1, 1)]), [v(3, 2)], [h(0, 2)]]);

  // A loop closed over the arrow of (2,1), with a third line at (3,2): the
  // arrows in it are red like the lines.
  await board.press("#t-flow");
  await board.drag([g.cell(2, 2), g.cell(3, 2), g.cell(3, 1), g.cell(2, 1)]);
  const broken = M.brokenSides(g.n, sample.puzzle.blocked, (await board.marks()).map((mark) => mark === SEG));
  assert.ok(broken.includes(v(2, 1)) && broken.includes(v(3, 2)) && !broken.includes(h(0, 2)));
  assert.deepEqual(await redArrows(), broken.filter((side) => given.includes(side)));
  await coloured(board, broken);
  await board.shot("chains-arrows-in-a-loop");

  // Reset leaves the arrows, each a chain again. Switched off, they are as given.
  await board.press("#reset");
  chains = await coloured(board);
  assert.deepEqual(chains.map((chain) => chain.sides), given.map((side) => [side]));
  assert.equal(new Set(chains.map((chain) => chain.colour)).size, 4);
  await board.press("#t-chains");
  assert.deepEqual(await paint(board), allIn(given, GIVEN));
  assert.equal(await board.count('#board .chain, #board [style*="chain"]'), 0);
});

for (const device of ["phone", "desktop"]) {
  check(`chains (${device}): the finished loop has the colour of a loop, solved or shown`, async (session) => {
    const board = await session.open("fixtures.html", { device, sample: "fx-arrows" });
    const sample = fixture(session, "fx-arrows");
    await board.sync();
    const g = board.grid;
    await board.press("#t-chains");
    const given = M.givenSides(g.n, sample.puzzle.blocked, sample.puzzle.clues);
    const lines = sample.solution.flatMap((on, side) => (on ? [side] : []));
    const finished = (ink) => Object.fromEntries(lines.map((side) => [side, given.includes(side) ? GIVEN : ink]));

    // The loop but for its last line is one chain, arrows and all.
    const cycle = M.cycle(g.n, sample.puzzle.blocked, sample.solution);
    await board.drag(cycle);
    const open = await coloured(board);
    assert.deepEqual(open.map((chain) => chain.sides.length), [lines.length - 1]);
    await board.shot(`${device}-chains-before-the-last-line`);

    // The last line closes it. The loop is green, the arrows are as given,
    // and nothing is left of the colour of the chain.
    await board.drag([cycle[cycle.length - 1], cycle[0]]);
    assert.equal((await board.run()).finished, "solved");
    assert.deepEqual(await paint(board), finished(SOLVED));
    assert.equal(await board.count("#board .chain"), 0);
    assert.ok(await switchedOn(board));
    await board.shot(`${device}-chains-solved`);

    // One step back it is a chain again, in the colour it had.
    await board.press("#undo");
    assert.deepEqual(await coloured(board), open);

    // The loop that the page shows instead of the player has the plain colour
    // of a line. Undo gives the two chains of the player back.
    await board.choose("fx-plain");
    const plain = fixture(session, "fx-plain");
    await board.drag([g.cell(0, 0), g.cell(0, 1)]);
    await board.drag([g.cell(3, 3), g.cell(3, 2)]);
    const parts = await coloured(board);
    assert.equal(parts.length, 2);
    await board.press("#solution");
    await board.press("#confirm-yes");
    assert.equal((await board.run()).finished, "revealed");
    assert.deepEqual(await paint(board), allIn(plain.solution.flatMap((on, side) => (on ? [side] : [])), INK));
    assert.equal(await board.count("#board .chain"), 0);
    await board.shot(`${device}-chains-solution-shown`);
    await board.press("#undo");
    assert.deepEqual(await coloured(board), parts);

    // Another loop than the stored one that satisfies the clues is solved as well.
    await board.press("#reset");
    const other = M.fromAscii(OTHER_LOOP).lines;
    const round = M.cycle(g.n, plain.puzzle.blocked, other);
    await board.drag(round);
    assert.equal((await coloured(board)).length, 1);
    await board.drag([round[round.length - 1], round[0]]);
    assert.deepEqual([(await board.run()).complete, (await board.run()).finished], ["other", "solved"]);
    assert.deepEqual(await paint(board), allIn(other.flatMap((on, side) => (on ? [side] : [])), SOLVED));
    assert.equal(await board.count("#board .chain"), 0);
  });
}

check("chains: a hint keeps its own colour, and the lines it puts on the board take the colour of their chain", async (session) => {
  const board = await session.open("fixtures.html", { sample: "fx-traced" });
  await board.sync();
  const g = board.grid;
  const [v, h] = [(r, c) => g.vSide(r, c), (r, c) => g.hSide(r, c)];
  await board.press("#t-chains");
  // A line of the solution, so that a hint has nothing to set right first.
  await board.drag([g.cell(3, 2), g.cell(3, 3)]);
  const before = await coloured(board);

  await board.press("#hint");
  assert.deepEqual(await board.numbers("#l-ghost .hint-line"), sorted([v(0, 0), h(0, 0)]));
  const ghosts = await board.page.$$eval("#l-ghost .hint-line", (nodes) => nodes.map((node) => getComputedStyle(node).stroke));
  assert.deepEqual(ghosts, [HINT, HINT]);
  assert.equal(await board.count("#l-ghost .chain"), 0);
  assert.deepEqual(await coloured(board), before);

  await board.press("#hint");
  const chains = await coloured(board);
  assert.deepEqual(chains.map((chain) => chain.sides), [sorted([v(0, 0), h(0, 0)]), [v(3, 2)]]);
  assert.equal(colourOf(chains, v(3, 2)), before[0].colour);
  assert.notEqual(chains[0].colour, before[0].colour);
});

check("chains: on any drawing, the lines of one colour are one chain, and a chain that grows keeps its colour", async (session) => {
  const board = await session.open("fixtures.html", { sample: "fx-blocked-only" });
  await board.sync();
  const g = board.grid;
  await board.press("#t-chains");
  // A generator of numbers that gives the same drawings on every run.
  let seed = 20250311;
  const random = () => {
    seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0;
    return seed / 2 ** 32;
  };
  const tally = { grown: 0, joined: 0, cut: 0, red: 0 };
  for (const id of ["fx-blocked-only", "fx-arrows", "fx-plain"]) {
    await board.choose(id);
    await board.sync();
    // Which way a line runs is not the matter here: what is red is what breaks the base rule.
    const flow = board.page.locator("#t-flow");
    if ((await flow.isVisible()) && (await flow.isChecked())) await board.press("#t-flow");
    const sample = fixture(session, id);
    const given = new Set(M.givenSides(g.n, sample.puzzle.blocked, sample.puzzle.clues));
    const free = [];
    for (let side = 0; side < g.nSides; side++) {
      if (!given.has(side) && g.sideCells(side).every((cell) => !sample.puzzle.blocked[cell])) free.push(side);
    }
    const read = async () => {
      const lines = (await board.marks()).map((mark) => mark === SEG);
      const red = M.brokenSides(g.n, sample.puzzle.blocked, lines);
      tally.red += red.length;
      return coloured(board, red);
    };
    for (let round = 0; round < 4; round++) {
      if (round > 0) await board.press("#reset");
      let before = await read();
      const history = [before];
      for (let k = 0; k < 26; k++) {
        // A stroke over one side draws a line there, or erases the one that is there.
        const side = free[Math.floor(random() * free.length)];
        const erased = before.some((chain) => chain.sides.includes(side));
        await board.drag(g.sideCells(side));
        const after = await read();
        const where = `${id}, round ${round}, step ${k}, side ${side}`;

        // The chains that the stroke touched, and the chains they are now.
        const cells = g.sideCells(side);
        const touched = before.filter((chain) => chain.sides.some((other) => g.sideCells(other).some((cell) => cells.includes(cell))));
        const made = after.filter((chain) => chain.sides.includes(side) || touched.some((old) => old.sides.some((other) => chain.sides.includes(other))));
        // Every other chain is as it was.
        for (const chain of before) {
          if (!touched.includes(chain)) assert.deepEqual(after.find((now) => now.sides[0] === chain.sides[0]), chain, where);
        }
        const biggest = (list) => {
          const most = Math.max(...list.map((chain) => chain.sides.length));
          const top = list.filter((chain) => chain.sides.length === most);
          return top.length === 1 ? top[0] : null;
        };
        if (!erased) {
          // Drawn: one chain, in the colour of the biggest chain that it holds.
          assert.equal(made.length, 1, where);
          const from = biggest(touched);
          if (from) assert.equal(made[0].colour, from.colour, where);
          if (touched.length === 1) tally.grown++;
          if (touched.length === 2) tally.joined++;
        } else {
          // Erased: the bigger of the parts that are left keeps the colour.
          const [old] = touched.filter((chain) => chain.sides.includes(side));
          const parts = made.filter((chain) => chain.sides.some((other) => old.sides.includes(other)));
          const keeps = biggest(parts);
          if (keeps) assert.equal(keeps.colour, old.colour, where);
          if (parts.length === 2) tally.cut++;
        }
        before = after;
        history.push(after);
      }
      // Back and forth through the history every chain has the colour it had.
      const last = history.length - 1;
      for (let back = 1; back <= 6; back++) {
        await board.press("#undo");
        assert.deepEqual(await read(), history[last - back], `${id}, round ${round}, ${back} steps back`);
      }
      for (let back = 5; back >= 3; back--) {
        await board.press("#redo");
        assert.deepEqual(await read(), history[last - back], `${id}, round ${round}, forward to ${back} steps back`);
      }
      for (let back = 4; back <= 6; back++) {
        await board.press("#undo");
        assert.deepEqual(await read(), history[last - back], `${id}, round ${round}, ${back} steps back again`);
      }
    }
  }
  for (const [what, count] of Object.entries(tally)) assert.ok(count >= 10, `the drawings were too tame to say much: ${JSON.stringify(tally)} (${what})`);
});

// Distances in the OKLab colour space, times 100: about 2 is a difference
// that can just be seen side by side.
const channels = (colour) => colour.match(/\d+/g).map((part) => Number(part) / 255).map((part) => (part <= 0.04045 ? part / 12.92 : ((part + 0.055) / 1.055) ** 2.4));
function lab(colour) {
  const [r, g, b] = channels(colour);
  const l = Math.cbrt(0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b);
  const m = Math.cbrt(0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b);
  const s = Math.cbrt(0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b);
  return [0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s, 1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s, 0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s];
}
const distance = (a, b) => 100 * Math.hypot(...lab(a).map((part, k) => part - lab(b)[k]));
const luminance = (colour) => {
  const [r, g, b] = channels(colour);
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
};
/** The contrast of a colour to a lighter one. */
const contrast = (colour, light) => (luminance(light) + 0.05) / (luminance(colour) + 0.05);

/** What every colour of a chain has to keep to, whether picked by hand or generated. */
function assertUsable(colour, tints) {
  for (const [name, other] of Object.entries({ WARNING, HINT, SOLVED, GIVEN })) {
    assert.ok(distance(colour, other) >= 18, `${colour} is ${distance(colour, other).toFixed(1)} from the colour ${name}`);
  }
  // A line, and the white marks of its direction on it, show against white
  // and against the tint of every lake.
  assert.ok(contrast(colour, "rgb(255, 255, 255)") >= 2.9, `${colour} has a contrast of ${contrast(colour, "rgb(255, 255, 255)").toFixed(2)} to white`);
  for (const tint of tints) assert.ok(contrast(colour, tint) >= 2.4, `${colour} has a contrast of ${contrast(colour, tint).toFixed(2)} to the tint ${tint}`);
}

/** The tints of the lakes: the ground of every pattern of the board. */
const lakeTints = (board) => board.page.$$eval("#board pattern > rect", (nodes) => nodes.map((node) => getComputedStyle(node).fill));

check("chains: the twelve colours picked by hand are far apart, of many hues, and clear of the colours that say something else", async (session) => {
  const board = await session.open("fixtures.html", { sample: "fx-plain" });
  const picked = (await board.page.evaluate(() => window.loopPlayer.chains().colours)).map(rgb);
  assert.equal(picked.length, PICKED);
  // The first chain of a board looks like the lines of a board without the assist.
  assert.equal(picked[0], INK);
  const tints = await lakeTints(board);
  assert.equal(tints.length, 12);

  for (const [k, a] of picked.entries()) {
    for (const b of picked.slice(k + 1)) assert.ok(distance(a, b) >= 12, `${a} and ${b} are ${distance(a, b).toFixed(1)} apart`);
    assertUsable(a, tints);
  }

  // Not one family of colours in twelve shades: no more than four of them
  // are violets or purples, and four are neither blue, violet nor pink (a
  // green, a wine red, a brown, a grey).
  const hues = picked.map((colour) => {
    const [, a, b] = lab(colour);
    return { colour, chroma: Math.hypot(a, b), hue: ((Math.atan2(b, a) * 180) / Math.PI + 360) % 360 };
  });
  const purples = hues.filter((one) => one.chroma >= 0.05 && one.hue >= 280 && one.hue <= 340);
  const others = hues.filter((one) => one.chroma < 0.05 || one.hue < 215 || one.hue > 350);
  assert.ok(purples.length <= 4, `${purples.length} violets and purples: ${purples.map((one) => one.colour).join(", ")}`);
  assert.ok(others.length >= 4, `only ${others.length} colours that are neither blue, violet nor pink`);
});

check("chains: beyond twelve the colours are generated, and no colour comes twice for as many chains as a board can hold", async (session) => {
  const board = await session.open("fixtures.html", { sample: "fx-plain" });
  const tints = await lakeTints(board);
  // A board of 16 by 16, the largest the page takes, holds 128 chains at most.
  const colours = (await board.page.evaluate(() => Array.from({ length: 128 }, (_, k) => window.loopPlayer.chainColour(k)))).map(rgb);
  const picked = (await board.page.evaluate(() => window.loopPlayer.chains().colours)).map(rgb);
  assert.deepEqual(colours.slice(0, PICKED), picked);
  assert.equal(new Set(colours).size, colours.length, "a colour comes twice");
  for (const colour of colours) assertUsable(colour, tints);

  // Every colour is told from all before it: clearly among the first thirty,
  // and still by more than a just visible difference among them all.
  let [thirty, least] = [Infinity, Infinity];
  for (const [k, a] of colours.entries()) {
    for (const b of colours.slice(0, k)) {
      least = Math.min(least, distance(a, b));
      if (k < 30) thirty = Math.min(thirty, distance(a, b));
    }
  }
  assert.ok(thirty >= 7, `two of the first thirty colours are ${thirty.toFixed(1)} apart`);
  assert.ok(least >= 3, `two of the colours are ${least.toFixed(1)} apart`);
  // The same colours whenever they are asked for.
  assert.deepEqual((await board.page.evaluate(() => Array.from({ length: 128 }, (_, k) => window.loopPlayer.chainColour(k)))).map(rgb), colours);
});
