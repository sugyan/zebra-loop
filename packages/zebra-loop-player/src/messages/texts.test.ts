import { describe, expect, it } from "vitest";
import { MAX_SEED } from "../utils/seed";
import { MESSAGES } from "./index";

/**
 * Every text of a language by the path of its key. A text that depends on a
 * number is there for 1 and for 2. `notExact` takes two names instead, and
 * `splitLead` the name of a grid line.
 */
function textsOf(value: unknown, path = ""): Map<string, unknown> {
  if (typeof value === "function") {
    const names = { notExact: 2, splitLead: 1 }[path];
    const facts = (n: number) =>
      names ? Array.from({ length: names }, () => `${n}`) : [n];
    return new Map([1, 2].map((n) => [`${path}(${n})`, value(...facts(n))]));
  }
  if (typeof value !== "object" || value === null) {
    return new Map([[path, value]]);
  }
  return new Map(
    Object.entries(value).flatMap(([key, inner]) => [
      ...textsOf(inner, path === "" ? key : `${path}.${key}`),
    ]),
  );
}

// The texts of the hints, which get other facts, are tested with `words.ts`.
const en = textsOf({ ...MESSAGES.en, hints: {} });
const ja = textsOf({ ...MESSAGES.ja, hints: {} });

/** What reads the same in both languages, and what is a sign and no word. */
const SAME = ["title", "speech.crosses(1)", "speech.crosses(2)"];

/** What stands between other texts, and is no word in every language. */
const BETWEEN = ["sentenceGap", "nameGap", "speech.comma", "speech.and"];

describe("the texts", () => {
  it("are there in both languages", () => {
    expect([...ja.keys()]).toEqual([...en.keys()]);
    for (const [key, text] of [...en, ...ja]) {
      expect(text, key).toBeTypeOf("string");
      if (key !== "sentenceGap") expect(text, key).not.toBe("");
    }
  });

  it("are each in their own language", () => {
    const japanese = /[\p{Script=Hiragana}\p{Script=Katakana}\p{Script=Han}]/u;
    for (const [key, text] of en) expect(text, key).not.toMatch(japanese);
    for (const [key, text] of ja) {
      if ([...SAME, ...BETWEEN].includes(key)) continue;
      expect(text, key).toMatch(japanese);
    }
  });

  it("name the largest seed that the form takes", () => {
    for (const texts of [en, ja]) {
      expect(texts.get("seedInvalid")).toContain(` ${MAX_SEED}`);
    }
  });
});
