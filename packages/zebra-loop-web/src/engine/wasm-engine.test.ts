import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Board, Puzzle, Solution } from "zebra-loop-player";
import type { Reply, Request } from "./protocol";
import { WasmEngine } from "./wasm-engine";

/** The workers that were started, in order. */
let workers: FakeWorker[] = [];
/** What starting a worker throws, if it does. */
let refusal: Error | null = null;

/** A worker that answers when the test says so. */
class FakeWorker {
  readonly url: string;
  readonly options: unknown;
  /** The calls that it got. */
  readonly calls: Request[] = [];
  ended = false;
  onmessage: (event: { data: Reply }) => void = () => {};
  onerror: (event: { message?: string }) => void = () => {};

  constructor(url: string, options: unknown) {
    if (refusal) throw refusal;
    this.url = url;
    this.options = options;
    workers.push(this);
  }

  postMessage(message: Request) {
    expect(this.ended).toBe(false);
    this.calls.push(structuredClone(message));
  }

  terminate() {
    this.ended = true;
  }

  reply(data: Reply) {
    this.onmessage({ data });
  }

  /** Answers a call with a puzzle that can be told by its number. */
  make(call: Request, mark: number) {
    this.reply({ id: call.id, result: JSON.stringify(generated(mark)) });
  }
}

const generated = (mark: number) => ({
  puzzle: { n: mark },
  solution: { n: mark, lines: [2, 1] },
  difficulty: "hard",
  exact: true,
  attempts: 1,
  version: 1,
});
/** What the player gets of it. */
const result = (mark: number) => ({
  puzzle: { n: mark },
  solution: { n: mark, lines: [2, 1] },
  difficulty: "hard",
  exact: true,
});

const current = () => workers.at(-1)!;
const running = () => workers.filter((worker) => !worker.ended);
/** The calls that a worker got, without their ids. */
const callsOf = (worker: FakeWorker) =>
  worker.calls.map(({ id, ...call }) => {
    expect(id).toBeTypeOf("number");
    return call;
  });

/** Makes the engine start anew: whoever still waits would be sent again. */
async function expectNobodyWaits(engine: WasmEngine) {
  const controller = new AbortController();
  const { signal } = controller;
  const asked = engine.generatePuzzle(6, 0n, "easy", { signal });
  controller.abort();
  await expect(asked).rejects.toThrow();
  expect(running()).toEqual([current()]);
  expect(current().calls).toEqual([]);
}

beforeEach(() => {
  workers = [];
  refusal = null;
  vi.stubGlobal("Worker", FakeWorker);
});

afterEach(() => {
  vi.unstubAllGlobals();
});

