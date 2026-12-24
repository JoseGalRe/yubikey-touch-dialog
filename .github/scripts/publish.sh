#!/usr/bin/env bash
set -euo pipefail

tag=$RELEASE_TAG
repo=$GITHUB_REPOSITORY
api="repos/$repo"
commit=$(git rev-parse HEAD)

check_tag() {
    if [[ $(gh api "$api/commits/$tag" --jq .sha) != "$commit" ]]; then
        echo "The release tag no longer points to the build commit." >&2
        exit 1
    fi
}

check_tag
notes=$(mktemp)
trap 'rm -f -- "$notes"' EXIT
awk -v version="${tag#v}" '
    /^## / { selected = ($2 == "[" version "]"); next }
    /^\[[^]]+\]: / { next }
    selected { print }
' CHANGELOG.md > "$notes"
if ! grep -q '[^[:space:]]' "$notes"; then
    echo "No changelog entry for $tag." >&2
    exit 1
fi

cd dist

name=yubikey-touch-dialog
version=${tag#v}
expected=(
    "$name-$version-linux-"{x86_64,aarch64}
    "${name}_${version}-1_"{amd64,arm64}.deb
    "$name-$version.tar.gz"
    "$name-$version-"*-{x86_64,aarch64}.pkg.tar.zst
)

if [[ ${#expected[@]} != 7 ]]; then
    echo "Expected seven release assets before checksumming." >&2
    exit 1
fi

sha256sum -- "${expected[@]}" > SHA256SUMS
files=(*)

if [[ ${#files[@]} != 8 ]]; then
    echo "Expected eight files in dist, found ${#files[@]}." >&2
    exit 1
fi

# The public tag endpoint excludes drafts. Include them when resuming a failed upload.
release=$(gh api --paginate "$api/releases?per_page=100" |
    jq -ser --arg tag "$tag" '[.[][] | select(.tag_name == $tag)] |
        if length > 1 then error("Multiple releases for this tag") else .[0] // {} end')

if [[ $(jq -r .draft <<< "$release") == false ]]; then
    echo "$tag is already published. Leaving its assets unchanged."
    exit 0
fi

if [[ $release == '{}' ]]; then
    gh release create "$tag" --repo "$repo" --draft --verify-tag --notes-file "$notes" --title "$tag"
elif ! jq -e --argjson expected "$(printf '%s\n' "${files[@]}" | jq -R . | jq -s .)" \
    '([.assets[].name] - $expected) == []' <<< "$release" >/dev/null; then
    echo "The draft contains unexpected files." >&2
    exit 1
fi

gh release upload "$tag" "${files[@]}" --repo "$repo" --clobber

assets=$(gh release view "$tag" --repo "$repo" --json assets,isDraft,databaseId)

if ! jq -e --argjson count "${#files[@]}" '.isDraft and (.assets | length == $count)' <<< "$assets" >/dev/null; then
    echo "Expected a draft with ${#files[@]} uploaded assets." >&2
    exit 1
fi

for file in "${files[@]}"; do
    digest=$(sha256sum "$file")

    if ! jq -e --arg name "$file" --arg digest "sha256:${digest%% *}" \
        'any(.assets[]; .name == $name and .state == "uploaded" and .digest == $digest)' <<< "$assets" >/dev/null; then
        echo "Upload verification failed for $file." >&2
        exit 1
    fi
done

check_tag

id=$(jq -er .databaseId <<< "$assets")

gh api --method PATCH "$api/releases/$id" -F draft=false --jq .html_url
