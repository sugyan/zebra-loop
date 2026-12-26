// @vitest-environment happy-dom
import { StrictMode, act, type ReactNode } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, describe, expect, it, onTestFinished, vi } from "vitest";
import { black8, tutorial6 } from "../fixtures";
import { LADDER, type Technique } from "../engine/hint";
import { EXAMPLES } from "../hints/examples";
import { HINT_TEXTS } from "../hints/texts";
import { sentenceText } from "../hints/words";
import { TEXTS, type Lang } from "../i18n";
import { DIFFICULTIES } from "../types";
import { HowToPlayModal, type HowToPlayModalProps } from "./HowToPlayModal";

// Lets React know that the updates below are wrapped in act().
(
  globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }
).IS_REACT_ACT_ENVIRONMENT = true;

let container: HTMLDivElement;
let root: Root;

function render(node: ReactNode) {
  container = document.createElement("div");
  document.body.appendChild(container);
  root = createRoot(container);
  act(() => root.render(node));
}

afterEach(() => {
  act(() => root.unmount());
  container.remove();
});

const dialog = () => container.querySelector("dialog")!;
const button = (name: string) =>
  [...container.querySelectorAll("button")].find(
    (b) => (b.getAttribute("aria-label") ?? b.textContent) === name,
  )!;

/** Makes the window as large, and the main pointer as coarse, as a test wants. */
function pretend({ wide = true, coarse = false }) {
  const matchMedia = vi
    .spyOn(window, "matchMedia")
    .mockImplementation((query) => {
      const matches = query.includes("coarse") ? coarse : wide;
      return Object.assign(new EventTarget(), {
        matches,
      }) as unknown as MediaQueryList;
    });
  onTestFinished(() => matchMedia.mockRestore());
}

/**
 * Presses the pointer on one element and lets go on another. The browser sends
 * the click to what holds them both.
 */
function press(down: Element, up: Element) {
  down.dispatchEvent(new PointerEvent("pointerdown", { bubbles: true }));
  up.dispatchEvent(new PointerEvent("pointerup", { bubbles: true }));
  const target = down === up ? down : dialog();
  target.dispatchEvent(new MouseEvent("click", { bubbles: true }));
}

describe.each<Lang>(["en", "ja"])("the window in %s", (lang) => {
  const texts = TEXTS[lang];

  it("has a section for the rules, one for the controls and one for the techniques, with all their texts", () => {
    render(<HowToPlayModal lang={lang} onClose={() => {}} />);
    expect(dialog().lang).toBe(lang);
    const titles = [...container.querySelectorAll("section > h3")].map(
      (title) => title.textContent,
    );
    const {
      techniquesTitle,
      techniquesIntro,
      techniquesPictures,
      lessons,
      splitLesson,
    } = HINT_TEXTS[lang];
    expect(titles).toEqual([
      texts.rules.title,
      texts.controls.title,
      techniquesTitle,
    ]);
    for (const text of [
      ...Object.values(texts.rules),
      ...Object.values(texts.controls),
      techniquesIntro,
      techniquesPictures,
      ...Object.values(lessons).flat(),
      splitLesson,
    ]) {
      expect(container.textContent).toContain(text);
    }
  });

  it("calls the controls by the names that they have in the player", () => {
    render(<HowToPlayModal lang={lang} onClose={() => {}} />);
    const names = [...container.querySelectorAll("dt")].map(
      (name) => name.textContent,
    );
    expect(names).toEqual(
      expect.arrayContaining([
        `${texts.undo} / ${texts.redo}`,
        texts.reset,
        texts.check,
        texts.hint,
      ]),
    );
    expect(texts.controls.autoCrossText).toContain(texts.autoCrosses);
    // What the small number on them means.
    const { hintText } = texts.controls;
    expect(hintText).toMatch(/The small number|小さな数字/);
  });

  it("has contents that lead to its sections and give them the focus", () => {
    render(<HowToPlayModal lang={lang} onClose={() => {}} />);
    const contents = container.querySelector("nav")!;
    expect(contents.getAttribute("aria-label")).toBe(texts.contents);
    // They come first in what scrolls, which they stay on top of.
    expect(contents.parentElement!.getAttribute("role")).toBe("region");
    expect(contents.previousElementSibling).toBeNull();
    const titles = [...container.querySelectorAll("section > h3")];
    const links = [...contents.querySelectorAll("a")];
    expect(links.map((link) => link.textContent)).toEqual(
      titles.map((title) => title.textContent),
    );
    links.forEach((link, i) => {
      expect(link.getAttribute("href")).toBe(`#${titles[i].id}`);
      const click = new MouseEvent("click", {
        bubbles: true,
        cancelable: true,
      });
      act(() => link.dispatchEvent(click));
      // The address stays as it is.
      expect(click.defaultPrevented).toBe(true);
      expect(document.activeElement).toBe(titles[i]);
    });
  });

  it("has the keys under a heading that is folded where the pointer is a finger", () => {
    const { controls } = texts;
    const keyboard = (coarse: boolean) => {
      pretend({ coarse });
      render(<HowToPlayModal lang={lang} onClose={() => {}} />);
      return container.querySelector<HTMLDetailsElement>(
        "[data-part=keyboard]",
      )!;
    };
    const open = keyboard(false);
    expect(open.open).toBe(true);
    act(() => root.unmount());
    const folded = keyboard(true);
    expect(folded.open).toBe(false);
    expect(folded.querySelector("summary")!.textContent).toBe(controls.keys);
    expect(
      [...folded.querySelectorAll("dt")].map((name) => name.textContent),
    ).toEqual([
      controls.moveKeys,
      controls.lineKeys,
      controls.crossKeys,
      controls.splitKeys,
      controls.escapeKeys,
      controls.undoKeys,
    ]);
    for (const text of [controls.keysText, controls.undoKeysText]) {
      expect(folded.textContent).toContain(text);
    }
  });
});

