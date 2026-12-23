#!/usr/bin/env bash
#
# Pushes a tree that `build-player-dist.sh` made as the `player-dist` branch of
# a remote, and tags it `player-dist-<first 8 characters of the source commit>`.
#
# Usage, from anywhere in the repository, with the source commit checked out:
#
#   scripts/publish-player-dist.sh DIST_DIR REMOTE
#
# The branch is replaced each time: it has a single commit without parents, so
# that whoever installs from it gets the package and nothing of its history.
# The commit of the build before is then on no branch any more, where a host of
# repositories may delete it. The tag is what keeps it, for a project that has
# pinned that build. A tag is never moved: if the one of this source commit is
# there already, nothing is pushed.
#
# The branch only moves forward: from the build of a commit to that of one of
# its descendants. The message of a build names its source commit, and the
# history of the checkout tells whether that is an ancestor of the one that is
# published. If it is not, or if the checkout does not have it, as in a shallow
# clone, only the tag is pushed. (Once the history of the source has been
# rewritten, no build moves the branch until somebody deletes it.)
#
# The commit has the date of the source commit, so that the same source gives
# the same commit whenever it is built.

set -euo pipefail

fail() {
  echo "error: $*" >&2
  exit 1
}

[ $# -eq 2 ] || fail "usage: $0 DIST_DIR REMOTE"
DIST_DIR="$1"
REMOTE="$2"

REPO_ROOT="$(git -C "$(dirname "${BASH_SOURCE[0]}")" rev-parse --show-toplevel)"
REPOSITORY_URL="${REPOSITORY_URL:-https://github.com/sugyan/zebra-loop}"
SOURCE_COMMIT="$(git -C "$REPO_ROOT" rev-parse HEAD)"
SOURCE_DATE="$(git -C "$REPO_ROOT" show -s --format=%cI HEAD)"
TAG="player-dist-${SOURCE_COMMIT:0:8}"
BRANCH_REF="refs/heads/player-dist"

[ -f "$DIST_DIR/package.json" ] || fail "$DIST_DIR holds no package"
[ ! -e "$DIST_DIR/.git" ] || fail "$DIST_DIR is a repository already"

built_from="$(sed -n 's/^  "gitHead": "\([0-9a-f]*\)",\{0,1\}$/\1/p' "$DIST_DIR/package.json")"
[ "$built_from" = "$SOURCE_COMMIT" ] ||
  fail "$DIST_DIR was built from ${built_from:-an unknown commit}, but $SOURCE_COMMIT is checked out"

# 0: the tag is there. 2: it is not. Anything else: the remote did not answer.
found=0
git ls-remote --exit-code --tags "$REMOTE" "refs/tags/$TAG" > /dev/null || found=$?
case "$found" in
  0)
    echo "$TAG is there already: nothing to publish"
    exit 0
    ;;
  2) ;;
  *) fail "could not ask the remote for its tags" ;;
esac

# The commit that the branch points to. Empty: there is no branch yet.
published="$(git ls-remote "$REMOTE" "$BRANCH_REF" | cut -f 1)"

cd "$DIST_DIR"
git init -q -b player-dist
# By force, since the ignore file of a user may name `dist`.
git add --force .
GIT_AUTHOR_DATE="$SOURCE_DATE" GIT_COMMITTER_DATE="$SOURCE_DATE" git \
  -c user.name="github-actions[bot]" \
  -c user.email="41898282+github-actions[bot]@users.noreply.github.com" \
  -c commit.gpgsign=false \
  commit -q \
  -m "Build from ${SOURCE_COMMIT:0:8}" \
  -m "Source: $REPOSITORY_URL/commit/$SOURCE_COMMIT"
git tag "$TAG"

# Why the branch has to stay where it is. Empty: it moves.
stays=""
if [ -n "$published" ]; then
  git fetch --quiet --no-tags --depth=1 "$REMOTE" "$BRANCH_REF"
  # What is judged here is what the push below may replace.
  published="$(git rev-parse FETCH_HEAD)"
  source="$(git show -s --format=%B "$published" | sed -n 's|^Source: .*/commit/\([0-9a-f]\{40\}\)$|\1|p')"
  if [ -z "$source" ]; then
    stays="its commit does not name a source commit"
  elif ! git -C "$REPO_ROOT" cat-file -e "$source^{commit}" 2> /dev/null; then
    stays="it was built from $source, which this checkout does not have"
  elif ! git -C "$REPO_ROOT" merge-base --is-ancestor "$source" "$SOURCE_COMMIT"; then
    stays="it was built from $source, which is not known to be an ancestor of $SOURCE_COMMIT"
  fi
fi

if [ -n "$stays" ]; then
  echo "the branch player-dist stays where it is: $stays" >&2
  git push --quiet "$REMOTE" "refs/tags/$TAG:refs/tags/$TAG"
  echo "published $TAG ($(git rev-parse --short HEAD)), without the branch"
  exit 0
fi

# Both or neither. The branch may be overwritten only while it is what it was
# found to be above. A tag that somebody else has pushed meanwhile makes the
# whole push fail.
git push --quiet --atomic --force-with-lease="$BRANCH_REF:$published" "$REMOTE" \
  "$BRANCH_REF:$BRANCH_REF" "refs/tags/$TAG:refs/tags/$TAG"

echo "published $TAG ($(git rev-parse --short HEAD))"
