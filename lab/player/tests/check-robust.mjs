// What the page does with samples it cannot use, and with files that leave
// out optional fields.

import assert from "node:assert/strict";
import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { buildPage } from "../build.mjs";
import { SEG, check } from "./harness.mjs";
import * as M from "./model.mjs";

const SLOT = '<script id="samples" type="application/json">__SAMPLES__</script>';

/** Writes a page whose samples block holds `text` exactly as given. */
function rawPage(env, name, text) {
  assert.ok(env.template.includes(SLOT));
  writeFileSync(join(env.outDir, name), env.template.replace(SLOT, () => SLOT.replace("__SAMPLES__", () => text)));
  return name;
}

/** Writes a page built from a samples document. */
function builtPage(env, name, doc) {
  writeFileSync(join(env.outDir, name), buildPage(env.template, doc));
  return name;
}

/** The message shown instead of the player. */
async function refusal(board) {
  const page = board.page;
  assert.ok(await page.locator("#fatal").isVisible(), "no message is shown");
  assert.ok(await page.locator("#app").isHidden(), "the player is shown next to the message");
  assert.ok((await board.text("#fatal h1")).length > 0);
  return {
    ja: await board.text('#fatal-text p[lang="ja"]'),
    en: await board.text('#fatal-text p[lang="en"]'),
    detail: (await page.locator("#fatal pre").isVisible()) ? await board.text("#fatal pre") : "",
  };
}

async function solve(board, sample) {
  const cycle = M.cycle(sample.puzzle.n, sample.puzzle.blocked, sample.solution);
  await board.drag([...cycle, cycle[0]], 1);
  assert.equal((await board.run()).complete, "solution", `${sample.id} is not solved`);
}

check("robust: the template itself says that it has to be built", async (session) => {
  const board = await session.open(rawPage(session.env, "template.html", "__SAMPLES__"));
  const shown = await refusal(board);
  assert.match(shown.en, /page template.*build\.mjs/);
  assert.match(shown.ja, /ひな形.*build\.mjs/);
  await board.shot("robust-template");
  await session.close();

  const blank = await session.open(rawPage(session.env, "blank.html", "  "));
  assert.match((await refusal(blank)).en, /page template/);
});

check("robust: unreadable samples give a message instead of a blank page", async (session) => {
  const { env } = session;
  const broken = { ...env.fixtures.samples[0], solution: [true] };
  const cases = [
    ["{ not json", /not valid JSON/, /./],
    ["[1, 2]", /expected shape/, /"samples" must be a list/],
    ['{"version": 1, "samples": "none"}', /expected shape/, /"samples" must be a list/],
    ['{"version": 3, "samples": []}', /expected shape/, /unsupported "version": 3 \(this page reads versions 1 and 2\)/],
    ['{"version": 1, "samples": []}', /no usable sample/, /^$/],
    [JSON.stringify({ samples: [broken, 7] }), /no usable sample/, /samples\[0\] \(fx-plain\): solution must hold 24 booleans\s+samples\[1\]: not an object/],
  ];
  for (const [i, [text, sentence, detail]] of cases.entries()) {
    const board = await session.open(rawPage(env, `unreadable-${i}.html`, text));
    const shown = await refusal(board);
    assert.match(shown.en, sentence, text);
    assert.ok(shown.ja.length > 0 && shown.ja !== shown.en, text);
    assert.match(shown.detail, detail, text);
    if (i === 0) await board.shot("robust-unreadable");
    await session.close();
  }
});

