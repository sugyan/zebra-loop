import { describe, expect, it } from "vitest";
import { LADDER, type Reason } from "../engine/hint";
import { MESSAGES, type Lang } from "../messages";
import { WIRE, puzzleOf, wireSteps } from "../test-boards";
import type { Puzzle } from "../types";
import { hintWords, pointerText, sentenceText } from "./words";

const LANGS: Lang[] = ["en", "ja"];
const JAPANESE = /[\p{Script=Hiragana}\p{Script=Katakana}\p{Script=Han}]/u;

/** The numbers in a text, those that are words included. */
function numbersIn(text: string): number[] {
  const words: Record<string, number> = {
    no: 0,
    none: 0,
    never: 0,
    one: 1,
    once: 1,
    twice: 2,
    two: 2,
    both: 2,
    three: 3,
    // "There is no line yet", "no side is left", and so on.
    線がまだなく: 0,
    線がないまま: 0,
    線も未定の辺も: 0,
    残っておらず: 0,
    通れる辺がなくなります: 0,
    未定の辺はありません: 0,
  };
  const known = new RegExp(
    `\\d+|\\p{Script=Latin}+|${Object.keys(words).join("|")}`,
    "gu",
  );
  return (withoutNames(text).toLowerCase().match(known) ?? []).flatMap(
    (word) => (/\d/.test(word) ? [Number(word)] : (words[word] ?? [])),
  );
}

/**
 * A sentence without the names of techniques that it quotes: "No early loop" and
 * 「線が2本のマス」 are no numbers of the step.
 */
function withoutNames(text: string): string {
  const quoted = LANGS.flatMap((lang) =>
    Object.values(MESSAGES[lang].hints.names).map((name) =>
      lang === "ja" ? `「${name}」` : `“${name}”`,
    ),
  );
  return quoted.reduce((rest, name) => rest.replaceAll(name, ""), text);
}

/** Every number that a sentence about a step may have, besides its places. */
function factsOf(reason: Reason, marks: number, nOpen: number): number[] {
  switch (reason.kind) {
    case "full-cell":
    case "two-open-sides":
      return [1, 2, marks];
    case "no-early-loop":
      return [2, reason.chain.length, nOpen - reason.chain.length];
    case "line-count": {
      const { count, drawn, open } = reason;
      return [count, drawn, open, count - drawn];
    }
    case "row-count": {
      const { cells, before, after, joins, drawn, open } = reason;
      const [a, b] = [before, after].map((x) => (x === "frame" ? 0 : x));
      return [2, 0, cells, 2 * cells, a, b, a + b, 2 * joins].concat([
        joins,
        drawn,
        open,
        joins - drawn,
      ]);
    }
    case "ways-through": {
      const cells = reason.chain.length + 1;
      return [1, 2, 3, cells, nOpen - cells];
    }
    case "two-ways-in":
      return [1, 2, reason.part.length, nOpen - reason.part.length];
    case "line-colours": {
      const { count, dark, light, need, drawn, open } = reason;
      const surplus = Math.abs(dark - light);
      return [1, 2, count, dark, light, surplus, 2 * surplus, need].concat([
        count - need,
        drawn,
        open,
        need - drawn,
      ]);
    }
    case "area-colours": {
      const { area, dark, light, at_dark, at_light } = reason;
      const cells = area.cells ? [area.cells.length] : [];
      // With what is still open, a number of lines can go up to the sum.
      return [1, dark, light, 2 * Math.abs(dark - light), ...cells].concat(
        [at_dark, at_light].flatMap(({ need, drawn, open }) => [
          need,
          drawn,
          open,
          drawn + 1,
          drawn + open,
        ]),
      );
    }
    case "what-if": {
      const { rounds, conflict } = reason;
      const inConflict = Object.values(conflict).filter(
        (value) => typeof value === "number",
      );
      const loop =
        conflict.kind === "early-loop"
          ? [conflict.cells.length, nOpen - conflict.cells.length]
          : [];
      // A round says how many marks each technique gives: no more than it has.
      const inRounds = rounds.flatMap((round) => round.map((_, i) => i + 1));
      // Of the lines across a grid line, some are on the board already.
      const before =
        conflict.kind === "count-exceeded"
          ? Array.from({ length: conflict.drawn }, (_, i) => i + 1)
          : [];
      return [2, ...inRounds, ...inConflict, ...loop, ...before];
    }
  }
}

/** The numbers of a count of lines and places that a sentence has to say. */
function countsOf(reason: Reason): number[] {
  if (reason.kind === "area-colours") {
    const { at_dark, at_light } = reason;
    return [at_dark, at_light].flatMap(({ need, drawn, open }) => [
      need,
      drawn,
      open,
    ]);
  }
  if (reason.kind !== "what-if") return [];
  const { conflict } = reason;
  switch (conflict.kind) {
    case "too-many-lines":
      return [conflict.lines];
    case "too-few-sides":
      return [conflict.left];
    case "count-exceeded":
      return [conflict.drawn];
    case "count-out-of-reach":
      return [conflict.drawn, conflict.open];
    case "early-loop":
      return [conflict.cells.length];
  }
}

/** The numbers of the rows, columns and counts in the names of the places. */
function placesOf(puzzle: Puzzle): number[] {
  return [
    ...Array.from({ length: puzzle.n }, (_, i) => i + 1),
    ...[...puzzle.vertical, ...puzzle.horizontal].filter((c) => c !== null),
  ];
}

describe.each(LANGS)("every hint of the golden file in %s", (lang) => {
  const said = WIRE.map(({ hint, puzzle, board }) => ({
    hint,
    puzzle,
    words: hintWords(hint, puzzle, board, MESSAGES[lang].hints),
  }));

  it("has a name and a sentence, and a step a pointer, with nothing left out", () => {
    for (const { hint, words } of said) {
      const { name, pointer, sentence } = words;
      expect(pointer === null, name).toBe(hint.kind !== "step");
      for (const text of [name, sentence, pointer ?? "pointer"]) {
        expect(text.trim(), name).toBe(text);
        expect(text, name).not.toBe("");
        expect(text, name).not.toMatch(
          /undefined|null|NaN|Infinity|object|[{}$]|-\d| {2}| [.,:]|、、|。。/,
        );
      }
      expect(sentence, name).toMatch(lang === "ja" ? /。$/ : /\.$/);
    }
  });

  it("is in that language", () => {
    for (const { words } of said) {
      for (const text of Object.values(words) as (string | null)[]) {
        if (text === null) continue;
        if (lang === "ja") expect(text).toMatch(JAPANESE);
        else expect(text).not.toMatch(JAPANESE);
      }
    }
  });

  it("has no number that is not one of its reason", () => {
    for (const { hint, puzzle, words } of said) {
      if (hint.kind !== "step") continue;
      const nOpen = puzzle.n ** 2 - puzzle.black.length;
      const facts = factsOf(hint.reason, hint.marks.length, nOpen);
      const allowed = new Set([...facts, ...placesOf(puzzle)]);
      const wrong = numbersIn(words.sentence).filter((x) => !allowed.has(x));
      expect(wrong, words.sentence).toEqual([]);
    }
  });

  it("says every number of a count, a 0 too", () => {
    for (const { hint, words } of said) {
      if (hint.kind !== "step") continue;
      expect(numbersIn(words.sentence), words.sentence).toEqual(
        expect.arrayContaining(countsOf(hint.reason)),
      );
    }
  });

  it("points to a place without a word of what follows there", () => {
    for (const { hint, puzzle, words } of said) {
      if (hint.kind !== "step") continue;
      const { reason } = hint;
      if (reason.kind === "what-if") {
        // It says which mark to suppose, and nothing of the marks that follow
        // or of the rule that is broken in the end.
        const other = reason.assumed === "line" ? "cross" : "line";
        const turned = { ...reason, assumed: other } as const;
        expect(pointerText(turned, puzzle, MESSAGES[lang].hints)).not.toBe(
          words.pointer,
        );
        const later = {
          ...reason,
          conflict: { kind: "early-loop", cells: [] },
        };
        expect(pointerText(later as Reason, puzzle, MESSAGES[lang].hints)).toBe(
          words.pointer,
        );
        expect(words.pointer).not.toMatch(/numbered|番号|[①-⑨]/);
        for (const name of Object.values(MESSAGES[lang].hints.names)) {
          const quoted = lang === "ja" ? `「${name}」` : `“${name}”`;
          expect(words.pointer).not.toContain(quoted);
        }
      } else {
        expect(words.pointer).not.toMatch(/×|\bis\b|\bare\b|です/);
        if ("case" in reason) {
          const other = reason.case === "reached" ? "needs-all" : "reached";
          const turned = { ...reason, case: other } as const;
          expect(pointerText(turned, puzzle, MESSAGES[lang].hints)).toBe(
            words.pointer,
          );
        }
      }
    }
  });
});

