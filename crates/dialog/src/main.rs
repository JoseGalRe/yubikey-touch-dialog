mod i18n;
mod requester;
mod window;

use i18n::TEXT;
use rustix::event::{PollFd, PollFlags, Timespec, poll};
use std::env;
use std::io::{self, Read, Write};
use std::os::fd::AsFd;
use std::process::{Child, Command, Stdio};
use yubikey_detector::{Detector, Event};

struct Window {
    child: Child,
    target: Option<requester::Target>,
}

impl Drop for Window {
    fn drop(&mut self) {
        // Reap the old process before creating another confirmation channel.
        drop(self.child.stdin.take());
        let mut fds = [PollFd::new(self.child.stdout.as_ref().unwrap(), PollFlags::empty())];

        if !matches!(poll(&mut fds, Some(&Timespec { tv_sec: 1, tv_nsec: 0 })), Ok(1))
            && let Err(error) = self.child.kill()
        {
            eprintln!("{}: {error}", TEXT.close_error);
        }

        if let Err(error) = self.child.wait() {
            eprintln!("{}: {error}", TEXT.wait_error);
        }
    }
}

impl Window {
    fn start(detector: &Detector) -> io::Result<Self> {
        let (text, target) = requester::identify(detector.single());

        let child = Command::new(env::current_exe()?)
            .arg("--window")
            .env("GSK_RENDERER", "cairo")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()?;

        let mut window = Self { child, target };

        let pid = window.target.as_ref().map_or(0, requester::Target::pid);
        let input = window.child.stdin.as_mut().unwrap();

        input.write_all(&pid.to_le_bytes())?;
        input.write_all(&(text.len() as u32).to_le_bytes())?;
        input.write_all(text.as_bytes())?;

        Ok(window)
    }

    fn response(&mut self, detector: &Detector) -> io::Result<bool> {
        let mut response = [0];

        if self.child.stdout.as_mut().unwrap().read(&mut response)? == 0 {
            return Ok(false);
        }

        if response[0] == b'!'
            && let Some(target) = self.target.take()
        {
            let status = match target.interrupt(detector) {
                Ok(()) => b'+',
                Err(error) => {
                    eprintln!("{}: {error}", TEXT.interrupt_error);

                    b'-'
                }
            };

            self.child.stdin.as_mut().unwrap().write_all(&[status])?;
        }

        Ok(true)
    }
}

fn monitor(mut detector: Detector) -> io::Result<()> {
    let mut window: Option<Window> = None;

    loop {
        let input = window
            .as_ref()
            .and_then(|window| window.child.stdout.as_ref())
            .map(AsFd::as_fd);

        match detector.wait(input)? {
            Event::Ending => {
                if let Some(child) = &mut window {
                    child.target = None;

                    if child.child.stdin.as_mut().unwrap().write_all(b".").is_err() {
                        window = None;
                    }
                }
            }
            event @ (Event::Started | Event::Changed) => {
                if event == Event::Changed && window.is_none() {
                    continue;
                }

                drop(window.take());

                if detector.single().is_some() || detector.active() > 1 {
                    match Window::start(&detector) {
                        Ok(child) => window = Some(child),
                        Err(error) => eprintln!("{}: {error}", TEXT.show_error),
                    }
                }
            }
            Event::Input => match window.as_mut().unwrap().response(&detector) {
                Ok(true) => {}
                Ok(false) => window = None,
                Err(error) => {
                    eprintln!("{}: {error}", TEXT.channel_error);
                    window = None;
                }
            },
        }
    }
}

fn main() -> io::Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();

    match args.first().map(String::as_str).filter(|_| args.len() == 1) {
        None if args.is_empty() => monitor(Detector::new()?),
        Some("--fido") => monitor(Detector::new()?),
        Some("--check") => {
            println!("{}: {}", TEXT.interfaces, Detector::new()?.device_count());

            Ok(())
        }
        Some("--window") => window::run(false),
        Some("--demo") => window::run(true),
        _ => Err(io::Error::other(format!(
            "{}: yubikey-touch-dialog [--fido | --check | --demo]",
            TEXT.usage
        ))),
    }
}
