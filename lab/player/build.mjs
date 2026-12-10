#!/usr/bin/env node
// Embeds a samples file into the page template:
//
//   node lab/player/build.mjs <samples.json> <out.html>
//
// The result is one standalone HTML file with no external resources.

import { readFileSync, realpathSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const TEMPLATE = join(dirname(fileURLToPath(import.meta.url)), "player.html");
const SLOT = '<script id="samples" type="application/json">__SAMPLES__</script>';

/**
 * Serialises `data` for a `<script type="application/json">` block. Inside such
 * a block the HTML parser only looks for `</script` and `<!--`, so no `<` may
 * survive; `>` and `&` are escaped as well to keep the text inert wherever it is
 * pasted, and the two line separators that older script parsers reject.
 */
export function embeddableJson(data) {
  const escapes = { "<": "\\u003c", ">": "\\u003e", "&": "\\u0026", "\u2028": "\\u2028", "\u2029": "\\u2029" };
  return JSON.stringify(data).replace(/[<>&\u2028\u2029]/g, (ch) => escapes[ch]);
}

/** Returns the page with `data` embedded. */
export function buildPage(template, data) {
  const at = template.indexOf(SLOT);
  if (at < 0 || template.indexOf(SLOT, at + 1) >= 0) {
    throw new Error("the template must contain the samples slot exactly once");
  }
  const block = SLOT.replace("__SAMPLES__", () => embeddableJson(data));
  return template.slice(0, at) + block + template.slice(at + SLOT.length);
}

function main(argv) {
  if (argv.length !== 2) {
    console.error("usage: node build.mjs <samples.json> <out.html>");
    return 2;
  }
  const [samplesPath, outPath] = argv;
  let data;
  try {
    data = JSON.parse(readFileSync(samplesPath, "utf8"));
  } catch (err) {
    console.error(`build: cannot read ${samplesPath}: ${err.message}`);
    return 1;
  }
  if (data === null || typeof data !== "object" || !Array.isArray(data.samples)) {
    console.error(`build: ${samplesPath} has no "samples" array`);
    return 1;
  }
  try {
    writeFileSync(outPath, buildPage(readFileSync(TEMPLATE, "utf8"), data));
  } catch (err) {
    console.error(`build: ${err.message}`);
    return 1;
  }
  console.log(`build: ${data.samples.length} samples -> ${outPath}`);
  return 0;
}

const isEntryPoint = () => {
  try {
    return realpathSync(process.argv[1]) === realpathSync(fileURLToPath(import.meta.url));
  } catch {
    return false;
  }
};

if (isEntryPoint()) process.exitCode = main(process.argv.slice(2));