describe.each(LANGS)("a what-if of the golden file in %s", (lang) => {
  const whatIfs = WIRE.flatMap(({ hint, puzzle, board }) =>
    hint.kind === "step" && hint.reason.kind === "what-if"
      ? [
          {
            reason: hint.reason,
            puzzle,
            lines: hintWords(
              hint,
              puzzle,
              board,
              MESSAGES[lang].hints,
            ).sentence.split("\n"),
          },
        ]
      : [],
  );
  /** The marks that a line of the text counts. */
  const marksIn = (line: string) =>
    lang === "ja"
      ? [...line.matchAll(/(?:線が|×が)(\d+)(?:本|か所)/g)].reduce(
          (sum, [, count]) => sum + Number(count),
          0,
        )
      : [...line.matchAll(/(\d+) (?:lines|× marks)|a line|an ×/g)].reduce(
          (sum, [, count]) => sum + Number(count ?? 1),
          0,
        );

  it("has a line for the assumption, for each round, for the conflict and for the result", () => {
    expect(whatIfs.length).toBeGreaterThan(4);
    for (const { reason, lines } of whatIfs) {
      const rounds = reason.rounds.length;
      expect(lines.length, lines.join("|")).toBe(rounds + 3);
      lines.slice(1, 1 + rounds).forEach((line, i) => {
        expect(line.startsWith(`${"①②③④"[i]} `), line).toBe(true);
      });
    }
  });

  it("says of every round as many marks as it has", () => {
    for (const { reason, lines } of whatIfs) {
      reason.rounds.forEach((round, i) => {
        const line = withoutNames(lines[1 + i]);
        expect(marksIn(line), lines[1 + i]).toBe(round.length);
      });
    }
  });

  it("names every technique of a round, and the grid line of an exact count", () => {
    const { names, lineWithCountAt } = MESSAGES[lang].hints;
    let counted = 0;
    for (const { reason, puzzle, lines } of whatIfs) {
      reason.rounds.forEach((round, i) => {
        const line = lines[1 + i];
        for (const { side, technique } of round) {
          expect(line, line).toContain(names[technique]);
          if (technique !== "line-count") continue;
          counted++;
          // The grid line that the side lies on, by one of its two names.
          const { n } = puzzle;
          const vertical = side < n * (n - 1);
          const index = vertical
            ? (side % (n - 1)) + 1
            : Math.floor((side - n * (n - 1)) / n) + 1;
          const count = (vertical ? puzzle.vertical : puzzle.horizontal)[
            index - 1
          ]!;
          expect(line).toContain(lineWithCountAt(vertical, count, index));
        }
      });
    }
    expect(counted).toBeGreaterThan(0);
  });
});

describe("the rounds of a what-if", () => {
  // Two lines of the board cross the grid line between columns 2 and 3.
  const puzzle = puzzleOf(6, {
    vertical: [null, 2, null, null, null],
    horizontal: [null, null, null, 4, null],
  });
  const grid = {
    v: (r: number, c: number) => r * 5 + c,
    h: (r: number, c: number) => 30 + r * 6 + c,
  };
  const board = { lines: [grid.v(0, 1), grid.v(5, 1)], crosses: [] };
  const say = (rounds: Extract<Reason, { kind: "what-if" }>["rounds"]) =>
    LANGS.map((lang) =>
      sentenceText(
        {
          technique: "what-if",
          marks: [[grid.v(3, 1), "cross"]],
          reason: {
            kind: "what-if",
            side: grid.v(3, 1),
            assumed: "line",
            rounds,
            conflict: {
              kind: "count-exceeded",
              line: { vertical: true, index: 2 },
              count: 2,
              drawn: 3,
            },
          },
        },
        puzzle,
        board,
        MESSAGES[lang].hints,
      ).split("\n"),
    );

  it("are told as the marks are met on the board, from the top and from the left", () => {
    const [en, ja] = say([
      [
        { side: grid.h(4, 0), mark: "cross", technique: "full-cell" },
        { side: grid.v(1, 3), mark: "line", technique: "two-open-sides" },
        { side: grid.h(0, 5), mark: "cross", technique: "no-early-loop" },
      ],
    ]);
    expect(en[1]).toBe(
      "① an × in column 6 between rows 1 and 2 by “No early loop”; a line in row 2 between columns 4 and 5 by “Two open sides”; an × in column 1 between rows 5 and 6 by “Full cell”.",
    );
    expect(ja[1]).toBe(
      "① 「早すぎる輪」で×が1か所（6列目の1行目と2行目の間）、「通れる辺が2本だけ」で線が1本（2行目の4列目と5列目の間）、「線が2本のマス」で×が1か所（1列目の5行目と6行目の間）。",
    );
  });

  it("name the place of a single mark only where there is more to tell apart", () => {
    const alone = say([
      [{ side: grid.h(4, 0), mark: "cross", technique: "full-cell" }],
    ]);
    expect(alone.map((lines) => lines[1])).toEqual([
      "① an × by “Full cell”.",
      "① 「線が2本のマス」で×が1か所。",
    ]);
    // Two marks of one technique are not placed, and neither is an exact
    // count, which has its grid line.
    const [en, ja] = say([
      [
        { side: grid.h(4, 0), mark: "cross", technique: "full-cell" },
        { side: grid.h(4, 1), mark: "cross", technique: "full-cell" },
        { side: grid.v(2, 1), mark: "cross", technique: "line-count" },
      ],
    ]);
    expect(en[1]).toBe(
      "① an × by “Exact count” on the grid line with the 2 between columns 2 and 3; 2 × marks by “Full cell”.",
    );
    expect(ja[1]).toBe(
      "① 数字2の格子線（2列目と3列目の間）の「数がちょうど合う」で×が1か所、「線が2本のマス」で×が2か所。",
    );
  });

  it("name every grid line of an exact count with the marks on it", () => {
    const [en, ja] = say([
      [
        { side: grid.v(2, 1), mark: "cross", technique: "line-count" },
        { side: grid.h(3, 0), mark: "line", technique: "line-count" },
        { side: grid.h(3, 4), mark: "line", technique: "line-count" },
      ],
    ]);
    expect(en[1]).toBe(
      "① an × by “Exact count” on the grid line with the 2 between columns 2 and 3; 2 lines by “Exact count” on the grid line with the 4 between rows 4 and 5.",
    );
    expect(ja[1]).toBe(
      "① 数字2の格子線（2列目と3列目の間）の「数がちょうど合う」で×が1か所、数字4の格子線（4行目と5行目の間）の「数がちょうど合う」で線が2本。",
    );
  });

  it("go from the left within a row", () => {
    const [en, ja] = say([
      [
        { side: grid.v(2, 4), mark: "line", technique: "two-open-sides" },
        { side: grid.v(2, 0), mark: "cross", technique: "full-cell" },
      ],
    ]);
    expect(en[1]).toBe(
      "① an × in row 3 between columns 1 and 2 by “Full cell”; a line in row 3 between columns 5 and 6 by “Two open sides”.",
    );
    expect(ja[1]).toBe(
      "① 「線が2本のマス」で×が1か所（3行目の1列目と2列目の間）、「通れる辺が2本だけ」で線が1本（3行目の5列目と6列目の間）。",
    );
  });

  it("put a technique where the first of its marks is met, whatever its number", () => {
    // The sides in the rows have the lower numbers.
    const [en, ja] = say([
      [
        { side: grid.v(2, 3), mark: "line", technique: "two-open-sides" },
        { side: grid.v(4, 0), mark: "cross", technique: "full-cell" },
        { side: grid.h(0, 5), mark: "cross", technique: "full-cell" },
      ],
    ]);
    expect(en[1]).toBe(
      "① 2 × marks by “Full cell”; a line in row 3 between columns 4 and 5 by “Two open sides”.",
    );
    expect(ja[1]).toBe(
      "① 「線が2本のマス」で×が2か所、「通れる辺が2本だけ」で線が1本（3行目の4列目と5列目の間）。",
    );
  });

  it("end with the lines that are drawn already, where a count is exceeded", () => {
    const [en, ja] = say([]);
    expect(en[1]).toBe(
      "At once a rule is broken, where the picture is red: the grid line with the 2 between columns 2 and 3 would be crossed 3 times, 2 of them drawn already (they glow in the picture), which is too often.",
    );
    expect(ja[1]).toBe(
      "すると、それだけで赤いところでルールに反します。数字2の格子線（2列目と3列目の間）を、もう引いてある2回（図で光っている線）と合わせて3回横切ることになり、数字より多くなってしまいます。",
    );
  });
});

describe("the names of the techniques", () => {
  it("are there for every one, and differ", () => {
    for (const lang of LANGS) {
      const { names } = MESSAGES[lang].hints;
      expect(Object.keys(names)).toEqual(
        LADDER.map(({ technique }) => technique),
      );
      expect(new Set(Object.values(names)).size).toBe(LADDER.length);
    }
  });
});

/** The words for the hint of a technique at a place in the golden file. */
function wordsFor(
  technique: Parameters<typeof wireSteps>[0],
  at: number,
  lang: Lang,
): string[] {
  const { hint, puzzle, board } = wireSteps(technique)[at];
  const { pointer, sentence } = hintWords(
    hint,
    puzzle,
    board,
    MESSAGES[lang].hints,
  );
  return [pointer!, sentence];
}

