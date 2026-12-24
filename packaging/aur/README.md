# Arch Linux packaging

## Build locally

From the repository root, with `base-devel`, Git, stable Cargo and the dependencies in `PKGBUILD` installed:

```sh
bash packaging/aur/prepare-source.sh
cd packaging/aur
makepkg --cleanbuild
```

The script creates a source archive from the working tree, including uncommitted source edits.
`makepkg` checks the archive and service file against the recorded checksums. Cargo fetches the locked dependencies
in `prepare()`. Compilation and tests run offline. Use `CARGO_NET_OFFLINE=true makepkg --cleanbuild` with a warm cache.

Review the package with `pacman -Qip` and `pacman -Qlp` before installing it with `pacman -U`.
This package owns `/usr/bin/yubikey-touch-dialog` and the systemd user unit of the same name.
It replaces any installed package named `yubikey-touch-dialog`, including local builds with a higher version number.

## Run the monitor

Run `yubikey-touch-dialog --check` to check device access, or `yubikey-touch-dialog --demo` to preview the reminder.
Installation prints instructions and leaves activation to each user. Run the following commands without `sudo`
in a desktop session that starts `graphical-session.target`:

```sh
systemctl --user daemon-reload
systemctl --user enable --now yubikey-touch-dialog.service
```

After upgrading, wait for pending authentication to finish, then reload the unit and restart the monitor only if active:

```sh
systemctl --user daemon-reload
systemctl --user try-restart yubikey-touch-dialog.service
```

Use `systemctl --user disable --now yubikey-touch-dialog.service` to stop automatic startup.
For desktops without `graphical-session.target`, start `yubikey-touch-dialog --fido` from the desktop's autostart settings.

## Prepare an AUR submission

Keep `pkgver` in sync with the Cargo workspace version. Reset `pkgrel` to `1` for a new release and increment it
for packaging-only updates. Review the archive contents with `tar -tf` before publishing.

1. Before tagging, regenerate the local archive with `bash packaging/aur/prepare-source.sh` from the repository root.
   From `packaging/aur`, review both source files, run `updpkgsums` (pacman-contrib) and `makepkg --printsrcinfo > .SRCINFO`.
   Include both metadata files in the tagged commit. Use the default local `SRCDEST` to avoid stale downloads.
2. Enable immutable releases in the GitHub repository settings before pushing a `v<version>` tag (for example `v0.1.0`).
   The Publish workflow checks the tag, builds executables, `.deb` and Arch packages for x86-64 and ARM64, and uploads them with the
   exact source archive and `SHA256SUMS` to a draft. It verifies the uploads before publishing. A retry can finish
   a draft. A published release requires a new version for any file changes.
3. After publication, confirm `makepkg --verifysource` works in a fresh directory containing the four files below.
   Use the release asset URL in `PKGBUILD`. GitHub's automatic source archives have different contents.
4. Build in a clean Arch chroot and run `namcap` on the recipe and the package.
5. Submit only `PKGBUILD`, `.SRCINFO`, `yubikey-touch-dialog.install`, and `yubikey-touch-dialog.service` to the AUR repository.
   Keep the source archive, binaries and build directories out of AUR Git.
