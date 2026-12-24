# Changelog

## [0.1.0] - 2026-12-24

First release of YubiKey Touch Dialog for Linux. Get a desktop reminder when a WebAuthn sign-in or SSH operation
is waiting for a touch on your security key.

### Touch reminders

- Detect FIDO2 and U2F touch requests directly from Linux HID reports, without a separate detector service.
- Track connected keys, hotplug events and permission changes. The monitor never writes to the key.
- Open a temporary GTK 4 and libadwaita window only when needed. The reminder closes after the final response
  or when the request expires.
- Show possible requesting processes and their commands when available. Verify the operation before touching the key.
- Hide the reminder without interrupting authentication, or confirm an interruption for a single verified SSH helper
  at `/usr/lib/ssh/ssh-sk-helper`.
- Select English or Spanish from the desktop language preferences, with English as the fallback.

### Installation

- Download a Linux executable, Ubuntu 24.04 `.deb` or Arch Linux `.pkg.tar.zst` for x86-64 or ARM64.
  Verify the download against `SHA256SUMS`. The executables require compatible GTK 4 and libadwaita libraries.
- Run `yubikey-touch-dialog --check` to check device access or `yubikey-touch-dialog --demo` to preview the window.
- Start the monitor with `yubikey-touch-dialog --fido`. Both package formats include an optional systemd user service.

[0.1.0]: https://github.com/JoseGalRe/yubikey-touch-dialog/releases/tag/v0.1.0
