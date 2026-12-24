mod en;
mod es;

use std::sync::LazyLock;

pub static TEXT: LazyLock<&Messages> = LazyLock::new(|| select(adw::glib::language_names()));

fn select(languages: impl IntoIterator<Item = impl AsRef<str>>) -> &'static Messages {
    for language in languages {
        let code = language.as_ref().split(['_', '-', '.', '@']).next().unwrap_or_default();

        if code.eq_ignore_ascii_case("es") {
            return &es::TEXT;
        }

        if code.eq_ignore_ascii_case("en") || matches!(code, "C" | "POSIX") {
            break;
        }
    }

    &en::TEXT
}

pub struct Messages {
    pub demo: &'static str,
    pub requester: &'static str,
    pub unknown: &'static str,
    pub process: &'static str,
    pub command: &'static str,
    pub parent: &'static str,
    pub parent_command: &'static str,
    pub unavailable: &'static str,
    pub key: &'static str,
    pub prompt: &'static str,
    pub waiting: &'static str,
    pub hide: &'static str,
    pub interrupt_ssh: &'static str,
    pub confirm_title: &'static str,
    pub confirm_body: fn(i32) -> String,
    pub back: &'static str,
    pub interrupt: &'static str,
    pub requesting: &'static str,
    pub request_failed: &'static str,
    pub request_changed: &'static str,
    pub sent: &'static str,
    pub failed: &'static str,
    pub disclaimer: &'static str,
    pub no_pin: &'static str,
    pub interfaces: &'static str,
    pub usage: &'static str,
    pub close_error: &'static str,
    pub wait_error: &'static str,
    pub interrupt_error: &'static str,
    pub show_error: &'static str,
    pub channel_error: &'static str,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn regional_spanish_and_preference_order() {
        assert_ne!(es::TEXT.prompt, en::TEXT.prompt);

        for locale in ["es", "es_SV.UTF-8", "es-CR", "ES_mx", "es_ES@euro"] {
            assert_eq!(select(["fr", locale, "en"]).prompt, es::TEXT.prompt);
        }

        assert_eq!(select(["en_GB", "es"]).prompt, "Touch your YubiKey to continue.");
    }

    #[test]
    fn english_fallback_and_confirmation_pid() {
        for locale in ["", "C", "POSIX", "fr_FR", "est"] {
            assert_eq!(select([locale]).waiting, "Waiting for touch…");
        }

        assert_eq!(select(std::iter::empty::<&str>()).hide, "Hide");

        for locale in ["en", "es"] {
            assert!((select([locale]).confirm_body)(41603).contains("ssh-sk-helper (PID 41603)"));
        }
    }
}
