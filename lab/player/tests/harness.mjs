// A small harness for the checks of the sample player: a registry of named
// checks, and a wrapper around a Playwright page that knows where the cells and
// sides of the board are on the screen.

import { createRequire } from "node:module";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { Grid } from "./model.mjs";

/** The registered checks, in order: { name, run }. */
export const checks = [];

/** Registers a check; `run` receives a Session. */
export function check(name, run) {
  checks.push({ name, run });
}

/** Playwright, resolved the way `require("playwright")` resolves it. */
export function loadPlaywright() {
  return createRequire(import.meta.url)("playwright");
}

/** Marks as the page stores them, one per side. */
export const NONE = 0;
export const SEG = 1;
export const CROSS = 2;

function profile(devices, device) {
  switch (device) {
    case "desktop":
      return { viewport: { width: 1280, height: 860 }, deviceScaleFactor: 1 };
    case "phone":
      return { ...devices["iPhone 13"] };
    case "narrow":
      // The same phone with a 375 px wide screen.
      return { ...devices["iPhone 13"], viewport: { width: 375, height: 667 } };
    default:
      throw new Error(`unknown device ${device}`);
  }
}

// The language of the browser unless a check asks for another: the page
// follows it on a first visit, and most checks read the Japanese page.
const LOCALE = "ja-JP";

/**
 * What one check works with: the shared environment (`env`), pages opened on
 * demand, and the list of problems those pages reported (console errors and
 * warnings, uncaught exceptions, requests for anything but the page itself).
 */
export class Session {
  constructor(env) {
    this.env = env;
    this.problems = [];
    this.contexts = [];
  }

  /**
   * Opens a page of the scratch directory and returns a Board for it.
   * Options: `device` ("desktop", "phone" or "narrow"), `viewport` (desktop
   * only), `locale` (the language of the browser, "ja-JP" unless given),
   * `sample` (id put into the fragment), `query` (what stands behind "?" in
   * the address, as in "dev"), `lang` ("en" presses the EN button), `init`
   * (a script that runs before the page's own).
   */
  async open(file, options = {}) {
    const { browser, devices } = this.env;
    const device = options.device || "desktop";
    const settings = { ...profile(devices, device), locale: options.locale || LOCALE };
    if (options.viewport) settings.viewport = options.viewport;
    const context = await browser.newContext(settings);
    this.contexts.push(context);
    if (options.init) await context.addInitScript(options.init);
    const page = await context.newPage();
    page.setDefaultTimeout(10_000);
    const url = pathToFileURL(join(this.env.outDir, file)).href + (options.query ? `?${options.query}` : "");
    page.on("console", (message) => {
      if (["error", "warning"].includes(message.type())) this.problems.push(`console ${message.type()}: ${message.text()}`);
    });
    page.on("pageerror", (err) => this.problems.push(`uncaught: ${err.stack || err}`));
    page.on("request", (request) => {
      if (request.url().split("#")[0] !== url) this.problems.push(`request for ${request.url()}`);
    });
    await page.goto(options.sample ? `${url}#${encodeURIComponent(options.sample)}` : url);
    await page.waitForSelector("#app:not([hidden]), #fatal:not([hidden])");
    const board = new Board(this, context, page, device !== "desktop");
    if (options.lang === "en") await board.press('#lang button[data-lang="en"]');
    return board;
  }

  async close() {
    for (const context of this.contexts) await context.close();
    this.contexts = [];
  }
}

/** A page with the player on it. */
export class Board {
  constructor(session, context, page, touch) {
    this.session = session;
    this.context = context;
    this.page = page;
    this.touch = touch;
    this.grid = null;
    this.view = null;
    this.client = null;
  }

  /** Brings the board into view and reads where it is; needed after any change of layout. */
  async sync() {
    this.view = await this.page.evaluate(() => {
      document.getElementById("board").scrollIntoView({ block: "nearest" });
      return window.loopPlayer.view();
    });
    if (!this.grid || this.grid.n !== this.view.n) this.grid = new Grid(this.view.n);
    return this.view;
  }

  /** Client coordinates of a cell centre (after `sync`). */
  center(cell) {
    const [r, c] = this.grid.cellRC(cell);
    return [this.view.left + (c + 0.5) * this.view.cell, this.view.top + (r + 0.5) * this.view.cell];
  }

  /** Client coordinates of the middle of a side (after `sync`). */
  mid(side) {
    const [p, q] = this.grid.sidePoints(side).map((point) => this.grid.pointRC(point));
    return [
      this.view.left + ((p[1] + q[1]) / 2) * this.view.cell,
      this.view.top + ((p[0] + q[0]) / 2) * this.view.cell,
    ];
  }

  /** Client coordinates of a grid point (after `sync`). */
  corner(point) {
    const [pr, pc] = this.grid.pointRC(point);
    return [this.view.left + pc * this.view.cell, this.view.top + pr * this.view.cell];
  }

  /**
   * One stroke through the centres of the given cells: the mouse, or one finger
   * on a touch device. `legs` is the number of pointer positions per cell.
   */
  async drag(cells, legs = 2) {
    await this.sync();
    await this.stroke(cells.map((cell) => this.center(cell)), legs);
  }

