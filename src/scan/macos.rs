//! The macOS fast backend (spec 08, D-057). Each directory is opened once (relative to its
//! parent's kept handle, D-053) and listed with `getattrlistbulk(2)`, which returns the names and
//! attributes of many entries per call, so regular files need no `lstat` at all. The entries are
//! parsed by `scan/attrbuf.rs`, which has no `unsafe` code.
//!
//! Folders, links, and anything else are measured with `fstatat` relative to the open directory,
//! exactly as the oracle measures them: that gives folders their device number (mount points and
//! firmlinks, spec 08 §4) and their own sizes as `lstat` reports them. Regular files are most
//! entries, so this costs little.

#![allow(unsafe_code)] // Platform module (spec 17 §3): every block below has a SAFETY comment.

use std::cell::RefCell;
use std::ffi::CStr;
use std::io;
use std::os::fd::AsRawFd;
use std::path::Path;

use rustix::fd::OwnedFd;
use rustix::fs::{AtFlags, FileType, statat};
use rustix::process::{Resource, Rlimit, getrlimit, setrlimit};

use super::attrbuf::{self, Info, SF_DATALESS};
use super::backend::{
    Backend, DirError, DirJob, EntryMeta, FileId, Flags, Kind, MountClass, MountKey, RecordBuilder,
};
use super::keep::{Keeper, MAX_KEPT};
use super::portable::{self, Portable};
use super::unix::open_job;

// The parser's attribute bits must match the system's.
const _: () = {
    use attrbuf::bits;
    assert!(bits::CMN_NAME == libc::ATTR_CMN_NAME);
    assert!(bits::CMN_OBJTYPE == libc::ATTR_CMN_OBJTYPE);
    assert!(bits::CMN_FLAGS == libc::ATTR_CMN_FLAGS);
    assert!(bits::CMN_FILEID == libc::ATTR_CMN_FILEID);
    assert!(bits::CMN_RETURNED_ATTRS == libc::ATTR_CMN_RETURNED_ATTRS);
    assert!(bits::FILE_LINKCOUNT == libc::ATTR_FILE_LINKCOUNT);
    assert!(bits::FILE_TOTALSIZE == libc::ATTR_FILE_TOTALSIZE);
    assert!(bits::FILE_ALLOCSIZE == libc::ATTR_FILE_ALLOCSIZE);
};

/// The listing buffer of each worker thread (spec 08 §1).
const BUFFER: usize = 256 * 1024;

/// macOS's `OPEN_MAX`: the most the soft open-file limit is raised to (spec 08 §2).
const OPEN_MAX: u64 = 10_240;

thread_local! {
    static LISTING: RefCell<Vec<u8>> = RefCell::new(vec![0; BUFFER]);
}

pub struct MacOs {
    portable: Portable,
    keeper: Keeper,
}

impl MacOs {
    pub fn new() -> MacOs {
        let limit = raise_open_file_limit();
        MacOs {
            portable: Portable::new(),
            // Keep at most a quarter of the descriptors for subdirectories: the default soft
            // limit is only 256 if it could not be raised.
            keeper: Keeper::new(usize::try_from(limit / 4).unwrap_or(MAX_KEPT).min(MAX_KEPT)),
        }
    }
}

impl Default for MacOs {
    fn default() -> Self {
        MacOs::new()
    }
}

/// Raises the soft open-file limit to `min(hard limit, OPEN_MAX)` (spec 08 §2) and returns the
/// soft limit now in force.
fn raise_open_file_limit() -> u64 {
    let limits = getrlimit(Resource::Nofile);
    let current = limits.current.unwrap_or(OPEN_MAX);
    let target = limits.maximum.unwrap_or(OPEN_MAX).min(OPEN_MAX);
    if current >= target {
        return current;
    }
    let raised = Rlimit {
        current: Some(target),
        maximum: limits.maximum,
    };
    match setrlimit(Resource::Nofile, raised) {
        Ok(()) => target,
        Err(_) => current,
    }
}

