import { expect, test, type Page, type Route } from "@playwright/test";
import { boardOf, search } from "./support";

/** The file of the WebAssembly package, which the worker fetches. */
const PACKAGE = "**/*.wasm";

const generate = (page: Page) => page.getByRole("button", { name: "Generate" });

test("a puzzle that waits for the package can be cancelled", async ({
  page,
}) => {
  const held: Route[] = [];
  await page.route(PACKAGE, (route) => void held.push(route));
  await page.goto("/");
  await page.getByLabel("Size").selectOption("10");
  await page.getByLabel("Difficulty").selectOption("hard");
  await page.getByLabel("Seed", { exact: true }).fill("7");
  // The worker asks for the package before anybody asks for a puzzle.
  await expect.poll(() => held.length).toBe(1);

  await generate(page).click();
  await expect(
    page.getByRole("button", { name: "Generating…" }),
  ).toBeDisabled();
  await page.getByRole("button", { name: "Cancel" }).click();
  await expect(generate(page)).toBeEnabled();
  await expect(generate(page)).toBeFocused();
  await expect(page.getByLabel("Size")).toHaveValue("10");
  await expect(page.getByLabel("Difficulty")).toHaveValue("hard");
  await expect(page.getByLabel("Seed", { exact: true })).toHaveValue("7");
  await expect(page.getByRole("alert")).toHaveCount(0);
  expect(search(page)).toBe("");
  // Another worker has taken over, and asks for the package again.
  await expect.poll(() => held.length).toBe(2);

  await generate(page).click();
  await held[1].continue();
  await expect(boardOf(page)).toBeVisible();
  await expect.poll(() => search(page)).toMatch(/^\?n=10&seed=7&/);
});

for (const [name, fail, reason] of [
  [
    "is missing",
    (route: Route) => route.fulfill({ status: 404, body: "" }),
    /^the puzzle generator did not load: HTTP status 404 for zebra_loop_wasm_bg.*\.wasm$/,
  ],
  [
    "is out of reach",
    (route: Route) => route.abort("internetdisconnected"),
    /^the puzzle generator did not load: Failed to fetch$/,
  ],
] as const) {
  test(`a package that ${name} is reported, and tried again`, async ({
    page,
  }) => {
    await page.route(PACKAGE, fail);
    await page.goto("/");
    for (let k = 0; k < 2; k++) {
      await generate(page).click();
      await expect(page.getByRole("alert")).toHaveText(
        "The puzzle could not be generated. Try again, or change the size, the difficulty or the seed.",
      );
      await expect(page.getByText(reason)).toBeVisible();
      await expect(generate(page)).toBeEnabled();
    }
    await page.unroute(PACKAGE);
    await generate(page).click();
    await expect(boardOf(page)).toBeVisible();
    await expect(page.getByRole("alert")).toHaveCount(0);
  });
}

test("a worker that is missing is reported, and tried again", async ({
  page,
}) => {
  const script = "**/engine.worker*.js";
  await page.route(script, (route) => route.fulfill({ status: 404, body: "" }));
  await page.goto("/");
  await generate(page).click();
  await expect(
    page.getByText(
      "the puzzle generator could not be started: its script did not load",
    ),
  ).toBeVisible();
  await page.unroute(script);
  await generate(page).click();
  await expect(boardOf(page)).toBeVisible();
});