describe("the words of a hint", () => {
  it("say full-cell", () => {
    expect(wordsFor("full-cell", 0, "en")).toEqual([
      "Look at the lit cell in row 1, column 2.",
      "The cell in row 1, column 2 has its two lines already, and the loop passes through it only once. So its open side gets an ×.",
    ]);
    expect(wordsFor("full-cell", 0, "ja")).toEqual([
      "光っているマス（1行2列）を見てください。",
      "1行2列のマスには、もう線が2本入っています。輪はどのマスも1回しか通らないので、残りの辺（1本）は×です。",
    ]);
  });

  it("say two-open-sides", () => {
    expect(wordsFor("two-open-sides", 0, "en")).toEqual([
      "Look at the lit cell in row 1, column 1.",
      "From the cell in row 1, column 1 the loop can only go two ways, because of the edge of the board. It has to take both, so both are lines.",
    ]);
    expect(wordsFor("two-open-sides", 0, "ja")).toEqual([
      "光っているマス（1行1列）を見てください。",
      "1行1列のマスには、通れる辺が2本しかありません（盤面の端がある方向へは進めません）。輪はその両方を通るので、2本とも線です。",
    ]);
  });

  it("say no-early-loop", () => {
    expect(wordsFor("no-early-loop", 0, "en")).toEqual([
      "Look at the lit chain of lines and at its two ends, in row 2, column 1 and in row 2, column 2.",
      "The lit chain of lines joins 4 cells, and its two ends are neighbours. A line between them, in row 2 between columns 1 and 2, would close a loop that misses the other 20 cells. So this side gets an ×.",
    ]);
    expect(wordsFor("no-early-loop", 0, "ja")).toEqual([
      "光っているひとつながりの線と、その両端（2行1列と2行2列のマス）を見てください。",
      "光っている線は4マスをつないでいて、その両端がとなり合っています。その間（2行目の1列目と2列目の間）に線を引くと、残りの20マスを通らないまま輪が閉じてしまいます。だから、この辺は×です。",
    ]);
  });

  it("say line-count", () => {
    expect(wordsFor("line-count", 0, "en")).toEqual([
      "Look at the grid line with the 2 between rows 4 and 5.",
      "The grid line with the 2 between rows 4 and 5 is crossed twice already, as often as its number says. So the 2 places still open on it get an ×.",
    ]);
    expect(wordsFor("line-count", 0, "ja")).toEqual([
      "数字2の格子線（4行目と5行目の間）を見てください。",
      "輪は数字2の格子線（4行目と5行目の間）を、もう数字のとおり2回横切っています。だから、この格子線の残りの場所（2か所）は×です。",
    ]);
    expect(wordsFor("line-count", 1, "en")).toEqual([
      "Look at the grid line with the 4 between columns 4 and 5.",
      "The grid line with the 4 between columns 4 and 5 is crossed twice so far and needs 2 more crossings. Exactly 2 places on it are still open, so the loop crosses at both of them.",
    ]);
    expect(wordsFor("line-count", 1, "ja")).toEqual([
      "数字4の格子線（4列目と5列目の間）を見てください。",
      "輪は数字4の格子線（4列目と5列目の間）を、いま2回横切っていて、あと2回必要です。まだ横切れる場所もちょうど2か所なので、その両方が線です。",
    ]);
  });

  it("say row-count", () => {
    expect(wordsFor("row-count", 0, "en")).toEqual([
      "Look at row 3 and the grid lines above and below it.",
      "Two lines meet in each of the 4 cells of row 3 (black cells do not count), which makes 8 line ends. The loop has to cross the grid line above twice and the one below twice, which takes 4 of these ends. The other 4 belong to lines inside the row. Each of those has two ends, so there are 2 lines. Exactly 2 places are still open there, so both are lines.",
    ]);
    expect(wordsFor("row-count", 0, "ja")).toEqual([
      "3行目と、その上下の格子線を見てください。",
      "3行目の4マス（黒マスは数えません）には線が2本ずつ入るので、線の端が全部で8個あります。輪は上の格子線を2回、下の格子線を2回横切るので、そのうち4個は外へ出る線の端です。残りの4個は行の中の線の端で、1本に2個ずつなので、線は2本です。引ける場所もちょうど2か所なので、その両方が線です。",
    ]);
    expect(wordsFor("row-count", 1, "en")).toEqual([
      "Look at column 3 and the grid lines to the left and right of it.",
      "Two lines meet in each of the 6 cells of column 3, which makes 12 line ends. The loop has to cross the grid line on the left 4 times and the one on the right 4 times, which takes 8 of these ends. The other 4 belong to lines inside the column. Each of those has two ends, so there are 2 lines. Both are drawn already, so the 2 places still open there get an ×.",
    ]);
    expect(wordsFor("row-count", 1, "ja")).toEqual([
      "3列目と、その左右の格子線を見てください。",
      "3列目の6マスには線が2本ずつ入るので、線の端が全部で12個あります。輪は左の格子線を4回、右の格子線を4回横切るので、そのうち8個は外へ出る線の端です。残りの4個は列の中の線の端で、1本に2個ずつなので、線は2本です。その2本はもう引いてあるので、列の中の残りの場所（2か所）は×です。",
    ]);
    expect(wordsFor("row-count", 2, "en")).toEqual([
      "Look at row 1 and the grid line below it.",
      "Two lines meet in each of the 4 cells of row 1, which makes 8 line ends. The loop never crosses the edge of the board above and has to cross the grid line below twice, which takes 2 of these ends. The other 6 belong to lines inside the row. Each of those has two ends, so there are 3 lines. Exactly 3 places are still open there, so all are lines.",
    ]);
    expect(wordsFor("row-count", 2, "ja")).toEqual([
      "1行目と、その下の格子線を見てください。",
      "1行目の4マスには線が2本ずつ入るので、線の端が全部で8個あります。輪は盤面の上の端を横切らず、下の格子線を2回横切るので、そのうち2個は外へ出る線の端です。残りの6個は行の中の線の端で、1本に2個ずつなので、線は3本です。引ける場所もちょうど3か所なので、その全部が線です。",
    ]);
  });

  it("say ways-through", () => {
    expect(wordsFor("ways-through", 0, "en")).toEqual([
      "Look at the lit cell in row 2, column 2, and at where its open sides lead.",
      "The cell in row 2, column 2 has three open sides. Two of them lead to the two ends of the lit chain of lines. Taking both would close a loop of 4 cells that misses the other 32. So the loop has to take the third side, which is a line.",
    ]);
    expect(wordsFor("ways-through", 0, "ja")).toEqual([
      "光っているマス（2行2列）を見てください。まだ通れる辺は、どこへつながっているでしょうか。",
      "2行2列のマスで、まだ通れる辺は3本です。そのうち2本は、光っているひとつながりの線の両端につながっています。その両方を通ると、4マスだけで輪が閉じてしまい、残りの32マスを通れません。残りの1本は必ず通るので、線です。",
    ]);
  });

  it("say two-ways-in", () => {
    expect(wordsFor("two-ways-in", 0, "en")).toEqual([
      "Look at the 6 lit cells. How can the loop get in and out?",
      "Only two sides join the 6 lit cells to the other 18. The loop has to go in through one and come out through the other, so both are lines.",
    ]);
    expect(wordsFor("two-ways-in", 0, "ja")).toEqual([
      "光っている6マスを見てください。輪はどこから出入りできるでしょうか。",
      "光っている6マスと残りの18マスをつなぐ辺は、2本しかありません。輪は片方から入って、もう片方から出るしかないので、2本とも線です。",
    ]);
  });

  it("say line-colours", () => {
    expect(wordsFor("line-colours", 0, "en")).toEqual([
      "Look at the grid line with the 2 between columns 3 and 4, and count the dark and the light cells to the right of it.",
      "The side to the right of the grid line with the 2 between columns 3 and 4 has 4 dark cells and 5 light ones (black cells do not count). Every cell has two lines, and a line between two of these cells joins a dark cell and a light one. So 1 more light cell means 2 more crossings at light cells than at dark ones: both are at light cells of this side and none at dark ones. So the place still open at a dark cell gets an ×.",
    ]);
    expect(wordsFor("line-colours", 0, "ja")).toEqual([
      "数字2の格子線（3列目と4列目の間）を見てください。その右側にある濃いマスと薄いマスを数えてみましょう。",
      "数字2の格子線（3列目と4列目の間）の右側には、濃いマスが4個、薄いマスが5個あります（黒マスは数えません）。どのマスにも線は2本入り、この中のマスどうしを結ぶ線は、濃いマスと薄いマスを1個ずつつなぎます。薄いマスが1個多いので、薄いマスから横切る回数のほうが2回多くなります。つまり、2回のうち、濃いマスからが0回、薄いマスからが2回です。だから、濃いマスから横切る残りの場所（1か所）は×です。",
    ]);
    expect(wordsFor("line-colours", 1, "en")).toEqual([
      "Look at the grid line with the 4 between rows 2 and 3, and count the dark and the light cells above it.",
      "The side above the grid line with the 4 between rows 2 and 3 has 2 dark cells and 3 light ones (black cells do not count). Every cell has two lines, and a line between two of these cells joins a dark cell and a light one. So 1 more light cell means 2 more crossings at light cells than at dark ones: 1 of the 4 is at a dark cell of this side and 3 are at light ones. At light cells 2 are drawn (they glow in the picture) and 1 is missing, and exactly 1 place is still open, so it is a line.",
    ]);
    expect(wordsFor("line-colours", 1, "ja")).toEqual([
      "数字4の格子線（2行目と3行目の間）を見てください。その上側にある濃いマスと薄いマスを数えてみましょう。",
      "数字4の格子線（2行目と3行目の間）の上側には、濃いマスが2個、薄いマスが3個あります（黒マスは数えません）。どのマスにも線は2本入り、この中のマスどうしを結ぶ線は、濃いマスと薄いマスを1個ずつつなぎます。薄いマスが1個多いので、薄いマスから横切る回数のほうが2回多くなります。つまり、4回のうち、濃いマスからが1回、薄いマスからが3回です。薄いマスからは、いま2回横切っていて（図で光っている線）、あと1回必要です。薄いマスからまだ横切れる場所もちょうど1か所なので、そこが線です。",
    ]);
  });

  it("say area-colours", () => {
    expect(wordsFor("area-colours", 0, "en")).toEqual([
      "Look at the framed area (rows 1 to 2, columns 2 to 3), and count its dark and its light cells.",
      "The framed area (rows 1 to 2, columns 2 to 3) has 2 dark cells and 2 light ones. Lines inside it join a dark cell and a light one, so as many lines leave it at dark cells as at light ones. The lines that cross its frame glow in the picture. At dark cells 1 line crosses the frame and 1 side is open, so 1 or 2 lines; at light cells 2 lines cross it and 1 side is open, so 2 or 3 lines. These numbers have to be equal, so each is 2. So the open side at a dark cell is a line, and the open side at a light cell gets an ×.",
    ]);
    expect(wordsFor("area-colours", 0, "ja")).toEqual([
      "枠で囲んだ範囲（1〜2行目の2〜3列目）を見てください。濃いマスと薄いマスを数えてみましょう。",
      "枠で囲んだ範囲（1〜2行目の2〜3列目）には、濃いマスが2個、薄いマスが2個あります。中の線は濃いマスと薄いマスをつなぐので、濃いマスから外へ出る線と薄いマスから外へ出る線は同じ本数です。枠を越えている線は、図で光っています。濃いマスからは、いま1本が枠を越えていて、未定の辺が1本なので、1本か2本です。薄いマスからは、いま2本が枠を越えていて、未定の辺が1本なので、2本か3本です。同じ本数になるのは、どちらも2本のときだけです。だから、濃いマスの未定の辺は線、薄いマスの未定の辺は×です。",
    ]);
    expect(wordsFor("area-colours", 1, "en")).toEqual([
      "Look at the framed area (8 cells), and count its dark and its light cells.",
      "The framed area (8 cells) has 4 dark cells and 4 light ones. Lines inside it join a dark cell and a light one, so as many lines leave it at dark cells as at light ones, and at least 1 of each, since the loop has to get in and out. At dark cells no line crosses the frame yet and 2 sides are open, so at most 2 lines; at light cells no line crosses it yet and 1 side is open, so at most 1 line. These numbers have to be equal, so each is 1. So the open side at a light cell is a line.",
    ]);
    expect(wordsFor("area-colours", 1, "ja")).toEqual([
      "枠で囲んだ範囲（8マス）を見てください。濃いマスと薄いマスを数えてみましょう。",
      "枠で囲んだ範囲（8マス）には、濃いマスが4個、薄いマスが4個あります。中の線は濃いマスと薄いマスをつなぐので、濃いマスから外へ出る線と薄いマスから外へ出る線は同じ本数です。輪は必ず出入りするので、どちらも1本以上です。濃いマスからは、枠を越える線がまだなく、未定の辺が2本なので、多くても2本です。薄いマスからは、枠を越える線がまだなく、未定の辺が1本なので、多くても1本です。同じ本数になるのは、どちらも1本のときだけです。だから、薄いマスの未定の辺は線です。",
    ]);
  });

  it("say what-if", () => {
    expect(wordsFor("what-if", 0, "en")).toEqual([
      "Look at the side marked “?”, in row 3 between columns 5 and 6. Suppose it had an ×, and fill in what follows: a rule is soon broken.",
      "Suppose there were an × on the side marked “?”, in row 3 between columns 5 and 6. Then the numbered marks would follow:\n① 2 lines by “Two open sides”.\nIn the end a rule is broken, where the picture is red: the loop through 6 cells would be closed and miss the other 40.\nSo the side marked “?” is a line.",
    ]);
    expect(wordsFor("what-if", 0, "ja")).toEqual([
      "「?」の辺（3行目の5列目と6列目の間）を見てください。ここが×だと仮定して、決まるところを順にうめていきます。すると、すぐにルールに反するところが出ます。",
      "「?」の辺（3行目の5列目と6列目の間）が×だと仮定します。すると、番号の順に次のように決まります。\n① 「通れる辺が2本だけ」で線が2本。\nその結果、赤いところでルールに反します。赤で示した6マスだけで輪が閉じてしまい、残りの40マスを通れません。\nだから、「?」の辺は線です。",
    ]);
    expect(wordsFor("what-if", 1, "en")).toEqual([
      "Look at the side marked “?”, in row 3 between columns 3 and 4. Suppose it had an ×, and fill in what follows: a rule is soon broken.",
      "Suppose there were an × on the side marked “?”, in row 3 between columns 3 and 4. Then the numbered marks would follow:\n① a line in column 4 between rows 3 and 4 by “Two open sides”; a line by “Exact count” on the grid line with the 4 between columns 3 and 4.\n② an × in column 5 between rows 3 and 4 by “No early loop”; an × in row 4 between columns 4 and 5 by “Full cell”.\nIn the end a rule is broken, where the picture is red: the loop would have only one way into the framed cell in row 4, column 5, and could not leave it again.\nSo the side marked “?” is a line.",
    ]);
    expect(wordsFor("what-if", 1, "ja")).toEqual([
      "「?」の辺（3行目の3列目と4列目の間）を見てください。ここが×だと仮定して、決まるところを順にうめていきます。すると、すぐにルールに反するところが出ます。",
      "「?」の辺（3行目の3列目と4列目の間）が×だと仮定します。すると、番号の順に次のように決まります。\n① 「通れる辺が2本だけ」で線が1本（4列目の3行目と4行目の間）、数字4の格子線（3列目と4列目の間）の「数がちょうど合う」で線が1本。\n② 「早すぎる輪」で×が1か所（5列目の3行目と4行目の間）、「線が2本のマス」で×が1か所（4行目の4列目と5列目の間）。\nその結果、赤いところでルールに反します。枠で囲んだ4行5列のマスは、通れる辺が1本だけになり、輪が通り抜けられません。\nだから、「?」の辺は線です。",
    ]);
    expect(wordsFor("what-if", 2, "en")).toEqual([
      "Look at the side marked “?”, in row 3 between columns 5 and 6. Suppose there were a line across it, and fill in what follows: a rule is soon broken.",
      "Suppose there were a line across the side marked “?”, in row 3 between columns 5 and 6. Then the numbered marks would follow:\n① 2 × marks by “Full cell”.\n② 2 lines by “Two open sides”.\nIn the end a rule is broken, where the picture is red: the grid line with the 4 between columns 5 and 6 would be crossed 5 times, 2 of them drawn already (they glow in the picture), which is too often.\nSo the side marked “?” gets an ×.",
    ]);
    expect(wordsFor("what-if", 2, "ja")).toEqual([
      "「?」の辺（3行目の5列目と6列目の間）を見てください。ここが線だと仮定して、決まるところを順にうめていきます。すると、すぐにルールに反するところが出ます。",
      "「?」の辺（3行目の5列目と6列目の間）が線だと仮定します。すると、番号の順に次のように決まります。\n① 「線が2本のマス」で×が2か所。\n② 「通れる辺が2本だけ」で線が2本。\nその結果、赤いところでルールに反します。数字4の格子線（5列目と6列目の間）を、もう引いてある2回（図で光っている線）と合わせて5回横切ることになり、数字より多くなってしまいます。\nだから、「?」の辺は×です。",
    ]);
    expect(wordsFor("what-if", 3, "en")).toEqual([
      "Look at the side marked “?”, in row 3 between columns 2 and 3. Suppose there were a line across it, and fill in what follows: a rule is soon broken.",
      "Suppose there were a line across the side marked “?”, in row 3 between columns 2 and 3. Then the numbered marks would follow:\n① 2 × marks by “Full cell”.\n② a line by “Exact count” on the grid line with the 2 between rows 3 and 4; a line in row 4 between columns 1 and 2 by “Two open sides”.\nIn the end a rule is broken, where the picture is red: the framed cell in row 4, column 1 would have 3 lines.\nSo the side marked “?” gets an ×.",
    ]);
    expect(wordsFor("what-if", 3, "ja")).toEqual([
      "「?」の辺（3行目の2列目と3列目の間）を見てください。ここが線だと仮定して、決まるところを順にうめていきます。すると、すぐにルールに反するところが出ます。",
      "「?」の辺（3行目の2列目と3列目の間）が線だと仮定します。すると、番号の順に次のように決まります。\n① 「線が2本のマス」で×が2か所。\n② 数字2の格子線（3行目と4行目の間）の「数がちょうど合う」で線が1本、「通れる辺が2本だけ」で線が1本（4行目の1列目と2列目の間）。\nその結果、赤いところでルールに反します。枠で囲んだ4行1列のマスに、線が3本入ってしまいます。\nだから、「?」の辺は×です。",
    ]);
  });

  it("say deep-what-if", () => {
    expect(wordsFor("deep-what-if", 0, "en")).toEqual([
      "Look at the side marked “?”, in column 5 between rows 3 and 4. Suppose there were a line across it, and fill in what follows, step by step: in the end a rule is broken.",
      "Suppose there were a line across the side marked “?”, in column 5 between rows 3 and 4. Then the numbered marks would follow:\n① an × by “No early loop”.\n② 2 lines by “Two open sides”.\n③ an × in column 3 between rows 1 and 2 by “No early loop”; an × in column 4 between rows 1 and 2 by “Full cell”.\nIn the end a rule is broken, where the picture is red: the grid line with the 4 between rows 1 and 2 would have only 2 lines across it and 1 open place, which is not enough.\nSo the side marked “?” gets an ×.",
    ]);
    expect(wordsFor("deep-what-if", 0, "ja")).toEqual([
      "「?」の辺（5列目の3行目と4行目の間）を見てください。ここが線だと仮定して、決まるところを順にうめていきます。何段階か進むと、ルールに反するところが出ます。",
      "「?」の辺（5列目の3行目と4行目の間）が線だと仮定します。すると、番号の順に次のように決まります。\n① 「早すぎる輪」で×が1か所。\n② 「通れる辺が2本だけ」で線が2本。\n③ 「早すぎる輪」で×が1か所（3列目の1行目と2行目の間）、「線が2本のマス」で×が1か所（4列目の1行目と2行目の間）。\nその結果、赤いところでルールに反します。数字4の格子線（1行目と2行目の間）は、線が2本、まだ横切れる場所が1か所だけになり、数字に足りません。\nだから、「?」の辺は×です。",
    ]);
    expect(wordsFor("deep-what-if", 1, "en")).toEqual([
      "Look at the side marked “?”, in column 1 between rows 3 and 4. Suppose it had an ×, and fill in what follows, step by step: in the end a rule is broken.",
      "Suppose there were an × on the side marked “?”, in column 1 between rows 3 and 4. Then the numbered marks would follow:\n① 2 lines by “Two open sides”.\n② an × by “Full cell”.\n③ a line by “Two open sides”.\n④ an × in row 4 between columns 2 and 3 by “Full cell”; an × by “Exact count” on the grid line with the 2 between rows 4 and 5.\nIn the end a rule is broken, where the picture is red: the loop would have only one way into the framed cell in row 4, column 3, and could not leave it again.\nSo the side marked “?” is a line.",
    ]);
    expect(wordsFor("deep-what-if", 1, "ja")).toEqual([
      "「?」の辺（1列目の3行目と4行目の間）を見てください。ここが×だと仮定して、決まるところを順にうめていきます。何段階か進むと、ルールに反するところが出ます。",
      "「?」の辺（1列目の3行目と4行目の間）が×だと仮定します。すると、番号の順に次のように決まります。\n① 「通れる辺が2本だけ」で線が2本。\n② 「線が2本のマス」で×が1か所。\n③ 「通れる辺が2本だけ」で線が1本。\n④ 「線が2本のマス」で×が1か所（4行目の2列目と3列目の間）、数字2の格子線（4行目と5行目の間）の「数がちょうど合う」で×が1か所。\nその結果、赤いところでルールに反します。枠で囲んだ4行3列のマスは、通れる辺が1本だけになり、輪が通り抜けられません。\nだから、「?」の辺は線です。",
    ]);
  });
});

