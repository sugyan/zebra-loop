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

[ -f "$DIST_DIR/package.json" ] || fail "$DIST_DIR holds no package"
[ ! -e "$DIST_DIR/.git" ] || fail "$DIST_DIR is a repository already"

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

cd "$DIST_DIR"
git init -q -b player-dist
git add .
GIT_AUTHOR_DATE="$SOURCE_DATE" GIT_COMMITTER_DATE="$SOURCE_DATE" git \
  -c user.name="github-actions[bot]" \
  -c user.email="41898282+github-actions[bot]@users.noreply.github.com" \
  -c commit.gpgsign=false \
  commit -q \
  -m "Build from ${SOURCE_COMMIT:0:8}" \
  -m "Source: $REPOSITORY_URL/commit/$SOURCE_COMMIT"
git tag "$TAG"

# Both or neither. Only the branch may be overwritten: without the `+`, a tag
# that somebody else has pushed meanwhile makes the whole push fail.
git push --quiet --atomic "$REMOTE" "+refs/heads/player-dist:refs/heads/player-dist" "refs/tags/$TAG:refs/tags/$TAG"

echo "published $TAG ($(git rev-parse --short HEAD))"
