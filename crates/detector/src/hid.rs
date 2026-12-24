use crate::fido;
use rustix::fs::{Access, Mode, OFlags, access, open};
use rustix::ioctl::{Updater, ioctl, opcode};
use std::fs::{self, File};
use std::io;
use std::os::fd::AsRawFd;
use std::os::unix::fs::{FileTypeExt, MetadataExt};
use std::path::Path;

pub fn same_node(file: &File, path: &Path) -> bool {
    let (Ok(node), Ok(fd)) = (fs::symlink_metadata(path), file.metadata()) else {
        return false;
    };

    node.file_type().is_char_device()
        && node.dev() == fd.dev()
        && node.ino() == fd.ino()
        // Check the pinned node's current ACL even after a session switch.
        && access(format!("/proc/self/fd/{}", file.as_raw_fd()), Access::READ_OK).is_ok()
}

pub fn connect(path: &Path, expected: &[u8]) -> io::Result<File> {
    #[repr(C)]
    struct Descriptor {
        size: u32,
        bytes: [u8; 4096],
    }

    const GET_SIZE: rustix::ioctl::Opcode = opcode::read::<i32>(b'H', 1);
    const GET_DESCRIPTOR: rustix::ioctl::Opcode = opcode::read::<Descriptor>(b'H', 2);

    let flags = OFlags::RDONLY | OFlags::NONBLOCK | OFlags::NOFOLLOW | OFlags::CLOEXEC;
    let file = File::from(open(path, flags, Mode::empty())?);

    if !same_node(&file, path) || expected.len() > 4096 || !fido::descriptor(expected) {
        return Err(io::ErrorKind::InvalidData.into());
    }

    let mut size = 0i32;

    // SAFETY: HIDIOCGRDESCSIZE writes one Linux int.
    unsafe {
        ioctl(&file, Updater::<GET_SIZE, _>::new(&mut size))?;
    }

    if size as usize != expected.len() {
        return Err(io::ErrorKind::InvalidData.into());
    }

    let mut report = Descriptor {
        size: size as u32,
        bytes: [0; 4096],
    };

    // SAFETY: Linux HIDIOCGRDESC accepts this initialized repr(C) buffer.
    // The size limits writes to HID_MAX_DESCRIPTOR_SIZE, including on hotplug.
    unsafe {
        ioctl(&file, Updater::<GET_DESCRIPTOR, _>::new(&mut report))?;
    }

    if report.bytes.get(..report.size as usize) != Some(expected) {
        return Err(io::ErrorKind::InvalidData.into());
    }

    Ok(file)
}
