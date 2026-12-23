import type { Difficulty } from "zebra-loop-player";

/*
 * What the page and the worker of the engine say to each other. A structured
 * value crosses as the JSON text that the functions of the WebAssembly package
 * take and return; the page writes and parses it.
 */

/** A call of the package. */
export type Call =
  | { kind: "generate"; n: number; seed: bigint; difficulty?: Difficulty }
  | { kind: "hint"; puzzle: string; solution: string; board: string }
  | { kind: "version" };

/** From the page: a call, with a number that no other call has. */
export type Request = Call & { id: number };

/**
 * From the worker: the answer to the call with this `id`, which is what the
 * package returned or the message of the error that it threw. Or, once and to
 * no call, that the package could not be loaded: the worker is of no use then
 * and answers nothing.
 *
 * `trapped` is set where the package did not throw an error of its own but
 * broke off in the middle of its work. Its memory may be in any state then, and
 * nothing that this worker answers later is to be trusted.
 */
export type Reply =
  | { id: number; result: string }
  | { id: number; error: string; trapped?: boolean }
  | { loadError: string };
