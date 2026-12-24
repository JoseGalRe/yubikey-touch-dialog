#!/usr/bin/env bash
set -euo pipefail

if [[ ! $RELEASE_TAG =~ ^v[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
    echo 'Expected a release tag such as v0.1.0.' >&2
    exit 1
fi

# Use the original source tree, package metadata and changelog. Only CI scripts
# come from the workflow commit, so a retry can fix a failed build without retagging.
commit=$(git rev-parse --verify "refs/tags/$RELEASE_TAG^{commit}")

if ! git merge-base --is-ancestor "$commit" "$GITHUB_SHA"; then
    echo "$RELEASE_TAG is not an ancestor of the workflow commit." >&2
    exit 1
fi

git switch --detach "$commit"
git restore --source="$GITHUB_SHA" --worktree -- .github/scripts/build-arch.sh .github/scripts/publish.sh
