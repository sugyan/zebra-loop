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

check("rules: a tip that opens with the lead word itself is not given it twice", async (session) => {
  const { env } = session;
  const variant = {
    id: "v",
    name: { en: "Variant", ja: "種類" },
    rules: [{ en: "A rule.", ja: "ルール。" }],
    tips: [
      // Its opening ends in the lead word: that opening is the lead.
      { en: "For harder puzzles: colour the cells like a checkerboard.", ja: "むずかしい問題のコツ：マスを市松模様に塗り分けます。" },
      // A longer opening, as the tip of fairly hard puzzles has it.
      { en: "For fairly hard puzzles: colour the cells like a checkerboard.", ja: "ややむずかしい問題のコツ：マスを市松模様に塗り分けます。" },
      // It is the lead word that it opens with.
      { en: "Tip: look at the corners first.", ja: "コツ：はじめに角を見ます。" },
      // The word comes after the first sentence, or without its colon: the tip has no lead of its own.
      { en: "Look at the corners. Tip: is a word here.", ja: "角を見ます。コツ：は、ここではただの言葉です。" },
      { en: "A plain tip.", ja: "ふつうのコツです。" },
    ],
  };
  const samples = [{ ...env.fixtures.samples.find((sample) => sample.id === "fx-plain"), variant: "v" }];
  const board = await session.open(builtPage(env, "tips-lead.html", { version: 2, variants: [variant], samples }), { device: "phone" });
  const leads = () =>
    board.page.$$eval("#tip-list p", (nodes) =>
      nodes.map((node) => {
        const lead = node.querySelector(".lead");
        return [lead === node.firstChild && node.querySelectorAll(".lead").length === 1, lead.textContent, Number(getComputedStyle(lead).fontWeight) > Number(getComputedStyle(node).fontWeight)];
      }),
    );

  assert.deepEqual(await tips(board), [
    "むずかしい問題のコツ：マスを市松模様に塗り分けます。",
    "ややむずかしい問題のコツ：マスを市松模様に塗り分けます。",
    "コツ：はじめに角を見ます。",
    "コツ：角を見ます。コツ：は、ここではただの言葉です。",
    "コツ：ふつうのコツです。",
  ]);
  assert.deepEqual(await leads(), [
    [true, "むずかしい問題のコツ：", true],
    [true, "ややむずかしい問題のコツ：", true],
    [true, "コツ：", true],
    [true, "コツ：", true],
    [true, "コツ：", true],
  ]);
  await board.shot("rules-tip-own-lead");

  // In English the first two tips do not open with the word, so the page puts it there.
  await language(board, "en");
  assert.deepEqual(await tips(board), [
    "Tip: For harder puzzles: colour the cells like a checkerboard.",
    "Tip: For fairly hard puzzles: colour the cells like a checkerboard.",
    "Tip: look at the corners first.",
    "Tip: Look at the corners. Tip: is a word here.",
    "Tip: A plain tip.",
  ]);
  assert.deepEqual(await leads(), [
    [true, "Tip: ", true],
    [true, "Tip: ", true],
    [true, "Tip:", true],
    [true, "Tip: ", true],
    [true, "Tip: ", true],
  ]);
});

