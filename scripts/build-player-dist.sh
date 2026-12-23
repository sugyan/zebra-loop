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
# one line that is printed to standard output. The dependencies of the package
# have to be installed (`npm ci` in packages/zebra-loop-player).
#
# The tree is that of the commit that is checked out, and the same commit gives
# the same tree. So the script stops if a file of the package is changed or
# untracked, or if a dependency is installed in another version than the lock
# file of the commit names. It works on a copy that is made from the commit: a
# file that git ignores can get neither into the tree nor into the stylesheet,
# for which Tailwind reads every source file that it finds. The copy is a
# repository of its own, so that no ignore file above the temporary directory
# decides what Tailwind reads.
#
# The tree holds what `files` in the package's manifest names: the TypeScript
# sources without their tests, with the Tailwind source of the styles, and the
# plain stylesheet, which `npm run build:css` makes from it. The manifest loses
# what only this repository needs, and gains `./plain.css` for a host without
# Tailwind and `gitHead`, the source commit, by which `publish-player-dist.sh`
# knows what the tree was built from. The links of the README that lead to
# other files of this repository become links to them at that commit, since most
# of those files are not in the tree.

set -euo pipefail

REPO_ROOT="$(git -C "$(dirname "${BASH_SOURCE[0]}")" rev-parse --show-toplevel)"
PACKAGE="packages/zebra-loop-player"
# Where the links of the README lead.
REPOSITORY_URL="${REPOSITORY_URL:-https://github.com/sugyan/zebra-loop}"
SOURCE_COMMIT="$(git -C "$REPO_ROOT" rev-parse HEAD)"

fail() {
  echo "error: $*" >&2
  exit 1
}

command -v node > /dev/null || fail "node is not on the PATH"
command -v npm > /dev/null || fail "npm is not on the PATH"
[ -x "$REPO_ROOT/$PACKAGE/node_modules/.bin/tailwindcss" ] ||
  fail "the dependencies of the package are not installed: run \`npm ci\` in $PACKAGE first"

changes="$(git -C "$REPO_ROOT" status --porcelain --untracked-files=all -- "$PACKAGE" LICENSE)"
[ -z "$changes" ] || fail "these files are not as in the commit that is checked out:
$changes"

# What is installed is what the lock file names: the stylesheet comes out of
# Tailwind, and another version of it writes another one. A package that is not
# installed is one for another platform. (The `${...}` in the program below are
# those of JavaScript.)
# shellcheck disable=SC2016
stale="$(node -e '
  const fs = require("node:fs");
  const path = require("node:path");
  const [dir] = process.argv.slice(1);
  const lock = JSON.parse(fs.readFileSync(path.join(dir, "package-lock.json"), "utf8"));
  for (const [place, { version }] of Object.entries(lock.packages)) {
    const manifest = path.join(dir, place, "package.json");
    if (place === "" || version === undefined || !fs.existsSync(manifest)) continue;
    const installed = JSON.parse(fs.readFileSync(manifest, "utf8")).version;
    if (installed !== version) console.log(`${place}: ${installed}, not ${version}`);
  }
' "$REPO_ROOT/$PACKAGE")"
[ -z "$stale" ] || fail "these dependencies are not those of package-lock.json: run \`npm ci\` in $PACKAGE
$stale"

OUT_DIR="${1:-}"
if [ -z "$OUT_DIR" ]; then
  OUT_DIR="$(mktemp -d)"
else
  mkdir -p "$OUT_DIR"
  # A file of an earlier run that the package no longer has would stay.
  [ -z "$(ls -A "$OUT_DIR")" ] || fail "$OUT_DIR is not empty"
fi
OUT_DIR="$(cd "$OUT_DIR" && pwd)"

COPY="$(mktemp -d)"
trap 'rm -rf "$COPY"' EXIT
git -C "$REPO_ROOT" archive "$SOURCE_COMMIT:$PACKAGE" | tar -x -C "$COPY"
git init -q "$COPY"
ln -s "$REPO_ROOT/$PACKAGE/node_modules" "$COPY/node_modules"
(cd "$COPY" && npm run build:css >&2)

# The files that npm would publish: `files` of the manifest decides, here as there.
# (The `${...}` in the program below are those of JavaScript.)
# shellcheck disable=SC2016
(cd "$COPY" && npm pack --dry-run --json --ignore-scripts 2> /dev/null) |
  node -e '
    const fs = require("node:fs");
    const path = require("node:path");
    const [from, to, repository, commit] = process.argv.slice(1);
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
      return `](${repository}/blob/${commit}/${file})`;
    });
    fs.writeFileSync(path.join(to, "README.md"), linked);

    const manifest = JSON.parse(fs.readFileSync(path.join(from, "package.json"), "utf8"));
    delete manifest.private;
    delete manifest.scripts;
    delete manifest.devDependencies;
    manifest.files = ["dist", "src", "README.md", "LICENSE"];
    manifest.exports["./plain.css"] = "./dist/styles.css";
    manifest.gitHead = commit;
    fs.writeFileSync(path.join(to, "package.json"), JSON.stringify(manifest, null, 2) + "\n");
  ' "$COPY" "$OUT_DIR" "$REPOSITORY_URL" "$SOURCE_COMMIT"

git -C "$REPO_ROOT" show "$SOURCE_COMMIT:LICENSE" > "$OUT_DIR/LICENSE"

echo "$OUT_DIR"
