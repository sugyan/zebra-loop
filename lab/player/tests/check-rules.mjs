// The rules and tips of a variant: which sentences show for the puzzle on
// screen, and the shapes in which a samples file can give them.

import assert from "node:assert/strict";
import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { buildPage } from "../build.mjs";
import { check } from "./harness.mjs";

// The conditions of a rule or a tip, worked out from the puzzle of a sample.
const HOLDS = {
  open: (puzzle) => !puzzle.blocked.includes(true),
  blocked: (puzzle) => puzzle.blocked.includes(true),
  walls: (puzzle) => (puzzle.clues || []).some((clue) => clue.kind === "wall"),
  arrows: (puzzle) => (puzzle.clues || []).some((clue) => clue.kind === "arrow"),
};

const OPEN = { ja: "すべてのマスを通る輪を1つ描きます。", en: "Draw one closed loop through every cell." };
const BLOCKED = { ja: "黒マス以外のすべてのマスを通る輪を1つ描きます。", en: "Draw one closed loop through every cell except the black ones." };
const WALLS = { ja: "壁は越えられません。", en: "The loop cannot cross a wall." };

const rules = (board) => board.page.$$eval("#rule-list li", (nodes) => nodes.map((node) => node.textContent));
const tips = (board) => board.page.$$eval("#tip-list p", (nodes) => nodes.map((node) => node.textContent));
const language = (board, lang) => board.press(`#lang button[data-lang="${lang}"]`);

/** Writes a page built from a samples document. */
function builtPage(env, name, doc) {
  writeFileSync(join(env.outDir, name), buildPage(env.template, doc));
  return name;
}

/** How light a colour of the form rgb(r, g, b) is, from 0 to 255. */
function lightness(color) {
  const [r, g, b] = color.match(/\d+/g).map(Number);
  return 0.299 * r + 0.587 * g + 0.114 * b;
}

check("rules: a sentence shows exactly when its condition holds for the puzzle on screen", async (session) => {
  const doc = session.env.fixtures;
  const board = await session.open("fixtures.html", { device: "phone" });

  // The boards that differ in what they have, with their sentences by hand.
  const byHand = {
    "fx-plain": [OPEN.ja, "手がかりはありません。"],
    "fx-walls": [BLOCKED.ja, WALLS.ja],
    "fx-wall-only": [OPEN.ja, WALLS.ja],
    "fx-blocked-only": [BLOCKED.ja],
    "fx-one-way": [OPEN.ja, "段差。"],
    "fx-arrows": [OPEN.ja, "段差。", "矢印。"],
  };
  for (const [id, sentences] of Object.entries(byHand)) {
    await board.choose(id);
    assert.deepEqual(await rules(board), sentences, id);
    await board.shot(`rules-${id}`);
  }

  // Every board in both languages: each entry of its variant once where the
  // condition holds, in the order of the file, and not at all where it fails.
  const met = new Set();
  for (const lang of ["en", "ja"]) {
    await language(board, lang);
    for (const sample of doc.samples) {
      const variant = doc.variants.find((v) => v.id === sample.variant);
      if (!variant || !Array.isArray(variant.rules)) continue;
      await board.choose(sample.id);
      const wanted = variant.rules.filter((rule) => !rule.when || HOLDS[rule.when](sample.puzzle));
      assert.deepEqual(await rules(board), wanted.map((rule) => rule[lang]), `${sample.id} in ${lang}`);
      for (const rule of variant.rules.filter((r) => r.when)) met.add(`${rule.when} ${wanted.includes(rule) ? "holds" : "fails"}`);
    }
  }
  for (const when of Object.keys(HOLDS)) {
    for (const outcome of ["holds", "fails"]) assert.ok(met.has(`${when} ${outcome}`), `no fixture where "${when}" ${outcome}`);
  }
});

