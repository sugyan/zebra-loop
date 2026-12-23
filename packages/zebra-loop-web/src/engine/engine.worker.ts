import init, {
  generate_puzzle,
  generator_version,
  next_hint,
} from "zebra-loop-wasm";
import wasmUrl from "zebra-loop-wasm/zebra_loop_wasm_bg.wasm?url";
import type { Call, Reply, Request } from "./protocol";

/*
 * The worker of `WasmEngine`: it loads the WebAssembly package as soon as it
 * starts, and answers the calls in the order in which they come.
 */

async function load() {
  // The worker can have the URL of a stub, see `startWorker`, but this file
  // knows where it came from.
  const url = new URL(wasmUrl, import.meta.url);
  const response = await fetch(url);
  if (!response.ok) {
    const file = url.pathname.split("/").at(-1);
    throw new Error(`HTTP status ${response.status} for ${file}`);
  }
  await init({ module_or_path: response });
}

function answer(call: Call): string {
  switch (call.kind) {
    case "generate":
      return generate_puzzle(call.n, call.seed, call.difficulty);
    case "hint":
      return next_hint(call.puzzle, call.solution, call.board);
    case "version":
      return generator_version();
  }
}

const reply = (message: Reply) => self.postMessage(message);
const messageOf = (error: unknown) =>
  error instanceof Error ? error.message : String(error);

/**
 * Whether the package broke off in the middle of its work. A stack that ran
 * over is a trap too, but has an error of another kind.
 */
const isTrap = (error: unknown) =>
  error instanceof WebAssembly.RuntimeError || error instanceof RangeError;

const loaded = load().then(
  () => true,
  (error) => {
    reply({ loadError: messageOf(error) });
    return false;
  },
);

self.onmessage = async ({ data }: MessageEvent<Request>) => {
  if (!(await loaded)) return;
  const { id } = data;
  try {
    reply({ id, result: answer(data) });
  } catch (error) {
    reply({ id, error: messageOf(error), trapped: isTrap(error) });
  }
};
