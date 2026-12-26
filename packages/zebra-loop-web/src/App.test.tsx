// @vitest-environment happy-dom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { easy8, medium10, tutorial6 } from "zebra-loop-player/fixtures";
import App, { type AppEngine } from "./App";

// Lets React know that the updates below are wrapped in act().
(
  globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }
).IS_REACT_ACT_ENVIRONMENT = true;

const PUZZLES = new Map(
  [tutorial6, easy8, medium10].map((fixture) => [fixture.puzzle.n, fixture]),
);

/** An engine with one puzzle per size, whose generator has the version 2. */
function engineOf() {
  const generatePuzzle = vi.fn<AppEngine["generatePuzzle"]>(async (n) => ({
    ...PUZZLES.get(n)!,
    difficulty: "easy",
  }));
  const generatorVersion = vi.fn<AppEngine["generatorVersion"]>(async () => 2);
  return {
    generatePuzzle,
    generatorVersion,
    requestHint: async () => null,
    randomSeed: () => 5n,
  } satisfies AppEngine;
}

let engine: ReturnType<typeof engineOf>;
let container: HTMLDivElement;
let root: Root;

beforeEach(() => {
  engine = engineOf();
  vi.spyOn(navigator, "language", "get").mockReturnValue("en-US");
});

afterEach(() => {
  act(() => root.unmount());
  container.remove();
  vi.restoreAllMocks();
  sessionStorage.clear();
});

/** Opens the app at a URL. */
function open(search: string) {
  window.history.replaceState(null, "", `/${search}`);
  container = document.createElement("div");
  document.body.appendChild(container);
  root = createRoot(container);
  act(() => root.render(<App engine={engine} />));
}

const search = () => window.location.search;
const text = () => container.textContent;
const press = (name: string) =>
  act(() =>
    [...container.querySelectorAll("button")]
      .find((button) => button.textContent === name)!
      .click(),
  );
/** Changes a field of the form: the size, the difficulty or the seed. */
function fill(index: number, value: string) {
  const field = container.querySelectorAll<
    HTMLSelectElement | HTMLInputElement
  >("form select, form input")[index];
  // React hears of a value only if it is set behind its back.
  const { set } = Object.getOwnPropertyDescriptor(
    Object.getPrototypeOf(field),
    "value",
  )!;
  act(() => {
    set!.call(field, value);
    const type = field.localName === "select" ? "change" : "input";
    field.dispatchEvent(new Event(type, { bubbles: true }));
  });
}
/** Lets the engine finish. */
const wait = () =>
  act(() => new Promise<void>((resolve) => setTimeout(resolve)));
/** What the page says about the link. */
const notice = () =>
  container.querySelector("main > div:not(.zebra-app) [role=status]")
    ?.textContent;
const cells = () => container.querySelectorAll("[data-cell]").length;