check("rules: a tip shows exactly when its condition holds for the puzzle on screen", async (session) => {
  const { env } = session;
  const variant = {
    id: "v",
    name: { en: "Variant", ja: "種類" },
    rules: [{ en: "A rule.", ja: "ルール。" }],
    tips: [
      { en: "Always.", ja: "いつでも。" },
      { en: "No black cell.", ja: "黒マスなし。", when: "open" },
      { en: "Black cells.", ja: "黒マスあり。", when: "blocked" },
      { en: "Walls.", ja: "壁あり。", when: "walls" },
      { en: "Arrows.", ja: "矢印あり。", when: "arrows" },
    ],
  };
  const ids = ["fx-plain", "fx-walls", "fx-wall-only", "fx-blocked-only", "fx-one-way", "fx-arrows"];
  const samples = ids.map((id) => ({ ...env.fixtures.samples.find((sample) => sample.id === id), variant: "v" }));
  const board = await session.open(builtPage(env, "tips-when.html", { version: 2, variants: [variant], samples }), { device: "phone" });

  const met = new Set();
  for (const lang of ["ja", "en"]) {
    await language(board, lang);
    for (const sample of samples) {
      await board.choose(sample.id);
      const wanted = variant.tips.filter((tip) => !tip.when || HOLDS[tip.when](sample.puzzle));
      assert.deepEqual(await tips(board), wanted.map((tip) => `${lang === "ja" ? "コツ：" : "Tip: "}${tip[lang]}`), `${sample.id} in ${lang}`);
      for (const tip of variant.tips.filter((entry) => entry.when)) met.add(`${tip.when} ${wanted.includes(tip) ? "holds" : "fails"}`);
    }
  }
  for (const when of Object.keys(HOLDS)) {
    for (const outcome of ["holds", "fails"]) assert.ok(met.has(`${when} ${outcome}`), `no board where "${when}" ${outcome}`);
  }
  // Nothing is noted: every entry has a text and a condition the page knows.
  assert.ok(await board.page.locator("#skipped").isHidden());
});

check("rules: tips stand under the rules, behind a lead word and in a lighter colour", async (session) => {
  for (const device of ["phone", "desktop"]) {
    const board = await session.open("fixtures.html", { device, sample: "fx-counting" });
    const page = board.page;
    assert.deepEqual(await tips(board), ["コツ：ひとつめのコツ。", "コツ：ふたつめのコツ。"]);
    assert.deepEqual(await rules(board), [OPEN.ja, "数字。"]);

    const seen = await page.evaluate(() => {
      const box = (node) => node.getBoundingClientRect().toJSON();
      const rule = document.querySelector("#rule-list li:last-child");
      const lines = [...document.querySelectorAll("#tip-list p")];
      return {
        rule: box(rule),
        ruleColor: getComputedStyle(rule).color,
        tips: lines.map(box),
        tipColor: getComputedStyle(lines[0]).color,
        panel: box(document.getElementById("rules")),
        inPanel: lines.every((line) => line.closest("#rules") !== null && line.closest("#rule-list") === null),
        scrollWidth: document.documentElement.scrollWidth,
        innerWidth: window.innerWidth,
      };
    });
    assert.ok(seen.inPanel, `${device}: a tip is outside the panel or inside the list of rules`);
    assert.ok(seen.tips[0].top >= seen.rule.bottom, `${device}: the first tip is not below the rules`);
    assert.ok(seen.tips[1].top >= seen.tips[0].bottom, `${device}: the tips overlap`);
    for (const tip of seen.tips) {
      assert.ok(tip.left >= seen.panel.left && tip.right <= seen.panel.right, `${device}: a tip leaves the panel`);
      assert.ok(tip.height >= 14, `${device}: a tip is ${tip.height} px high`);
    }
    assert.ok(seen.scrollWidth <= seen.innerWidth, `${device}: the page scrolls sideways`);
    assert.ok(lightness(seen.tipColor) > lightness(seen.ruleColor) + 30, `${device}: tips in ${seen.tipColor}, rules in ${seen.ruleColor}`);
    await board.shot(`rules-tips-${device}`);

    await language(board, "en");
    assert.deepEqual(await tips(board), ["Tip: A first tip.", "Tip: A second tip."]);

    // A variant with one tip, and one without tips.
    await board.choose("fx-one-way");
    assert.deepEqual(await tips(board), ["Tip: Parallel lines run in opposite directions."]);
    await board.choose("fx-plain");
    assert.deepEqual(await tips(board), []);
    await board.choose("fx-walls");
    assert.deepEqual(await tips(board), []);

    // Tips fold away with the rules.
    await board.choose("fx-counting");
    assert.ok(await page.locator("#tip-list p").first().isVisible());
    await board.press("#rules-toggle");
    assert.equal(await page.locator("#tip-list p").first().isVisible(), false);
    assert.equal(await page.locator("#rule-list li").first().isVisible(), false);
    await session.close();
  }
});

