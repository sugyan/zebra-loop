#!/usr/bin/env bash
#
# Tests `build-player-dist.sh` and `publish-player-dist.sh`, as they are in this
# directory, in clones of this repository and against bare repositories, all of
# them in a temporary directory. Nothing leaves the machine.
#
# Usage, from anywhere in the repository, after `npm ci` in
# packages/zebra-loop-player:
#
#   scripts/test-player-dist.sh

set -euo pipefail

REPO_ROOT="$(git -C "$(dirname "${BASH_SOURCE[0]}")" rev-parse --show-toplevel)"
PACKAGE="packages/zebra-loop-player"
# A path with a space, which every quote of the scripts has to stand.
WORK="$(mktemp -d)/a b"
mkdir "$WORK"
trap 'rm -rf "$(dirname "$WORK")"' EXIT
LOG="$WORK/log"
# Outside of a check nothing may fail.
trap 'echo "stopped at line $LINENO of the test"' ERR

failures=0

# check NAME COMMAND...: the command has to succeed.
check() {
  local name="$1"
  shift
  if "$@" > /dev/null 2>&1; then
    echo "ok      $name"
  else
    echo "FAILED  $name"
    failures=$((failures + 1))
  fi
}

# refuses NAME TEXT COMMAND...: the command has to fail and to say TEXT.
refuses() {
  local name="$1" text="$2"
  shift 2
  if "$@" > "$LOG" 2>&1; then
    echo "it succeeded" > "$LOG"
  elif grep -qF -- "$text" "$LOG"; then
    echo "ok      $name"
    return
  fi
  echo "FAILED  $name:"
  cat "$LOG"
  failures=$((failures + 1))
}

says() { grep -qF -- "$1" "$LOG"; }
empty() { [ -z "$(ls -A "$1")" ]; }
absent() { [ ! -e "$1" ]; }

# The settings of the user must not change what the tests see.
unset REPOSITORY_URL
export GIT_CONFIG_NOSYSTEM=1 GIT_CONFIG_GLOBAL="$WORK/gitconfig"
git config --global user.name tester
git config --global user.email tester@example.com
git config --global advice.detachedHead false

clone() {
  git clone -q "$@"
  # The last argument is the directory.
  ln -s "$REPO_ROOT/$PACKAGE/node_modules" "${!#}/$PACKAGE/node_modules"
}

