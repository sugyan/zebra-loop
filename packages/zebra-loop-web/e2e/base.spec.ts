import { execFileSync } from "node:child_process";
import { readFileSync, statSync } from "node:fs";
import { createServer } from "node:http";
import type { AddressInfo } from "node:net";
import { extname, join } from "node:path";
import { expect, test } from "@playwright/test";
import {
  boardOf,
  errorsOf,
  nativePuzzles,
  puzzleOn,
  searchOf,
} from "./support";

const TYPES: Record<string, string> = {
  ".html": "text/html",
  ".js": "text/javascript",
  ".css": "text/css",
  ".svg": "image/svg+xml",
  ".wasm": "application/wasm",
};

/** Serves the files of a directory as they are, and nothing in their place. */
async function serve(root: string) {
  const server = createServer((request, response) => {
    const { pathname } = new URL(request.url!, "http://localhost");
    const path = pathname.endsWith("/") ? `${pathname}index.html` : pathname;
    const file = join(root, path);
    if (!statSync(file, { throwIfNoEntry: false })?.isFile()) {
      response.writeHead(404).end();
      return;
    }
    response.setHeader("content-type", TYPES[extname(file)] ?? "text/plain");
    response.end(readFileSync(file));
  });
  await new Promise<void>((resolve) => server.listen(0, "localhost", resolve));
  return {
    url: `http://localhost:${(server.address() as AddressInfo).port}`,
    close: () => server.close(),
  };
}

// Vite takes one build of a project at a time, so these run one after the other.
test.describe.configure({ mode: "default" });

// The other tests have the site at the root.
for (const [base, directory] of [
  ["/zebra-loop/", "zebra-loop"],
  ["./", "any/where"],
]) {
  test(`the site works with the base path ${base}`, async ({
    page,
  }, testInfo) => {
    test.skip(testInfo.project.name !== "desktop", "one window is enough");
    const root = testInfo.outputPath("site");
    const vite = join(import.meta.dirname, "../node_modules/vite/bin/vite.js");
    execFileSync(
      process.execPath,
      [vite, "build", "--outDir", join(root, directory)],
      {
        cwd: join(import.meta.dirname, ".."),
        env: { ...process.env, BASE_PATH: base },
      },
    );
    const site = await serve(root);
    try {
      const errors = errorsOf(page);
      const loaded: string[] = [];
      page.on("response", (response) => loaded.push(response.url()));
      await page.goto(`${site.url}/${directory}/${searchOf(nativePuzzles[0])}`);
      await expect(boardOf(page)).toBeVisible();
      expect(await puzzleOn(page)).toEqual(nativePuzzles[0].puzzle);
      // A file that is missing would be an error too.
      expect(errors).toEqual([]);
      for (const file of [/\.css$/, /engine\.worker.*\.js$/, /\.wasm$/]) {
        const urls = loaded.filter((url) => file.test(url));
        expect(urls, String(file)).toHaveLength(1);
        expect(urls[0]).toContain(`${site.url}/${directory}/assets/`);
      }
    } finally {
      site.close();
    }
  });
}
