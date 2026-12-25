# YubiKey Touch Dialog

A Linux desktop reminder for WebAuthn and SSH operations that need a touch on a FIDO security key.
The monitor listens for user presence requests without starting an authentication or writing to the key.
Other FIDO operations can trigger the same reminder.

## How it works

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/assets/architecture-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="docs/assets/architecture-light.svg" />
    <img src="docs/assets/architecture-dark.svg" width="100%" alt="A browser or SSH client talks directly to the security key. The monitor reads FIDO reports, opens a temporary GTK reminder when a touch is needed and closes it after the final response." />
  </picture>
</p>

The monitor starts the GTK window in a separate process only when a key needs a touch.
The window closes 200 ms after the final response, freeing its memory. A request expires after two seconds
without an update.

## WebAuthn and SSH reminders

<p align="center">
  <img src="docs/assets/webauthn.png" width="48%" alt="WebAuthn reminder showing Firefox as a possible requester">
  <img src="docs/assets/ssh.png" width="48%" alt="SSH reminder showing the SSH helper and the Interrupt SSH button">
</p>

The screenshots use example processes and commands. **Hide** dismisses the reminder and leaves the request running.
The dialog lists possible requesters based on which of your processes have the Yubico device open.
Command arguments may contain sensitive information. Verify the operation independently before touching the key.

**Interrupt SSH…** requires confirmation, a single pending request and one verified candidate at
`/usr/lib/ssh/ssh-sk-helper`. A change to the request invalidates the action. Distributions that install the helper
elsewhere still get reminders without the interrupt action.

## Install a release

Choose one installation method:

- [Ubuntu 24.04](#ubuntu-2404) — install a `.deb` with APT.
- [Arch Linux and Omarchy](#arch-linux-and-omarchy) — install a `.pkg.tar.zst` with pacman.
- [Standalone executable](#standalone-executable) — run without installing a system package.

From the [latest release](https://github.com/JoseGalRe/yubikey-touch-dialog/releases/latest), download
`SHA256SUMS` and **one** file matching your system below. Put both in a new, empty directory.
Open a terminal there and verify the download:

```sh
sha256sum --check --ignore-missing SHA256SUMS
```

Continue only if your file is listed as `OK`. Keep its original filename until verification is complete.

### Ubuntu 24.04

Run `dpkg --print-architecture`. Download the file ending in `_amd64.deb` for `amd64` or `_arm64.deb` for `arm64`.
After verification, install the package and preview the dialog:

```sh
sudo apt install ./yubikey-touch-dialog_*_"$(dpkg --print-architecture)".deb
yubikey-touch-dialog --demo
```

To receive reminders automatically, [enable the user service](#start-at-login).

### Arch Linux and Omarchy

Run `uname -m`. Download the file ending in `-x86_64.pkg.tar.zst` for `x86_64` or `-aarch64.pkg.tar.zst` for `aarch64`.
After verification, install the package and preview the dialog:

```sh
sudo pacman -U ./yubikey-touch-dialog-*-"$(uname -m)".pkg.tar.zst
yubikey-touch-dialog --demo
```

The package installs system-wide. Each user can [enable the monitor at login](#start-at-login).

### Standalone executable

Run `uname -m`. Download the file ending in `-linux-x86_64` or `-linux-aarch64` to match the result.
The executable is built on Ubuntu 24.04 and requires compatible system libraries, including GTK 4.10+
and libadwaita 1.5+.

After verification, run these commands as your regular user:

```sh
mv ./yubikey-touch-dialog-*-linux-"$(uname -m)" ./yubikey-touch-dialog
chmod +x ./yubikey-touch-dialog
./yubikey-touch-dialog --demo
./yubikey-touch-dialog --fido
```

Close the preview to start monitoring. Press `Ctrl+C` to stop. For automatic startup, add the executable's
absolute path followed by `--fido` to your desktop's autostart settings.

## Start at login

Both packages include a systemd user service. In a desktop session that starts `graphical-session.target`,
run these commands **without `sudo`**:

```sh
systemctl --user daemon-reload
systemctl --user enable --now yubikey-touch-dialog.service
systemctl --user is-active yubikey-touch-dialog.service
```

The last command should print `active`. To stop the monitor and disable automatic startup, run
`systemctl --user disable --now yubikey-touch-dialog.service`.

If your desktop does not start `graphical-session.target`, add `/usr/bin/yubikey-touch-dialog --fido`
to its autostart settings instead. Use only one startup method per session to avoid duplicate reminders.

The package leaves existing user units and overrides in place. Check `systemctl --user cat yubikey-touch-dialog.service`
if your session still runs a manually installed binary.

## Build from source

Install Rust with Cargo, `pkg-config`, `glib-compile-resources`, and the development files for GTK 4.10 or later
and libadwaita 1.5 or later.

```sh
cargo build --locked --release
target/release/yubikey-touch-dialog --check
target/release/yubikey-touch-dialog --demo
target/release/yubikey-touch-dialog --fido
```

- `--check` prints the number of accessible FIDO interfaces and exits. If it reports zero, check the connection
  and your session's permissions on `/dev/hidraw*`.
- `--demo` previews the reminder without accessing a key.
- `--fido` starts the monitor. This is also the default when you omit the arguments.
  Run one monitor per desktop session as your regular user to avoid duplicate reminders.

## Language

The dialog and command-line messages use the first supported language in your session's preference list.
English and Spanish are available, including regional variants. The fallback is English.
Preview either language without changing your session settings:

```sh
LANGUAGE=en target/release/yubikey-touch-dialog --demo
LANGUAGE=es target/release/yubikey-touch-dialog --demo
```

The executable embeds the translations from `crates/dialog/src/i18n/`.

## Development

The detector in `crates/detector` tracks device connections, removals, and permission changes.
It reads up to nine bytes from each report on a verified FIDO interface.
See the [Arch packaging guide](packaging/aur/README.md) for local builds and release preparation.
On Ubuntu 24.04 with `dpkg-dev` and `jq`, run `bash packaging/deb/build.sh` after the release build to create a `.deb`.

```sh
cargo test --locked --workspace
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo fmt --all --check
```

Cargo caches build artifacts in `target/` and uses incremental compilation in development.
Detector tests use synthetic reports.

## Acknowledgments and license

Maxim Baz's work on [yubikey-touch-detector](https://github.com/max-baz/yubikey-touch-detector)
inspired this project's approach to detecting when a security key is waiting for a touch.

The original code in this project is available under the [MIT License](LICENSE).
See [THIRD_PARTY_NOTICES](THIRD_PARTY_NOTICES) for the original ISC notice.
