# YubiKey Touch Dialog

A Linux desktop reminder for WebAuthn and SSH operations that need a touch on a FIDO security key.
The monitor listens for user presence requests without starting an authentication or writing to the key.
Other FIDO operations can trigger the same reminder.

## Build and run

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

### Arch Linux

The [Arch packaging guide](packaging/aur/README.md) covers local builds and the optional systemd user service.
After installation, enable the monitor from your graphical session:

```sh
systemctl --user daemon-reload
systemctl --user enable --now yubikey-touch-dialog.service
```

The package leaves existing user units and overrides in place. Check `systemctl --user cat yubikey-touch-dialog.service`
if your session still runs a manually installed binary. The packaged unit runs `/usr/bin/yubikey-touch-dialog --fido`.

## Language

The dialog and command-line messages use the first supported language in your session's preference list.
English and Spanish are available, including regional variants. The fallback is English.
Preview either language without changing your session settings:

```sh
LANGUAGE=en target/release/yubikey-touch-dialog --demo
LANGUAGE=es target/release/yubikey-touch-dialog --demo
```

The executable embeds the translations from `crates/dialog/src/i18n/`.

## How it works

The detector in `crates/detector` tracks device connections, removals, and permission changes.
It reads up to nine bytes from each report on a verified FIDO interface. A request expires after two seconds
without an update. The reminder closes 200 ms after the final response. The same executable runs the window
in a temporary process so the desktop can reclaim its memory when the window closes.

The dialog lists possible requesters based on which of your processes have the Yubico device open.
Command arguments may contain sensitive information. Verify the operation independently before touching the key.

Hiding the reminder leaves authentication running. Interrupting SSH requires your confirmation, a single pending
request, and one verified candidate at `/usr/lib/ssh/ssh-sk-helper`. A change to the request invalidates the action.

## Development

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