  /** One stroke through client positions, with `legs` pointer positions per leg. */
  async stroke(points, legs = 2) {
    const between = (a, b, k) => [a[0] + ((b[0] - a[0]) * k) / legs, a[1] + ((b[1] - a[1]) * k) / legs];
    if (this.touch) {
      this.client = this.client || (await this.context.newCDPSession(this.page));
      const send = (type, at) =>
        this.client.send("Input.dispatchTouchEvent", { type, touchPoints: at ? [{ x: at[0], y: at[1], id: 1 }] : [] });
      await send("touchStart", points[0]);
      for (let i = 1; i < points.length; i++) {
        for (let k = 1; k <= legs; k++) await send("touchMove", between(points[i - 1], points[i], k));
      }
      await send("touchEnd", null);
    } else {
      await this.page.mouse.move(...points[0]);
      await this.page.mouse.down();
      for (let i = 1; i < points.length; i++) await this.page.mouse.move(...points[i], { steps: legs });
      await this.page.mouse.up();
    }
  }

  /** A tap or click at a client position. */
  async tapAt(x, y) {
    if (this.touch) await this.page.touchscreen.tap(x, y);
    else await this.page.mouse.click(x, y);
  }

  /** A tap or click on the middle of a side. */
  async tap(side) {
    await this.sync();
    await this.tapAt(...this.mid(side));
  }

  /** A click with the right mouse button on the middle of a side. */
  async rightClick(side) {
    await this.sync();
    const [x, y] = this.mid(side);
    await this.page.mouse.click(x, y, { button: "right" });
  }

  /** Presses a control given by a selector. */
  async press(selector) {
    if (this.touch) await this.page.locator(selector).tap();
    else await this.page.locator(selector).click();
  }

  /**
   * Switches to another sample with the selectors: its variant first when
   * that is not the current one, then the puzzle, which is listed only then.
   */
  async choose(sampleId) {
    const variant = await this.page.evaluate((id) => {
      const found = window.loopPlayer.variants().find((entry) => entry.samples.includes(id));
      return found ? found.id : null;
    }, sampleId);
    if (variant === null) throw new Error(`the page has no sample ${sampleId}`);
    if ((await this.page.inputValue("#variant")) !== variant) await this.page.selectOption("#variant", variant);
    await this.page.selectOption("#puzzle", sampleId);
    await this.sync();
  }

  /**
   * What is painted at a client position, top first: the class, or else the
   * id, of every element there. On the board the first of them is the element
   * that takes the pointer for all the others.
   */
  stackAt(x, y) {
    return this.page.evaluate(
      ([px, py]) => document.elementsFromPoint(px, py).map((node) => node.getAttribute("class") || node.id),
      [x, y],
    );
  }

  marks() {
    return this.page.evaluate(() => window.loopPlayer.marks());
  }

  /** The sides that carry a mark of the given kind. */
  async sides(kind) {
    return (await this.marks()).flatMap((mark, side) => (mark === kind ? [side] : []));
  }

  derived() {
    return this.page.evaluate(() => window.loopPlayer.derived());
  }

  run() {
    return this.page.evaluate(() => window.loopPlayer.run());
  }

  count(selector) {
    return this.page.locator(selector).count();
  }

  async text(selector) {
    return ((await this.page.locator(selector).textContent()) || "").trim();
  }

  /**
   * What the status line says, in two parts: what it has to say (`said`),
   * and the line under it about what is red for a broken rule (`alarm`, ""
   * when nothing is).
   */
  async status() {
    return this.page.evaluate(() => {
      const parts = [...document.getElementById("message").childNodes];
      const alarm = (node) => node.nodeType === 1 && node.classList.contains("alarm");
      const text = (nodes) => nodes.map((node) => node.textContent).join("").trim();
      return { said: text(parts.filter((node) => !alarm(node))), alarm: text(parts.filter(alarm)) };
    });
  }

  /** The numeric value of an attribute for every element that matches, sorted. */
  async numbers(selector, attribute = "data-side") {
    const values = await this.page.$$eval(
      selector,
      (nodes, name) => nodes.map((node) => Number(node.getAttribute(name))),
      attribute,
    );
    return values.sort((a, b) => a - b);
  }

  /** The class attribute of the first element that matches, as a list. */
  async classes(selector) {
    return ((await this.page.locator(selector).first().getAttribute("class")) || "").split(/\s+/).filter(Boolean);
  }

  /**
   * Saves a screenshot when the run asked for screenshots: of the whole
   * page, or of the element that `selector` names.
   *
   * A screenshot that reaches beyond the window makes the browser lay the
   * page out in a larger one for a moment, and an emulated phone loses its
   * finger over that: from then on it reports a mouse for a pointer
   * (`pointer: coarse` no longer matches). The page follows its pointer. So
   * that the picture shows the page of a phone, and a check sees the same
   * page with and without screenshots, the answer to that one question is
   * held while the picture is taken, and the finger is given back after it.
   */
  async shot(name, selector = "") {
    const dir = this.session.env.shotsDir;
    if (!dir) return;
    const path = join(dir, `${name}.png`);
    if (this.touch) {
      await this.page.evaluate(() => {
        const real = Object.getOwnPropertyDescriptor(MediaQueryList.prototype, "matches");
        window.__realMatches = real;
        Object.defineProperty(MediaQueryList.prototype, "matches", {
          configurable: true,
          get() {
            return /pointer:\s*coarse/.test(this.media) || real.get.call(this);
          },
        });
      });
    }
    if (selector) await this.page.locator(selector).screenshot({ path });
    else await this.page.screenshot({ path, fullPage: true });
    if (!this.touch) return;
    this.client = this.client || (await this.context.newCDPSession(this.page));
    await this.client.send("Emulation.setTouchEmulationEnabled", { enabled: true, maxTouchPoints: 1 });
    await this.page.evaluate(() => {
      Object.defineProperty(MediaQueryList.prototype, "matches", window.__realMatches);
      delete window.__realMatches;
    });
  }
}