check("robust: unusable samples are skipped and listed, the others play", async (session) => {
  const { env } = session;
  const good = env.fixtures.samples[0];
  const withClue = (id, clue) => ({ ...good, id, puzzle: { ...good.puzzle, clues: [clue] } });
  const bad = [
    [{ ...good, id: "bad-solution", solution: good.solution.slice(1) }, /\(bad-solution\): solution must hold 24 booleans/],
    [withClue("bad-kind", { kind: "teleport", cell: 0 }), /\(bad-kind\): clues\[0\]: unknown clue kind "teleport"/],
    [withClue("bad-side", { kind: "wall", side: 24 }), /\(bad-side\): clues\[0\]: side out of range/],
    [withClue("bad-arrow", { kind: "arrow", cell: 0, dir: "X" }), /\(bad-arrow\): clues\[0\]: dir must be N, E, S or W/],
    [withClue("bad-line", { kind: "line-count", vertical: true, index: 4, n: 1 }), /\(bad-line\): clues\[0\]: index must be in 1\.\.3/],
    [withClue("bad-lake", { kind: "lake", cells: [] }), /\(bad-lake\): clues\[0\]: cells must be/],
    [{ ...good, id: "bad-size", puzzle: { ...good.puzzle, n: 17 } }, /\(bad-size\): board size 17 is not in 2\.\.16/],
    [{ ...good, id: "bad-blocked", puzzle: { ...good.puzzle, blocked: [true] } }, /\(bad-blocked\): puzzle\.blocked must hold 16 booleans/],
    [{ ...good }, /\(fx-plain\): duplicate id/],
    ["just text", /samples\[\d+\]: not an object/],
  ];
  // A sample with a damaged trace stays; only its trace is dropped.
  const half = { ...good, id: "half-trace", steps: [{ technique: "t", marks: [[0, "line"]] }, { marks: [[999, "line"]] }] };
  const doc = { ...env.fixtures, samples: [...env.fixtures.samples, ...bad.map(([sample]) => sample), half] };

  const board = await session.open(builtPage(env, "skipped.html", doc), { lang: "en" });
  const ids = await board.page.evaluate(() => window.loopPlayer.samples());
  assert.deepEqual([...ids].sort(), [...env.fixtures.samples.map((sample) => sample.id), "half-trace"].sort());
  // Each of them is in the list of its variant.
  const offered = [];
  for (const variant of await board.page.$$eval("#variant option", (nodes) => nodes.map((node) => node.value))) {
    await board.page.selectOption("#variant", variant);
    offered.push(...(await board.page.$$eval("#puzzle option", (nodes) => nodes.map((node) => node.value))));
  }
  assert.deepEqual(offered.sort(), [...ids].sort());
  assert.ok(await board.page.locator("#skipped").isVisible());
  assert.equal(await board.text("#skipped summary"), `${bad.length + 1} samples could not be loaded`);
  const listed = await board.page.$eval("#skipped pre", (node) => node.textContent);
  for (const [, reason] of bad) assert.match(listed, reason);
  assert.match(listed, /half-trace: trace ignored \(steps\[1\]: bad mark \[999,"line"\]\)/);
  assert.equal(listed.split("\n").length, bad.length + 1);
  await board.press('#lang button[data-lang="ja"]');
  assert.equal(await board.text("#skipped summary"), `読み込めなかったサンプル：${bad.length + 1} 件`);
  await board.shot("robust-skipped");

  // Without its trace the sample gets plain hints, and it plays as usual.
  await board.choose("half-trace");
  await board.press("#hint");
  assert.equal(await board.count("#l-ghost .hint-line"), 1);
  assert.match(await board.text("#message"), /印のついたところに線が通ります/);
  await solve(board, good);
});

check("robust: optional fields may be missing", async (session) => {
  const { env } = session;
  const board = await session.open("fixtures.html", { sample: "fx-loose" });
  const page = board.page;
  const loose = env.fixtures.samples.find((sample) => sample.id === "fx-loose");
  const rules = () => page.$$eval("#rule-list li", (nodes) => nodes.map((node) => node.textContent));

  // No label, steps, meta or clue list; a plain variant name; rules in English only.
  assert.equal(await board.text('#puzzle option[value="fx-loose"]'), "fx-loose");
  assert.equal(await board.text("#variant option:checked"), "Loose");
  assert.deepEqual(await rules(), ["Only an English sentence."]);
  assert.equal(await board.text("#meta"), "fx-loose");
  assert.equal(await page.locator("#skipped").isHidden(), true);
  await board.press("#hint");
  assert.equal(await board.count("#l-ghost .hint-line"), 1);
  await board.press('#lang button[data-lang="en"]');
  assert.deepEqual(await rules(), ["Only an English sentence."]);
  assert.equal(await board.text("#variant option:checked"), "Loose");
  await solve(board, { ...loose, puzzle: { ...loose.puzzle, clues: [] } });

  // A variant that is not declared: named by its id, without rules.
  await board.choose("fx-stray");
  assert.equal(await board.text("#variant option:checked"), "fx-undeclared");
  assert.ok(await page.locator("#rules").isHidden());
  await solve(board, env.fixtures.samples.find((sample) => sample.id === "fx-stray"));
  await session.close();

  // Neither "version" nor "variants", and rules in Japanese only.
  const plain = env.fixtures.samples[0];
  const bare = await session.open(builtPage(env, "bare.html", { samples: [{ ...plain, variant: undefined }] }));
  assert.equal(await bare.page.evaluate(() => window.loopPlayer.sample()), plain.id);
  assert.ok(await bare.page.locator("#rules").isHidden());
  await solve(bare, plain);
  await session.close();
  const japanese = await session.open(
    builtPage(env, "ja-only.html", {
      version: 1,
      variants: [{ id: "v", name: { ja: "日本語だけ" }, rules: { ja: ["一文目。", "二文目。"] } }],
      samples: [{ ...plain, variant: "v" }],
    }),
    { lang: "en" },
  );
  assert.equal(await japanese.text("#variant option:checked"), "日本語だけ");
  assert.deepEqual(await japanese.page.$$eval("#rule-list li", (nodes) => nodes.map((node) => node.textContent)), ["一文目。", "二文目。"]);
});