describe("the puzzle in the URL", () => {
  it("is asked for at once, and the URL stays as it is", async () => {
    open("?n=8&seed=18446744073709551615&difficulty=Hard");
    expect(engine.generatePuzzle.mock.calls).toEqual([
      [8, 18446744073709551615n, "hard", expect.anything()],
    ]);
    await wait();
    expect(cells()).toBe(64);
    expect(search()).toBe("?n=8&seed=18446744073709551615&difficulty=Hard");
  });

  it("may have no difficulty", () => {
    open("?n=10&seed=1");
    expect(engine.generatePuzzle.mock.calls).toEqual([
      [10, 1n, undefined, expect.anything()],
    ]);
    expect(notice()).toBeUndefined();
  });

  it.each([7, 9])("may be of odd size: %i", async (n) => {
    const none = Array<null>(n - 1).fill(null);
    engine.generatePuzzle.mockResolvedValueOnce({
      ...tutorial6,
      puzzle: { n, black: [0], walls: [], vertical: none, horizontal: none },
      difficulty: "hard",
    });
    open(`?n=${n}&seed=1&difficulty=hard`);
    expect(engine.generatePuzzle.mock.calls).toEqual([
      [n, 1n, "hard", expect.anything()],
    ]);
    expect(notice()).toBeUndefined();
    await wait();
    expect(cells()).toBe(n * n);
    press("New puzzle");
    expect(container.querySelector("select")!.value).toBe(String(n));
  });

  it.each([
    ["?n=8", "?n=8", ["8", "easy", ""]],
    ["?seed=1", "?seed=1", ["6", "easy", "1"]],
    ["?difficulty=Hard", "?difficulty=Hard", ["6", "hard", ""]],
    [
      "?n=5&seed=1&difficulty=hard",
      "?seed=1&difficulty=hard",
      ["6", "hard", "1"],
    ],
    ["?n=08&seed=1&ref=x", "?seed=1&ref=x", ["6", "easy", "1"]],
    ["?n=8&seed=-1", "?n=8", ["8", "easy", ""]],
    [
      "?n=8&seed=18446744073709551616&lang=en",
      "?n=8&lang=en",
      ["8", "easy", ""],
    ],
    ["?n=8&seed=1&difficulty=extreme", "?n=8&seed=1", ["8", "easy", "1"]],
    ["?n=x&seed=x&difficulty=x", "", ["6", "easy", ""]],
  ])(
    "is none if it is not whole, and the form has what is valid: %s",
    (url, left, values) => {
      open(url);
      expect(engine.generatePuzzle).not.toHaveBeenCalled();
      expect(notice()).toBe("This link does not lead to a puzzle.");
      const fields = container.querySelectorAll<
        HTMLSelectElement | HTMLInputElement
      >("form select, form input");
      expect([...fields].map((field) => field.value)).toEqual(values);
      expect(search()).toBe(left);
    },
  );

  it("is not missed where the URL does not speak of one", () => {
    open("?ref=x&lang=en");
    expect(notice()).toBeUndefined();
    expect(text()).toContain("Generate");
    expect(search()).toBe("?ref=x&lang=en");
  });

  it("is no longer missed once one is generated", async () => {
    open("?n=8&seed=x");
    press("日本語");
    expect(notice()).toBe("このリンクでは問題を開けません。");
    press("問題を作る");
    await wait();
    expect(cells()).toBe(64);
    expect(notice()).toBeUndefined();
    press("新しい問題");
    expect(notice()).toBeUndefined();
  });

  it("is written when one is generated and taken away when it is left", async () => {
    open("?ref=x&lang=en");
    const entries = window.history.length;
    press("Generate");
    expect(search()).toBe("?ref=x&lang=en");
    await wait();
    expect(search()).toBe("?ref=x&lang=en&n=6&seed=5&difficulty=easy&v=2");
    press("New puzzle");
    expect(search()).toBe("?ref=x&lang=en");
    expect(window.history.length).toBe(entries);
  });
});

