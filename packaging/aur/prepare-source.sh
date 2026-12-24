#!/usr/bin/env bash
set -euo pipefail

cd -- "$(dirname -- "$0")/../.."
name=yubikey-touch-dialog
package_id=$(cargo pkgid --locked --offline -p "$name")
version=${package_id##*#}
version=${version##*@}
release="$name-$version"
archive="packaging/aur/$release.tar.gz"

# Include local edits and the images referenced by the packaged README.
files=(
    Cargo.toml Cargo.lock LICENSE THIRD_PARTY_NOTICES README.md packaging/aur/README.md
    docs/assets/{architecture-dark.svg,architecture-light.svg,webauthn.png,ssh.png}
    crates/detector/{Cargo.toml,src}
    crates/dialog/{Cargo.toml,build.rs,src,assets}
)

git ls-files -z --cached --others --exclude-standard -- "${files[@]}" |
    LC_ALL=C sort -zu |
    tar --format=gnu --mtime=@0 --owner=0 --group=0 --numeric-owner \
    --mode='u+rwX,go+rX,go-w' --transform="s|^|$release/|" \
    -cf - --null -T - | gzip -n > "$archive"

sha256sum "$archive"