check("robust: text from the samples file is shown as text, never as markup", async (session) => {
  const { env } = session;
  const label = "x\u2028y\u2029z </SCRIPT> &amp; <b>bold</b>";
  const doc = {
    version: 1,
    variants: [
      {
        id: "v",
        name: { en: "</script><script>window.injected = 1</script>", ja: "<!-- & --><img src=x onerror=window.injected=2>" },
        rules: { en: ["a ]]> b <i>c</i>"] },
      },
    ],
    samples: [{ ...env.fixtures.samples[0], id: "nasty <id>", variant: "v", label, meta: { note: "<u>meta</u>" } }],
  };
  const board = await session.open(builtPage(env, "markup.html", doc));
  const page = board.page;
  assert.equal(await page.evaluate(() => window.injected), undefined);
  assert.equal(await page.evaluate(() => document.scripts.length), 2);
  assert.equal(await page.locator("#app b, #app i, #app u, #app img").count(), 0);
  assert.equal(await page.$eval("#puzzle option", (node) => node.textContent), label);
  assert.equal(await board.text("#variant option"), doc.variants[0].name.ja);
  assert.equal(await board.text("#rule-list li"), "a ]]> b <i>c</i>");
  assert.equal(await board.text("#meta"), "nasty <id> · note: <u>meta</u>");
  await board.press('#lang button[data-lang="en"]');
  assert.equal(await board.text("#variant option"), doc.variants[0].name.en);
  assert.equal(await page.evaluate(() => window.injected), undefined);
  assert.equal(await page.evaluate(() => window.loopPlayer.sample()), "nasty <id>");
});

check("robust: a stored solution that breaks the rules is pointed out", async (session) => {
  const { env } = session;
  const good = env.fixtures.samples[0];
  const crossed = good.solution.indexOf(true);
  const doc = {
    version: 1,
    samples: [
      { ...good, id: "wall-on-loop", puzzle: { ...good.puzzle, clues: [{ kind: "wall", side: crossed }] } },
      { ...good, id: "no-loop", solution: good.solution.map(() => false) },
      { ...good, id: "arrow-off", puzzle: { ...good.puzzle, clues: [{ kind: "arrow", cell: 0, dir: "N" }] } },
      { ...good, id: "fine" },
    ],
  };
  const board = await session.open(builtPage(env, "faulty.html", doc), { lang: "en" });
  // The warning is in the open, not in the folded lab data.
  const warning = () => board.page.locator("#fault");
  assert.ok(await warning().isVisible());
  assert.equal(await board.page.locator("#data").evaluate((node) => node.open), false);
  assert.equal(await warning().textContent(), `Warning: the stored solution of this sample does not satisfy the rules (side ${crossed} crosses a wall)`);
  assert.equal(await warning().evaluate((node) => getComputedStyle(node).color), "rgb(215, 48, 31)");
  await board.choose("no-loop");
  assert.match(await warning().textContent(), /Warning: .*\(cell 0 has 0 crossed sides\)/);
  await board.choose("fine");
  assert.ok(await warning().isHidden());
  assert.equal(await warning().textContent(), "");

  // An arrow that points off the board cannot hold; it is drawn up to the frame.
  await board.choose("arrow-off");
  assert.match(await warning().textContent(), /Warning: .*\(clue 0 \(arrow\) does not hold\)/);
  const stub = await board.page.$eval("#l-arrows g.arrow .arrow-line", (node) => {
    const r = node.getBoundingClientRect();
    return [r.left, r.top, r.right, r.bottom];
  });
  const [x, y] = board.center(0);
  const expected = [x, board.view.top, x, y];
  stub.forEach((value, k) => assert.ok(Math.abs(value - expected[k]) <= 1, `the arrow off the board is at ${stub}, not at ${expected}`));

  // Such a sample still shows what it has.
  await board.choose("wall-on-loop");
  await board.press("#solution");
  await board.press("#confirm-yes");
  assert.deepEqual(await board.sides(SEG), good.solution.flatMap((on, s) => (on ? [s] : [])));
});