describe("the words of a hint that is no step", () => {
  const say = (kind: string) => {
    const { hint, puzzle, board } = WIRE.find((w) => w.hint.kind === kind)!;
    return LANGS.map((lang) =>
      Object.values(hintWords(hint, puzzle, board, MESSAGES[lang].hints)),
    );
  };

  it("reveal a mark", () => {
    expect(say("reveal")).toEqual([
      [
        "No technique helps here",
        null,
        "None of the techniques leads on from here. This is one mark of the solution: a line in row 2 between columns 2 and 3.",
      ],
      [
        "使える手筋がありません",
        null,
        "ここからは、どの手筋を使っても先へ進めません。代わりに、解答の線を1つだけお見せします（2行目の2列目と3列目の間）。",
      ],
    ]);
  });

  it("count mistakes", () => {
    expect(say("mistakes")).toEqual([
      [
        "Mistakes",
        null,
        "1 line and 1 × on the board are wrong. Dashed rings mark them. Remove them before you go on.",
      ],
      [
        "まちがいがあります",
        null,
        "まちがっている線が1本、×が1か所あります（点線の丸で囲んであります）。先に消しておきましょう。",
      ],
    ]);
  });

  it("tell wrong lines from wrong crosses, and leave out the marks that are right", () => {
    const board = { lines: [0, 3, 7], crosses: [2, 9] };
    const hint = { kind: "mistakes", sides: [0, 7, 9] } as const;
    expect(
      LANGS.map(
        (lang) =>
          hintWords(hint, puzzleOf(4), board, MESSAGES[lang].hints).sentence,
      ),
    ).toEqual([
      "2 lines and 1 × on the board are wrong. Dashed rings mark them. Remove them before you go on.",
      "まちがっている線が2本、×が1か所あります（点線の丸で囲んであります）。先に消しておきましょう。",
    ]);
  });

  it("count one mistake, or several of both kinds", () => {
    expect(MESSAGES.en.hints.mistakes(1, 0)).toBe(
      "1 line on the board is wrong. A dashed ring marks it. Remove it before you go on.",
    );
    expect(MESSAGES.en.hints.mistakes(0, 1)).toBe(
      "1 × on the board is wrong. A dashed ring marks it. Remove it before you go on.",
    );
    expect(MESSAGES.en.hints.mistakes(2, 3)).toBe(
      "2 lines and 3 × marks on the board are wrong. Dashed rings mark them. Remove them before you go on.",
    );
    expect(MESSAGES.ja.hints.mistakes(1, 0)).toBe(
      "まちがっている線が1本あります（点線の丸で囲んであります）。先に消しておきましょう。",
    );
    expect(MESSAGES.ja.hints.mistakes(2, 3)).toBe(
      "まちがっている線が2本、×が3か所あります（点線の丸で囲んであります）。先に消しておきましょう。",
    );
  });
});

