use crate::i18n::TEXT;
use rustix::process::{Pid, PidfdFlags, Signal, getuid, pidfd_open, pidfd_send_signal};
use std::fs::{self, File};
use std::io::{self, Read};
use std::os::fd::OwnedFd;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use yubikey_detector::Detector;

const HELPER: &str = "/usr/lib/ssh/ssh-sk-helper";

#[derive(PartialEq)]
struct Process {
    pid: i32,
    parent: i32,
    started: u64,
    exe: PathBuf,
}

fn process(pid: i32) -> Option<Process> {
    let dir = PathBuf::from(format!("/proc/{pid}"));

    if fs::metadata(&dir).ok()?.uid() != getuid().as_raw() {
        return None;
    }

    let stat = fs::read_to_string(dir.join("stat")).ok()?;
    let mut fields = stat.rsplit_once(')')?.1.split_whitespace();

    Some(Process {
        pid,
        parent: fields.nth(1)?.parse().ok()?,
        started: fields.nth(17)?.parse().ok()?,
        exe: fs::read_link(dir.join("exe")).ok()?,
    })
}

fn holders(device: &Path) -> io::Result<Vec<Process>> {
    let deadline = Instant::now() + Duration::from_millis(300);

    let mut found = Vec::new();

    for entry in fs::read_dir("/proc")? {
        if Instant::now() >= deadline {
            return Err(io::ErrorKind::TimedOut.into());
        }

        let entry = entry?;

        let Ok(pid) = entry.file_name().to_string_lossy().parse::<i32>() else {
            continue;
        };

        if pid == std::process::id() as i32 {
            continue;
        }

        let Some(candidate) = process(pid) else {
            continue;
        };

        let Ok(fds) = fs::read_dir(entry.path().join("fd")) else {
            continue;
        };

        for fd in fds {
            if Instant::now() >= deadline {
                return Err(io::ErrorKind::TimedOut.into());
            }

            if fs::read_link(fd?.path()).is_ok_and(|link| link == device) {
                if process(pid).as_ref() == Some(&candidate) {
                    found.push(candidate);
                }

                break;
            }
        }

        if found.len() == 3 {
            break;
        }
    }

    Ok(found)
}

fn clean(input: &str) -> String {
    input.chars().take(512).flat_map(char::escape_debug).collect()
}

fn description(p: &Process, process_label: &str, command_label: &str) -> String {
    let name = clean(&p.exe.file_name().unwrap_or_default().to_string_lossy());

    let mut bytes = Vec::new();

    let command = match File::open(format!("/proc/{}/cmdline", p.pid)).and_then(|file| file.take(2048).read_to_end(&mut bytes))
    {
        Ok(n) if n > 0 => clean(&String::from_utf8_lossy(&bytes).trim_end_matches('\0').replace('\0', " ")),
        _ => TEXT.unavailable.into(),
    };

    format!("{process_label}: {name} (PID {})\n{command_label}: {command}", p.pid)
}

pub struct Target {
    process: Process,
    device: PathBuf,
    fd: OwnedFd,
}

impl Target {
    pub fn pid(&self) -> i32 {
        self.process.pid
    }

    pub fn interrupt(self, detector: &Detector) -> io::Result<()> {
        if holders(&self.device)?.as_slice() != [self.process] || !detector.quiet(&self.device) {
            return Err(io::Error::other(TEXT.request_changed));
        }

        Ok(pidfd_send_signal(self.fd, Signal::TERM)?)
    }
}

pub fn identify(device: Option<&Path>) -> (String, Option<Target>) {
    let Some(device) = device else {
        return (TEXT.unknown.into(), None);
    };

    let Some(name) = device.file_name() else {
        return (TEXT.unknown.into(), None);
    };

    let info = Path::new("/sys/class/hidraw").join(name).join("device/uevent");

    let vendor = fs::read_to_string(info).is_ok_and(|properties| {
        properties
            .lines()
            .any(|line| line.starts_with("HID_ID=") && line.split(':').nth(1) == Some("00001050"))
    });

    if !vendor {
        return (TEXT.unknown.into(), None);
    }

    let Ok(mut candidates) = holders(device) else {
        return (TEXT.unknown.into(), None);
    };

    if candidates.is_empty() {
        return (TEXT.unknown.into(), None);
    }

    let text = candidates
        .iter()
        .map(|candidate| {
            let parent = process(candidate.parent)
                .map(|parent| description(&parent, TEXT.parent, TEXT.parent_command))
                .unwrap_or_else(|| format!("{}: {} (PPID {}).", TEXT.parent, TEXT.unavailable, candidate.parent));

            format!("{}\n{parent}", description(candidate, TEXT.process, TEXT.command))
        })
        .collect::<Vec<_>>()
        .join("\n\n");

    let target = if candidates.len() == 1 && candidates[0].exe == Path::new(HELPER) {
        let candidate = candidates.remove(0);

        Pid::from_raw(candidate.pid)
            .and_then(|pid| pidfd_open(pid, PidfdFlags::empty()).ok())
            .filter(|_| process(candidate.pid).as_ref() == Some(&candidate))
            .map(|fd| Target {
                process: candidate,
                device: device.to_owned(),
                fd,
            })
    } else {
        None
    };

    (text, target)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn process_identity_and_missing_device() {
        let this = process(std::process::id() as i32).unwrap();
        assert_eq!(this.parent, rustix::process::getppid().unwrap().as_raw_nonzero().get());
        assert_eq!(this.exe, std::env::current_exe().unwrap());
        assert!(this.started > 0);

        let (text, target) = identify(None);
        assert_eq!(text, TEXT.unknown);
        assert!(target.is_none());
    }
}
