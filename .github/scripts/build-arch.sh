#!/usr/bin/env bash
set -euo pipefail

arch=$(uname -m)
name=yubikey-touch-dialog
version=${RELEASE_TAG#v}
archive="$name-$version.tar.gz"

bash packaging/aur/prepare-source.sh
mkdir -p dist

case "$arch" in
    x86_64)
        image=archlinux:base-devel@sha256:754e5935939a70ad97ee24578ecab61bd0d04575d9d6ad0a4063bda57c825d36
        cp "packaging/aur/$archive" dist/
        ;;
    aarch64)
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

        gpgv --keyring "$work/keys.gpg" --status-fd 1 "$work/rootfs.sig" "$work/rootfs.tar.gz" |
            grep -F '[GNUPG:] VALIDSIG 68B3537F39A313B3E574D06777193F152BDBE6A6 '

        image=$(docker import "$work/rootfs.tar.gz")
        ;;
    *) exit 1 ;;
esac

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
    useradd -m builder
    chown builder /work
    runuser -u builder -- makepkg --printsrcinfo | diff -u .SRCINFO -
    runuser -u builder -- makepkg --cleanbuild --nosign
'
cp "packaging/aur/$name-$version-"*-"$arch.pkg.tar.zst" dist/