check("rules: the panel says that every puzzle has exactly one answer, under the rules and above the tips", async (session) => {
  for (const device of ["phone", "desktop"]) {
    const board = await session.open("fixtures.html", { device, sample: "fx-counting" });
    const page = board.page;
    const note = page.locator("#rule-note");
    assert.equal(await note.textContent(), "どの問題も答えは1通りです。");
    const seen = await page.evaluate(() => {
      const box = (node) => node.getBoundingClientRect().toJSON();
      const line = document.getElementById("rule-note");
      const rule = document.querySelector("#rule-list li:last-child");
      return {
        note: box(line),
        rule: box(rule),
        tip: box(document.querySelector("#tip-list p")),
        panel: box(document.getElementById("rules")),
        font: [line, rule].map((node) => parseFloat(getComputedStyle(node).fontSize)),
        colour: [line, rule].map((node) => getComputedStyle(node).color),
        scrollWidth: document.documentElement.scrollWidth,
        innerWidth: window.innerWidth,
      };
    });
    assert.ok(seen.note.top >= seen.rule.bottom && seen.note.bottom <= seen.tip.top, `${device}: the line is not between the rules and the tips`);
    assert.ok(seen.note.left >= seen.panel.left && seen.note.right <= seen.panel.right, `${device}: the line leaves the panel`);
    // It reads like a rule: the same size and colour.
    assert.equal(seen.font[0], seen.font[1], device);
    assert.equal(seen.colour[0], seen.colour[1], device);
    assert.ok(seen.note.height >= 14, `${device}: the line is ${seen.note.height} px high`);
    assert.ok(seen.scrollWidth <= seen.innerWidth, `${device}: the page scrolls sideways`);
    await board.shot(`rules-one-answer-${device}`);

    // In English, for every variant that has rules, and folded away with them.
    await language(board, "en");
    for (const id of ["fx-counting", "fx-plain", "fx-walls", "fx-one-way", "fx-loose"]) {
      await board.choose(id);
      assert.equal(await note.textContent(), "Every puzzle has exactly one answer.", id);
      assert.ok(await note.isVisible(), id);
    }
    await board.press("#rules-toggle");
    assert.equal(await note.isVisible(), false, `${device}: the line stays while the rules are folded away`);
    // A puzzle without any rule text has no panel, and no such line either.
    await board.choose("fx-stray");
    assert.equal(await note.isVisible(), false, `${device}: the line shows without rules`);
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

check("rules: every variant keeps its panel folded away or on show, and a variant not read yet shows it", async (session) => {
  const board = await session.open("demo.html", { device: "phone", sample: "demo-posts-6" });
  const page = board.page;
  const open = async () => {
    const expanded = (await page.getAttribute("#rules-toggle", "aria-expanded")) === "true";
    assert.equal(await page.locator("#rules").isVisible(), expanded, "the button and the panel disagree");
    return expanded;
  };
  const folded = () => page.evaluate(() => (JSON.parse(localStorage.getItem("loop-player:prefs") || "{}").folded));

  // Both puzzles of the variant have had their rules on screen: the second
  // has black cells, and with them a first figure of its own.
  assert.equal(await open(), true);
  await board.choose("demo-posts-10");
  await board.choose("demo-posts-6");
  await board.press("#rules-toggle");
  assert.equal(await open(), false);
  assert.equal(await folded(), "demo-posts");

  // Another puzzle of the variant, and a reload, leave the panel folded.
  await board.choose("demo-posts-10");
  assert.equal(await open(), false);
  await page.reload();
  assert.equal(await open(), false);

  // Another variant has rules the player has not read: they show, and the
  // rules of the first stay folded away.
  await page.selectOption("#variant", "demo-lakes");
  assert.equal(await open(), true);
  assert.deepEqual(await rules(board), session.env.demo.variants.find((v) => v.id === "demo-lakes").rules.ja);
  assert.equal(await folded(), "demo-posts");
  // Coming back, they are folded away as they were: nothing there is new.
  await page.selectOption("#variant", "demo-posts");
  assert.equal(await open(), false);
  // Folded in the second variant as well, each keeps its own, across a reload.
  await page.selectOption("#variant", "demo-lakes");
  await board.press("#rules-toggle");
  assert.equal(await folded(), "demo-posts\ndemo-lakes");
  await page.reload();
  assert.equal(await open(), false);
  await page.selectOption("#variant", "demo-posts");
  assert.equal(await open(), false);
  // Shown again in one of them, the other stays folded.
  await board.press("#rules-toggle");
  assert.equal(await open(), true);
  assert.equal(await folded(), "demo-lakes");
  await page.selectOption("#variant", "demo-lakes");
  assert.equal(await open(), false);

  // A link to a puzzle of a variant not read yet, from one folded away.
  await page.evaluate(() => {
    location.hash = "#demo-arrows-6";
  });
  await page.waitForFunction(() => window.loopPlayer.sample() === "demo-arrows-6");
  assert.equal(await open(), true);
  // The same within the variant keeps the fold, once both puzzles were shown.
  const link = async (id) => {
    await page.evaluate((hash) => {
      location.hash = hash;
    }, `#${id}`);
    await page.waitForFunction((wanted) => window.loopPlayer.sample() === wanted, id);
  };
  await link("demo-arrows-10");
  await board.press("#rules-toggle");
  await link("demo-arrows-6");
  assert.equal(await open(), false);
  await session.close();

  // A visit that starts on another variant than the one that was folded.
  const init = () => localStorage.setItem("loop-player:prefs", JSON.stringify({ folded: "demo-walls" }));
  const other = await session.open("demo.html", { sample: "demo-lakes-6", init });
  assert.equal(await other.page.getAttribute("#rules-toggle", "aria-expanded"), "true");
  assert.ok(await other.page.locator("#rule-list li").first().isVisible());
});

check("rules: a folded panel opens for a sentence, a tip or a figure that it has not shown, and only then", async (session) => {
  const { env } = session;
  const name = (en, ja) => ({ en, ja });
  const as = (id, from, variant) => ({ ...env.fixtures.samples.find((sample) => sample.id === from), id, variant });
  const doc = {
    version: 2,
    variants: [
      // A sentence for a board with a wall, a tip for one, and numbers that bring figures.
      { id: "sentence", name: name("Sentence", "文"), rules: [name("A rule.", "ルール。"), { ...name("Walls.", "壁。"), when: "walls" }] },
      { id: "tip", name: name("Tip", "コツ"), rules: [name("A rule.", "ルール。")], tips: [{ ...name("About walls.", "壁について。"), when: "walls" }] },
      { id: "figure", name: name("Figure", "図"), rules: [name("Numbers.", "数字。")] },
    ],
    samples: [
      as("sentence-plain", "fx-plain", "sentence"),
      as("sentence-wall", "fx-wall-only", "sentence"),
      as("sentence-traced", "fx-traced", "sentence"),
      as("tip-plain", "fx-plain", "tip"),
      as("tip-wall", "fx-wall-only", "tip"),
      as("figure-lake", "fx-lake-square", "figure"),
      as("figure-numbers", "fx-counting", "figure"),
    ],
  };
  const file = builtPage(env, "seen.html", doc);
  const open = async (board) => {
    const expanded = (await board.page.getAttribute("#rules-toggle", "aria-expanded")) === "true";
    assert.equal(await board.page.locator("#rules").isVisible(), expanded, "the button and the panel disagree");
    return expanded;
  };
  const stored = (board, key) => board.page.evaluate((name) => JSON.parse(localStorage.getItem(name) || "null"), `loop-player:${key}`);
  const figures = (board) => board.page.$$eval("#figures figure", (nodes) => nodes.map((node) => node.dataset.fig));

  // What the second puzzle of each variant brings that the first has not.
  const cases = [
    ["sentence-plain", "sentence-wall", async (board) => assert.deepEqual(await rules(board), ["ルール。", "壁。"])],
    ["tip-plain", "tip-wall", async (board) => assert.deepEqual(await tips(board), ["コツ：壁について。"])],
    ["figure-lake", "figure-numbers", async (board) => assert.ok((await figures(board)).includes("figPost3"), "no figure of a number")],
  ];
  for (const [first, second, shows] of cases) {
    const board = await session.open(file, { device: "phone", sample: first });
    assert.equal(await open(board), true, first);
    await board.press("#rules-toggle");
    assert.equal(await open(board), false, first);

    // The second puzzle has something new: the panel opens, and the fold is gone.
    await board.choose(second);
    assert.equal(await open(board), true, `${second}: the panel stayed folded over something new`);
    assert.equal((await stored(board, "prefs")).folded, "", second);
    await shows(board);

    // Now both have been shown: folded again, the panel stays folded for
    // either, in either language, and after a reload.
    await board.press("#rules-toggle");
    for (const id of [first, second, first]) {
      await board.choose(id);
      assert.equal(await open(board), false, `${id}: the panel opened without anything new`);
    }
    await language(board, "en");
    assert.equal(await open(board), false, `${first}: the panel opened for the other language`);
    await board.choose(second);
    assert.equal(await open(board), false, `${second} in English`);
    await board.page.reload();
    assert.equal(await open(board), false, `${second}: the panel opened after a reload`);
    await board.choose(first);
    assert.equal(await open(board), false, `${first} after a reload`);

    // What was shown is kept as fingerprints, not as text.
    const kept = await stored(board, "seen");
    assert.ok(Array.isArray(kept) && kept.length >= 4 && kept.every((print) => /^[0-9a-z]+-[0-9a-z]+$/.test(print)), JSON.stringify(kept));
    // Without that memory everything is new again: the panel opens once.
    await board.page.evaluate(() => localStorage.removeItem("loop-player:seen"));
    await board.page.reload();
    assert.equal(await open(board), true, `${first}: a fold without a memory of what was shown`);
    await session.close();
  }

  // A puzzle that brings nothing new leaves the fold alone from the start.
  const same = await session.open(file, { sample: "sentence-plain" });
  await same.press("#rules-toggle");
  await same.choose("sentence-traced");
  assert.equal(await open(same), false);
  // What a folded panel did not show stays new: the wall opens it later too.
  await same.page.reload();
  await same.choose("sentence-wall");
  assert.equal(await open(same), true);
  await session.close();

  // A fold that an earlier visit left, with no memory or a damaged one.
  for (const memory of [null, "{", '{"a":1}', "[1,null]"]) {
    // The script that runs before the page's own, with the memory written into it.
    const init = `localStorage.setItem("loop-player:prefs", JSON.stringify({ folded: "sentence" }));
      if (${JSON.stringify(memory)} !== null) localStorage.setItem("loop-player:seen", ${JSON.stringify(memory)});`;
    const board = await session.open(file, { sample: "sentence-plain", init });
    assert.equal(await open(board), true, `memory ${memory}`);
    assert.deepEqual(await rules(board), ["ルール。"]);
    await session.close();
  }

  // Without storage the page remembers for the visit.
  const init = () => Object.defineProperty(window, "localStorage", { get: () => { throw new DOMException("denied", "SecurityError"); } });
  const bare = await session.open(file, { sample: "sentence-plain", init });
  await bare.press("#rules-toggle");
  await bare.choose("sentence-wall");
  assert.equal(await open(bare), true);
  await bare.press("#rules-toggle");
  for (const id of ["sentence-plain", "sentence-wall"]) {
    await bare.choose(id);
    assert.equal(await open(bare), false, `${id} without storage`);
  }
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
