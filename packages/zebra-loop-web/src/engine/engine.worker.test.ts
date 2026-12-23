import { afterEach, beforeEach, expect, it, vi } from "vitest";
import type { Reply, Request } from "./protocol";

/** The functions of the package. */
const wasm = vi.hoisted(() => ({
  default: vi.fn(),
  generate_puzzle: vi.fn(),
  next_hint: vi.fn(),
  generator_version: vi.fn(),
}));
vi.mock("zebra-loop-wasm", () => wasm);

const replies: Reply[] = [];
const worker = {
  onmessage: null as null | ((event: { data: Request }) => Promise<void>),
  postMessage: (message: Reply) => void replies.push(message),
};

beforeEach(async () => {
  replies.length = 0;
  vi.resetModules();
  vi.stubGlobal("self", worker);
  vi.stubGlobal("fetch", async () => new Response());
  await import("./engine.worker");
});

afterEach(() => {
  vi.unstubAllGlobals();
  vi.resetAllMocks();
});

const send = (data: Request) => worker.onmessage!({ data });

it("hands each call to its function, and the text back", async () => {
  wasm.generate_puzzle.mockReturnValue("a puzzle");
  wasm.next_hint.mockReturnValue("a hint");
  wasm.generator_version.mockReturnValue("1");
  await send({ id: 1, kind: "generate", n: 8, seed: 5n, difficulty: "hard" });
  await send({ id: 2, kind: "hint", puzzle: "p", solution: "s", board: "b" });
  await send({ id: 3, kind: "version" });
  expect(wasm.generate_puzzle.mock.calls).toEqual([[8, 5n, "hard"]]);
  expect(wasm.next_hint.mock.calls).toEqual([["p", "s", "b"]]);
  expect(replies).toEqual([
    { id: 1, result: "a puzzle" },
    { id: 2, result: "a hint" },
    { id: 3, result: "1" },
  ]);
});

it.each([
  ["an error of the package", new Error("no puzzle"), false],
  ["a trap", new WebAssembly.RuntimeError("unreachable"), true],
  ["a stack that ran over", new RangeError("call stack"), true],
])("tells of %s what it is", async (_, error, trapped) => {
  wasm.generator_version.mockImplementation(() => {
    throw error;
  });
  await send({ id: 1, kind: "version" });
  expect(replies).toEqual([{ id: 1, error: error.message, trapped }]);
});