describe("the engine", () => {
  it("starts one module worker when it is made, and keeps it", async () => {
    const engine = new WasmEngine();
    expect(workers).toHaveLength(1);
    expect(current().url).toMatch(/engine\.worker/);
    expect(current().options).toEqual({ type: "module" });
    expect(current().calls).toEqual([]);
    const version = engine.generatorVersion();
    current().reply({ id: current().calls[0].id, result: "3" });
    expect(await version).toBe(3);
    expect(workers).toHaveLength(1);
    await expectNobodyWaits(engine);
  });

  it("starts it from a stub in a document without an origin", () => {
    vi.stubGlobal("origin", "null");
    new WasmEngine();
    const [type, stub] = current().url.split(",");
    expect(type).toBe("data:text/javascript");
    expect(decodeURIComponent(stub)).toMatch(
      /^import "[a-z]+:\/\/.*engine\.worker.*";$/,
    );
    expect(current().options).toEqual({ type: "module" });
  });

  it("hands on what the package gives, and nothing that the player does not know", async () => {
    const engine = new WasmEngine();
    const asked = engine.generatePuzzle(8, 2n ** 64n - 1n, "hard");
    expect(callsOf(current())).toEqual([
      { kind: "generate", n: 8, seed: 2n ** 64n - 1n, difficulty: "hard" },
    ]);
    const answer = { ...generated(1), exact: false };
    current().reply({
      id: current().calls[0].id,
      result: JSON.stringify(answer),
    });
    // The lines of the solution are in the order in which they came.
    expect(await asked).toEqual({ ...result(1), exact: false });
  });

  it("sends the texts of a puzzle, its solution and a board for a hint", async () => {
    const engine = new WasmEngine();
    const puzzle: Puzzle = {
      n: 2,
      black: [],
      walls: [],
      vertical: [2],
      horizontal: [null],
    };
    const solution: Solution = { n: 2, lines: [0, 1, 2, 3] };
    const board: Board = { lines: [0], crosses: [] };
    const asked = engine.requestHint(puzzle, solution, board);
    expect(callsOf(current())).toEqual([
      {
        kind: "hint",
        puzzle:
          '{"n":2,"black":[],"walls":[],"vertical":[2],"horizontal":[null]}',
        solution: '{"n":2,"lines":[0,1,2,3]}',
        board: '{"lines":[0],"crosses":[]}',
      },
    ]);
    current().reply({
      id: current().calls[0].id,
      result: '{"kind":"mistakes","sides":[0]}',
    });
    expect(await asked).toEqual({ kind: "mistakes", sides: [0] });
  });

  it("draws seeds of at most nine digits", () => {
    const engine = new WasmEngine();
    const seeds = Array.from({ length: 64 }, () => engine.randomSeed());
    expect(seeds.every((seed) => seed >= 0n && seed < 10n ** 9n)).toBe(true);
    // Two of them are equal once in 500 000 runs, and three pairs never.
    expect(new Set(seeds).size).toBeGreaterThan(61);
    // The chance that none of them has nine digits is 10^-64.
    expect(seeds.some((seed) => seed >= 10n ** 8n)).toBe(true);
  });
});

describe("several calls at once", () => {
  it("go out in order, each with an id of its own, and get their own answers", async () => {
    const engine = new WasmEngine();
    const first = engine.generatePuzzle(6, 1n);
    const second = engine.generatePuzzle(6, 2n);
    const version = engine.generatorVersion();
    const { calls } = current();
    expect(callsOf(current()).map((call) => call.kind)).toEqual([
      "generate",
      "generate",
      "version",
    ]);
    expect(new Set(calls.map(({ id }) => id)).size).toBe(3);
    current().reply({ id: calls[2].id, result: "1" });
    current().make(calls[1], 2);
    current().make(calls[0], 1);
    expect(await Promise.all([first, second, version])).toEqual([
      result(1),
      result(2),
      1,
    ]);
    await expectNobodyWaits(engine);
  });

  it("fail alone when the package throws at one of them", async () => {
    const engine = new WasmEngine();
    const wrong = engine.generatePuzzle(3, 1n);
    const right = engine.generatePuzzle(6, 1n);
    const { calls } = current();
    const error = "no puzzle: board size 3 is not in 4..=12";
    current().reply({ id: calls[0].id, error });
    current().make(calls[1], 1);
    await expect(wrong).rejects.toThrow(new Error(error));
    expect(await right).toEqual(result(1));
    expect(workers).toHaveLength(1);
    await expectNobodyWaits(engine);
  });
});

