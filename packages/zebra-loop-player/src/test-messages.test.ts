// @vitest-environment happy-dom
import { describe, expect, it } from "vitest";
import {
  KEYS,
  fixedIn,
  keysIn,
  keysMissing,
  keysShown,
  markedMessages,
  namesIn,
  sayerOf,
  textsIn,
} from "./test-messages";

describe("the marked messages", () => {
  const { solved, undo, redo, speech, hints } = markedMessages;

  it("have a key for every text, each with one who says it", () => {
    expect(new Set(KEYS).size).toBe(KEYS.length);
    expect(KEYS).toEqual(
      expect.arrayContaining([
        "solved",
        "speech.dirs.N",
        "hints.names.what-if",
      ]),
    );
    expect(KEYS).toContain("hints.lessons.line-count.2");
    expect(["solved", "speech.help", "speech.and"].map(sayerOf)).toEqual([
      "components",
      "components",
      "speech",
    ]);
    expect(["hints.splitLesson", "hints.solved"].map(sayerOf)).toEqual([
      "components",
      "hints",
    ]);
    expect(keysMissing("hints", KEYS)).toEqual([]);
    expect(keysMissing("speech", [])).toContain("speech.lineDrawn");
  });

  it("tell their words from others, also with a name inside", () => {
    const drawn = speech.lineDrawn(speech.dirs.E);
    expect(keysIn(drawn)).toEqual(["speech.lineDrawn", "speech.dirs.E"]);
    expect(fixedIn(`${solved}${drawn}`)).toEqual([]);
    expect(fixedIn(`${solved} So ${drawn}`)).toEqual([" So "]);
    expect(fixedIn("Solved!")).toEqual(["Solved!"]);
  });

  it("tell what the code puts before or after them, but for one space", () => {
    expect(fixedIn(`${solved}:`)).toEqual([":"]);
    expect(fixedIn(`→ ${solved} 2/4`)).toEqual(["→ ", " 2/4"]);
    expect(fixedIn(` ${solved} `)).toEqual([]);
    expect(fixedIn(`${solved}  `)).toEqual(["  "]);
  });

  it.each(["", " ", "12", "2/", "2/4", "6×6", "×", "?", "●", "○"])(
    "leave %j alone, which the player shows by itself",
    (sign) => expect(fixedIn(sign)).toEqual([]),
  );

  it.each([",", " · ", "/", "(", "12:", "××", "4 / 4", "…"])(
    "tell %j where it stands alone",
    (sign) => expect(fixedIn(sign)).toEqual([sign.trim()]),
  );

  it("tell what the code puts between two of them, also inside of a third", () => {
    const { N, E } = speech.dirs;
    expect(fixedIn(`${solved} ${undo}`)).toEqual([" "]);
    expect(fixedIn(`${undo}, ${redo}`)).toEqual([", "]);
    expect(fixedIn(speech.lineDrawn(N + speech.and + E))).toEqual([]);
    expect(fixedIn(speech.lineDrawn(`${N} & ${E}`))).toContain(" & ");
    // The one that stands in the code.
    expect(fixedIn(`${undo} / ${redo}`)).toEqual([]);
    expect(fixedIn(`${redo} / ${undo}`)).toEqual([" / "]);
  });

  it("are no messages any more with another first letter", () => {
    for (const other of [
      solved[0].toUpperCase() + solved.slice(1),
      solved[0].toLowerCase() + solved.slice(1),
      solved.slice(1),
    ]) {
      expect(fixedIn(other)).toEqual([other]);
      expect(keysIn(other)).toEqual([]);
    }
    // A sentence of the host may begin with a name.
    const { splitLead } = markedMessages;
    expect(fixedIn(splitLead(hints.lineBetweenRows(1)))).toEqual([]);
  });

  it("show a name that is no message, and let the codes of a hint be", () => {
    expect(fixedIn(speech.lineDrawn("right"))).toEqual(["right"]);
    expect(fixedIn(hints.pointers.half("a line", "above"))).toEqual(["a line"]);
    const line = hints.lineBetweenRows(1);
    expect(fixedIn(hints.pointers.half(line, "above"))).toEqual([]);
  });
});

describe("what a part of the page shows", () => {
  const partOf = (html: string) => {
    const part = document.createElement("div");
    // `[a]` stands for a text with the key `a`.
    part.innerHTML = html.replace(/\[(\w)\]/g, "ǅ⟦$1¦Text⟧");
    return part;
  };

  it("has the texts of its attributes, but not what only keeps its room", () => {
    const part = partOf(
      '<p title="[a]">[b]</p><p aria-hidden="true">[c]</p>' +
        '<div class="invisible"><button aria-label="[d]">x</button></div>',
    );
    expect(keysShown(part)).toEqual(["b", "a"]);
    expect(textsIn(part).flatMap(fixedIn)).toEqual(["x"]);
  });

  it("has what is hidden only where it describes something", () => {
    const part = partOf(
      '<p hidden>[a]</p><p class="hidden">[b]</p><p hidden id="i">[c]</p>' +
        '<p hidden id="j">[d]</p><button aria-describedby="i">[e]</button>',
    );
    expect(keysShown(part)).toEqual(["c", "e"]);
  });

  it("has a text in one piece, and what stands between two elements as another", () => {
    const part = partOf("<b>[a]</b>, <b>[b]</b> · <b>[c]</b>");
    expect(textsIn(part).flatMap(fixedIn)).toEqual([",", "·"]);
    // A space there may be from the code.
    const spaced = partOf("<b>[a]</b> <b>[b]</b>");
    expect(textsIn(spaced).flatMap(fixedIn)).toEqual([]);
    part.innerHTML = "<b>ǅ⟦a¦One</b>, <b>two</b> and⟧<b> three</b>";
    expect(textsIn(part).flatMap(fixedIn)).toEqual(["three"]);
    const [one, two] = [partOf("[a]"), partOf("[b]")];
    // As a component that has them in one line leaves them.
    one.append(" / ", ...two.childNodes);
    expect(textsIn(one).flatMap(fixedIn)).toEqual([" / "]);
  });

  it("has a name for all that needs one, or none", () => {
    const part = partOf(
      '<h2 id="i">[a]</h2><nav aria-labelledby="i"></nav>' +
        '<svg aria-label="[b]"></svg><svg aria-label="4×4"></svg>' +
        '<svg aria-hidden="true"></svg><button>[c]</button>' +
        '<label for="j">[d]</label><input id="j"><label>[e]<input></label>' +
        '<h5></h5><a><span aria-hidden="true">[f]</span></a>' +
        '<nav aria-labelledby="k"></nav>' +
        '<p id="k"><b aria-hidden="true">[g]</b></p>' +
        '<section data-slot="hint"></section><button aria-label="">[h]</button>',
    );
    expect(namesIn(part).map(({ key }) => key)).toEqual([
      "a",
      "a",
      "b",
      undefined,
      "c",
      "d",
      "e",
      undefined,
      undefined,
      undefined,
      undefined,
      undefined,
    ]);
  });
});