impl Backend for MacOs {
    fn name(&self) -> &'static str {
        "macos"
    }

    fn root_meta(&self, path: &Path) -> io::Result<EntryMeta> {
        portable::root_meta(path)
    }

    fn read_dir(&self, dir: &DirJob, out: &mut RecordBuilder) -> Result<(), DirError> {
        let fd = open_job(dir).map_err(|err| DirError::from_io(&err))?;
        let opened = self.keeper.keep(fd, out);
        let fd = opened.handle();
        LISTING.with(|buffer| {
            let mut buffer = buffer.borrow_mut();
            let mut first = true;
            loop {
                let count = match bulk(fd, &mut buffer) {
                    Ok(0) => return Ok(()),
                    Ok(count) => count,
                    // Some network and third-party filesystems can't list in bulk (spec 08 §1).
                    Err(err) if first && unsupported(&err) => {
                        return self.portable.read_dir(dir, out);
                    }
                    Err(err) if first => return Err(DirError::from_io(&err)),
                    Err(_) => {
                        // The listing broke off: what was read is kept.
                        out.skip();
                        return Ok(());
                    }
                };
                first = false;
                for entry in attrbuf::entries(&buffer, count) {
                    let Ok(info) = entry else {
                        out.skip();
                        return Ok(());
                    };
                    measure(fd, dir.mount, &info, out);
                }
            }
        })
    }

    fn classify_mount(&self, path: &Path, mount: MountKey) -> MountClass {
        self.portable.classify_mount(path, mount)
    }
}

/// Adds one listed entry: a regular file from the listing; anything else, or a file the listing
/// has incomplete attributes for, from `fstatat` as the oracle reads it.
fn measure(dir: &OwnedFd, device: MountKey, info: &Info, out: &mut RecordBuilder) {
    if let Some(file) = info.regular_file() {
        let flags = if file.dataless {
            Flags::CLOUD_PLACEHOLDER
        } else {
            Flags::NONE
        };
        out.push(
            info.name(),
            EntryMeta {
                kind: Kind::File,
                disk: file.disk,
                apparent: file.apparent,
                links: Some(u64::from(file.links)),
                // A file is on its directory's device: no mount point is a file on macOS.
                id: Some(FileId {
                    volume: device,
                    file: u128::from(file.file_id),
                }),
                mount: device,
                flags,
            },
        );
        return;
    }
    let Ok(name) = CStr::from_bytes_with_nul(info.name_with_nul) else {
        out.skip();
        return;
    };
    match statat(dir, name, AtFlags::SYMLINK_NOFOLLOW) {
        Ok(st) => out.push(info.name(), from_stat(&st)),
        // Deleted between listing and measuring: it no longer uses space.
        Err(rustix::io::Errno::NOENT) => {}
        Err(_) => out.skip(),
    }
}

/// An entry's metadata from `fstatat`, as the portable backend reads it with `lstat`.
fn from_stat(st: &rustix::fs::Stat) -> EntryMeta {
    let kind = match FileType::from_raw_mode(st.st_mode) {
        FileType::Directory => Kind::Dir,
        FileType::RegularFile => Kind::File,
        FileType::Symlink => Kind::Symlink,
        _ => Kind::Other,
    };
    // Widened with sign extension, as `std`'s `MetadataExt::dev` (and so the oracle) does.
    let device = i64::from(st.st_dev).cast_unsigned();
    EntryMeta {
        kind,
        disk: u64::try_from(st.st_blocks).unwrap_or(0).saturating_mul(512),
        apparent: u64::try_from(st.st_size).unwrap_or(0),
        links: Some(u64::from(st.st_nlink)),
        id: Some(FileId {
            volume: device,
            file: u128::from(st.st_ino),
        }),
        mount: device,
        flags: if st.st_flags & SF_DATALESS != 0 {
            Flags::CLOUD_PLACEHOLDER
        } else {
            Flags::NONE
        },
    }
}

/// Errors that mean the filesystem can't list in bulk.
fn unsupported(err: &io::Error) -> bool {
    matches!(err.raw_os_error(), Some(libc::ENOTSUP | libc::EINVAL))
}

/// Fills `buf` with the next entries of `dir`. Returns how many it holds; 0 at the end.
fn bulk(dir: &OwnedFd, buf: &mut [u8]) -> io::Result<usize> {
    let mut list = libc::attrlist {
        bitmapcount: libc::ATTR_BIT_MAP_COUNT,
        reserved: 0,
        commonattr: attrbuf::COMMON,
        volattr: 0,
        dirattr: 0,
        fileattr: attrbuf::FILE,
        forkattr: 0,
    };
    // SAFETY: `dir` is an open directory descriptor for the duration of the call; `list` is a
    // valid `attrlist` the call only reads; `buf` is a live, writable byte buffer of `buf.len()`
    // bytes, which the kernel writes at most that many bytes into. No option bits are passed.
    let count = unsafe {
        libc::getattrlistbulk(
            dir.as_raw_fd(),
            (&raw mut list).cast(),
            buf.as_mut_ptr().cast(),
            buf.len(),
            0,
        )
    };
    usize::try_from(count).map_err(|_| io::Error::last_os_error())
}
