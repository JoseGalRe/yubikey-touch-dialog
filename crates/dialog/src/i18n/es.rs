use super::Messages;

pub static TEXT: Messages = Messages {
    demo: "YubiKey — prueba",
    requester: "Posible solicitante",
    unknown: "No identificado (sin indicios suficientes).",
    process: "Proceso",
    command: "Comando",
    parent: "Proceso padre",
    parent_command: "Comando padre",
    unavailable: "no disponible",
    key: "Llave de seguridad USB",
    prompt: "Toca tu YubiKey para continuar.",
    waiting: "Esperando el toque…",
    hide: "Ocultar aviso",
    interrupt_ssh: "Interrumpir SSH…",
    confirm_title: "¿Interrumpir este helper SSH?",
    confirm_body: |pid| {
        format!(
            "Se enviará SIGTERM solo a ssh-sk-helper (PID {pid}).\n\n\
             La conexión SSH puede fallar o reintentar. No se terminará el proceso padre ni otros programas."
        )
    },
    back: "Volver",
    interrupt: "Interrumpir",
    requesting: "Solicitando interrupción del helper SSH…",
    request_failed: "No se pudo solicitar la interrupción.",
    request_changed: "La solicitud cambió",
    sent: "SIGTERM enviado al helper SSH. La aplicación podría reintentar.",
    failed: "No se pudo interrumpir el helper SSH. No se terminó ningún otro proceso.",
    disclaimer: "Información orientativa: puede mostrar intermediarios o procesos ajenos a esta solicitud.",
    no_pin: "Este aviso no solicita PIN ni contraseña.",
    interfaces: "Interfaces FIDO disponibles",
    usage: "Uso",
    close_error: "No se pudo cerrar la ventana",
    wait_error: "No se pudo esperar a la ventana",
    interrupt_error: "No se pudo interrumpir SSH",
    show_error: "No se pudo mostrar el aviso",
    channel_error: "Falló el canal de la ventana",
};
