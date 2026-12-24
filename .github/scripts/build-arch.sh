#!/usr/bin/env bash
set -euo pipefail

arch=$(uname -m)
name=yubikey-touch-dialog
version=${RELEASE_TAG#v}
archive="$name-$version.tar.gz"
pkgrel=$(awk '$1 == "pkgrel" { print $3 }' packaging/aur/.SRCINFO)

if [[ ! $pkgrel =~ ^[0-9]+$ ]]; then
    echo "Invalid pkgrel in packaging/aur/.SRCINFO: $pkgrel" >&2
    exit 1
fi

package="$name-$version-$pkgrel-$arch.pkg.tar.zst"

bash packaging/aur/prepare-source.sh
mkdir -p dist

if [[ $arch == x86_64 ]]; then
    image=archlinux:base-devel@sha256:754e5935939a70ad97ee24578ecab61bd0d04575d9d6ad0a4063bda57c825d36
    cp "packaging/aur/$archive" dist/
elif [[ $arch == aarch64 ]]; then
    # Import only a root filesystem signed by the Arch Linux ARM build system.
    work=$(mktemp -d)

    trap 'rm -rf -- "$work"' EXIT

    url=https://mirrors.dotsrc.org/archlinuxarm/os/ArchLinuxARM-aarch64-latest.tar.gz
    keyring=https://raw.githubusercontent.com/archlinuxarm/archlinuxarm-keyring/91e6b11698f8df66042d56aaa56fbe9c9263847d

    # The upstream .gpg file is ASCII-armored; gpgv expects a binary keyring.
    curl -fsSL --retry 3 "$keyring/archlinuxarm.gpg" |
        gpg --batch --dearmor --output "$work/keys.gpg"
    curl -fsSL --retry 3 "$url.sig" -o "$work/rootfs.sig"
    curl -fsSL --retry 3 "$url" -o "$work/rootfs.tar.gz"

    if ! gpgv --keyring "$work/keys.gpg" --status-fd 1 "$work/rootfs.sig" "$work/rootfs.tar.gz" |
        grep -F '[GNUPG:] VALIDSIG 68B3537F39A313B3E574D06777193F152BDBE6A6 '; then
        echo "Arch Linux ARM root filesystem signature verification failed." >&2
        exit 1
    fi

    image=$(docker import "$work/rootfs.tar.gz")
    rm -- "$work/rootfs.tar.gz"
else
    echo "Unsupported Arch Linux architecture: $arch" >&2
    exit 1
fi

docker run --rm -v "$PWD/packaging/aur:/work" -w /work "$image" /bin/bash -euo pipefail -c '
    pacman_args=(-Syu --needed --noconfirm)

    if [[ $(uname -m) == aarch64 ]]; then
        pacman-key --init
        pacman-key --populate archlinuxarm
        echo "Server = https://mirrors.dotsrc.org/archlinuxarm/\$arch/\$repo" > /etc/pacman.d/mirrorlist

        # The hosted ARM runner rejects Landlock rules inside this container.
        pacman_args+=(--disable-sandbox-filesystem)
    fi

    pacman "${pacman_args[@]}" base-devel rust gtk4 libadwaita glib2-devel
    rm -f -- /var/cache/pacman/pkg/*.pkg.tar.*
    useradd -m builder
    chown builder /work

    # Arch Linux ARM defaults to .xz. Publish the same format on both architectures.
    build=(runuser -u builder -- env PKGEXT=.pkg.tar.zst makepkg)

    if ! "${build[@]}" --printsrcinfo | diff -u .SRCINFO -; then
        echo "PKGBUILD and .SRCINFO are out of sync." >&2
        exit 1
    fi

    packages=$("${build[@]}" --packagelist)

    if ! grep -Fx "/work/$1" <<< "$packages"; then
        echo "Expected /work/$1, but makepkg listed: $packages" >&2
        exit 1
    fi

    "${build[@]}" --cleanbuild --clean --nosign
' bash "$package"
cp "packaging/aur/$package" dist/
