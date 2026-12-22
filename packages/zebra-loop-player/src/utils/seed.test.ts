import { describe, expect, it } from "vitest";
import { parseSeed } from "./seed";

describe("parseSeed", () => {
  it("takes any 64-bit number, in full-width digits too", () => {
    for (const [text, seed] of [
      ["0", 0n],
      ["42", 42n],
      [" 007 ", 7n],
      ["18446744073709551615", 2n ** 64n - 1n],
      ["１２３", 123n],
    ] as const) {
      expect(parseSeed(text), text).toBe(seed);
    }
  });

  it("gives null for anything else", () => {
    for (const text of [
      "",
      " ",
      "-1",
      "+1",
      "1.5",
      "1e3",
      "0x10",
      "1 2",
      "abc",
      "18446744073709551616",
    ]) {
      expect(parseSeed(text), text).toBeNull();
    }
  });
});
