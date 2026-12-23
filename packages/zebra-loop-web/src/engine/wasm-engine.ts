import type {
  Board,
  Difficulty,
  GenerateOptions,
  GenerateResult,
  Puzzle,
  Solution,
  ZebraLoopEngine,
} from "zebra-loop-player";
import workerUrl from "./engine.worker?worker&url";
import type { Call, Reply, Request } from "./protocol";

/** A call that has no answer yet. */
interface Waiting {
  call: Call;
  resolve: (result: string) => void;
  reject: (error: Error) => void;
}

/**
 * How long a hint may take, in ms. It is there in a moment on a slow phone too,
 * and nothing on the page cancels it. A puzzle may take longer, and has Cancel.
 */
const HINT_LIMIT_MS = 10_000;

/** Seeds that the page draws itself are below this. */
const RANDOM_SEEDS = 1_000_000_000n;

/** When a call ends without an answer. */
interface Limits {
  signal?: AbortSignal;
  ms?: number;
}

/**
 * The engine that runs the Rust crates as WebAssembly, in a Web Worker, so that
 * the page stays alive while a puzzle is made.
 *
 * The worker starts with the engine. If it or the package cannot be loaded,
 * the calls that wait are rejected, and the next call tries again. The same
 * goes for a worker that leaves a hint without an answer.
 */
export class WasmEngine implements ZebraLoopEngine {
  #worker: Worker | null = null;
  /** The calls without an answer by their ids, in the order of the calls. */
  readonly #waiting = new Map<number, Waiting>();
  #lastId = 0;

  constructor() {
    this.#start();
  }

  /**
   * Makes the puzzle of a seed. A computation in WebAssembly stops only with its
   * worker: when `signal` aborts, a new worker takes over, and gets the calls
   * of others that were waiting for the old one.
   */
  async generatePuzzle(
    n: number,
    seed: bigint,
    difficulty?: Difficulty,
    { signal }: GenerateOptions = {},
  ): Promise<GenerateResult> {
    const text = await this.#ask(
      { kind: "generate", n, seed, difficulty },
      { signal },
    );
    const { puzzle, solution, difficulty: has, exact } = JSON.parse(text);
    return { puzzle, solution, difficulty: has, exact };
  }

  async requestHint(puzzle: Puzzle, solution: Solution, board: Board) {
    const text = await this.#ask(
      {
        kind: "hint",
        puzzle: JSON.stringify(puzzle),
        solution: JSON.stringify(solution),
        board: JSON.stringify(board),
      },
      { ms: HINT_LIMIT_MS },
    );
    return JSON.parse(text);
  }

  /** The number that changes whenever a seed would give another puzzle. */
  async generatorVersion(): Promise<number> {
    return JSON.parse(await this.#ask({ kind: "version" }));
  }

  /**
   * A seed of at most nine digits, which can be read out and written down. The
   * generator takes any 64-bit number, and so do the form and the links. The
   * remainder of 64 random bits is even enough: no seed is likelier than another
   * by more than one part in ten thousand million.
   */
  randomSeed(): bigint {
    return crypto.getRandomValues(new BigUint64Array(1))[0] % RANDOM_SEEDS;
  }

  /** Sends a call to the worker, and gives the text that the package returns. */
  #ask(call: Call, { signal, ms }: Limits = {}): Promise<string> {
    if (signal?.aborted) return Promise.reject(abortError());
    return new Promise((resolve, reject) => {
      const id = ++this.#lastId;
      const abort = () => {
        this.#waiting.delete(id);
        reject(abortError());
        this.#restart();
      };
      signal?.addEventListener("abort", abort, { once: true });
      const timer =
        ms === undefined
          ? undefined
          : setTimeout(() => {
              this.#fail(
                `the puzzle generator gave no answer for ${ms / 1000} seconds`,
              );
            }, ms);
      const settled = () => {
        signal?.removeEventListener("abort", abort);
        clearTimeout(timer);
      };
      this.#waiting.set(id, {
        call,
        resolve: (result) => {
          settled();
          resolve(result);
        },
        reject: (error) => {
          settled();
          reject(error);
        },
      });
      if (this.#worker) this.#send(this.#worker, id, call);
      else this.#start();
    });
  }

  /** Starts a worker, and sends it every call that waits. */
  #start() {
    let worker: Worker;
    try {
      worker = startWorker();
    } catch (error) {
      const reason = error instanceof Error ? error.message : String(error);
      this.#fail(`the puzzle generator could not be started: ${reason}`);
      return;
    }
    worker.onmessage = ({ data }: MessageEvent<Reply>) => {
      if (worker === this.#worker) this.#receive(data);
    };
    worker.onerror = ({ message }) => {
      if (worker !== this.#worker) return;
      // An event without a message is that of a script that did not load.
      this.#fail(
        message
          ? `the puzzle generator stopped: ${message}`
          : "the puzzle generator could not be started: its script did not load",
      );
    };
    this.#worker = worker;
    for (const [id, { call }] of this.#waiting) this.#send(worker, id, call);
  }

  /** Puts a new worker in the place of this one, for the calls that wait. */
  #restart() {
    this.#stop();
    this.#start();
  }

  #stop() {
    this.#worker?.terminate();
    this.#worker = null;
  }

  #send(worker: Worker, id: number, call: Call) {
    worker.postMessage({ ...call, id } satisfies Request);
  }

  #receive(reply: Reply) {
    if ("loadError" in reply) {
      this.#fail(`the puzzle generator did not load: ${reply.loadError}`);
      return;
    }
    const waiting = this.#waiting.get(reply.id);
    this.#waiting.delete(reply.id);
    if ("result" in reply) {
      waiting?.resolve(reply.result);
      return;
    }
    waiting?.reject(new Error(reply.error));
    if (reply.trapped) this.#restart();
  }

  /** Gives up on the worker, and on every call that waits for it. */
  #fail(message: string) {
    this.#stop();
    const waiting = [...this.#waiting.values()];
    this.#waiting.clear();
    for (const { reject } of waiting) reject(new Error(message));
  }
}

/**
 * Starts the worker. A document without an origin of its own, such as that of a
 * sandboxed frame, may not start one from a file of the site. It may from a
 * `data:` URL, and that stub imports the file.
 */
function startWorker(): Worker {
  const file = new URL(workerUrl, import.meta.url).href;
  const url =
    globalThis.origin === "null"
      ? `data:text/javascript,${encodeURIComponent(`import ${JSON.stringify(file)};`)}`
      : file;
  return new Worker(url, { type: "module" });
}

function abortError() {
  return new DOMException("the puzzle is no longer wanted", "AbortError");
}
