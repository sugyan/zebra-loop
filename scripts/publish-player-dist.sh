#!/usr/bin/env bash
#
# Pushes a tree that `build-player-dist.sh` made as the `player-dist` branch of
# a remote, and tags it `player-dist-<first 8 characters of the source commit>`.
#
# Usage, from anywhere in the repository, with the source commit checked out:
#
#   scripts/publish-player-dist.sh DIST_DIR REMOTE
#
# REMOTE is a URL, a path, or the name of a remote of this checkout.
#
# The branch is replaced each time: it has a single commit without parents, so
# that whoever installs from it gets the package and nothing of its history.
# The commit of the build before is then on no branch any more, where a host of
# repositories may delete it. The tag is what keeps it, for a project that has
# pinned that build. A tag is never moved: if the one of this source commit is
# there already, no new build is pushed.
#
# The branch only moves forward: from the build of a commit to that of one of
# its descendants. The message of a build names its source commit, and the
# history of the checkout tells whether that is an ancestor of the one that is
# published. If it is not, or if the checkout does not have it, as in a shallow
# clone, the branch stays and only the tag is pushed. A commit whose tag is
# there already can still bring the branch up to its build, where the branch is
# missing or behind: so the branch comes back after somebody has deleted it,
# which is the way out once the history of the source has been rewritten.
#
# The commit has the date of the source commit, so that the same source gives
# the same commit whenever and by whomever it is built. DIST_DIR is left as it
# was, whether the publication succeeds or not.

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
TAG_REF="refs/tags/$TAG"
BRANCH_REF="refs/heads/player-dist"

# The name of a remote stands for its URL, which is known everywhere.
if url="$(git -C "$REPO_ROOT" remote get-url "$REMOTE" 2> /dev/null)"; then
  REMOTE="$url"
fi

[ -f "$DIST_DIR/package.json" ] || fail "$DIST_DIR holds no package"
[ ! -e "$DIST_DIR/.git" ] || fail "$DIST_DIR is a repository already"

built_from="$(sed -n 's/^  "gitHead": "\([0-9a-f]*\)",\{0,1\}$/\1/p' "$DIST_DIR/package.json")"
[ "$built_from" = "$SOURCE_COMMIT" ] ||
  fail "$DIST_DIR was built from ${built_from:-an unknown commit}, but $SOURCE_COMMIT is checked out"

# The commits are made and fetched in a repository of their own, which goes
# away in the end. Neither the hooks nor the signing of the user have a part in
# them.
STORE="$(mktemp -d)"
trap 'rm -rf "$STORE"' EXIT
store() {
  git --git-dir="$STORE/.git" -c core.hooksPath=/dev/null \
    -c commit.gpgsign=false -c tag.gpgSign=false "$@"
}
git init -q -b player-dist "$STORE"

# The source commit that a build names in its message. Empty: it names none.
source_of() {
  store show -s --format=%B "$1" |
    sed -n 's|^Source: .*/commit/\([0-9a-f]\{40\}\)$|\1|p'
}

# Sets `published`, the commit that the branch of the remote points to (empty:
# there is no branch), and `stays`, the reason why the branch has to stay where
# it is (empty: it may move to a build of the source commit).
look_at_branch() {
  local source
  stays=""
  published="$(git ls-remote "$REMOTE" "$BRANCH_REF" | cut -f 1)"
  [ -n "$published" ] || return 0
  store fetch --quiet --no-tags --depth=1 "$REMOTE" "$BRANCH_REF"
  # What is judged here is what the push may replace.
  published="$(store rev-parse FETCH_HEAD)"
  source="$(source_of "$published")"
  if [ -z "$source" ]; then
    stays="its commit does not name a source commit"
  elif ! git -C "$REPO_ROOT" cat-file -e "$source^{commit}" 2> /dev/null; then
    stays="it was built from $source, which this checkout does not have"
  elif ! git -C "$REPO_ROOT" merge-base --is-ancestor "$source" "$SOURCE_COMMIT"; then
    stays="it was built from $source, which is not known to be an ancestor of $SOURCE_COMMIT"
  fi
}

# 0: the tag is there. 2: it is not. Anything else: the remote did not answer.
found=0
tagged="$(git ls-remote --exit-code --tags "$REMOTE" "$TAG_REF")" || found=$?
case "$found" in
  0)
    # The build of this commit is published. The branch may still be behind it.
    tagged="${tagged%%[[:space:]]*}"
    store fetch --quiet --no-tags --depth=1 "$REMOTE" "$TAG_REF"
    [ "$(source_of "$tagged")" = "$SOURCE_COMMIT" ] ||
      fail "$TAG is there already, but it is no build of $SOURCE_COMMIT"
    look_at_branch
    if [ "$published" = "$tagged" ] || [ -n "$stays" ]; then
      echo "$TAG is there already: nothing to publish"
      exit 0
    fi
    # Only while the branch is what it was found to be.
    store push --quiet --force-with-lease="$BRANCH_REF:$published" \
      "$REMOTE" "$tagged:$BRANCH_REF"
    echo "$TAG is there already: the branch player-dist now has it"
    exit 0
    ;;
  2) ;;
  *) fail "could not ask the remote for its tags" ;;
esac

look_at_branch

# With the tree as the working directory of that repository. By force, since the
# ignore file of a user may name `dist`.
in_tree() { store -C "$DIST_DIR" --work-tree=. "$@"; }
in_tree add --force .
GIT_AUTHOR_DATE="$SOURCE_DATE" GIT_COMMITTER_DATE="$SOURCE_DATE" in_tree \
  -c user.name="github-actions[bot]" \
  -c user.email="41898282+github-actions[bot]@users.noreply.github.com" \
  commit -q \
  -m "Build from ${SOURCE_COMMIT:0:8}" \
  -m "Source: $REPOSITORY_URL/commit/$SOURCE_COMMIT"
store tag "$TAG"
build="$(store rev-parse HEAD)"

if [ -n "$stays" ]; then
  echo "the branch player-dist stays where it is: $stays" >&2
  store push --quiet "$REMOTE" "$TAG_REF:$TAG_REF"
  echo "published $TAG (${build:0:7}), without the branch"
  exit 0
fi

# Both or neither. The branch may be overwritten only while it is what it was
# found to be above. A tag that somebody else has pushed meanwhile makes the
# whole push fail.
store push --quiet --atomic --force-with-lease="$BRANCH_REF:$published" "$REMOTE" \
  "$BRANCH_REF:$BRANCH_REF" "$TAG_REF:$TAG_REF"

echo "published $TAG (${build:0:7})"
