#!/usr/bin/env bash
#
# Puts the package `zebra-loop-player` together as it stands at the root of the
# `player-dist` branch, from which other projects install it:
#
#   npm install github:sugyan/zebra-loop#player-dist-<first 8 characters of a commit>
#
# Usage, from anywhere in the repository:
#
#   scripts/build-player-dist.sh [OUTPUT_DIR]
#
# Without OUTPUT_DIR a new temporary directory is made. The directory is the
# one line that is printed to standard output.
#
# The tree holds what `files` in the package's manifest names: the TypeScript
# sources without their tests, with the Tailwind source of the styles, and the
# plain stylesheet that `npm run build:css` makes, which has to be there
# already. The manifest loses what only this repository needs, and gains
# `./plain.css` for a host without Tailwind. The links of the README that lead
# to other files of this repository become links to them at the commit that is
# checked out, since most of those files are not in the tree.

set -euo pipefail

REPO_ROOT="$(git -C "$(dirname "${BASH_SOURCE[0]}")" rev-parse --show-toplevel)"
PLAYER_DIR="$REPO_ROOT/packages/zebra-loop-player"
# Where the links of the README lead.
REPOSITORY_URL="${REPOSITORY_URL:-https://github.com/sugyan/zebra-loop}"
SOURCE_COMMIT="$(git -C "$REPO_ROOT" rev-parse HEAD)"

fail() {
  echo "error: $*" >&2
  exit 1
}

command -v node > /dev/null || fail "node is not on the PATH"
command -v npm > /dev/null || fail "npm is not on the PATH"
[ -f "$PLAYER_DIR/dist/styles.css" ] ||
  fail "there is no dist/styles.css: run \`npm ci\` and \`npm run build:css\` in packages/zebra-loop-player first"

OUT_DIR="${1:-}"
if [ -z "$OUT_DIR" ]; then
  OUT_DIR="$(mktemp -d)"
else
  mkdir -p "$OUT_DIR"
  # A file of an earlier run that the package no longer has would stay.
  [ -z "$(ls -A "$OUT_DIR")" ] || fail "$OUT_DIR is not empty"
fi
OUT_DIR="$(cd "$OUT_DIR" && pwd)"

# The files that npm would publish: `files` of the manifest decides, here as there.
# (The `${...}` in the program below are those of JavaScript.)
# shellcheck disable=SC2016
(cd "$PLAYER_DIR" && npm pack --dry-run --json --ignore-scripts 2> /dev/null) |
  node -e '
    const fs = require("node:fs");
    const path = require("node:path");
    const [from, to, blob] = process.argv.slice(1);
    const [pack] = JSON.parse(fs.readFileSync(0, "utf8"));
    for (const { path: file } of pack.files) {
      if (file === "package.json" || file === "README.md") continue;
      fs.mkdirSync(path.dirname(path.join(to, file)), { recursive: true });
      fs.copyFileSync(path.join(from, file), path.join(to, file));
    }

    // A link to a file, such as `](src/index.ts)` or `](../../crates/x/README.md#part)`,
    // is read from the directory of the package. Links to a part of the README itself
    // and to other sites stay.
    const readme = fs.readFileSync(path.join(from, "README.md"), "utf8");
    const linked = readme.replace(/\]\((?!#|[a-z]+:)([^)\s]+)\)/g, (_, target) => {
      const file = path.posix.normalize(path.posix.join("packages/zebra-loop-player", target));
      if (file.startsWith("..")) throw new Error(`a link of the README leaves the repository: ${target}`);
      return `](${blob}/${file})`;
    });
    fs.writeFileSync(path.join(to, "README.md"), linked);

    const manifest = JSON.parse(fs.readFileSync(path.join(from, "package.json"), "utf8"));
    delete manifest.private;
    delete manifest.scripts;
    delete manifest.devDependencies;
    manifest.files = ["dist", "src", "README.md", "LICENSE"];
    manifest.exports["./plain.css"] = "./dist/styles.css";
    fs.writeFileSync(path.join(to, "package.json"), JSON.stringify(manifest, null, 2) + "\n");
  ' "$PLAYER_DIR" "$OUT_DIR" "$REPOSITORY_URL/blob/$SOURCE_COMMIT"

cp "$REPO_ROOT/LICENSE" "$OUT_DIR/LICENSE"

echo "$OUT_DIR"
