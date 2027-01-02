// The built page in a real browser. A visitor has to get a puzzle from the form
// and from a link, and a hint for it, with no error and no request that fails.
// Nothing else opens the page before it is put online: the other checks see
// that it builds.
//
// Run it after `npm run build`, with the same BASE_PATH if there was one.
import { existsSync } from "node:fs";
import { chromium } from "playwright";
import { preview } from "vite";

if (!existsSync(new URL("dist/index.html", import.meta.url))) {
  console.error("There is no build to open: run `npm run build` first.");
  process.exit(1);
}

// Where the site has the page. It comes from the environment, as for the build,
// and not from the build: a build for another path has to fail here.
const base = (process.env.BASE_PATH ?? "/").replace(/\/*$/, "/");

// Vite's server for the build beside this script. As `mpa` it has no page for a
// path without a file, so that such a path is a 404, as on the site.
const server = await preview({
  root: import.meta.dirname,
  appType: "mpa",
  preview: { host: "127.0.0.1" },
});
const home = `http://127.0.0.1:${server.httpServer.address().port}${base}`;

const browser = await chromium.launch();
const page = await browser.newPage();
// A good run takes a few seconds in all.
page.setDefaultTimeout(10_000);

const problems = [];
page.on("pageerror", (error) => problems.push(`uncaught: ${error}`));
page.on("console", (message) => {
  if (message.type() === "error") problems.push(`console: ${message.text()}`);
});
page.on("requestfailed", (request) =>
  problems.push(`no answer: ${request.url()}`),
);
page.on("response", (response) => {
  if (response.status() >= 400)
    problems.push(`${response.status()}: ${response.url()}`);
});

// A button by its name. The button in a hint turns from "Next" into "Apply" and
// takes no press for a moment after that: it is found once it takes one.
const button = (name) =>
  page
    .getByRole("button", { name, exact: true })
    .and(page.locator(":not([data-settling] *)"));
const board = (n) =>
  page.getByRole("application", { name: `Board, ${n}×${n}`, exact: true });

try {
  // The form makes a puzzle of the size and the difficulty that were chosen.
  // The seed that the page draws is short, and the address is the puzzle's.
  await page.goto(home);
  await button("Choose size and difficulty").click();
  await page.getByRole("radio", { name: "8×8", exact: true }).check();
  await page.getByRole("radio", { name: "Hard", exact: true }).check();
  await button("Generate").click();
  await board(8).waitFor();
  const drawn = await page.getByText(/^Seed: \d{1,9}$/).textContent();
  const link = `?n=8&seed=${drawn.slice("Seed: ".length)}&difficulty=hard`;
  await page.waitForURL((url) => url.href === home + link);

  // A link opens its puzzle, and the board is whole in the window: without
  // the style sheet of the player it is much larger.
  await page.goto(`${home}?n=8&seed=77&difficulty=hard`);
  await page.getByText("Seed: 77", { exact: true }).waitFor();
  await page.getByText("Hard", { exact: true }).first().waitFor();
  const box = await board(8).boundingBox();
  const { width, height } = page.viewportSize();
  if (
    box.x < 0 ||
    box.y < 0 ||
    box.x + box.width > width ||
    box.y + box.height > height
  )
    problems.push("the board is not whole in the window");

  // A hint names a place, gives its reason and puts its marks on the board.
  const undo = (disabled) =>
    page.getByRole("button", { name: "Undo", exact: true, disabled }).waitFor();
  await undo(true);
  await button("Hint").click();
  await button("Next").click();
  await button("Apply").click();
  await undo(false);

  // A link that cannot be read leads to the form.
  await page.goto(`${home}?n=8&seed=77&difficulty=none`);
  await button("Generate").waitFor();
} catch (error) {
  // An error while a puzzle is made is shown on the page and nowhere else.
  // One of a hint is not told at all: the page says that there is no hint.
  const text = await page.innerText("body").catch(() => "");
  const words = text.replace(/\s+/g, " ").slice(0, 800);
  problems.push(String(error), `the page at ${page.url()} says: ${words}`);
} finally {
  await browser.close();
  await server.close();
}

if (problems.length > 0) {
  console.error("The page does not work:");
  for (const problem of problems) console.error(`- ${problem}`);
  process.exit(1);
}
console.log("The page made a puzzle, opened one of a link and applied a hint.");