describe("what the golden file does not show", () => {
  const puzzle = puzzleOf(6, {
    black: [8],
    walls: [31],
    vertical: [0, 4, null, 2, 4],
    horizontal: [null, 4, 2, null, 6],
  });
  const say = (
    reason: Reason,
    marks = 1,
    on: { puzzle?: Puzzle; lines?: number[] } = {},
  ) =>
    LANGS.map((lang) =>
      sentenceText(
        {
          technique: "full-cell",
          marks: Array.from({ length: marks }, (_, i) => [i, "line"] as const),
          reason,
        },
        on.puzzle ?? puzzle,
        { lines: on.lines ?? [], crosses: [2] },
        MESSAGES[lang].hints,
      ),
    );
  const vertical = (index: number) => ({ vertical: true, index });
  const horizontal = (index: number) => ({ vertical: false, index });
  it("says two open sides of a full cell", () => {
    expect(say({ kind: "full-cell", cell: 14 }, 2)).toEqual([
      "The cell in row 3, column 3 has its two lines already, and the loop passes through it only once. So its 2 open sides get an ×.",
      "3行3列のマスには、もう線が2本入っています。輪はどのマスも1回しか通らないので、残りの辺（2本）は×です。",
    ]);
  });

  it("says a cell with one of its two lines", () => {
    expect(say({ kind: "two-open-sides", cell: 1 })).toEqual([
      "From the cell in row 1, column 2 the loop can only go two ways, because of the edge of the board and a wall. It has to take both, and one is a line already, so the other is a line too.",
      "1行2列のマスには、通れる辺が2本しかありません（盤面の端と壁がある方向へは進めません）。輪はその両方を通るので、まだ決まっていないほうの辺も線です。",
    ]);
  });

  it("says a cell between two black cells or crosses", () => {
    expect(say({ kind: "two-open-sides", cell: 9 }, 2)).toEqual([
      "From the cell in row 2, column 4 the loop can only go two ways, because of a black cell. It has to take both, so both are lines.",
      "2行4列のマスには、通れる辺が2本しかありません（黒マスがある方向へは進めません）。輪はその両方を通るので、2本とも線です。",
    ]);
  });

  it("says a grid line without a line yet", () => {
    expect(
      say({
        kind: "line-count",
        line: horizontal(5),
        count: 6,
        drawn: 0,
        open: 6,
        case: "needs-all",
      }),
    ).toEqual([
      "The grid line with the 6 between rows 5 and 6 has to be crossed 6 times. Exactly 6 places on it are still open, so the loop crosses at every one of them.",
      "輪は数字6の格子線（5行目と6行目の間）を6回横切ります。まだ横切れる場所もちょうど6か所なので、その全部が線です。",
    ]);
  });

  it("says a grid line that needs one place", () => {
    expect(
      say({
        kind: "line-count",
        line: horizontal(5),
        count: 6,
        drawn: 5,
        open: 1,
        case: "needs-all",
      }),
    ).toEqual([
      "The grid line with the 6 between rows 5 and 6 is crossed 5 times so far and needs 1 more crossing. Exactly 1 place on it is still open, so the loop crosses there.",
      "輪は数字6の格子線（5行目と6行目の間）を、いま5回横切っていて、あと1回必要です。まだ横切れる場所もちょうど1か所なので、そこが線です。",
    ]);
  });

  it("says a grid line with a 0", () => {
    expect(
      say({
        kind: "line-count",
        line: vertical(1),
        count: 0,
        drawn: 0,
        open: 3,
        case: "reached",
      }),
    ).toEqual([
      "The grid line with the 0 between columns 1 and 2 is never crossed. So the 3 places still open on it get an ×.",
      "輪は数字0の格子線（1列目と2列目の間）を一度も横切りません。だから、この格子線の残りの場所（3か所）は×です。",
    ]);
  });

  it("says a row that has a part of its lines", () => {
    expect(
      say({
        kind: "row-count",
        column: false,
        index: 1,
        cells: 5,
        before: 2,
        after: 4,
        joins: 2,
        drawn: 1,
        open: 1,
        case: "needs-all",
      }),
    ).toEqual([
      "Two lines meet in each of the 5 cells of row 2 (black cells do not count), which makes 10 line ends. The loop has to cross the grid line above twice and the one below 4 times, which takes 6 of these ends. The other 4 belong to lines inside the row. Each of those has two ends, so there are 2 lines. So far 1 is drawn, and 1 is missing. Exactly 1 place is still open there, so it is a line.",
      "2行目の5マス（黒マスは数えません）には線が2本ずつ入るので、線の端が全部で10個あります。輪は上の格子線を2回、下の格子線を4回横切るので、そのうち6個は外へ出る線の端です。残りの4個は行の中の線の端で、1本に2個ずつなので、線は2本です。いま1本あり、あと1本必要で、引ける場所もちょうど1か所なので、そこが線です。",
    ]);
  });

  it("says a row without a line inside", () => {
    expect(
      say({
        kind: "row-count",
        column: false,
        index: 1,
        cells: 5,
        before: 6,
        after: 4,
        joins: 0,
        drawn: 0,
        open: 2,
        case: "reached",
      }),
    ).toEqual([
      "Two lines meet in each of the 5 cells of row 2 (black cells do not count), which makes 10 line ends. The loop has to cross the grid line above 6 times and the one below 4 times, which takes 10 of these ends. None is left for a line inside the row, so the 2 places still open there get an ×.",
      "2行目の5マス（黒マスは数えません）には線が2本ずつ入るので、線の端が全部で10個あります。輪は上の格子線を6回、下の格子線を4回横切るので、そのうち10個は外へ出る線の端です。これで全部なので、行の中には線がありません。だから、行の中の残りの場所（2か所）は×です。",
    ]);
  });

  it("says a column at the frame on the right", () => {
    expect(
      say({
        kind: "row-count",
        column: true,
        index: 5,
        cells: 5,
        before: 2,
        after: "frame",
        joins: 4,
        drawn: 1,
        open: 3,
        case: "needs-all",
      }),
    ).toEqual([
      "Two lines meet in each of the 5 cells of column 6 (black cells do not count), which makes 10 line ends. The loop has to cross the grid line on the left twice and never crosses the edge of the board on the right, which takes 2 of these ends. The other 8 belong to lines inside the column. Each of those has two ends, so there are 4 lines. So far 1 is drawn, and 3 are missing. Exactly 3 places are still open there, so all are lines.",
      "6列目の5マス（黒マスは数えません）には線が2本ずつ入るので、線の端が全部で10個あります。輪は左の格子線を2回横切り、盤面の右の端は横切らないので、そのうち2個は外へ出る線の端です。残りの8個は列の中の線の端で、1本に2個ずつなので、線は4本です。いま1本あり、あと3本必要で、引ける場所もちょうど3か所なので、その全部が線です。",
    ]);
  });

  it("says a row below a grid line with a 0", () => {
    expect(
      say({
        kind: "row-count",
        column: false,
        index: 1,
        cells: 5,
        before: 0,
        after: 4,
        joins: 3,
        drawn: 3,
        open: 1,
        case: "reached",
      }),
    ).toEqual([
      "Two lines meet in each of the 5 cells of row 2 (black cells do not count), which makes 10 line ends. The loop never crosses the grid line above and has to cross the grid line below 4 times, which takes 4 of these ends. The other 6 belong to lines inside the row. Each of those has two ends, so there are 3 lines. All are drawn already, so the place still open there gets an ×.",
      "2行目の5マス（黒マスは数えません）には線が2本ずつ入るので、線の端が全部で10個あります。輪は上の格子線を横切らず、下の格子線を4回横切るので、そのうち4個は外へ出る線の端です。残りの6個は行の中の線の端で、1本に2個ずつなので、線は3本です。その3本はもう引いてあるので、行の中の残りの場所（1か所）は×です。",
    ]);
  });

  it("says a row whose only line is drawn", () => {
    expect(
      say({
        kind: "row-count",
        column: false,
        index: 1,
        cells: 5,
        before: 4,
        after: 4,
        joins: 1,
        drawn: 1,
        open: 2,
        case: "reached",
      }),
    ).toEqual([
      "Two lines meet in each of the 5 cells of row 2 (black cells do not count), which makes 10 line ends. The loop has to cross the grid line above 4 times and the one below 4 times, which takes 8 of these ends. The other 2 belong to lines inside the row. Each of those has two ends, so there is 1 line. It is drawn already, so the 2 places still open there get an ×.",
      "2行目の5マス（黒マスは数えません）には線が2本ずつ入るので、線の端が全部で10個あります。輪は上の格子線を4回、下の格子線を4回横切るので、そのうち8個は外へ出る線の端です。残りの2個は行の中の線の端で、1本に2個ずつなので、線は1本です。その1本はもう引いてあるので、行の中の残りの場所（2か所）は×です。",
    ]);
  });

  it("says nothing of black cells in a row that has none", () => {
    expect(
      say({
        kind: "row-count",
        column: false,
        index: 2,
        cells: 6,
        before: 4,
        after: 2,
        joins: 3,
        drawn: 0,
        open: 3,
        case: "needs-all",
      }),
    ).toEqual([
      "Two lines meet in each of the 6 cells of row 3, which makes 12 line ends. The loop has to cross the grid line above 4 times and the one below twice, which takes 6 of these ends. The other 6 belong to lines inside the row. Each of those has two ends, so there are 3 lines. Exactly 3 places are still open there, so all are lines.",
      "3行目の6マスには線が2本ずつ入るので、線の端が全部で12個あります。輪は上の格子線を4回、下の格子線を2回横切るので、そのうち6個は外へ出る線の端です。残りの6個は行の中の線の端で、1本に2個ずつなので、線は3本です。引ける場所もちょうど3か所なので、その全部が線です。",
    ]);
  });

  it("says a part with a line into it", () => {
    expect(say({ kind: "two-ways-in", sides: [1, 2], part: [0, 1] })).toEqual([
      "Only two sides join the 2 lit cells to the other 33. The loop has to go in through one and come out through the other, and one is a line already, so the other is a line too.",
      "光っている2マスと残りの33マスをつなぐ辺は、2本しかありません。輪は片方から入って、もう片方から出るしかないので、まだ決まっていないほうの辺も線です。",
    ]);
  });

  it("says as many dark cells as light ones, and a missing line", () => {
    expect(
      say({
        kind: "line-colours",
        line: vertical(4),
        count: 2,
        half: "after",
        dark: 6,
        light: 6,
        colour: "light",
        need: 1,
        drawn: 0,
        open: 1,
        case: "needs-all",
      }),
    ).toEqual([
      "The side to the right of the grid line with the 2 between columns 4 and 5 has 6 dark cells and 6 light ones. Every cell has two lines, and a line between two of these cells joins a dark cell and a light one. So with as many dark cells as light ones, the crossings are shared evenly: 1 of the 2 is at a dark cell of this side and 1 is at a light one. At light cells exactly 1 place is still open, so it is a line.",
      "数字2の格子線（4列目と5列目の間）の右側には、濃いマスが6個、薄いマスが6個あります。どのマスにも線は2本入り、この中のマスどうしを結ぶ線は、濃いマスと薄いマスを1個ずつつなぎます。濃いマスと薄いマスが同じ数なので、濃いマスから横切る回数と、薄いマスから横切る回数も同じです。つまり、2回のうち、濃いマスからが1回、薄いマスからが1回です。薄いマスからまだ横切れる場所もちょうど1か所なので、そこが線です。",
    ]);
  });

  it("says as many dark cells as light ones, and no line missing", () => {
    expect(
      say({
        kind: "line-colours",
        line: vertical(4),
        count: 2,
        half: "after",
        dark: 6,
        light: 6,
        colour: "light",
        need: 1,
        drawn: 1,
        open: 3,
        case: "reached",
      }),
    ).toEqual([
      "The side to the right of the grid line with the 2 between columns 4 and 5 has 6 dark cells and 6 light ones. Every cell has two lines, and a line between two of these cells joins a dark cell and a light one. So with as many dark cells as light ones, the crossings are shared evenly: 1 of the 2 is at a dark cell of this side and 1 is at a light one. The one at a light cell is drawn already (it glows in the picture), so the 3 places still open at light cells get an ×.",
      "数字2の格子線（4列目と5列目の間）の右側には、濃いマスが6個、薄いマスが6個あります。どのマスにも線は2本入り、この中のマスどうしを結ぶ線は、濃いマスと薄いマスを1個ずつつなぎます。濃いマスと薄いマスが同じ数なので、濃いマスから横切る回数と、薄いマスから横切る回数も同じです。つまり、2回のうち、濃いマスからが1回、薄いマスからが1回です。薄いマスからの1回（図で光っている線）はもう引いてあるので、薄いマスから横切る残りの場所（3か所）は×です。",
    ]);
  });

  it("says a grid line with all its crossings at one colour", () => {
    // Left of the 4 the loop runs in two pieces, round one black cell each.
    const twoBlack = puzzleOf(8, {
      black: [17, 49],
      vertical: [null, 4, null, null, null, null, null],
    });
    expect(
      say(
        {
          kind: "line-colours",
          line: vertical(2),
          count: 4,
          half: "before",
          dark: 8,
          light: 6,
          colour: "light",
          need: 0,
          drawn: 0,
          open: 2,
          case: "reached",
        },
        2,
        { puzzle: twoBlack },
      ),
    ).toEqual([
      "The side to the left of the grid line with the 4 between columns 2 and 3 has 8 dark cells and 6 light ones (black cells do not count). Every cell has two lines, and a line between two of these cells joins a dark cell and a light one. So 2 more dark cells mean 4 more crossings at dark cells than at light ones: all 4 are at dark cells of this side and none at light ones. So the 2 places still open at light cells get an ×.",
      "数字4の格子線（2列目と3列目の間）の左側には、濃いマスが8個、薄いマスが6個あります（黒マスは数えません）。どのマスにも線は2本入り、この中のマスどうしを結ぶ線は、濃いマスと薄いマスを1個ずつつなぎます。濃いマスが2個多いので、濃いマスから横切る回数のほうが4回多くなります。つまり、4回のうち、濃いマスからが4回、薄いマスからが0回です。だから、薄いマスから横切る残りの場所（2か所）は×です。",
    ]);
  });

  it("says an area with two more dark cells", () => {
    expect(
      say({
        kind: "area-colours",
        area: { rectangle: { top: 0, left: 0, bottom: 2, right: 2 } },
        dark: 5,
        light: 3,
        at_dark: { need: 4, drawn: 1, open: 3, case: "needs-all" },
        at_light: { need: 0, drawn: 0, open: 2, case: "reached" },
      }),
    ).toEqual([
      "The framed area (rows 1 to 3, columns 1 to 3) has 5 dark cells and 3 light ones (black cells do not count). Lines inside it join a dark cell and a light one, so 4 more lines leave it at dark cells than at light ones. The line that crosses its frame glows in the picture. At dark cells 1 line crosses the frame and 3 sides are open, so 1 to 4 lines; at light cells no line crosses it yet and 2 sides are open, so at most 2 lines. With 4 more at dark cells, that leaves only one way: 4 lines at dark cells and none at light ones. So the 3 open sides at dark cells are lines, and the 2 open sides at light cells get an ×.",
      "枠で囲んだ範囲（1〜3行目の1〜3列目）には、濃いマスが5個、薄いマスが3個あります（黒マスは数えません）。中の線は濃いマスと薄いマスをつなぐので、外へ出る線は、濃いマスからのほうが4本多くなります。枠を越えている線は、図で光っています。濃いマスからは、いま1本が枠を越えていて、未定の辺が3本なので、1〜4本です。薄いマスからは、枠を越える線がまだなく、未定の辺が2本なので、多くても2本です。濃いマスからのほうが4本多くなるのは、濃いマスからが4本、薄いマスからが0本のときだけです。だから、濃いマスの未定の辺は線、薄いマスの未定の辺は×です。",
    ]);
  });

  it("says an area with two more light cells, and no line at the dark ones", () => {
    expect(
      say({
        kind: "area-colours",
        area: { rectangle: { top: 0, left: 0, bottom: 2, right: 2 } },
        dark: 3,
        light: 5,
        at_dark: { need: 0, drawn: 0, open: 2, case: "reached" },
        at_light: { need: 4, drawn: 1, open: 3, case: "needs-all" },
      }),
    ).toEqual([
      "The framed area (rows 1 to 3, columns 1 to 3) has 3 dark cells and 5 light ones (black cells do not count). Lines inside it join a dark cell and a light one, so 4 more lines leave it at light cells than at dark ones. The line that crosses its frame glows in the picture. At dark cells no line crosses the frame yet and 2 sides are open, so at most 2 lines; at light cells 1 line crosses it and 3 sides are open, so 1 to 4 lines. With 4 more at light cells, that leaves only one way: no line at dark cells and 4 at light ones. So the 2 open sides at dark cells get an ×, and the 3 open sides at light cells are lines.",
      "枠で囲んだ範囲（1〜3行目の1〜3列目）には、濃いマスが3個、薄いマスが5個あります（黒マスは数えません）。中の線は濃いマスと薄いマスをつなぐので、外へ出る線は、薄いマスからのほうが4本多くなります。枠を越えている線は、図で光っています。濃いマスからは、枠を越える線がまだなく、未定の辺が2本なので、多くても2本です。薄いマスからは、いま1本が枠を越えていて、未定の辺が3本なので、1〜4本です。薄いマスからのほうが4本多くなるのは、濃いマスからが0本、薄いマスからが4本のときだけです。だから、濃いマスの未定の辺は×、薄いマスの未定の辺は線です。",
    ]);
  });

  it("says a row as an area", () => {
    expect(
      say({
        kind: "area-colours",
        area: { rectangle: { top: 1, left: 0, bottom: 1, right: 5 } },
        dark: 2,
        light: 3,
        at_dark: { need: 1, drawn: 1, open: 0, case: null },
        at_light: { need: 3, drawn: 1, open: 2, case: "needs-all" },
      }),
    ).toEqual([
      "The framed area (row 2, columns 1 to 6) has 2 dark cells and 3 light ones (black cells do not count). Lines inside it join a dark cell and a light one, so 2 more lines leave it at light cells than at dark ones. The lines that cross its frame glow in the picture. At dark cells 1 line crosses the frame and no side is open; at light cells 1 line crosses it and 2 sides are open, so 1 to 3 lines. With 2 more at light cells, that leaves only one way: 1 line at dark cells and 3 at light ones. So the 2 open sides at light cells are lines.",
      "枠で囲んだ範囲（2行目の1〜6列目）には、濃いマスが2個、薄いマスが3個あります（黒マスは数えません）。中の線は濃いマスと薄いマスをつなぐので、外へ出る線は、薄いマスからのほうが2本多くなります。枠を越えている線は、図で光っています。濃いマスからは、1本が枠を越えていて、未定の辺はありません。薄いマスからは、いま1本が枠を越えていて、未定の辺が2本なので、1〜3本です。薄いマスからのほうが2本多くなるのは、濃いマスからが1本、薄いマスからが3本のときだけです。だから、薄いマスの未定の辺は線です。",
    ]);
  });

  it("says an area with one more dark cell and no line yet, which light cells need not have", () => {
    expect(
      say({
        kind: "area-colours",
        area: { rectangle: { top: 3, left: 3, bottom: 5, right: 5 } },
        dark: 5,
        light: 4,
        at_dark: { need: 2, drawn: 0, open: 2, case: "needs-all" },
        at_light: { need: 0, drawn: 0, open: 1, case: "reached" },
      }),
    ).toEqual([
      "The framed area (rows 4 to 6, columns 4 to 6) has 5 dark cells and 4 light ones. Lines inside it join a dark cell and a light one, so 2 more lines leave it at dark cells than at light ones. At dark cells no line crosses the frame yet and 2 sides are open, so at most 2 lines; at light cells no line crosses it yet and 1 side is open, so at most 1 line. With 2 more at dark cells, that leaves only one way: 2 lines at dark cells and none at light ones. So the 2 open sides at dark cells are lines, and the open side at a light cell gets an ×.",
      "枠で囲んだ範囲（4〜6行目の4〜6列目）には、濃いマスが5個、薄いマスが4個あります。中の線は濃いマスと薄いマスをつなぐので、外へ出る線は、濃いマスからのほうが2本多くなります。濃いマスからは、枠を越える線がまだなく、未定の辺が2本なので、多くても2本です。薄いマスからは、枠を越える線がまだなく、未定の辺が1本なので、多くても1本です。濃いマスからのほうが2本多くなるのは、濃いマスからが2本、薄いマスからが0本のときだけです。だから、濃いマスの未定の辺は線、薄いマスの未定の辺は×です。",
    ]);
  });

  it("says nothing of black cells for an area that has none", () => {
    // A block beside the black cell, and a part in steps on its other side.
    expect(
      say({
        kind: "area-colours",
        area: { rectangle: { top: 0, left: 0, bottom: 1, right: 1 } },
        dark: 2,
        light: 2,
        at_dark: { need: 1, drawn: 0, open: 1, case: "needs-all" },
        at_light: { need: 1, drawn: 0, open: 2, case: null },
      }),
    ).toEqual([
      "The framed area (rows 1 to 2, columns 1 to 2) has 2 dark cells and 2 light ones. Lines inside it join a dark cell and a light one, so as many lines leave it at dark cells as at light ones, and at least 1 of each, since the loop has to get in and out. At dark cells no line crosses the frame yet and 1 side is open, so at most 1 line; at light cells no line crosses it yet and 2 sides are open, so at most 2 lines. These numbers have to be equal, so each is 1. So the open side at a dark cell is a line.",
      "枠で囲んだ範囲（1〜2行目の1〜2列目）には、濃いマスが2個、薄いマスが2個あります。中の線は濃いマスと薄いマスをつなぐので、濃いマスから外へ出る線と薄いマスから外へ出る線は同じ本数です。輪は必ず出入りするので、どちらも1本以上です。濃いマスからは、枠を越える線がまだなく、未定の辺が1本なので、多くても1本です。薄いマスからは、枠を越える線がまだなく、未定の辺が2本なので、多くても2本です。同じ本数になるのは、どちらも1本のときだけです。だから、濃いマスの未定の辺は線です。",
    ]);
    expect(
      say({
        kind: "area-colours",
        area: { cells: [4, 5, 9, 10] },
        dark: 2,
        light: 2,
        at_dark: { need: 2, drawn: 1, open: 1, case: "needs-all" },
        at_light: { need: 2, drawn: 2, open: 0, case: null },
      }),
    ).toEqual([
      "The framed area (4 cells) has 2 dark cells and 2 light ones. Lines inside it join a dark cell and a light one, so as many lines leave it at dark cells as at light ones. The lines that cross its frame glow in the picture. At dark cells 1 line crosses the frame and 1 side is open, so 1 or 2 lines; at light cells 2 lines cross it and no side is open. These numbers have to be equal, so each is 2. So the open side at a dark cell is a line.",
      "枠で囲んだ範囲（4マス）には、濃いマスが2個、薄いマスが2個あります。中の線は濃いマスと薄いマスをつなぐので、濃いマスから外へ出る線と薄いマスから外へ出る線は同じ本数です。枠を越えている線は、図で光っています。濃いマスからは、いま1本が枠を越えていて、未定の辺が1本なので、1本か2本です。薄いマスからは、2本が枠を越えていて、未定の辺はありません。同じ本数になるのは、どちらも2本のときだけです。だから、濃いマスの未定の辺は線です。",
    ]);
  });

  it("says one cell of a colour as one", () => {
    const [area] = say({
      kind: "area-colours",
      area: { cells: [4, 5, 11] },
      dark: 2,
      light: 1,
      at_dark: { need: 2, drawn: 1, open: 1, case: "needs-all" },
      at_light: { need: 0, drawn: 0, open: 1, case: "reached" },
    });
    expect(area).toContain(
      "The framed area (3 cells) has 2 dark cells and 1 light one. ",
    );
    const [half] = say({
      kind: "line-colours",
      line: horizontal(1),
      count: 2,
      half: "before",
      dark: 1,
      light: 2,
      colour: "dark",
      need: 0,
      drawn: 0,
      open: 1,
      case: "reached",
    });
    expect(half).toContain(
      " has 1 dark cell and 2 light ones. Every cell has two lines, and a line between two of these cells joins a dark cell and a light one. So 1 more light cell means 2 more crossings at light cells than at dark ones: both are at light cells of this side and none at dark ones. ",
    );
  });

  it.each([
    [
      0,
      2,
      "At dark cells no line crosses the frame and no side is open; at light cells no line crosses it yet and 2 sides are open, so at most 2 lines.",
      "濃いマスからは、枠を越える線も未定の辺もありません。薄いマスからは、枠を越える線がまだなく、未定の辺が2本なので、多くても2本です。",
    ],
    [
      1,
      0,
      "At dark cells no line crosses the frame yet and 1 side is open, so at most 1 line; at light cells no line crosses it and no side is open.",
      "濃いマスからは、枠を越える線がまだなく、未定の辺が1本なので、多くても1本です。薄いマスからは、枠を越える線も未定の辺もありません。",
    ],
  ])(
    "says an area with no line yet, and %i and %i sides",
    (dark, light, en, ja) => {
      const at = (open: number) => ({ need: open, drawn: 0, open, case: null });
      const reason = {
        kind: "area-colours",
        area: { rectangle: { top: 0, left: 0, bottom: 1, right: 1 } },
        dark: 2,
        light: 2,
        at_dark: at(dark),
        at_light: at(light),
      } as const;
      const said = say(reason);
      expect(said[0]).toContain(en);
      expect(said[1]).toContain(ja);
      for (const text of said) {
        expect(numbersIn(text)).toEqual(
          expect.arrayContaining(countsOf(reason)),
        );
      }
    },
  );

  it.each([
    [
      1,
      2,
      "have only 1 line across it and 2 open places,",
      "線が1本、まだ横切れる場所が2か所だけになり、",
    ],
    [
      2,
      0,
      "have only 2 lines across it and no open place left,",
      "線が2本だけで、横切れる場所がもう残っておらず、",
    ],
    [
      0,
      1,
      "have no line across it and only 1 open place,",
      "線がまだなく、横切れる場所も1か所だけになり、",
    ],
    [
      0,
      0,
      "have no line across it and no open place left,",
      "線がないまま、横切れる場所がもう残っておらず、",
    ],
  ])(
    "says a grid line with %i lines and %i places, which are too few",
    (drawn, open, en, ja) => {
      const reason = {
        kind: "what-if",
        side: 3,
        assumed: "cross",
        rounds: [],
        conflict: {
          kind: "count-out-of-reach",
          line: horizontal(5),
          count: 6,
          drawn,
          open,
        },
      } as const;
      const said = say(reason);
      expect(said).toEqual([
        `Suppose there were an × on the side marked “?”, in row 1 between columns 4 and 5.\nAt once a rule is broken, where the picture is red: the grid line with the 6 between rows 5 and 6 would ${en} which is not enough.\nSo the side marked “?” is a line.`,
        `「?」の辺（1行目の4列目と5列目の間）が×だと仮定します。\nすると、それだけで赤いところでルールに反します。数字6の格子線（5行目と6行目の間）は、${ja}数字に足りません。\nだから、「?」の辺は線です。`,
      ]);
      for (const text of said) {
        expect(numbersIn(text)).toEqual(
          expect.arrayContaining(countsOf(reason)),
        );
      }
    },
  );

  it.each([
    [
      "no line",
      [],
      [13, 18],
      "2 lines by",
      "線が2本",
      "crossed 3 times, which is too often",
      "を、3回横切る",
    ],
    [
      "one line",
      [28],
      [13],
      "a line by",
      "線が1本",
      "crossed 3 times, 1 of them drawn already (it glows in the picture), which is too often",
      "を、もう引いてある1回（図で光っている線）と合わせて3回横切る",
    ],
  ])(
    "says a count that is exceeded with %s on the board",
    (_, lines, follow, ...parts) => {
      const [gainEn, gainJa, en, ja] = parts;
      const reason: Reason = {
        kind: "what-if",
        side: 3,
        assumed: "line",
        rounds: [
          follow.map((side) => ({
            side,
            mark: "line",
            technique: "two-open-sides",
          })),
        ],
        conflict: {
          kind: "count-exceeded",
          line: vertical(4),
          count: 2,
          drawn: 3,
        },
      };
      expect(say(reason, 1, { lines })).toEqual([
        `Suppose there were a line across the side marked “?”, in row 1 between columns 4 and 5. Then the numbered marks would follow:\n① ${gainEn} “Two open sides”.\nIn the end a rule is broken, where the picture is red: the grid line with the 2 between columns 4 and 5 would be ${en}.\nSo the side marked “?” gets an ×.`,
        `「?」の辺（1行目の4列目と5列目の間）が線だと仮定します。すると、番号の順に次のように決まります。\n① 「通れる辺が2本だけ」で${gainJa}。\nその結果、赤いところでルールに反します。数字2の格子線（4列目と5列目の間）${ja}ことになり、数字より多くなってしまいます。\nだから、「?」の辺は×です。`,
      ]);
    },
  );

  it("says an assumption that breaks a rule at once", () => {
    expect(
      say({
        kind: "what-if",
        side: 3,
        assumed: "line",
        rounds: [],
        conflict: { kind: "too-few-sides", cell: 5, left: 0 },
      }),
    ).toEqual([
      "Suppose there were a line across the side marked “?”, in row 1 between columns 4 and 5.\nAt once a rule is broken, where the picture is red: the loop would have no way into the framed cell in row 1, column 6.\nSo the side marked “?” gets an ×.",
      "「?」の辺（1行目の4列目と5列目の間）が線だと仮定します。\nすると、それだけで赤いところでルールに反します。枠で囲んだ1行6列のマスは、通れる辺がなくなります。\nだから、「?」の辺は×です。",
    ]);
  });
});
