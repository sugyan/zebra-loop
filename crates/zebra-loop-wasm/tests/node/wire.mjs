// Checks the WebAssembly package against the golden file of the wire format, and
// measures it.
//
//   wasm-pack build --target web crates/zebra-loop-wasm
//   node crates/zebra-loop-wasm/tests/node/wire.mjs [seeds]
//
// Every call of tests/data/wire.json is made through the exported functions and has to
// return the same text as the native code. Then come arguments that the functions
// cannot use, which have to throw an Error and leave the module in order, and a few that
// JavaScript converts before the module sees them. At the end the script prints the size
// of the module, how long `generate_puzzle` takes with so many seeds (5 without an
// argument) per board size and difficulty, and how long `solve_puzzle` takes to give up.
// The times are not checked.

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { gzipSync } from "node:zlib";

import init, * as wasm from "../../pkg/zebra_loop_wasm.js";

const read = (path) => readFileSync(new URL(path, import.meta.url));

const module = read("../../pkg/zebra_loop_wasm_bg.wasm");
await init({ module_or_path: module });

const { calls } = JSON.parse(read("../data/wire.json"));

/** How a call of the file is made: the arguments in order, as they cross. */
const functions = {
  generate_puzzle: ({ n, seed, difficulty }) =>
    wasm.generate_puzzle(n, BigInt(seed), difficulty),
  next_hint: ({ puzzle, solution, board }) =>
    wasm.next_hint(
      JSON.stringify(puzzle),
      JSON.stringify(solution),
      JSON.stringify(board),
    ),
  solve_puzzle: ({ puzzle }) => wasm.solve_puzzle(JSON.stringify(puzzle)),
  rate_puzzle: ({ puzzle }) => wasm.rate_puzzle(JSON.stringify(puzzle)),
  generator_version: () => wasm.generator_version(),
};

/** Makes every call of the file and compares the texts. */
function replay() {
  for (const { function: name, arguments: args, result } of calls) {
    const text = functions[name](args);
    const call = `${name}(${JSON.stringify(args)})`;
    assert.equal(text, JSON.stringify(result), call);
  }
}

// Nothing is exported that the file does not call. `initSync` is the other way to
// start the module.
const exported = Object.keys(wasm).filter(
  (name) => name !== "default" && name !== "initSync",
);
const called = new Set(calls.map((call) => call.function));
assert.deepEqual(exported.sort(), [...called].sort());

replay();
console.log(`${calls.length} calls give what the native code gives`);

const find = (name) => calls.find((call) => call.function === name).arguments;
const hint = find("next_hint");
const puzzle = JSON.stringify(hint.puzzle);
const solution = JSON.stringify(hint.solution);
const board = JSON.stringify(hint.board);

