// Runs a Rust test binary that was built for `wasm32-wasip1`, under the WASI of Node.
//
// The crates run in the browser as 32-bit WebAssembly, where `usize` has 32 bits and
// the stack is small. Their own tests, run on such a target, show that they do the same
// there as natively. `wasm32-unknown-unknown`, the target of the browser build, has no
// standard output and no files, which a test binary needs; `wasm32-wasip1` generates
// the same code and has both.
//
// Cargo calls the runner of a target with the test binary and the arguments for it,
// in the directory of the crate. The path of this script has to be absolute because of
// that directory. From the root of the repository:
//
//   rustup target add wasm32-wasip1
//   CARGO_TARGET_WASM32_WASIP1_RUNNER="node --no-warnings $PWD/scripts/wasi-test-runner.mjs" \
//     cargo test --target wasm32-wasip1 -p zebra-loop-core
//
// A WASI module sees no file that its host does not open for it. Some tests read data
// files of their crate, by absolute paths that are made from `CARGO_MANIFEST_DIR` when
// they are compiled. So the module gets the directory of the crate under its own path,
// and as `.` too, which is where cargo starts a native test. (Opening `/` as well would
// not add to that but break it: the C library of the target takes `/` and `.` for the
// same directory and uses one of them for both.)
//
// The target cannot unwind. So the harness skips tests with `should_panic`, and a test
// that fails ends the whole binary; its message is shown with `-- --nocapture`.

import { readFile } from "node:fs/promises";
import { setFlagsFromString } from "node:v8";
import { WASI } from "node:wasi";

// Without this, Node 22 crashes with a segmentation fault now and then when a test that
// uses much memory prints a line: `fd_write` is called through the fast path for native
// functions, on which V8 must not collect garbage, but it allocates, and that can start
// a collection. Node 24 did not show the fault.
setFlagsFromString("--no-turbo-fast-api-calls");

const [file, ...args] = process.argv.slice(2);
if (file === undefined) {
  console.error("usage: node wasi-test-runner.mjs <test.wasm> [arguments]");
  process.exit(2);
}

const directory = process.cwd();
const wasi = new WASI({
  version: "preview1",
  args: [file, ...args],
  env: process.env,
  preopens: { [directory]: directory, ".": directory },
  returnOnExit: true,
});
const module = await WebAssembly.compile(await readFile(file));
const instance = await WebAssembly.instantiate(module, wasi.getImportObject());
process.exitCode = wasi.start(instance);