describe("the help that the host allows", () => {
  /** The names of the controls and of the keys, and the end of the lesson. */
  function shown(props: Partial<HowToPlayModalProps>) {
    render(<HowToPlayModal onClose={() => {}} {...props} />);
    const names = (selector: string) =>
      [...container.querySelectorAll(selector)].map((name) => name.textContent);
    const [controls, keys] = [
      names("section > dl dt"),
      names("[data-part=keyboard] dt"),
    ];
    const paragraphs = names("[data-technique=line-colours] > div > p");
    return { controls, keys, end: paragraphs.at(-1) };
  }

  const before = [
    "Draw a line",
    "Erase a line",
    "Set an ×",
    "Automatic ×",
    "2/4 beside the board",
  ];
  const after = ["Red", "Undo / Redo", "Reset"];
  const keys = [
    "Arrow key",
    "Shift + arrow key",
    "X, then an arrow key",
    "Esc",
    "Undo and Redo by key",
  ];
  const COUNT = /^Then count the places on the grid line colour by colour\./;

  it.each([{}, { assist: "hint" }] as const)(
    "is all there with %o",
    (props) => {
      const seen = shown({ lang: "en", ...props });
      expect(seen.controls).toEqual([
        ...before,
        "A number",
        ...after,
        "Check",
        "Hint",
      ]);
      expect(seen.keys).toEqual([
        ...keys.slice(0, 3),
        "C, then an arrow key",
        ...keys.slice(3),
      ]);
      expect(seen.end).toMatch(
        /^A click or tap on the number does this counting for you/,
      );
    },
  );

  it("is Check without Hint and the split of a number", () => {
    const seen = shown({ lang: "en", assist: "check" });
    expect(seen.controls).toEqual([...before, ...after, "Check"]);
    expect(seen.keys).toEqual(keys);
    expect(seen.end).toMatch(COUNT);
  });

  it("is none of the three", () => {
    const seen = shown({ lang: "en", assist: "none" });
    expect(seen.controls).toEqual([...before, ...after]);
    expect(seen.keys).toEqual(keys);
    expect(seen.end).toMatch(COUNT);
  });

  it("is left out in Japanese too", () => {
    const seen = shown({ lang: "ja", assist: "check" });
    expect(seen.controls).toEqual([
      "線を引く",
      "線を消す",
      "×をつける",
      "自動の×",
      "数字のそばの 2/4",
      "赤い表示",
      "元に戻す / やり直す",
      "リセット",
      "チェック",
    ]);
    expect(seen.keys).not.toContain("C のあとに矢印キー");
    expect(seen.keys).toHaveLength(5);
    expect(seen.end).toMatch(/^あとは、格子線の上の場所を色ごとに数えます。/);
  });
});

