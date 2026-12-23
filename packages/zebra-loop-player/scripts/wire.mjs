// Turns the golden file of the wire format, which the tests of the Rust side
// hold to what the engine returns, into a TypeScript module. Each value in it
// is checked against the types in `src/engine/hint.ts`, so that a field that is
// renamed, missing or new in the file fails the type check, and so does one that
// only the types have, unless it is optional.
//
// The module is made anew for each type check and each test run and is not
// committed: a copy could be out of date, and whoever changes the format on the
// Rust side has only the golden file to write.
import { readFileSync, writeFileSync } from "node:fs";

const GOLDEN = "../../../crates/zebra-loop-wasm/tests/data/wire.json";
const MODULE = "../src/engine/wire.generated.ts";

const read = (path) => readFileSync(new URL(path, import.meta.url), "utf8");
const { ladder, calls, steps } = JSON.parse(read(GOLDEN));
const hints = calls
  .filter((call) => call.function === "next_hint")
  .map((call) => ({ arguments: call.arguments, hint: call.result }));

const list = (name, type, values) =>
  [
    `export const ${name} = [`,
    ...values.map(
      (value) => `  ${JSON.stringify(value)} as const satisfies ${type},`,
    ),
    "] as const;",
    "",
  ].join("\n");

writeFileSync(
  new URL(MODULE, import.meta.url),
  [
    "// Written by `scripts/wire.mjs` from the golden file of the Rust side.",
    'import type { Board, Difficulty, Puzzle, Solution } from "../types";',
    'import type { Hint, Step, Technique } from "./hint";',
    "",
    "type Frozen<T> = T extends object",
    "  ? { readonly [K in keyof T]: Frozen<T[K]> }",
    "  : T;",
    "interface Rung {",
    "  technique: Technique;",
    "  difficulty: Difficulty;",
    "}",
    "interface Call {",
    "  arguments: Frozen<{ puzzle: Puzzle; solution: Solution; board: Board }>;",
    "  hint: Hint;",
    "}",
    "",
    list("WIRE_LADDER", "Rung", ladder),
    "/** Calls of `next_hint` with what they return. */",
    list("WIRE_HINTS", "Call", hints),
    "/** Steps that no call returns although their type allows them. */",
    list("WIRE_STEPS", "Step", steps),
  ].join("\n"),
);