describe("the version of the generator in the URL", () => {
  const link = "?n=8&seed=1&difficulty=hard";
  const NOTE = /^The generator has changed since this link was made/;
  /** The height that the notice takes from the player. */
  const height = () =>
    container.querySelector<HTMLElement>(":scope > div")!.style.cssText;

  it.each([link, `${link}&v=2`])(
    "says nothing about a link of this version, or without one: %s",
    async (url) => {
      open(url);
      await wait();
      expect(cells()).toBe(64);
      expect(notice()).toBeUndefined();
      expect(search()).toBe(url);
    },
  );

  it.each(["1", "3", "02", "x", ""])(
    "says that a link of the version %j may lead to another puzzle, until it is closed",
    async (version) => {
      const rect = vi
        .spyOn(Element.prototype, "getBoundingClientRect")
        .mockReturnValue(new DOMRect(0, 0, 100, 47.2));
      const url = `${link}&v=${version}`;
      open(url);
      await wait();
      expect(cells()).toBe(64);
      expect(notice()).toMatch(NOTE);
      expect(height()).toContain("--notice-height: 48px");
      rect.mockRestore();
      // The URL is for the puzzle that is shown, so that a reload says nothing.
      expect(search()).toBe(`${link}&v=2`);
      press("日本語");
      expect(notice()).toMatch(/^リンクの作成後に問題の作り方が変わった/);
      act(() =>
        container.querySelector<HTMLElement>("[aria-label=閉じる]")!.click(),
      );
      expect(notice()).toBeUndefined();
      expect(height()).toContain("--notice-height: 0px");
      expect(cells()).toBe(64);
      expect(search()).toBe(`${link}&v=2&lang=ja`);
    },
  );

  it("goes with the puzzle, and so does the notice", async () => {
    open(`${link}&v=1`);
    await wait();
    expect(notice()).toMatch(NOTE);
    press("New puzzle");
    expect(notice()).toBeUndefined();
    expect(search()).toBe("");
    press("Generate");
    await wait();
    expect(notice()).toBeUndefined();
    expect(search()).toBe("?n=8&seed=5&difficulty=hard&v=2");
  });

  it("is spoken of once the puzzle of the link is there, also after Cancel", async () => {
    vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
    // An engine that cannot stop its work, so that its answer comes too late.
    let late: () => void = () => {};
    engine.generatePuzzle.mockImplementationOnce(
      () =>
        new Promise((resolve) => {
          late = () =>
            resolve({ ...PUZZLES.get(8)!, difficulty: "hard" as const });
        }),
    );
    open(`${link}&v=1`);
    await act(async () => vi.advanceTimersByTime(1000));
    vi.useRealTimers();
    press("Cancel");
    await act(async () => late());
    await wait();
    // There is no puzzle that the line could be about.
    expect(cells()).toBe(0);
    expect(notice()).toBeUndefined();
    expect(search()).toBe(`${link}&v=1`);
    press("Generate");
    await wait();
    expect(cells()).toBe(64);
    expect(notice()).toMatch(NOTE);
    expect(search()).toBe(`${link}&v=2`);
  });

  it("is spoken of when the puzzle of the link comes after a failure", async () => {
    engine.generatePuzzle.mockRejectedValueOnce(new Error("offline"));
    engine.generatorVersion.mockRejectedValueOnce(new Error("offline"));
    open(`${link}&v=1`);
    await wait();
    expect(text()).toContain("offline");
    expect(notice()).toBeUndefined();
    engine.generatorVersion.mockReset().mockResolvedValue(2);
    press("Generate");
    await wait();
    expect(cells()).toBe(64);
    expect(notice()).toMatch(NOTE);
    expect(search()).toBe(`${link}&v=2`);
  });

  it.each([
    ["size", 0, "10", `n=10&seed=1&difficulty=hard`],
    ["difficulty", 1, "expert", `n=8&seed=1&difficulty=expert`],
    ["seed", 2, "2", `n=8&seed=2&difficulty=hard`],
  ])(
    "says nothing of a puzzle with another %s than that of the link",
    async (_, field, value, asked) => {
      engine.generatePuzzle.mockRejectedValueOnce(new Error("offline"));
      open(`${link}&v=1`);
      await wait();
      fill(field, value);
      press("Generate");
      await wait();
      expect(cells()).toBeGreaterThan(0);
      expect(notice()).toBeUndefined();
      expect(search()).toBe(`?${asked}&v=2`);
    },
  );

  it("says nothing of a puzzle whose link had no difficulty, once one is chosen", async () => {
    engine.generatePuzzle.mockRejectedValueOnce(new Error("offline"));
    open("?n=8&seed=1&v=1");
    await wait();
    press("Generate");
    await wait();
    expect(cells()).toBe(64);
    expect(notice()).toBeUndefined();
    expect(search()).toBe("?n=8&seed=1&difficulty=easy&v=2");
  });

  it("is not that of the puzzle before, nor of one that is gone", async () => {
    let answer: (version: number) => void = () => {};
    open("?n=6&v=1");
    await wait();
    // It names no puzzle, so that the version says nothing.
    expect(notice()).toBe("This link does not lead to a puzzle.");
    engine.generatorVersion.mockImplementation(
      () => new Promise((resolve) => (answer = resolve)),
    );
    press("Generate");
    await wait();
    expect(search()).toBe("?n=6&seed=5&difficulty=easy");
    press("New puzzle");
    await act(async () => answer(2));
    expect(search()).toBe("");
  });

  it("says nothing of a puzzle of the link that is gone before it is known", async () => {
    let answer: (version: number) => void = () => {};
    engine.generatorVersion.mockImplementation(
      () => new Promise((resolve) => (answer = resolve)),
    );
    open(`${link}&v=1`);
    await wait();
    expect(cells()).toBe(64);
    press("New puzzle");
    await act(async () => answer(2));
    expect(notice()).toBeUndefined();
    expect(search()).toBe("");
  });

  it("is missing where the engine cannot tell it", async () => {
    engine.generatorVersion.mockRejectedValue(new Error("no"));
    open(`${link}&v=1`);
    await wait();
    expect(notice()).toBeUndefined();
    press("New puzzle");
    press("Generate");
    await wait();
    expect(search()).toBe("?n=8&seed=5&difficulty=hard");
  });
});

