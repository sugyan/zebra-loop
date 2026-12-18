// Nothing moves under the pointer. A line that comes or goes in the status
// (what is red for a broken rule, the legend of a hint) leaves the switches
// under it where they are, and a line of legend that goes at the end of the
// page does not let the window slide over it.

import assert from "node:assert/strict";
import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { buildPage } from "../build.mjs";
import { verifySample } from "./check-data.mjs";
import { snake } from "./fixtures.mjs";
import { check } from "./harness.mjs";
import * as M from "./model.mjs";

const text = (en, ja) => ({ en, ja });

// The note of a count of colours, as long as the longest of a samples file,
// and true of the board of its step.
export const LONG_NOTE = text(
  "The area coloured like a checkerboard has 1 dark and 2 light cells. The loop alternates between dark and light cells, so 2 more lines leave the area from light cells than from dark cells. Look at the boundary of the area: so far 1 line leaves it from dark cells and 1 from light cells, so 2 more of the lines still to come have to leave from light cells than from dark cells. Exactly 2 boundary sides are still open at light cells: both are lines, and every boundary side still open at a dark cell gets an ×.",
  "市松模様に塗り分けた範囲には、濃いマスが1個、薄いマスが2個あります。輪は濃いマスと薄いマスを交互に通るので、この範囲から外へ出る線は、薄いマスからのほうが濃いマスからより2本多くなります。この範囲の境目を見ると、いまは濃いマスから1本、薄いマスから1本出ています。これから出る線は、薄いマスからのほうが2本多くなければなりません。薄いマスの側でまだ決まっていない辺はちょうど2本なので、その2本は線になり、濃いマスの側でまだ決まっていない辺はすべて×になります。",
);

/**
 * A page with one board of eight by eight, as wide on a phone as the boards
 * of a samples file: numbers above and beside it, a count of nought down its
 * first grid line, and a trace whose third step counts the colours of three
 * cells in a long note. Returns the sample.
 */
export function steadyPage(env) {
  const art = M.fromAscii(snake(8));
  const g = new M.Grid(8);
  const [v, h, cell] = [(r, c) => g.vSide(r, c), (r, c) => g.hSide(r, c), (r, c) => g.cell(r, c)];
  const count = (sides) => sides.filter((side) => art.lines[side]).length;
  const sample = {
    id: "st-count",
    variant: "steady",
    label: text("8×8 steady", "8×8 steady"),
    puzzle: {
      n: 8,
      blocked: art.blocked,
      clues: [
        { kind: "line-count", vertical: true, index: 1, n: count(g.lineSides(true, 1)) },
        { kind: "line-count", vertical: true, index: 4, n: count(g.lineSides(true, 4)) },
        { kind: "line-count", vertical: false, index: 1, n: count(g.lineSides(false, 1)) },
        // The loop runs down the first column: it crosses none of these.
        { kind: "count", sides: [1, 2, 3, 4, 5, 6].map((r) => v(r, 0)), n: 0 },
      ],
    },
    solution: art.lines,
    steps: [
      { technique: text("Corner", "かど"), marks: [[v(0, 6), "line"], [h(0, 7), "line"]] },
      { technique: text("Next", "つぎ"), marks: [[v(1, 6), "line"]] },
      // The three cells at the top of the last column: one dark, two light.
      // Two lines leave them on the board of this step, and two more will.
      {
        id: "colour-count",
        kind: "rectangle",
        technique: text("Colour count", "市松の数え上げ"),
        note: LONG_NOTE,
        marks: [[v(2, 6), "line"], [h(2, 7), "line"]],
        focus: { cells: [cell(0, 7), cell(1, 7), cell(2, 7)], points: [], sides: [v(0, 6), v(1, 6), v(2, 6), h(2, 7)], clues: [] },
      },
    ],
  };
  const doc = { version: 2, variants: [{ id: "steady", name: text("Steady", "不動"), rules: [text("A loop.", "輪。")] }], samples: [sample] };
  verifySample(sample);
  writeFileSync(join(env.outDir, "steady.html"), buildPage(env.template, doc));
  return sample;
}

/**
 * Where the things stand that take a pointer, in the window: every switch
 * on show, the row of buttons and the board, and how far the page is
 * scrolled.
 */