# Four commits in a row, A to D, and SIDE beside B. A is the present commit with
# the scripts as they are now.
SRC="$WORK/source"
clone "$REPO_ROOT" "$SRC"
cp "$REPO_ROOT"/scripts/*-player-dist.sh "$SRC/scripts/"
commit() {
  git -C "$SRC" add scripts "$PACKAGE/src"
  git -C "$SRC" commit -q --allow-empty -m "$1"
  git -C "$SRC" rev-parse HEAD
}
A="$(commit A)"
echo "// B" >> "$SRC/$PACKAGE/src/index.ts"
B="$(commit B)"
git -C "$SRC" checkout -q "$A"
SIDE="$(commit SIDE)"
git -C "$SRC" checkout -q "$B"
C="$(commit C)"
echo "// D" >> "$SRC/$PACKAGE/src/index.ts"
D="$(commit D)"

# build COMMIT DIRECTORY
build() {
  git -C "$SRC" checkout -q "$1"
  "$SRC/scripts/build-player-dist.sh" "$2" > "$LOG" 2>&1 || { cat "$LOG"; return 1; }
}
for name in A B C D SIDE; do build "${!name}" "$WORK/tree-$name"; done

# publish NAME REMOTE: the build of a commit, with that commit checked out.
publish() {
  local tree="$WORK/publish"
  rm -rf "$tree"
  cp -R "$WORK/tree-$1" "$tree"
  git -C "$SRC" checkout -q "${!1}"
  "$SRC/scripts/publish-player-dist.sh" "$tree" "$2" > "$LOG" 2>&1
}
remote() { git init -q --bare "$WORK/$1.git" && echo "$WORK/$1.git"; }
tag_of() { echo "refs/tags/player-dist-${1:0:8}"; }
# points_to REMOTE REF COMMIT: the ref has the build of the source commit.
points_to() {
  git -C "$1" show -s --format=%B "$2" |
    grep -xF "Source: https://github.com/sugyan/zebra-loop/commit/$3" > /dev/null
}
has_no() { ! git -C "$1" rev-parse -q --verify "$2"; }

echo "# build"

git -C "$SRC" checkout -q "$B"
printed="$("$SRC/scripts/build-player-dist.sh" "$WORK/again" 2> /dev/null)"
check "the directory is all that is printed" [ "$printed" = "$WORK/again" ]
check "the same commit gives the same tree" diff -r "$WORK/tree-B" "$WORK/again"
check "the manifest names the source commit" \
  [ "$(node -p 'require(process.argv[1]).gitHead' "$WORK/again/package.json")" = "$B" ]
check "the plain stylesheet is there" grep -qF -- --zebra-board-max-width "$WORK/again/dist/styles.css"
check "the license is there" cmp "$REPO_ROOT/LICENSE" "$WORK/again/LICENSE"

clone "$SRC" "$WORK/other"
git -C "$WORK/other" checkout -q "$B"
"$WORK/other/scripts/build-player-dist.sh" "$WORK/from-other" > /dev/null 2>&1
check "another clone gives the same tree" diff -r "$WORK/tree-B" "$WORK/from-other"

# Files that git ignores: a stylesheet and a second file of an earlier build, a
# log beside the sources, and a generated source with a class of its own.
mkdir "$SRC/$PACKAGE/dist"
echo "/* old */" > "$SRC/$PACKAGE/dist/styles.css"
echo "/* old */" > "$SRC/$PACKAGE/dist/old.css"
echo "notes" > "$SRC/$PACKAGE/src/notes.log"
echo 'export const x = "rotate-45";' > "$SRC/$PACKAGE/src/x.generated.ts"
"$SRC/scripts/build-player-dist.sh" "$WORK/ignored" > /dev/null 2>&1
check "ignored files change nothing" diff -r "$WORK/tree-B" "$WORK/ignored"
rm -r "$SRC/$PACKAGE/dist" "$SRC/$PACKAGE/src/notes.log" "$SRC/$PACKAGE/src/x.generated.ts"

echo "// changed" >> "$SRC/$PACKAGE/src/index.ts"
refuses "a changed file stops the build" "$PACKAGE/src/index.ts" \
  "$SRC/scripts/build-player-dist.sh" "$WORK/none"
git -C "$SRC" checkout -q -- "$PACKAGE"

mkdir "$SRC/$PACKAGE/src/new"
echo "notes" > "$SRC/$PACKAGE/src/new/notes.txt"
refuses "an untracked file stops the build" "$PACKAGE/src/new/notes.txt" \
  "$SRC/scripts/build-player-dist.sh" "$WORK/none"
rm -r "$SRC/$PACKAGE/src/new"

echo "changed" >> "$SRC/LICENSE"
refuses "a changed license stops the build" "LICENSE" "$SRC/scripts/build-player-dist.sh" "$WORK/none"
git -C "$SRC" checkout -q -- LICENSE
check "a build that was stopped leaves nothing" absent "$WORK/none"

refuses "a directory with files in it is refused" "is not empty" \
  "$SRC/scripts/build-player-dist.sh" "$WORK/again"

rm "$SRC/$PACKAGE/node_modules"
refuses "missing dependencies are named" "npm ci" "$SRC/scripts/build-player-dist.sh" "$WORK/none"
ln -s "$REPO_ROOT/$PACKAGE/node_modules" "$SRC/$PACKAGE/node_modules"

echo "# publish"

R="$(remote forward)"
check "the first build is published" publish B "$R"
check "it makes the branch" points_to "$R" player-dist "$B"
check "and the tag" points_to "$R" "$(tag_of "$B")" "$B"
first="$(git -C "$R" rev-parse player-dist)"
check "the published files are those of the tree" \
  [ "$(git -C "$R" ls-tree -r --name-only player-dist | wc -l)" -eq "$(find "$WORK/tree-B" -type f | wc -l)" ]

check "the same commit again succeeds" publish B "$R"
check "it says that there is nothing to do" says "nothing to publish"
check "the branch is the same" [ "$(git -C "$R" rev-parse player-dist)" = "$first" ]