describe("a page that may not write its URL", () => {
  it("plays and speaks as any other", async () => {
    const url = "?n=8&seed=x";
    const write = window.history.replaceState.bind(window.history);
    const refused = vi
      .spyOn(window.history, "replaceState")
      // This is the test itself, which opens the page.
      .mockImplementationOnce(write)
      .mockImplementation(() => {
        throw new DOMException("denied", "SecurityError");
      });
    open(url);
    expect(notice()).toBe("This link does not lead to a puzzle.");
    press("Generate");
    await wait();
    expect(cells()).toBe(64);
    press("日本語");
    press("新しい問題");
    expect(cells()).toBe(0);
    press("問題を作る");
    await wait();
    expect(cells()).toBe(64);
    // The mistake, the puzzle and its version, the language, the end, and the
    // second puzzle.
    expect(refused).toHaveBeenCalledTimes(1 + 1 + 2 + 1 + 1 + 2);
    expect(search()).toBe(url);
  });
});

describe("the game over a reload", () => {
  const url = "?n=6&seed=1";
  const lines = () => container.querySelectorAll(".zebra-segment").length;
  /** Draws a line from the cell of the cursor to the right. */
  const draw = () =>
    act(() => {
      container.querySelector(".zebra-playable")!.dispatchEvent(
        new KeyboardEvent("keydown", {
          key: "ArrowRight",
          shiftKey: true,
          bubbles: true,
        }),
      );
    });
  async function reload() {
    act(() => root.unmount());
    container.remove();
    open(url);
    await wait();
  }

  it("is as it was, for the storage of the tab", async () => {
    open(url);
    await wait();
    draw();
    draw();
    await reload();
    expect(lines()).toBe(2);
    sessionStorage.clear();
    await reload();
    expect(lines()).toBe(0);
  });

  it("is not kept where the browser blocks the storage", async () => {
    vi.spyOn(window, "sessionStorage", "get").mockImplementation(() => {
      throw new DOMException("denied", "SecurityError");
    });
    open(url);
    await wait();
    draw();
    expect(lines()).toBe(1);
    await reload();
    expect(lines()).toBe(0);
  });
});

describe("the language", () => {
  it.each([
    ["?lang=ja", "en-US", "ja"],
    ["?lang=en", "ja-JP", "en"],
    ["", "ja-JP", "ja"],
    ["", "en-US", "en"],
    ["?lang=fr", "ja-JP", "ja"],
  ])("of %j in a browser in %s is %s", (url, browser, lang) => {
    vi.spyOn(navigator, "language", "get").mockReturnValue(browser);
    open(url);
    expect(document.documentElement.lang).toBe(lang);
    expect(text()).toContain(lang === "ja" ? "問題を作る" : "Generate");
    expect(container.querySelector("[aria-pressed=true]")!.textContent).toBe(
      lang === "ja" ? "日本語" : "English",
    );
    // The URL gets no language that nobody chose.
    expect(search()).toBe(url);
  });

  it("changes with the switch, and the game goes on", async () => {
    open("?n=6&seed=1");
    await wait();
    press("Check");
    const uses = () => container.querySelector("button ~ [aria-hidden]");
    expect(uses()!.textContent).toBe("1");
    press("日本語");
    expect(search()).toBe("?n=6&seed=1&lang=ja");
    expect(document.documentElement.lang).toBe("ja");
    expect(text()).toContain("チェック");
    expect(uses()!.textContent).toBe("1");
    expect(engine.generatePuzzle).toHaveBeenCalledTimes(1);
    press("English");
    expect(search()).toBe("?n=6&seed=1&lang=en");
    expect(text()).toContain("Check");
  });
});
