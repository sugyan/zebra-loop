// Checks that need no browser: the reference model, the demo samples, the
// fixtures and the build script.

import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { existsSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { buildPage } from "../build.mjs";
import { check } from "./harness.mjs";
import * as M from "./model.mjs";

const KINDS = ["wall", "post", "one-way", "arrow", "line-count", "count", "lake"];

/** Asserts that a sample has a valid loop as solution and only true clues. */
export function verifySample(sample) {
  const { n, blocked, clues = [] } = sample.puzzle;
  const where = `sample ${sample.id}`;
  assert.equal(M.loopFault(n, blocked, sample.solution), null, `${where}: the solution is not a loop`);
  clues.forEach((clue, i) => {
    assert.ok(M.satisfies(n, sample.solution, clue), `${where}: clue ${i} (${JSON.stringify(clue)}) is false`);
  });
  for (const [i, step] of (sample.steps || []).entries()) {
    for (const [side, kind] of step.marks) {
      assert.ok(["line", "cross"].includes(kind), `${where}: step ${i} has a mark of kind ${kind}`);
      assert.equal(sample.solution[side], kind === "line", `${where}: step ${i} contradicts the solution on side ${side}`);
    }
  }
}

check("model: id arithmetic agrees with the reference values of lab-core", () => {
  const g6 = new M.Grid(6);
  assert.deepEqual([g6.nCells, g6.nSides, g6.nPoints], [36, 60, 49]);

  // Every side has the two cells its row and column name, and its ids are dense.
  for (const n of [2, 3, 6, 10, 16]) {
    const g = new M.Grid(n);
    const seen = new Array(g.nSides).fill(false);
    for (let r = 0; r < n; r++) {
      for (let c = 0; c + 1 < n; c++) {
        const s = g.vSide(r, c);
        assert.deepEqual(g.sideRC(s), [true, r, c]);
        assert.deepEqual(g.sideCells(s), [g.cell(r, c), g.cell(r, c + 1)]);
        assert.equal(g.sideBetween(g.cell(r, c), g.cell(r, c + 1)), s);
        seen[s] = true;
      }
    }
    for (let r = 0; r + 1 < n; r++) {
      for (let c = 0; c < n; c++) {
        const s = g.hSide(r, c);
        assert.deepEqual(g.sideRC(s), [false, r, c]);
        assert.deepEqual(g.sideCells(s), [g.cell(r, c), g.cell(r + 1, c)]);
        seen[s] = true;
      }
    }
    assert.ok(seen.every(Boolean));

    // Every side appears at exactly two points, in the slot of its direction.
    const uses = new Array(g.nSides).fill(0);
    for (let p = 0; p < g.nPoints; p++) {
      g.pointSides(p).forEach((s, i) => {
        if (s === null) return;
        uses[s]++;
        assert.ok(g.sidePoints(s).includes(p));
        assert.equal(g.isVSide(s), i === 0 || i === 2);
      });
    }
    assert.ok(uses.every((u) => u === 2));
    assert.ok(g.pointSides(g.point(1, 1)).every((s) => s !== null));
    assert.ok(g.pointSides(g.point(0, 0)).every((s) => s === null));

    // The grid lines partition the sides.
    const onLine = new Array(g.nSides).fill(0);
    for (const vertical of [true, false]) {
      for (let index = 1; index < n; index++) {
        const sides = g.lineSides(vertical, index);
        assert.equal(sides.length, n);
        for (const s of sides) {
          assert.equal(g.isVSide(s), vertical);
          onLine[s]++;
        }
      }
    }
    assert.ok(onLine.every((u) => u === 1));
  }

  const g3 = new M.Grid(3);
  assert.equal(g3.sideRightPoint(g3.vSide(0, 0)), g3.point(1, 1));
  assert.equal(g3.sideLeftPoint(g3.vSide(0, 0)), g3.point(0, 1));
  assert.equal(g3.sideRightPoint(g3.hSide(0, 0)), g3.point(1, 0));
  assert.equal(g3.sideLeftPoint(g3.hSide(0, 0)), g3.point(1, 1));
});

check("model: loops, inside points and clues agree with the reference values of lab-core", () => {
  const ring = M.fromAscii("┌┐\n└┘");
  const g2 = new M.Grid(2);
  assert.equal(M.loopFault(2, ring.blocked, ring.lines), null);
  assert.deepEqual(M.cycle(2, ring.blocked, ring.lines), [0, 1, 3, 2]);
  const forward = M.forwardSides(2, ring.lines);
  assert.deepEqual(
    [forward[g2.vSide(0, 0)], forward[g2.hSide(0, 1)], forward[g2.vSide(1, 0)], forward[g2.hSide(0, 0)]],
    [true, true, false, false],
  );
  assert.equal(M.toAscii(2, ring.blocked, ring.lines).trim(), "┌┐\n└┘");

  const notch = M.fromAscii(`
    ┌──┐
    │┌┐│
    ││││
    └┘└┘`);
  const g4 = new M.Grid(4);
  assert.equal(M.loopFault(4, notch.blocked, notch.lines), null);
  const inside = M.insidePoints(4, notch.lines);
  const expected = [[1, 1], [2, 1], [3, 1], [1, 2], [1, 3], [2, 3], [3, 3]].map(([pr, pc]) => g4.point(pr, pc));
  for (let p = 0; p < g4.nPoints; p++) assert.equal(inside[p], expected.includes(p), `point ${p}`);
  // A side is crossed exactly when its end points lie on different sides of the loop.
  for (let s = 0; s < g4.nSides; s++) {
    const [p, q] = g4.sidePoints(s);
    assert.equal(inside[p] !== inside[q], notch.lines[s]);
  }
  const cycle = M.cycle(4, notch.blocked, notch.lines);
  assert.equal(cycle.length, 16);
  assert.deepEqual(cycle.slice(0, 5), [0, 1, 2, 3, 7]);

  const hole = M.fromAscii("┌─┐\n│#│\n└─┘");
  assert.equal(M.loopFault(3, hole.blocked, hole.lines), null);
  assert.equal(M.insidePoints(3, hole.lines).filter(Boolean).length, 4);
  assert.deepEqual(M.cycle(3, hole.blocked, hole.lines), [0, 1, 2, 5, 8, 7, 6, 3]);

  const two = M.fromAscii("┌┐┌┐\n└┘└┘\n┌┐┌┐\n└┘└┘");
  assert.notEqual(M.loopFault(4, two.blocked, two.lines), null);
  const open = M.fromAscii("┌┐\n└#");
  assert.notEqual(M.loopFault(2, open.blocked, open.lines), null);

  const holds = (clue) => M.satisfies(4, notch.lines, clue);
  const top = g4.vSide(0, 0);
  assert.equal(holds({ kind: "wall", side: top }), false);
  assert.equal(holds({ kind: "wall", side: g4.vSide(2, 1) }), true);
  assert.equal(holds({ kind: "post", point: g4.point(2, 2), n: 3 }), true);
  assert.equal(holds({ kind: "post", point: g4.point(2, 2), n: 2 }), false);
  assert.equal(holds({ kind: "one-way", side: top, forward: true }), true);
  assert.equal(holds({ kind: "one-way", side: top, forward: false }), false);
  assert.equal(holds({ kind: "one-way", side: g4.vSide(2, 1), forward: true }), true);
  assert.equal(holds({ kind: "one-way", side: g4.vSide(2, 1), forward: false }), true);
  assert.equal(holds({ kind: "arrow", cell: g4.cell(0, 0), dir: "E" }), true);
  assert.equal(holds({ kind: "arrow", cell: g4.cell(0, 1), dir: "W" }), false);
  assert.equal(holds({ kind: "arrow", cell: g4.cell(0, 0), dir: "S" }), false);
  assert.equal(holds({ kind: "arrow", cell: g4.cell(0, 0), dir: "N" }), false);
  assert.equal(holds({ kind: "arrow", cell: g4.cell(3, 3), dir: "W" }), true);
  assert.equal(holds({ kind: "line-count", vertical: true, index: 2, n: 2 }), true);
  assert.equal(holds({ kind: "count", sides: g4.lineSides(false, 1), n: 2 }), true);
  assert.equal(holds({ kind: "lake", cells: [g4.cell(1, 1), g4.cell(1, 2)] }), true);
  assert.equal(holds({ kind: "lake", cells: [g4.cell(2, 1), g4.cell(2, 2)] }), false);

  assert.deepEqual(M.directedForm(g4, { kind: "arrow", cell: g4.cell(1, 1), dir: "E" }), {
    side: g4.vSide(1, 1),
    forward: true,
    mustCross: true,
  });
  assert.deepEqual(M.directedForm(g4, { kind: "arrow", cell: g4.cell(1, 1), dir: "N" }), {
    side: g4.hSide(0, 1),
    forward: false,
    mustCross: true,
  });
  assert.equal(M.directedForm(g4, { kind: "arrow", cell: g4.cell(0, 0), dir: "N" }), null);
  const lake = M.exactForms(g4, { kind: "lake", cells: [0, 1, 4, 5] });
  assert.deepEqual([lake[0].sides.length, lake[0].n, lake[1].sides.length, lake[1].n], [4, 2, 4, 3]);
});

check("demo samples: valid loops, true clues, every clue kind on 6x6 and on 10x10", ({ env }) => {
  const doc = env.demo;
  assert.equal(doc.version, 1);

  const variantIds = new Set();
  for (const variant of doc.variants) {
    assert.ok(typeof variant.id === "string" && !variantIds.has(variant.id), `variant id ${variant.id}`);
    variantIds.add(variant.id);
    for (const lang of ["en", "ja"]) {
      assert.ok(variant.name[lang], `${variant.id}: name in ${lang}`);
      assert.ok(variant.rules[lang].length > 0, `${variant.id}: rules in ${lang}`);
    }
    assert.equal(variant.rules.en.length, variant.rules.ja.length, `${variant.id}: as many sentences in both languages`);
  }

  const sampleIds = new Set();
  const seen = new Set();
  for (const sample of doc.samples) {
    assert.ok(!sampleIds.has(sample.id), `duplicate sample id ${sample.id}`);
    sampleIds.add(sample.id);
    assert.ok(variantIds.has(sample.variant), `${sample.id}: unknown variant ${sample.variant}`);
    assert.ok(sample.label, `${sample.id}: label`);
    verifySample(sample);
    for (const clue of sample.puzzle.clues) seen.add(`${clue.kind}/${sample.puzzle.n}`);
    if (sample.steps) {
      // A trace leads all the way to the loop, so the hints can finish the puzzle.
      const lines = new Set(sample.steps.flatMap((step) => step.marks.filter((m) => m[1] === "line").map((m) => m[0])));
      const missing = sample.solution.flatMap((on, s) => (on && !lines.has(s) ? [s] : []));
      assert.deepEqual(missing, [], `${sample.id}: the trace leaves out lines`);
    }
  }
  for (const n of [6, 10]) {
    for (const kind of KINDS) assert.ok(seen.has(`${kind}/${n}`), `no ${kind} clue on a ${n}x${n} board`);
  }
  assert.ok(doc.samples.some((sample) => sample.steps && sample.steps.length > 0), "no sample has a trace");
  assert.ok(doc.samples.some((sample) => !sample.steps), "no sample without a trace");
});

check("fixtures: valid loops and true clues", ({ env }) => {
  for (const sample of env.fixtures.samples) verifySample(sample);
});

check("build: the embedded JSON cannot end the script block", ({ env }) => {
  const nasty = {
    version: 1,
    variants: [{ id: "v", name: { en: "</script><script>window.injected = 1</script>", ja: "<!-- & -->" }, rules: { en: ["a ]]> b"] } }],
    samples: [{ ...env.fixtures.samples[0], id: "nasty", variant: "v", label: "x\u2028y\u2029z </SCRIPT> &amp;" }],
  };
  const html = buildPage(env.template, nasty);
  const blocks = html.match(/<script id="samples" type="application\/json">[\s\S]*?<\/script>/g);
  assert.equal(blocks.length, 1);
  const json = blocks[0].slice('<script id="samples" type="application/json">'.length, -"</script>".length);
  assert.ok(!/[<>&\u2028\u2029]/.test(json), "a character that needs escaping survived");
  assert.deepEqual(JSON.parse(json), nasty);
  assert.equal(html.replace(json, "__SAMPLES__"), env.template, "the build changed the template outside the slot");
  assert.throws(() => buildPage("<html></html>", nasty), /slot/);
  writeFileSync(join(env.outDir, "nasty.html"), html);
});

check("build: the command line reports wrong usage and unusable input", ({ env }) => {
  const script = join(env.playerDir, "build.mjs");
  const run = (...args) => spawnSync(process.execPath, [script, ...args], { encoding: "utf8" });
  const out = join(env.outDir, "never-written.html");

  const usage = run();
  assert.equal(usage.status, 2);
  assert.match(usage.stderr, /usage:/);

  const missing = run(join(env.outDir, "no-such-file.json"), out);
  assert.equal(missing.status, 1);
  assert.match(missing.stderr, /cannot read/);

  const shapeless = join(env.outDir, "shapeless.json");
  writeFileSync(shapeless, JSON.stringify({ version: 1 }));
  const shape = run(shapeless, out);
  assert.equal(shape.status, 1);
  assert.match(shape.stderr, /samples/);

  const broken = join(env.outDir, "broken.json");
  writeFileSync(broken, "{ not json");
  assert.equal(run(broken, out).status, 1);
  assert.ok(!existsSync(out), "a page was written for unusable input");

  const good = run(join(env.playerDir, "demo-samples.json"), join(env.outDir, "demo-cli.html"));
  assert.equal(good.status, 0, good.stderr);
  assert.ok(good.stdout.startsWith(`build: ${env.demo.samples.length} samples -> `), good.stdout);
});
