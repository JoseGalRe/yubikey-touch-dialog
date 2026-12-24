use super::Messages;

pub static TEXT: Messages = Messages {
    demo: "YubiKey — demo",
    requester: "Possible requester",
    unknown: "Not enough information to identify the requester.",
    process: "Process",
    command: "Command",
    parent: "Parent process",
    parent_command: "Parent command",
    unavailable: "unavailable",
    key: "USB security key",
    prompt: "Touch your YubiKey to continue.",
    waiting: "Waiting for touch…",
    hide: "Hide",
    interrupt_ssh: "Interrupt SSH…",
    confirm_title: "Interrupt this SSH helper?",
    confirm_body: |pid| {
        format!(
            "Only ssh-sk-helper (PID {pid}) will receive SIGTERM.\n\n\
             The SSH connection may fail or retry. The parent process and other programs will keep running."
        )
    },
    back: "Back",
    interrupt: "Interrupt",
    requesting: "Requesting SSH helper interruption…",
    request_failed: "Could not request an interruption.",
    request_changed: "The request changed",
    sent: "Sent SIGTERM to the SSH helper. The application may retry.",
    failed: "Could not interrupt the SSH helper. No other process was terminated.",
    disclaimer: "The list may include intermediary processes or programs unrelated to this request.",
    no_pin: "This reminder never asks for a PIN or password.",
    interfaces: "Available FIDO interfaces",
    usage: "Usage",
    close_error: "Could not close the window",
    wait_error: "Could not wait for the window to close",
    interrupt_error: "Could not interrupt SSH",
    show_error: "Could not show the reminder",
    channel_error: "Window communication failed",
};