const places = (page) =>
  page.evaluate(() => {
    const at = (node) => {
      const box = node.getBoundingClientRect();
      return [Math.round(box.left * 10) / 10, Math.round(box.top * 10) / 10];
    };
    const rows = [...document.querySelectorAll("#toggles .switch")].filter((row) => !row.hidden);
    return {
      switches: Object.fromEntries(rows.map((row) => [row.querySelector("input").id, at(row)])),
      buttons: at(document.getElementById("actions")),
      board: at(document.getElementById("board")),
      scrolled: window.scrollY,
    };
  });

/** What the status holds: its height, that of the line about what is red, and whether its text is cut. */
const status = (page) =>
  page.evaluate(() => {
    const box = document.getElementById("status").getBoundingClientRect();
    const alarm = document.querySelector("#message .alarm");
    const line = alarm ? alarm.getBoundingClientRect() : null;
    return {
      height: box.height,
      alarm: line ? line.height : 0,
      // The line about what is red is whole inside the status, and inside the window.
      whole: line ? line.top >= box.top - 0.5 && line.bottom <= box.bottom + 0.5 && line.bottom <= window.innerHeight : true,
      cut: document.querySelector("#message .say").classList.contains("cut"),
    };
  });

/** Brings the switches to the middle of the window, as a player has them who is about to press one. */
const toSwitches = (page) => page.evaluate(() => document.getElementById("toggles").scrollIntoView({ block: "center" }));

const LEAD = { ja: "赤いところはルールに合っていません。", en: "What is red breaks a rule." };
const NUMBER = { ja: "数字に合わなくなっています。", en: "A number can no longer be met." };

for (const device of ["desktop", "phone"]) {
  check(`steady (${device}): a switch that turns a number red moves no switch: the line about it has its room`, async (session) => {
    steadyPage(session.env);
    for (const lang of ["ja", "en"]) {
      const board = await session.open("steady.html", { device, lang });
      const page = board.page;
      await board.sync();
      const g = board.grid;
      // The first grid line wants two crossings. With an x on one of its two
      // places it still has both; the count of nought down the line takes
      // the other places once the switch for a full clue is on.
      await board.tap(g.vSide(7, 0));
      await toSwitches(page);
      const before = await places(page);
      const room = await status(page);
      assert.equal((await board.status()).alarm, "");
      await board.press("#t-autoclue");
      assert.equal((await board.status()).alarm, LEAD[lang] + (lang === "en" ? " " : "") + NUMBER[lang]);
      assert.deepEqual(await places(page), before, `${lang}: the red line moved what stands under it`);
      let now = await status(page);
      assert.ok(now.whole && !now.cut, `${lang}: the red line or the help line is cut: ${JSON.stringify(now)}`);
      assert.equal(now.height, room.height);
      if (lang === "ja") await board.shot(`steady-${device}-red-line`);
      // The second press on the same spot takes it away again, and finds the same switch.
      await board.press("#t-autoclue");
      assert.equal((await board.status()).alarm, "");
      assert.deepEqual(await places(page), before, `${lang}: the switches moved when the red line went`);
      await session.close();
    }
  });

  check(`steady (${device}): under a hint and beyond its room, what a switch adds or takes away leaves the status its height`, async (session) => {
    steadyPage(session.env);
    const board = await session.open("steady.html", { device, lang: "en" });
    const page = board.page;
    await board.sync();
    const g = board.grid;
    // The long note of the third step is on show, and a mark that is wrong.
    for (let k = 0; k < 5; k++) await board.press("#hint");
    assert.match(await board.text("#message"), /^Hint \[Colour count\]/);
    await board.tap(g.vSide(7, 0));
    await toSwitches(page);
    const before = await places(page);
    const tall = await status(page);
    assert.equal(tall.alarm, 0);
    // The switch turns the number red: the line about it comes under the
    // hint, whose text gives way to it.
    await board.press("#t-autoclue");
    let now = await status(page);
    assert.ok(now.alarm > 0 && now.whole, `the red line is not to be seen: ${JSON.stringify(now)}`);
    assert.ok(now.cut, "the note of the hint did not give way");
    assert.deepEqual([await places(page), now.height], [before, tall.height]);
    // What is cut can be read by scrolling the box, and the mark for more goes at its end.
    await page.$eval("#message .say", (say) => say.scrollTo(0, say.scrollHeight));
    await page.waitForFunction(() => !document.querySelector("#message .say").classList.contains("cut"));
    // Switched off again, the line goes and leaves its room.
    await board.press("#t-autoclue");
    now = await status(page);
    assert.deepEqual([now.alarm, now.cut], [0, false]);
    assert.deepEqual([await places(page), now.height], [before, tall.height]);
    await board.press("#t-autoclue");
    await board.shot(`steady-${device}-hint-gives-way`);
    // The status is held for the press of a switch only: once the hint is
    // put on the board, it is as high as what it says.
    await board.press("#hint");
    assert.ok((await status(page)).height < tall.height, "the status kept the height of a hint that is gone");
    await session.close();

    // Without a hint: with three rules broken at once the line about them
    // can need more than the two lines that are kept. Two are broken by
    // lines; the third comes with the switch, and where it needs a line
    // more, it takes that from the help line above it.
    for (const lang of ["ja", "en"]) {
      const idle = await session.open("steady.html", { device, lang });
      await idle.sync();
      await idle.drag([g.cell(3, 3), g.cell(3, 4), g.cell(4, 4), g.cell(4, 3), g.cell(3, 3), g.cell(2, 3)]);
      await idle.tap(g.vSide(7, 0));
      await toSwitches(idle.page);
      const start = await places(idle.page);
      const two = await status(idle.page);
      await idle.press("#t-autoclue");
      const three = await status(idle.page);
      assert.ok((await idle.status()).alarm.endsWith(NUMBER[lang]), "the number of this case is not red");
      assert.ok(three.alarm >= two.alarm && three.whole, `${lang}: the line about what is red is cut: ${JSON.stringify(three)}`);
      assert.deepEqual([await places(idle.page), three.height], [start, two.height], lang);
      await idle.press("#t-autoclue");
      assert.deepEqual(await places(idle.page), start, lang);
      await session.close();
    }
  });
}