check "a later commit is published" publish D "$R"
check "the branch moves on, over a commit without a build" points_to "$R" player-dist "$D"
check "the tag of the earlier build stays" [ "$(git -C "$R" rev-parse "$(tag_of "$B")")" = "$first" ]

check "an older commit is published" publish C "$R"
check "it gets its tag" points_to "$R" "$(tag_of "$C")" "$C"
check "the branch does not go back" points_to "$R" player-dist "$D"
check "the reason is said" says "stays where it is"

check "a commit beside the published one is published" publish SIDE "$R"
check "it gets its tag" points_to "$R" "$(tag_of "$SIDE")" "$SIDE"
check "the branch does not go aside" points_to "$R" player-dist "$D"

# A branch whose source the checkout does not know, and one that names none.
stranger() {
  local commit
  commit="$(git -C "$1" commit-tree -m Build -m "$2" "$(git -C "$1" mktree < /dev/null)")"
  git -C "$1" update-ref refs/heads/player-dist "$commit"
  echo "$commit"
}
for case in "unknown=Source: https://example.com/commit/$(printf '1%.0s' {1..40})" "unnamed=no source"; do
  R="$(remote "${case%%=*}")"
  before="$(stranger "$R" "${case#*=}")"
  check "a build over one of ${case%%=*} source is published" publish B "$R"
  check "it gets its tag" points_to "$R" "$(tag_of "$B")" "$B"
  check "the branch stays" [ "$(git -C "$R" rev-parse player-dist)" = "$before" ]
done

# A shallow clone at D does not have B, which is published.
R="$(remote shallow)"
publish B "$R"
git -C "$SRC" checkout -q "$D"
clone --depth 1 "file://$SRC" "$WORK/shallow"
tree="$("$WORK/shallow/scripts/build-player-dist.sh" 2> /dev/null)"
check "a shallow clone publishes" "$WORK/shallow/scripts/publish-player-dist.sh" "$tree" "$R"
rm -rf "$tree"
check "it gets its tag" points_to "$R" "$(tag_of "$D")" "$D"
check "the branch stays" points_to "$R" player-dist "$B"

R="$(remote refused)"
git -C "$SRC" checkout -q "$C"
refuses "a tree of another commit is refused" "was built from $B" \
  "$SRC/scripts/publish-player-dist.sh" "$WORK/tree-B" "$R"
check "nothing is pushed then" [ -z "$(git -C "$R" for-each-ref)" ]

R="$(remote ignoring)"
echo "dist/" > "$WORK/ignore"
git config --global core.excludesFile "$WORK/ignore"
check "a user who ignores dist/ publishes" publish B "$R"
check "it is the same build" [ "$(git -C "$R" rev-parse player-dist)" = "$first" ]
git config --global --unset core.excludesFile

# Somebody else pushes between the look at the remote and the push: `git` on the
# path is one that does this before it pushes.
mkdir "$WORK/bin"
cat > "$WORK/bin/git" << 'EOF'
#!/usr/bin/env bash
if [ "$1" = push ]; then
  "$REAL_GIT" -C "$RACE_REMOTE" update-ref "$RACE_REF" "$RACE_COMMIT"
fi
exec "$REAL_GIT" "$@"
EOF
chmod +x "$WORK/bin/git"
REAL_GIT="$(command -v git)"
export REAL_GIT
race() {
  RACE_REMOTE="$R" RACE_REF="$1" RACE_COMMIT="$2" PATH="$WORK/bin:$PATH" publish D "$R"
}
for ref in player-dist "$(tag_of "$D")"; do
  R="$(remote "race-${ref##*/}")"
  publish B "$R"
  other="$(git -C "$R" commit-tree -m other "$(git -C "$R" mktree < /dev/null)")"
  full="$ref"
  [ "$ref" != player-dist ] || full=refs/heads/player-dist
  if race "$full" "$other"; then raced=published; else raced=refused; fi
  check "a push of somebody else to $ref is not overwritten" \
    [ "$(git -C "$R" rev-parse "$full")" = "$other" ]
  check "the script fails then" [ "$raced" = refused ]
done
check "the branch stays when the tag is taken" points_to "$R" player-dist "$B"

if [ "$failures" -gt 0 ]; then
  echo "$failures checks failed"
  exit 1
fi
echo "all checks passed"
