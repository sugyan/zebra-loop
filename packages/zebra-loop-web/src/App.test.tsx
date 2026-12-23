// @vitest-environment happy-dom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import App from "./App";
import { FixtureEngine } from "./engine/fixture-engine";

// Lets React know that the updates below are wrapped in act().
(
  globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }
).IS_REACT_ACT_ENVIRONMENT = true;

let container: HTMLDivElement;
let root: Root;

beforeEach(() => {
  vi.useFakeTimers();
  vi.spyOn(navigator, "language", "get").mockReturnValue("en-US");
});

afterEach(() => {
  act(() => root.unmount());
  container.remove();
  vi.restoreAllMocks();
  sessionStorage.clear();
  vi.useRealTimers();
});

/** Opens the app at a URL. */
function open(search: string) {
  window.history.replaceState(null, "", `/${search}`);
  container = document.createElement("div");
  document.body.appendChild(container);
  root = createRoot(container);
  act(() => root.render(<App />));
}

const search = () => window.location.search;
const text = () => container.textContent;
const press = (name: string) =>
  act(() =>
    [...container.querySelectorAll("button")]
      .find((button) => button.textContent === name)!
      .click(),
  );
/** Lets the engine finish. */
const wait = () => act(() => vi.advanceTimersByTimeAsync(1000));
/** What the page says about the link. */
const notice = () =>
  container.querySelector("main > [role=status]")?.textContent;
const cells = () => container.querySelectorAll("[data-cell]").length;

describe("the puzzle in the URL", () => {
  it("is asked for at once, and the URL stays as it is", async () => {
    const generate = vi.spyOn(FixtureEngine.prototype, "generatePuzzle");
    open("?n=8&seed=18446744073709551615&difficulty=Hard");
    expect(generate.mock.calls).toEqual([
      [8, 18446744073709551615n, "hard", expect.anything()],
    ]);
    await wait();
    expect(cells()).toBe(64);
    expect(search()).toBe("?n=8&seed=18446744073709551615&difficulty=Hard");
  });

  it("may have no difficulty", () => {
    const generate = vi.spyOn(FixtureEngine.prototype, "generatePuzzle");
    open("?n=10&seed=1");
    expect(generate.mock.calls).toEqual([
      [10, 1n, undefined, expect.anything()],
    ]);
    expect(notice()).toBeUndefined();
  });

  it.each([
    ["?n=8", "?n=8", ["8", "easy", ""]],
    ["?seed=1", "?seed=1", ["6", "easy", "1"]],
    ["?difficulty=Hard", "?difficulty=Hard", ["6", "hard", ""]],
    [
      "?n=7&seed=1&difficulty=hard",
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
      const generate = vi.spyOn(FixtureEngine.prototype, "generatePuzzle");
      open(url);
      expect(generate).not.toHaveBeenCalled();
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
    vi.spyOn(FixtureEngine.prototype, "randomSeed").mockReturnValue(5n);
    open("?ref=x&lang=en");
    const entries = window.history.length;
    press("Generate");
    expect(search()).toBe("?ref=x&lang=en");
    await wait();
    expect(search()).toBe("?ref=x&lang=en&n=6&seed=5&difficulty=easy");
    press("New puzzle");
    expect(search()).toBe("?ref=x&lang=en");
    expect(window.history.length).toBe(entries);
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
    const generate = vi.spyOn(FixtureEngine.prototype, "generatePuzzle");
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
    expect(generate).toHaveBeenCalledTimes(1);
    press("English");
    expect(search()).toBe("?n=6&seed=1&lang=en");
    expect(text()).toContain("Check");
  });

  it("has a word about the fixed puzzles in the footer", () => {
    open("");
    const footer = () => container.querySelector("footer")!.textContent;
    expect(footer()).toMatch(/one fixed puzzle per size/);
    press("日本語");
    expect(footer()).toMatch(/サイズごとに決まった1問/);
  });
});