describe("a signal that aborts", () => {
  it("ends the worker and the call, and the others get their answers from a new one", async () => {
    const engine = new WasmEngine();
    const controller = new AbortController();
    const before = engine.generatePuzzle(6, 1n, "easy");
    const aborted = engine.generatePuzzle(10, 2n, "master", {
      signal: controller.signal,
    });
    const after = engine.generatorVersion();
    const old = current();
    controller.abort();
    await expect(aborted).rejects.toMatchObject({ name: "AbortError" });
    expect(old.ended).toBe(true);
    expect(workers).toHaveLength(2);
    // The same calls, in the same order, under the same ids.
    expect(current().calls).toEqual([old.calls[0], old.calls[2]]);
    // What the old one had on its way is no answer any more.
    old.make(old.calls[0], 9);
    old.onerror({ message: "late" });
    current().make(current().calls[0], 1);
    current().reply({ id: current().calls[1].id, result: "1" });
    expect(await before).toEqual(result(1));
    expect(await after).toBe(1);
    expect(workers).toHaveLength(2);
    await expectNobodyWaits(engine);
  });

  it("does nothing once the call has its answer or its error", async () => {
    const engine = new WasmEngine();
    const controller = new AbortController();
    const { signal } = controller;
    const answered = engine.generatePuzzle(6, 1n, "easy", { signal });
    const failed = engine.generatePuzzle(6, 2n, "easy", { signal });
    current().make(current().calls[0], 1);
    current().reply({ id: current().calls[1].id, error: "no" });
    await answered;
    await expect(failed).rejects.toThrow("no");
    controller.abort();
    expect(workers).toHaveLength(1);
    expect(current().ended).toBe(false);
  });

  it("that has done so before keeps the call from being made", async () => {
    const engine = new WasmEngine();
    await expect(
      engine.generatePuzzle(6, 1n, "easy", { signal: AbortSignal.abort() }),
    ).rejects.toMatchObject({ name: "AbortError" });
    expect(workers).toHaveLength(1);
    expect(current().calls).toEqual([]);
    await expectNobodyWaits(engine);
  });
});

describe("a package that trapped", () => {
  it("fails that call, and a new worker gets the calls that wait", async () => {
    const engine = new WasmEngine();
    const failed = engine.generatePuzzle(6, 1n);
    const other = engine.generatePuzzle(6, 2n);
    const old = current();
    old.reply({ id: old.calls[0].id, error: "unreachable", trapped: true });
    await expect(failed).rejects.toThrow(new Error("unreachable"));
    expect(old.ended).toBe(true);
    expect(workers).toHaveLength(2);
    expect(current().calls).toEqual([old.calls[1]]);
    // The old one had that call too, and its answer is not to be trusted.
    old.make(old.calls[1], 9);
    current().make(current().calls[0], 2);
    expect(await other).toEqual(result(2));
    await expectNobodyWaits(engine);
  });

  it("is not used again when nobody waits", async () => {
    const engine = new WasmEngine();
    const failed = engine.generatorVersion();
    const old = current();
    old.reply({ id: old.calls[0].id, error: "unreachable", trapped: true });
    await expect(failed).rejects.toThrow("unreachable");
    expect(old.ended).toBe(true);
    const next = engine.generatorVersion();
    expect(workers).toHaveLength(2);
    current().reply({ id: current().calls[0].id, result: "1" });
    expect(await next).toBe(1);
  });
});

describe("a hint without an answer", () => {
  const LIMIT = 10_000;
  const askHint = (engine: WasmEngine) =>
    engine.requestHint(
      { n: 2, black: [], walls: [], vertical: [2], horizontal: [null] },
      { n: 2, lines: [0, 1, 2, 3] },
      { lines: [], crosses: [] },
    );

  beforeEach(() => {
    vi.useFakeTimers();
  });
  afterEach(() => {
    vi.useRealTimers();
  });

  it("is given up after ten seconds, with its worker and what else waits", async () => {
    const engine = new WasmEngine();
    const calls = [askHint(engine), engine.generatorVersion()];
    const ends = Promise.allSettled(calls);
    const old = current();
    vi.advanceTimersByTime(LIMIT - 1);
    expect(old.ended).toBe(false);
    vi.advanceTimersByTime(1);
    expect(old.ended).toBe(true);
    const reason = new Error(
      "the puzzle generator gave no answer for 10 seconds",
    );
    expect(await ends).toEqual([
      { status: "rejected", reason },
      { status: "rejected", reason },
    ]);
    // Nothing is tried again before somebody asks.
    expect(workers).toHaveLength(1);
    const next = askHint(engine);
    expect(workers).toHaveLength(2);
    expect(callsOf(current()).map(({ kind }) => kind)).toEqual(["hint"]);
    current().reply({ id: current().calls[0].id, result: "null" });
    expect(await next).toBeNull();
  });

  it("is one only until the answer or the error is there", async () => {
    const engine = new WasmEngine();
    const answered = askHint(engine);
    const failed = askHint(engine);
    current().reply({ id: current().calls[0].id, result: "null" });
    current().reply({ id: current().calls[1].id, error: "no" });
    expect(await answered).toBeNull();
    await expect(failed).rejects.toThrow("no");
    vi.advanceTimersByTime(2 * LIMIT);
    expect(workers).toHaveLength(1);
    expect(current().ended).toBe(false);
  });

  it("is nothing that a puzzle can be, which may take longer", async () => {
    const engine = new WasmEngine();
    const asked = engine.generatePuzzle(10, 1n, "master");
    const version = engine.generatorVersion();
    vi.advanceTimersByTime(100 * LIMIT);
    expect(current().ended).toBe(false);
    current().make(current().calls[0], 1);
    current().reply({ id: current().calls[1].id, result: "1" });
    expect(await asked).toEqual(result(1));
    expect(await version).toBe(1);
  });
});

