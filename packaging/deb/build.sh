#!/usr/bin/env bash
set -euo pipefail

cd -- "$(dirname -- "$0")/../.."

name=yubikey-touch-dialog
version=$(cargo metadata --locked --no-deps --format-version 1 | jq -er --arg name "$name" '.packages[] | select(.name == $name) | .version')
arch=$(dpkg --print-architecture)

machine=$(uname -m)

if [[ $machine:$arch != x86_64:amd64 && $machine:$arch != aarch64:arm64 ]]; then
    echo "Unsupported native Debian architecture: $machine:$arch" >&2
    exit 1
fi

out="$PWD/dist"
binary="$out/$name-$version-linux-$machine"
package="$out/${name}_${version}-1_$arch.deb"
work=$(mktemp -d)

trap 'rm -rf -- "$work"' EXIT

root="$work/package"
docs="$root/usr/share/doc/$name"

install -Dm755 "target/release/$name" "$binary"
install -Dm755 "$binary" "$root/usr/bin/$name"
install -Dm644 "packaging/aur/$name.service" "$root/usr/lib/systemd/user/$name.service"
install -Dm644 -t "$docs" README.md
install -Dm644 -t "$docs/docs/assets" docs/assets/*
install -Dm644 -t "$docs/packaging/aur" packaging/aur/README.md

cat LICENSE THIRD_PARTY_NOTICES > "$docs/copyright"

# Resolve library requirements against the distribution that built the executable.
cd "$work"
mkdir debian package/DEBIAN
cat > debian/control <<EOF
Source: $name
Section: utils
Priority: optional
Maintainer: YubiKey Touch Dialog contributors <JoseGalRe@users.noreply.github.com>

Package: $name
Architecture: any
Description: Desktop touch reminders for WebAuthn and SSH with FIDO security keys
EOF
dependencies=$(dpkg-shlibdeps -O "package/usr/bin/$name")

if [[ $dependencies != shlibs:Depends=?* ]]; then
    echo "dpkg-shlibdeps did not report any shared library dependencies." >&2
    exit 1
fi

{
    echo "Package: $name"
    echo "Version: $version-1"
    echo "Architecture: $arch"
    grep -E '^(Section|Priority|Maintainer|Description):' debian/control
    echo "Depends: ${dependencies#shlibs:Depends=}"
    echo "Homepage: https://github.com/JoseGalRe/yubikey-touch-dialog"
} > package/DEBIAN/control

dpkg-deb --root-owner-group --build package "$package"
dpkg-deb --info "$package"
dpkg-deb --extract "$package" extracted

if ! cmp "$binary" "extracted/usr/bin/$name"; then
    echo "The packaged executable differs from the release binary." >&2
    exit 1
fi

if ! cmp "package/usr/lib/systemd/user/$name.service" "extracted/usr/lib/systemd/user/$name.service"; then
    echo "The packaged systemd unit differs from the original." >&2
    exit 1
fi