/** Calls that cannot be answered, with the start of the message. */
const refused = [
  [() => wasm.generate_puzzle(3, 1n), "no puzzle: board size 3 "],
  [() => wasm.generate_puzzle(13, 1n, "easy"), "no puzzle: board size 13 "],
  // Numbers that are no size, two of them 8 in their lowest 32 bits.
  ...[-1, 8.9, 2 ** 32 + 8, 8 - 2 ** 32, NaN].map((n) => [
    () => wasm.generate_puzzle(n, 1n, "easy"),
    `no puzzle: board size ${n} is not in 4..=12`,
  ]),
  [() => wasm.generate_puzzle(Infinity, 1n), "no puzzle: board size "],
  [() => wasm.generate_puzzle(undefined, 1n), "no puzzle: board size NaN "],
  [() => wasm.generate_puzzle(6, 1n, "Easy"), 'unknown difficulty "Easy": '],
  [() => wasm.generate_puzzle(6, 1n, ""), 'unknown difficulty "": '],
  ...[5, 0, {}, false].map((difficulty) => [
    () => wasm.generate_puzzle(6, 1n, difficulty),
    "wrong difficulty: expected a string",
  ]),
  // The values themselves in place of their text, and other things without one.
  ...[hint.puzzle, undefined, null, 5, [], ["a"], new String(puzzle)].flatMap(
    (value) =>
      [
        () => wasm.rate_puzzle(value),
        () => wasm.solve_puzzle(value),
        () => wasm.next_hint(value, solution, board),
      ].map((call) => [call, "wrong puzzle: expected JSON text, "]),
  ),
  [
    () => wasm.next_hint(puzzle, hint.solution, board),
    "wrong solution: expected JSON text, ",
  ],
  [
    () => wasm.next_hint(puzzle, solution, hint.board),
    "wrong board: expected JSON text, ",
  ],
  [() => wasm.next_hint("{", solution, board), "wrong puzzle: "],
  [() => wasm.next_hint(puzzle, puzzle, board), "wrong solution: "],
  [() => wasm.next_hint(puzzle, solution, "[]"), "wrong board: "],
  // The fields by position.
  [
    () => wasm.rate_puzzle(JSON.stringify(Object.values(hint.puzzle))),
    "wrong puzzle: invalid type: sequence, expected a puzzle: ",
  ],
  [
    () => wasm.next_hint(puzzle, solution, "[[],[]]"),
    "wrong board: invalid type: sequence, expected the marks of a board: ",
  ],
  [
    () => wasm.next_hint(puzzle, solution, '{"lines":[999],"crosses":[]}'),
    "wrong board: side 999 ",
  ],
  [
    () => wasm.next_hint(puzzle, '{"n":2,"lines":[0,1,2,3]}', board),
    "no hint: the solution ",
  ],
  [() => wasm.solve_puzzle(""), "wrong puzzle: "],
  [() => wasm.solve_puzzle("not JSON"), "wrong puzzle: "],
  [() => wasm.solve_puzzle("[".repeat(100_000)), "wrong puzzle: "],
  [() => wasm.rate_puzzle("null"), "wrong puzzle: "],
];
for (const [call, start] of refused) {
  assert.throws(call, (error) => {
    // A panic would be a WebAssembly.RuntimeError, which is an Error too.
    assert.equal(Object.getPrototypeOf(error), Error.prototype, String(error));
    assert.ok(error.message.startsWith(start), error.message);
    return true;
  });
}
// The module still answers, and as before.
replay();
console.log(`${refused.length} calls with wrong arguments throw an Error`);

// What JavaScript itself makes of a seed or a size of another type.
const zero = wasm.generate_puzzle(8, 0n, "easy");
for (const seed of ["", [], false]) {
  assert.equal(wasm.generate_puzzle(8, seed, "easy"), zero);
}
const eight = wasm.generate_puzzle(8, 8n, "easy");
assert.equal(wasm.generate_puzzle("8", "8", "easy"), eight);

// The release profile of the workspace keeps debug information for native profiles. It
// is several times the size of the code and must not get into the package.
for (const section of [".debug_info", ".debug_line", ".debug_str"]) {
  const found = WebAssembly.Module.customSections(
    new WebAssembly.Module(module),
    section,
  );
  assert.equal(found.length, 0, `the module has a section ${section}`);
}

const kilobytes = (bytes) => (bytes.length / 1000).toFixed(0);
console.log(
  `the module has ${module.length} bytes, ${kilobytes(module)} kB, and ` +
    `${kilobytes(gzipSync(module, { level: 9 }))} kB gzipped`,
);

const seeds = Number(process.argv[2] ?? 5);

/** The time of a call in milliseconds. */
function time(call) {
  const start = performance.now();
  call();
  return performance.now() - start;
}

console.log(
  `\ngenerate_puzzle, ${seeds} seeds each: median and maximum in milliseconds\n`,
);
const difficulties = ["easy", "medium", "hard", "expert", "master"];
console.log(`| n | ${difficulties.join(" | ")} |`);
console.log(`|---:|${"---:|".repeat(difficulties.length)}`);
for (let n = 6; n <= 12; n++) {
  const cells = difficulties.map((difficulty) => {
    const times = Array.from({ length: seeds }, (_, seed) =>
      time(() => wasm.generate_puzzle(n, BigInt(seed), difficulty)),
    ).sort((a, b) => a - b);
    const median = times[Math.floor(times.length / 2)];
    return `${median.toFixed(1)}, ${times.at(-1).toFixed(1)}`;
  });
  console.log(`| ${n} | ${cells.join(" | ")} |`);
}

const unknown = calls.find((call) => call.result.status === "unknown");
const gaveUp = time(() => functions.solve_puzzle(unknown.arguments));
console.log(`\nsolve_puzzle gives up after ${gaveUp.toFixed(0)} ms`);