describe("a worker that fails", () => {
  it.each<[string, (worker: FakeWorker) => void, string]>([
    [
      "cannot load the package",
      (worker) => worker.reply({ loadError: "HTTP status 404 for x.wasm" }),
      "the puzzle generator did not load: HTTP status 404 for x.wasm",
    ],
    [
      "does not load itself",
      (worker) => worker.onerror({}),
      "the puzzle generator could not be started: its script did not load",
    ],
    [
      "breaks down",
      (worker) => worker.onerror({ message: "Error: out of memory" }),
      "the puzzle generator stopped: Error: out of memory",
    ],
  ])(
    "because it %s says so to every call, and the next call has a new one",
    async (_, fail, message) => {
      const engine = new WasmEngine();
      const calls = [engine.generatePuzzle(6, 1n), engine.generatorVersion()];
      const old = current();
      fail(old);
      for (const call of calls) {
        await expect(call).rejects.toThrow(new Error(message));
      }
      expect(old.ended).toBe(true);
      // Nothing is tried again before somebody asks.
      expect(workers).toHaveLength(1);
      const next = engine.generatePuzzle(6, 2n);
      expect(workers).toHaveLength(2);
      expect(callsOf(current())).toEqual([
        { kind: "generate", n: 6, seed: 2n, difficulty: undefined },
      ]);
      current().make(current().calls[0], 2);
      expect(await next).toEqual(result(2));
      await expectNobodyWaits(engine);
    },
  );

  it("while nobody waits is replaced at the next call", async () => {
    const engine = new WasmEngine();
    current().reply({ loadError: "Failed to fetch" });
    const version = engine.generatorVersion();
    expect(workers).toHaveLength(2);
    current().reply({ id: current().calls[0].id, result: "1" });
    expect(await version).toBe(1);
  });

  it("because the page may not start one says why, and can be asked again", async () => {
    refusal = new Error("workers are forbidden");
    const engine = new WasmEngine();
    const message =
      "the puzzle generator could not be started: workers are forbidden";
    await expect(engine.generatePuzzle(6, 1n)).rejects.toThrow(
      new Error(message),
    );
    await expect(engine.generatorVersion()).rejects.toThrow(message);
    refusal = null;
    const next = engine.generatePuzzle(6, 2n);
    expect(callsOf(current())).toHaveLength(1);
    current().make(current().calls[0], 2);
    expect(await next).toEqual(result(2));
    await expectNobodyWaits(engine);
  });

  it("when it takes over after an abort says so to those that were sent again", async () => {
    const engine = new WasmEngine();
    const controller = new AbortController();
    const other = engine.generatorVersion();
    const aborted = engine.generatePuzzle(6, 1n, "easy", {
      signal: controller.signal,
    });
    refusal = new Error("no more");
    controller.abort();
    await expect(aborted).rejects.toMatchObject({ name: "AbortError" });
    await expect(other).rejects.toThrow("no more");
    refusal = null;
    await expectNobodyWaits(engine);
  });
});
