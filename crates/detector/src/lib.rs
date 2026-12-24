//! Passive Linux FIDO touch monitoring.
mod fido;
mod hid;

use rustix::event::{PollFd, PollFlags, Timespec, poll};
use rustix::fs::inotify::{self, CreateFlags, WatchFlags};
use rustix::io::{Errno, read};
use std::fs::{self, File};
use std::io;
use std::os::fd::{BorrowedFd, OwnedFd};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

struct Device {
    path: PathBuf,
    file: File,
    wait: Option<fido::Wait>,
}

pub struct Detector {
    devices: Vec<Device>,
    hotplug: OwnedFd,
    scan: Instant,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Event {
    Started,
    Ending,
    Changed,
    Input,
}

impl Detector {
    pub fn new() -> io::Result<Self> {
        let hotplug = inotify::init(CreateFlags::NONBLOCK | CreateFlags::CLOEXEC)?;

        inotify::add_watch(
            &hotplug,
            "/dev",
            WatchFlags::CREATE | WatchFlags::DELETE | WatchFlags::ATTRIB | WatchFlags::MOVED_TO | WatchFlags::MOVED_FROM,
        )?;

        let mut detector = Self {
            devices: Vec::new(),
            hotplug,
            scan: Instant::now(),
        };

        detector.rescan(true)?;

        Ok(detector)
    }

    pub fn device_count(&self) -> usize {
        self.devices.len()
    }

    fn rescan(&mut self, initial: bool) -> io::Result<bool> {
        let mut changed = false;

        self.devices.retain(|device| {
            let keep = hid::same_node(&device.file, &device.path);

            changed |= !keep && device.wait.is_some();

            keep
        });

        self.scan = Instant::now() + Duration::from_secs(30);

        let entries = match fs::read_dir("/sys/class/hidraw") {
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(changed),
            result => result?,
        };

        for entry in entries {
            let entry = entry?;
            let path = Path::new("/dev").join(entry.file_name());

            if self.devices.iter().any(|device| device.path == path) {
                continue;
            }

            let Ok(bytes) = fs::read(entry.path().join("device/report_descriptor")) else {
                continue;
            };

            if !fido::descriptor(&bytes) {
                continue;
            }

            match hid::connect(&path, &bytes) {
                Ok(file) => self.devices.push(Device { file, path, wait: None }),
                Err(error) => {
                    if initial {
                        eprintln!("{}: {error}", path.display());
                    }

                    self.scan = Instant::now() + Duration::from_secs(1);
                }
            }
        }

        Ok(changed)
    }

    pub fn active(&self) -> usize {
        self.devices.iter().filter(|device| device.wait.is_some()).count()
    }

    pub fn single(&self) -> Option<&Path> {
        if self.active() != 1 {
            return None;
        }

        self.devices
            .iter()
            .find(|device| device.wait.is_some_and(|wait| !wait.ending && wait.deadline > Instant::now()))
            .map(|device| device.path.as_path())
    }

    /// Reject actions when a report, disconnect or permission change is pending.
    pub fn quiet(&self, path: &Path) -> bool {
        let mut fds = self.poll_fds();

        self.single() == Some(path)
            && self.devices.iter().all(|device| hid::same_node(&device.file, &device.path))
            && poll(&mut fds, Some(&Timespec::default())) == Ok(0)
    }

    fn poll_fds(&self) -> Vec<PollFd<'_>> {
        std::iter::once(PollFd::new(&self.hotplug, PollFlags::IN))
            .chain(self.devices.iter().map(|device| PollFd::new(&device.file, PollFlags::IN)))
            .collect()
    }

    /// Wait for a touch transition or optional controller input. Device events take priority.
    pub fn wait(&mut self, input: Option<BorrowedFd<'_>>) -> io::Result<Event> {
        loop {
            let deadline = self
                .devices
                .iter()
                .filter_map(|device| device.wait.map(|wait| wait.deadline))
                .fold(self.scan, Instant::min);

            let timeout = Timespec::try_from(deadline.saturating_duration_since(Instant::now()))
                .map_err(|_| io::ErrorKind::InvalidInput)?;

            let mut fds = self.poll_fds();

            if let Some(ref fd) = input {
                fds.push(PollFd::new(fd, PollFlags::IN));
            }

            match poll(&mut fds, Some(&timeout)) {
                Err(Errno::INTR) => continue,
                result => result?,
            };

            let events: Vec<_> = fds.iter().map(PollFd::revents).collect();
            let now = Instant::now();

            if !events[0].is_empty() {
                read(&self.hotplug, &mut [0u8; 8192])?;
                self.scan = now;
            }

            let mut changed = false;
            let mut started = false;
            let mut ending = false;

            for index in (0..self.devices.len()).rev() {
                let device = &mut self.devices[index];
                let flags = events[index + 1];

                if device.wait.is_some_and(|wait| wait.deadline <= now) {
                    device.wait = None;
                    changed = true;
                }

                if flags.is_empty() {
                    continue;
                }

                // hidraw discards the remainder; read only the status header.
                let mut header = [0u8; 9];

                if flags == PollFlags::IN && hid::same_node(&device.file, &device.path) {
                    match read(&device.file, &mut header) {
                        Ok(n) if n > 0 => {
                            if fido::update(&mut device.wait, &header[..n], now) {
                                changed = true;
                                started |= device.wait.is_some_and(|wait| !wait.ending);
                                ending |= device.wait.is_some_and(|wait| wait.ending);
                            }

                            continue;
                        }
                        Err(Errno::AGAIN | Errno::INTR) => continue,
                        _ => {}
                    }
                }

                changed |= self.devices.swap_remove(index).wait.is_some();

                self.scan = now + Duration::from_secs(1);
            }

            if self.scan <= now {
                changed |= self.rescan(false)?;
            }

            if changed {
                let event = if started {
                    Event::Started
                } else if ending {
                    Event::Ending
                } else {
                    Event::Changed
                };

                return Ok(event);
            }

            if input.is_some() && events.last().is_some_and(|flags| !flags.is_empty()) {
                return Ok(Event::Input);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::fd::AsFd;
    use std::os::unix::net::UnixStream;

    #[test]
    fn overlapping_keys_and_disconnect_take_priority_over_input() {
        let mut detector = Detector {
            devices: Vec::new(),
            hotplug: inotify::init(CreateFlags::NONBLOCK | CreateFlags::CLOEXEC).unwrap(),
            scan: Instant::now() + Duration::from_secs(30),
        };

        for path in ["first", "second"] {
            let (file, peer) = UnixStream::pair().unwrap();

            let mut device = Device {
                path: path.into(),
                file: File::from(OwnedFd::from(file)),
                wait: None,
            };

            let now = Instant::now();

            fido::update(&mut device.wait, &[1, 2, 3, 4, 0xbb, 0, 1, 2], now);

            detector.devices.push(device);

            if path == "first" {
                assert_eq!(detector.single(), Some(Path::new("first")));
            } else {
                assert_eq!(detector.active(), 2);
                assert!(detector.single().is_none());
            }

            drop(peer);
        }

        let (input, sender) = UnixStream::pair().unwrap();

        drop(sender);

        assert_eq!(detector.wait(Some(input.as_fd())).unwrap(), Event::Changed);
        assert_eq!(detector.active(), 0);
        assert_eq!(detector.wait(Some(input.as_fd())).unwrap(), Event::Input);
    }
}