describe("the pictures", () => {
  it("are a puzzle, its solution, and a solved board with black cells", () => {
    render(<HowToPlayModal lang="en" onClose={() => {}} />);
    const rules = container.querySelector("section")!;
    const boards = [...rules.querySelectorAll(".zebra-board")].map((board) => ({
      walls: board.querySelectorAll(".zebra-wall").length,
      counts: [...board.querySelectorAll(".zebra-count")].map((count) =>
        Number(count.textContent),
      ),
      black: board.querySelectorAll(".zebra-black").length,
      lines: [...board.querySelectorAll(".zebra-segment")].map((line) =>
        Number(line.getAttribute("data-side")),
      ),
    }));
    // The captions speak of one wall, of five numbers and of the only 4 and
    // the only 6 among them.
    const first = { walls: 1, counts: [2, 2, 4, 6, 2], black: 0 };
    expect(boards).toEqual([
      { ...first, lines: [] },
      { ...first, lines: tutorial6.solution.lines },
      {
        walls: 0,
        counts: [2, 4, 2, 4, 4, 6, 6],
        black: 2,
        lines: black8.solution.lines,
      },
    ]);
  });
});

describe.each<Lang>(["en", "ja"])("the techniques in %s", (lang) => {
  /** Opens the window on a screen that is as large as a query says, or not. */
  function open(wide: boolean, technique?: Technique) {
    pretend({ wide });
    render(
      <HowToPlayModal lang={lang} technique={technique} onClose={() => {}} />,
    );
    return [...container.querySelectorAll("[data-technique]")];
  }

  it("come in the order of the ladder, under their difficulties", () => {
    const parts = open(true);
    const { names } = HINT_TEXTS[lang];
    expect(
      parts.map((part) => ({
        technique: part.getAttribute("data-technique"),
        name: part.querySelector("h5, summary")!.textContent,
        difficulty: part.parentElement!.querySelector("h4")!.textContent,
      })),
    ).toEqual(
      LADDER.map(({ technique, difficulty }) => ({
        technique,
        name: names[technique],
        difficulty: TEXTS[lang].difficulties[difficulty],
      })),
    );
  });

  it("have a picture each, with a hint and what it says", () => {
    for (const part of open(true)) {
      const technique = part.getAttribute("data-technique")!;
      expect(part.querySelectorAll(".zebra-board"), technique).toHaveLength(1);
      expect(
        part.querySelectorAll("[data-layer=ghosts] path[data-side]").length,
        technique,
      ).toBeGreaterThan(0);
      const { step, puzzle, board } = EXAMPLES[technique as Technique];
      const sentence = sentenceText(step, puzzle, board, HINT_TEXTS[lang]);
      const caption = part.querySelector("figcaption")!;
      expect(caption.textContent, technique).toBe(sentence);
      // The rounds of a what-if hang on their numbers.
      expect(
        [...caption.querySelectorAll("[data-round]")].map(
          (line) => line.textContent,
        ),
        technique,
      ).toEqual(sentence.split("\n").slice(1, -2));
    }
  });

  it("say where the player does the counting", () => {
    const lesson = open(true).find(
      (part) => part.getAttribute("data-technique") === "line-colours",
    )!;
    expect(lesson.textContent).toContain(
      {
        en: "A click or tap on the number does this counting for you",
        ja: "数字をクリック（タップ）すると、この数え上げを代わりにしてくれます",
      }[lang],
    );
  });

  const list = () =>
    container.querySelector(
      `nav[aria-label="${HINT_TEXTS[lang].techniquesList}"]`,
    )!;

  it("have a list of their names by difficulty, before the first of them", () => {
    const [first] = open(false);
    const { names } = HINT_TEXTS[lang];
    expect(
      [...list().querySelectorAll("[role=group]")].map((group) => [
        document.getElementById(group.getAttribute("aria-labelledby")!)!
          .textContent,
        ...[...group.querySelectorAll("a")].map((link) => link.textContent),
      ]),
    ).toEqual(
      DIFFICULTIES.map((difficulty) => [
        TEXTS[lang].difficulties[difficulty],
        ...LADDER.filter((rung) => rung.difficulty === difficulty).map(
          ({ technique }) => names[technique],
        ),
      ]),
    );
    expect(
      list().compareDocumentPosition(first) & Node.DOCUMENT_POSITION_FOLLOWING,
    ).not.toBe(0);
  });

  it("are unfolded by their names in the list, and get the focus", () => {
    const parts = open(false);
    const links = [...list().querySelectorAll("a")];
    expect(links).toHaveLength(parts.length);
    links.forEach((link, i) => {
      expect(link.getAttribute("href")).toBe(`#${parts[i].id}`);
      const click = new MouseEvent("click", {
        bubbles: true,
        cancelable: true,
      });
      act(() => link.dispatchEvent(click));
      // The address stays as it is.
      expect(click.defaultPrevented).toBe(true);
      expect(document.activeElement).toBe(
        parts[i].querySelector("h5, summary"),
      );
      // This one is open now, and those after it are as they were.
      expect(
        parts.map((part) => !(part instanceof HTMLDetailsElement) || part.open),
      ).toEqual(parts.map((_, k) => k <= Math.max(i, 3)));
    });
    // Also when the host renders the window again.
    act(() => root.render(<HowToPlayModal lang={lang} onClose={() => {}} />));
    expect(parts.at(-1)!.matches("[open]")).toBe(true);
  });

  it("are folded on a phone but for the easy ones", () => {
    const folded = (parts: Element[]) =>
      parts.filter((part) => part instanceof HTMLDetailsElement && !part.open);
    const parts = open(false);
    expect(folded(parts)).toEqual(parts.slice(4));
    act(() => root.unmount());
    expect(folded(open(true))).toEqual([]);
  });

  it("are folded on a phone but for the one that the window opens at", () => {
    const unfolded = (parts: Element[]) =>
      parts
        .filter((part) => part instanceof HTMLDetailsElement && part.open)
        .map((part) => part.getAttribute("data-technique"));
    for (const { technique } of LADDER.slice(4)) {
      expect(unfolded(open(false, technique))).toEqual([technique]);
      act(() => root.unmount());
    }
    expect(unfolded(open(false, "line-count"))).toEqual([]);
    // The name and the focus of the window are as they are without one.
    const name = dialog().getAttribute("aria-labelledby")!;
    expect(document.getElementById(name)!.textContent).toBe(
      TEXTS[lang].howToPlay,
    );
    expect(document.activeElement!.getAttribute("role")).toBe("region");
  });
});