for (const device of ["phone", "desktop"]) {
  check(`rules (${device}): a button of at least 40 px folds the rules away and says whether they show`, async (session) => {
    const board = await session.open("fixtures.html", { device, sample: "fx-counting" });
    const page = board.page;
    const button = page.locator("#rules-toggle");
    const expanded = () => button.getAttribute("aria-expanded");
    const boardTop = async () => (await page.locator("#board").boundingBox()).y;

    // A real button with a name, big enough for a finger, that points at the panel.
    assert.equal(await button.evaluate((node) => node.tagName), "BUTTON");
    assert.equal((await button.textContent()).trim(), "ルール");
    assert.equal(await button.getAttribute("aria-controls"), "rules");
    assert.equal(await page.locator("#rules").count(), 1);
    const box = await button.boundingBox();
    assert.ok(box.height >= 40 && box.width >= 40, `the button is ${box.width} x ${box.height} px`);
    assert.ok(box.x >= 0 && box.x + box.width <= page.viewportSize().width, "the button leaves the screen");
    const look = await button.evaluate((node) => {
      const css = getComputedStyle(node);
      return { border: parseFloat(css.borderTopWidth), font: parseFloat(css.fontSize), background: css.backgroundColor };
    });
    assert.ok(look.border >= 1 && look.font >= 13, `border ${look.border} px, text ${look.font} px`);

    // Open at first; a press folds the panel away and gives its room to the board.
    assert.equal(await expanded(), "true");
    assert.ok(await page.locator("#rule-list li").first().isVisible());
    const top = await boardTop();
    await board.shot(`rules-open-${device}`);
    await board.press("#rules-toggle");
    assert.equal(await expanded(), "false");
    assert.ok(await page.locator("#rules").isHidden());
    assert.ok(await button.isVisible(), "the button went away with the panel");
    assert.ok((await boardTop()) < top, "folding the rules did not move the board up");
    assert.notEqual(await button.evaluate((node) => getComputedStyle(node).backgroundColor), look.background, "the button looks the same folded and open");
    await board.shot(`rules-folded-${device}`);

    // The keyboard works it as well, and the board still takes input where it is now.
    await button.focus();
    await page.keyboard.press("Enter");
    assert.equal(await expanded(), "true");
    assert.ok(await page.locator("#rule-list li").first().isVisible());
    await page.keyboard.press("Space");
    assert.equal(await expanded(), "false");
    await board.drag([0, 1]);
    assert.equal((await board.marks()).filter((mark) => mark === 1).length, 1);

    // In English.
    await language(board, "en");
    assert.equal((await button.textContent()).trim(), "Rules");
    assert.equal(await expanded(), "false");
  });
}

check("rules: the panel shows again whenever the variant changes", async (session) => {
  const board = await session.open("demo.html", { device: "phone", sample: "demo-posts-6" });
  const page = board.page;
  const open = async () => {
    const expanded = (await page.getAttribute("#rules-toggle", "aria-expanded")) === "true";
    assert.equal(await page.locator("#rules").isVisible(), expanded, "the button and the panel disagree");
    return expanded;
  };
  const folded = () => page.evaluate(() => (JSON.parse(localStorage.getItem("loop-player:prefs") || "{}").folded));

  assert.equal(await open(), true);
  await board.press("#rules-toggle");
  assert.equal(await open(), false);
  assert.equal(await folded(), "demo-posts");

  // Another puzzle of the variant, and a reload, leave the panel folded.
  await board.choose("demo-posts-10");
  assert.equal(await open(), false);
  await page.reload();
  assert.equal(await open(), false);

  // Another variant has rules the player has not read: they show.
  await page.selectOption("#variant", "demo-lakes");
  assert.equal(await open(), true);
  assert.deepEqual(await rules(board), session.env.demo.variants.find((v) => v.id === "demo-lakes").rules.ja);
  assert.equal(await folded(), "");
  // Coming back, they show as well: the fold was for the visit to that variant.
  await page.selectOption("#variant", "demo-posts");
  assert.equal(await open(), true);

  // A link to a puzzle of another variant.
  await board.press("#rules-toggle");
  assert.equal(await open(), false);
  await page.evaluate(() => {
    location.hash = "#demo-arrows-6";
  });
  await page.waitForFunction(() => window.loopPlayer.sample() === "demo-arrows-6");
  assert.equal(await open(), true);
  // The same within the variant keeps the fold.
  await board.press("#rules-toggle");
  await page.evaluate(() => {
    location.hash = "#demo-arrows-10";
  });
  await page.waitForFunction(() => window.loopPlayer.sample() === "demo-arrows-10");
  assert.equal(await open(), false);
  await session.close();

  // A visit that starts on another variant than the one that was folded.
  const init = () => localStorage.setItem("loop-player:prefs", JSON.stringify({ folded: "demo-walls" }));
  const same = await session.open("demo.html", { sample: "demo-walls-10", init });
  assert.equal(await same.page.getAttribute("#rules-toggle", "aria-expanded"), "false");
  await session.close();
  const other = await session.open("demo.html", { sample: "demo-lakes-6", init });
  assert.equal(await other.page.getAttribute("#rules-toggle", "aria-expanded"), "true");
  assert.ok(await other.page.locator("#rule-list li").first().isVisible());
});