check("steady (phone): a line of legend that goes at the end of the page does not let the window slide", async (session) => {
  steadyPage(session.env);
  const board = await session.open("steady.html", { device: "phone" });
  const page = board.page;
  // The window stands on the end of the page, where the legends are.
  await page.evaluate(() => window.scrollTo(0, document.documentElement.scrollHeight));
  const before = await places(page);
  assert.ok(before.scrolled > 0, "the page of this case does not scroll");
  assert.equal(await board.count("#legend p"), 1);
  // The switch that is on goes off, and its line of legend with it.
  await board.press("#t-autox");
  assert.equal(await board.count("#legend p"), 0);
  assert.deepEqual(await places(page), before, "the page slid under the finger");
  // On again, and off once more: the same switch every time.
  await board.press("#t-autox");
  await board.press("#t-autox");
  assert.equal(await page.isChecked("#t-autox"), false);
  assert.deepEqual(await places(page), before);
  // The page is as long as its parts again once the window has moved up.
  await page.evaluate(() => window.scrollTo(0, 0));
  await board.sync();
  await board.tap(board.grid.vSide(7, 0));
  const length = await page.evaluate(() => [document.documentElement.scrollHeight, Math.ceil(document.getElementById("app").getBoundingClientRect().bottom + window.scrollY)]);
  assert.ok(length[0] <= Math.max(length[1], 664), `the page stays ${length[0]} px long over parts of ${length[1]} px`);
});

check("steady: where the board is fitted to what stands under it, a switch leaves the board its size", async (session) => {
  steadyPage(session.env);
  // A window too narrow for two columns and high enough to hold the page:
  // the board is as large as the rest of the page lets it be.
  const board = await session.open("steady.html", { viewport: { width: 800, height: 960 } });
  const page = board.page;
  const cell = (await board.sync()).cell;
  assert.ok(cell > 40 && cell < 80, `the board of this case is not fitted: cells of ${cell} px`);
  const before = await places(page);
  for (const id of ["#t-points", "#t-chains", "#t-points"]) {
    await board.press(id);
    assert.deepEqual([(await page.evaluate(() => window.loopPlayer.view())).cell, await places(page)], [cell, before], `after ${id}`);
  }
  // The next time the window changes, the board is fitted to what is there now.
  assert.equal(await board.count("#legend p"), 2);
  await page.setViewportSize({ width: 800, height: 961 });
  await page.waitForFunction((was) => window.loopPlayer.view().cell < was, cell);
});