describe("the window", () => {
  it("opens with the focus on its content, which the keys then scroll", () => {
    render(<HowToPlayModal lang="en" onClose={() => {}} />);
    expect(dialog().open).toBe(true);
    const content = document.activeElement!;
    expect(dialog().contains(content)).toBe(true);
    expect(content.querySelectorAll("section")).toHaveLength(3);
    const name = document.getElementById(
      dialog().getAttribute("aria-labelledby")!,
    );
    expect(name?.textContent).toBe("How to play");
  });

  it.each([
    ["the button in its corner", () => button("Close").click()],
    ["the button at its end", () => button("Got it").click()],
    // The browser closes a dialog on Escape like this.
    ["Escape", () => dialog().close()],
    ["a click beside it", () => press(dialog(), dialog())],
  ])("is closed by %s", (_, close) => {
    const onClose = vi.fn();
    render(<HowToPlayModal lang="en" onClose={onClose} />);
    const panel = container.querySelector("figure")!;
    act(() => press(panel, panel));
    expect(onClose).not.toHaveBeenCalled();
    act(close);
    expect(onClose).toHaveBeenCalledTimes(1);
    expect(dialog().open).toBe(false);
  });

  it("stays open when text in it is selected beyond its edge", () => {
    const onClose = vi.fn();
    render(<HowToPlayModal lang="en" onClose={onClose} />);
    act(() => press(container.querySelector("li")!, dialog()));
    expect(onClose).not.toHaveBeenCalled();
    expect(dialog().open).toBe(true);
    act(() => press(dialog(), dialog()));
    expect(onClose).toHaveBeenCalledTimes(1);
  });

  it("stays open under StrictMode, which mounts it twice", () => {
    const onClose = vi.fn();
    render(
      <StrictMode>
        <HowToPlayModal lang="en" onClose={onClose} />
      </StrictMode>,
    );
    expect(dialog().open).toBe(true);
    expect(onClose).not.toHaveBeenCalled();
    act(() => button("Close").click());
    expect(onClose).toHaveBeenCalledTimes(1);
  });

  it("speaks the language of the browser unless the host sets one", () => {
    const language = vi.spyOn(navigator, "language", "get");
    onTestFinished(() => language.mockRestore());
    language.mockReturnValue("ja-JP");
    render(<HowToPlayModal onClose={() => {}} />);
    expect(container.querySelector("h2")!.textContent).toBe("遊び方");
  });
});
