#!/usr/bin/env node
// Checks of the sample player. Builds the demo page and a page of small test
// boards into a scratch directory, opens them from file:// in Chromium and
// exits non-zero when a check fails.
//
//   node lab/player/tests/run.mjs [--out <dir>] [--shots <dir>] [--only <text>] [--list]
//
//   --out <dir>    scratch directory for the built pages (default: a fresh
//                  directory under the system's temporary directory, or
//                  $LOOP_PLAYER_SCRATCH when that is set)
//   --shots <dir>  also save screenshots of what the checks look at
//   --only <text>  run only the checks whose name contains <text>
//   --list         print the names of the checks and stop

import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { fixtures } from "./fixtures.mjs";
import { Session, checks, loadPlaywright } from "./harness.mjs";

import "./check-data.mjs";
import "./check-render.mjs";
import "./check-input.mjs";
import "./check-givens.mjs";
import "./check-warnings.mjs";
import "./check-chains.mjs";
import "./check-assists.mjs";
import "./check-feedback.mjs";
import "./check-hints.mjs";
import "./check-kept.mjs";
import "./check-rules.mjs";
import "./check-figures.mjs";
import "./check-steady.mjs";
import "./check-robust.mjs";

const HERE = dirname(fileURLToPath(import.meta.url));
const PLAYER = dirname(HERE);
const CHECK_TIMEOUT_MS = 120_000;

function parseArgs(argv) {
  const args = { out: process.env.LOOP_PLAYER_SCRATCH || "", shots: "", only: "", list: false };
  for (let i = 0; i < argv.length; i++) {
    const arg = argv[i];
    if (arg === "--list") args.list = true;
    else if (["--out", "--shots", "--only"].includes(arg) && i + 1 < argv.length) args[arg.slice(2)] = argv[++i];
    else throw new Error(`unknown or incomplete argument ${arg}`);
  }
  return args;
}

/** Builds a page with the real command line, as a user would. */
function build(samplesPath, outPath) {
  const output = execFileSync(process.execPath, [join(PLAYER, "build.mjs"), samplesPath, outPath], { encoding: "utf8" });
  if (!/^build: \d+ samples -> /.test(output)) throw new Error(`unexpected output of build.mjs: ${output}`);
}

async function main() {
  const args = parseArgs(process.argv.slice(2));
  const selected = checks.filter((c) => c.name.includes(args.only));
  if (args.list) {
    for (const c of selected) console.log(c.name);
    return 0;
  }
  if (selected.length === 0) throw new Error(`no check matches ${JSON.stringify(args.only)}`);

  const ownScratch = args.out === "";
  const outDir = ownScratch ? mkdtempSync(join(tmpdir(), "loop-player-")) : resolve(args.out);
  mkdirSync(outDir, { recursive: true });
  const shotsDir = args.shots ? resolve(args.shots) : "";
  if (shotsDir) mkdirSync(shotsDir, { recursive: true });

  const demoPath = join(PLAYER, "demo-samples.json");
  build(demoPath, join(outDir, "demo.html"));
  const fixturesDoc = fixtures();
  writeFileSync(join(outDir, "fixtures.json"), JSON.stringify(fixturesDoc));
  build(join(outDir, "fixtures.json"), join(outDir, "fixtures.html"));

  const { chromium, devices } = loadPlaywright();
  const browser = await chromium.launch();
  const env = {
    browser,
    devices,
    outDir,
    shotsDir,
    playerDir: PLAYER,
    template: readFileSync(join(PLAYER, "player.html"), "utf8"),
    demo: JSON.parse(readFileSync(demoPath, "utf8")),
    fixtures: fixturesDoc,
  };

  let failed = 0;
  try {
    for (const { name, run } of selected) {
      const session = new Session(env);
      const started = Date.now();
      let timer;
      try {
        await Promise.race([
          run(session),
          new Promise((_, reject) => {
            timer = setTimeout(() => reject(new Error(`no result after ${CHECK_TIMEOUT_MS / 1000} s`)), CHECK_TIMEOUT_MS);
          }),
        ]);
        if (session.problems.length) throw new Error(`the page reported problems:\n  ${session.problems.join("\n  ")}`);
        console.log(`ok    ${name} (${Date.now() - started} ms)`);
      } catch (err) {
        failed++;
        console.log(`FAIL  ${name}`);
        console.log(String(err && err.stack ? err.stack : err).replace(/^/gm, "      "));
      } finally {
        clearTimeout(timer);
        await session.close().catch(() => {});
      }
    }
  } finally {
    await browser.close();
  }

  console.log(`\n${selected.length - failed} of ${selected.length} checks passed`);
  if (failed === 0 && ownScratch) rmSync(outDir, { recursive: true, force: true });
  else console.log(`built pages: ${outDir}`);
  if (shotsDir) console.log(`screenshots: ${shotsDir}`);
  return failed === 0 ? 0 : 1;
}

main().then(
  (code) => {
    process.exitCode = code;
  },
  (err) => {
    console.error(String(err && err.stack ? err.stack : err));
    process.exitCode = 2;
  },
);