check("rules: entries may lack a language; a broken one is left out or always shown, and listed", async (session) => {
  const { env } = session;
  const plain = env.fixtures.samples.find((sample) => sample.id === "fx-plain");
  const doc = {
    version: 2,
    variants: [
      {
        id: "v",
        name: { en: "Variant", ja: "種類" },
        rules: [
          { en: "Both.", ja: "両方。" },
          { ja: "日本語だけ。" },
          { en: "English only." },
          { en: "Walls.", ja: "壁。", when: "walls" },
          { en: "Night.", ja: "夜。", when: "night" },
          { en: "", ja: "" },
          "just text",
        ],
        // A tip carries a condition as a rule does.
        tips: [
          { ja: "コツは日本語だけ。" },
          { en: "About walls.", ja: "壁について。", when: "walls" },
          { en: "About the night.", ja: "夜について。", when: "night" },
          {},
          { en: "Without black cells.", ja: "黒マスがなければ。", when: "open" },
        ],
      },
      // Nothing to show on a board without walls: no sentence holds and there is no tip.
      { id: "empty", name: "Empty", rules: [{ en: "Walls.", ja: "壁。", when: "walls" }] },
      // Tips without rules.
      { id: "tips-only", name: "Tips only", tips: [{ en: "Alone.", ja: "ひとつだけ。" }] },
    ],
    samples: [
      { ...plain, id: "loose", variant: "v" },
      { ...plain, id: "empty", variant: "empty" },
      { ...plain, id: "tips-only", variant: "tips-only" },
    ],
  };
  const board = await session.open(builtPage(env, "loose-rules.html", doc));
  const page = board.page;

  assert.deepEqual(await rules(board), ["両方。", "日本語だけ。", "English only.", "夜。"]);
  assert.deepEqual(await tips(board), ["コツ：コツは日本語だけ。", "コツ：夜について。", "コツ：黒マスがなければ。"]);
  await language(board, "en");
  assert.deepEqual(await rules(board), ["Both.", "日本語だけ。", "English only.", "Night."]);
  assert.deepEqual(await tips(board), ["Tip: コツは日本語だけ。", "Tip: About the night.", "Tip: Without black cells."]);
  assert.deepEqual((await page.$eval("#skipped pre", (node) => node.textContent)).split("\n"), [
    'variants[0] (v): rules[4]: unknown condition "night", always shown',
    "variants[0] (v): rules[5]: no text",
    "variants[0] (v): rules[6]: no text",
    'variants[0] (v): tips[2]: unknown condition "night", always shown',
    "variants[0] (v): tips[3]: no text",
  ]);

  await board.choose("empty");
  assert.ok(await page.locator("#rules").isHidden(), "an empty panel is shown");
  assert.ok(await page.locator("#rules-toggle").isHidden(), "a button for an empty panel is shown");
  await board.choose("tips-only");
  assert.ok(await page.locator("#rules").isVisible());
  assert.ok(await page.locator("#rules-toggle").isVisible());
  assert.deepEqual(await rules(board), []);
  assert.deepEqual(await tips(board), ["Tip: Alone."]);
  await board.shot("rules-tips-only");
});

check("rules: a file of version 1 and a file of version 2 with the same sentences show the same", async (session) => {
  const { env } = session;
  const plain = env.fixtures.samples.find((sample) => sample.id === "fx-plain");
  const name = { en: "Variant", ja: "種類" };
  const sentences = [
    { en: "One.", ja: "いち。" },
    { en: "Two.", ja: "に。" },
  ];
  const docs = {
    "shape-1.html": {
      version: 1,
      variants: [{ id: "v", name, rules: { en: sentences.map((s) => s.en), ja: sentences.map((s) => s.ja) } }],
      samples: [{ ...plain, variant: "v" }],
    },
    "shape-2.html": { version: 2, variants: [{ id: "v", name, rules: sentences, tips: [] }], samples: [{ ...plain, variant: "v" }] },
    // The version may be left out with either shape.
    "shape-none.html": { variants: [{ id: "v", name, rules: sentences }], samples: [{ ...plain, variant: "v" }] },
  };
  for (const [file, doc] of Object.entries(docs)) {
    const board = await session.open(builtPage(env, file, doc));
    assert.deepEqual(await rules(board), ["いち。", "に。"], file);
    assert.deepEqual(await tips(board), [], file);
    await language(board, "en");
    assert.deepEqual(await rules(board), ["One.", "Two."], file);
    assert.ok(await board.page.locator("#skipped").isHidden(), file);
    await session.close();
  }
});
