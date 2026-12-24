use crate::i18n::TEXT;
use adw::{gio, glib, gtk, prelude::*};
use glib::{ControlFlow, IOCondition};
use gtk::Orientation::{Horizontal, Vertical};
use rustix::event::{PollFd, PollFlags, Timespec, poll};
use std::io::{self, Read, Write};

fn label(text: &str) -> gtk::Label {
    gtk::Label::builder()
        .label(text)
        .xalign(0.0)
        .wrap(true)
        .wrap_mode(gtk::pango::WrapMode::WordChar)
        .build()
}

fn scroll(child: &impl IsA<gtk::Widget>, height: i32) -> gtk::ScrolledWindow {
    gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .propagate_natural_height(true)
        .max_content_height(height)
        .child(child)
        .build()
}

fn confirm(window: &adw::Window, pid: i32, button: &gtk::Button, waiting: &gtk::Label) {
    let body = (TEXT.confirm_body)(pid);
    let alert = adw::AlertDialog::new(Some(TEXT.confirm_title), Some(&body));

    alert.add_response("back", TEXT.back);
    alert.add_response("interrupt", TEXT.interrupt);
    alert.set_default_response(Some("back"));
    alert.set_close_response("back");
    alert.set_response_appearance("interrupt", adw::ResponseAppearance::Destructive);

    let waiting = waiting.clone();
    let button = button.clone();

    alert.connect_response(Some("interrupt"), move |_, _| {
        if !button.is_visible() {
            return;
        }

        button.set_visible(false);


        let mut output = io::stdout().lock();
        let message = if output.write_all(b"!").and_then(|_| output.flush()).is_ok() {
            TEXT.requesting
        } else {
            TEXT.request_failed
        };

        waiting.set_text(message);
    });

    alert.present(Some(window));
}

fn initial(mut input: impl Read) -> io::Result<(i32, String)> {
    let mut bytes = [0; 4];

    input.read_exact(&mut bytes)?;

    let pid = i32::from_le_bytes(bytes);

    input.read_exact(&mut bytes)?;

    let size = u32::from_le_bytes(bytes);

    if size > 65536 || pid < 0 {
        return Err(io::ErrorKind::InvalidData.into());
    }

    let mut text = vec![0; size as usize];

    input.read_exact(&mut text)?;

    Ok((pid, String::from_utf8(text).map_err(|_| io::ErrorKind::InvalidData)?))
}

pub fn run(demo: bool) -> io::Result<()> {
    let (pid, text) = if demo {
        (0, TEXT.unknown.into())
    } else {
        initial(io::stdin().lock())?
    };

    adw::init().map_err(io::Error::other)?;

    let main_loop = glib::MainLoop::new(None, false);
    let window_title = if demo { TEXT.demo } else { "YubiKey" };

    let window = adw::Window::builder().default_width(560).title(window_title).build();

    let layout = gtk::Box::new(Vertical, 0);
    let header = adw::HeaderBar::builder().decoration_layout(":close").build();

    layout.append(&header);

    let content = gtk::Box::builder()
        .orientation(Vertical)
        .margin_top(28)
        .margin_bottom(28)
        .margin_start(28)
        .margin_end(28)
        .build();

    let heading = label(TEXT.requester);
    heading.add_css_class("heading");
    heading.set_margin_bottom(8);
    content.append(&heading);

    let requester = label(&text);
    requester.set_selectable(true);
    requester.set_max_width_chars(64);
    content.append(&scroll(&requester, 144));

    gio::resources_register_include!("resources.gresource").map_err(io::Error::other)?;
    gtk::IconTheme::for_display(&WidgetExt::display(&window)).add_resource_path("/org/yubikey/dialog/icons");

    let icon = gtk::Image::from_icon_name("yubikey-touch-symbolic");
    icon.set_pixel_size(128);
    icon.set_halign(gtk::Align::Center);
    icon.set_margin_top(28);
    icon.set_margin_bottom(20);
    icon.update_property(&[gtk::accessible::Property::Label(TEXT.key)]);
    content.append(&icon);

    let title = gtk::Label::new(Some(TEXT.prompt));
    title.set_wrap(true);
    title.set_justify(gtk::Justification::Center);
    title.add_css_class("title-2");
    content.append(&title);

    let status = gtk::Box::new(Horizontal, 8);
    status.set_halign(gtk::Align::Center);
    status.set_margin_top(16);

    let spinner = gtk::Spinner::new();

    if let Some(settings) = gtk::Settings::default() {
        settings.set_gtk_label_select_on_focus(false);
        settings
            .bind_property("gtk-enable-animations", &spinner, "spinning")
            .sync_create()
            .build();
    }

    status.append(&spinner);

    let waiting = gtk::Label::new(Some(TEXT.waiting));
    status.append(&waiting);
    content.append(&status);

    let actions = gtk::Box::new(Horizontal, 12);
    actions.set_halign(gtk::Align::End);
    actions.set_margin_top(24);

    let hide = gtk::Button::with_label(TEXT.hide);
    let quit = main_loop.clone();
    hide.connect_clicked(move |_| quit.quit());
    actions.append(&hide);

    let button = gtk::Button::with_label(TEXT.interrupt_ssh);

    if pid > 0 {
        button.add_css_class("destructive-action");

        let weak = window.downgrade();
        let waiting = waiting.clone();

        button.connect_clicked(move |button| {
            if let Some(parent) = weak.upgrade() {
                confirm(&parent, pid, button, &waiting);
            }
        });
        actions.append(&button);
    }

    content.append(&actions);

    let footer = gtk::Box::new(Vertical, 12);
    footer.set_margin_top(28);

    for message in [TEXT.disclaimer, TEXT.no_pin] {
        let caption = label(message);
        caption.add_css_class("caption");
        footer.append(&caption);
    }

    content.append(&footer);
    layout.append(&scroll(&content, 640));
    window.set_content(Some(&layout));

    let quit = main_loop.clone();
    window.connect_close_request(move |_| {
        quit.quit();

        glib::Propagation::Proceed
    });

    if !demo {
        let stdin = io::stdin();
        let mut fds = [PollFd::new(&stdin, PollFlags::empty())];

        if poll(&mut fds, Some(&Timespec::default()))? > 0 {
            return Ok(());
        }

        let quit = main_loop.clone();
        let weak = window.downgrade();

        glib_unix::unix_fd_add_local(0, IOCondition::IN | IOCondition::HUP | IOCondition::ERR, move |_, flags| {
            let mut byte = [0];

            if flags != IOCondition::IN || io::stdin().read_exact(&mut byte).is_err() {
                quit.quit();
                return ControlFlow::Break;
            }

            if byte[0] == b'.' {
                button.set_visible(false);

                if let Some(window) = weak.upgrade()
                    && let Some(dialog) = window.visible_dialog()
                {
                    dialog.force_close();
                }

                return ControlFlow::Continue;
            }

            waiting.set_wrap(true);

            let message = if byte[0] == b'+' { TEXT.sent } else { TEXT.failed };

            waiting.set_text(message);

            ControlFlow::Continue
        });
    }

    window.present();
    main_loop.run();

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_complete_bounded_messages() {
        assert_eq!(initial(&b"\x01\0\0\0\x02\0\0\0ok"[..]).unwrap(), (1, "ok".into()));
        assert!(initial(&b"\0\0\0\0\x02\0\0\0x"[..]).is_err());
        assert!(initial(&b"\0\0\0\0\xff\xff\xff\xff"[..]).is_err());
        assert!(initial(&b"\0\0\0\0\x01\0\0\0\xff"[..]).is_err());
    }
}
