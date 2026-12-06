//! The Linux fast backend (spec 07): each directory is opened once with `openat`, listed with
//! `getdents64` into a large per-thread buffer, and every entry is measured with `statx` relative
//! to the open directory, so the kernel never walks a path twice. Mount points are found by mount
//! id and classified from `/proc/self/mountinfo` without another system call.
//!
//! Everything here goes through `rustix`'s safe wrappers; no `unsafe` code is needed.

use std::cell::RefCell;
use std::ffi::CStr;
use std::io;
use std::os::unix::ffi::OsStrExt;
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, OnceLock};

use rustix::fd::{AsFd, OwnedFd};
use rustix::fs::{
    AtFlags, CWD, FileType, Mode, OFlags, RawDir, Statx, StatxFlags, openat, statat, statx,
};
use rustix::io::Errno;

use super::backend::{
    Backend, DirError, DirHandle, DirJob, EntryMeta, FileId, Flags, Kind, MountClass, MountKey,
    RecordBuilder,
};
use super::mounts::MountTable;

/// The listing buffer of each worker thread (spec 07 §1).
const BUFFER: usize = 128 * 1024;

/// What `statx` is asked for: only what the scan uses.
const MASK: StatxFlags = StatxFlags::TYPE
    .union(StatxFlags::MODE)
    .union(StatxFlags::NLINK)
    .union(StatxFlags::INO)
    .union(StatxFlags::SIZE)
    .union(StatxFlags::BLOCKS)
    .union(StatxFlags::MNT_ID);

/// Paths longer than this are opened a piece at a time (Linux's `PATH_MAX` is 4,096 bytes).
const PATH_PIECE: usize = 3_800;

/// The most directory handles kept open for subdirectories at once (D-053). Beyond it, a
/// subdirectory is opened by its full path, as before.
const MAX_KEPT: usize = 256;

thread_local! {
    static LISTING: RefCell<Vec<u8>> = RefCell::new(Vec::with_capacity(BUFFER));
}

pub struct Linux {
    mounts: MountTable,
    /// Whether mount keys are mount ids (`statx` with `STATX_MNT_ID`, Linux 5.8 and later) or,
    /// failing that, device numbers. Decided once, from the starting directory.
    mount_ids: OnceLock<bool>,
    /// Handles kept open for subdirectories right now.
    kept: Arc<AtomicUsize>,
}

/// A directory handle kept open for its subdirectories, counted against `MAX_KEPT`.
struct Kept {
    fd: OwnedFd,
    count: Arc<AtomicUsize>,
}

impl Drop for Kept {
    fn drop(&mut self) {
        self.count.fetch_sub(1, Ordering::Relaxed);
    }
}

impl Linux {
    pub fn new() -> Linux {
        Linux {
            mounts: MountTable::load(),
            mount_ids: OnceLock::new(),
            kept: Arc::new(AtomicUsize::new(0)),
        }
    }

    fn uses_mount_ids(&self) -> bool {
        self.mount_ids.get().copied().unwrap_or(false)
    }
}

impl Default for Linux {
    fn default() -> Self {
        Linux::new()
    }
}

impl Backend for Linux {
    fn name(&self) -> &'static str {
        "linux"
    }

    fn root_meta(&self, path: &Path) -> io::Result<EntryMeta> {
        let flags = AtFlags::SYMLINK_NOFOLLOW | AtFlags::STATX_DONT_SYNC;
        let (meta, has_mount_id) = match statx(CWD, path, flags, MASK) {
            Ok(st) => {
                let has = st.stx_mask & StatxFlags::MNT_ID.bits() != 0;
                (from_statx(&st, has), has)
            }
            Err(Errno::NOSYS) => (from_stat(CWD, path)?, false),
            Err(err) => return Err(err.into()),
        };
        let _ = self.mount_ids.set(has_mount_id);
        Ok(meta)
    }

    fn read_dir(&self, dir: &DirJob, out: &mut RecordBuilder) -> Result<(), DirError> {
        let fd = open_job(dir).map_err(|err| DirError::from_io(&err))?;
        // Keep the handle for the subdirectories, unless too many are kept already (D-053).
        let opened = if self.kept.fetch_add(1, Ordering::Relaxed) < MAX_KEPT {
            let kept = Arc::new(Kept {
                fd,
                count: Arc::clone(&self.kept),
            });
            out.keep_for_children(Arc::clone(&kept) as DirHandle);
            Ok(kept)
        } else {
            self.kept.fetch_sub(1, Ordering::Relaxed);
            Err(fd)
        };
        let fd: &OwnedFd = match &opened {
            Ok(kept) => &kept.fd,
            Err(fd) => fd,
        };
        let mount_ids = self.uses_mount_ids();
        LISTING.with(|buffer| {
            let mut buffer = buffer.borrow_mut();
            let mut entries = RawDir::new(fd.as_fd(), buffer.spare_capacity_mut());
            while let Some(entry) = entries.next() {
                let Ok(entry) = entry else {
                    // The listing broke off (an I/O error): what was read is kept.
                    out.skip();
                    break;
                };
                let name = entry.file_name();
                let bytes = name.to_bytes();
                if bytes == b"." || bytes == b".." {
                    continue;
                }
                match measure(fd, name, mount_ids) {
                    Ok(meta) => out.push(bytes, meta),
                    // Deleted between listing and measuring: it no longer uses space.
                    Err(err) if err.kind() == io::ErrorKind::NotFound => {}
                    Err(_) => out.skip(),
                }
            }
        });
        Ok(())
    }

    fn classify_mount(&self, path: &Path, mount: MountKey) -> MountClass {
        if self.uses_mount_ids() {
            // A different mount id is always a mount point; btrfs subvolumes share their mount's.
            self.mounts.classify_id(mount).unwrap_or(MountClass::Normal)
        } else {
            self.mounts.classify(path)
        }
    }
}

/// Measures one entry relative to its open directory, without following a link (spec 07 §1).
fn measure(dir: &OwnedFd, name: &CStr, mount_ids: bool) -> io::Result<EntryMeta> {
    let flags = AtFlags::SYMLINK_NOFOLLOW | AtFlags::STATX_DONT_SYNC;
    match statx(dir, name, flags, MASK) {
        Ok(st) => Ok(from_statx(&st, mount_ids)),
        // Kernels before 4.11 have no statx (spec 07 §1, fallback).
        Err(Errno::NOSYS) => from_stat(dir, name),
        Err(err) => Err(err.into()),
    }
}

fn from_statx(st: &Statx, mount_ids: bool) -> EntryMeta {
    let device = (u64::from(st.stx_dev_major) << 32) | u64::from(st.stx_dev_minor);
    EntryMeta {
        kind: kind_of(FileType::from_raw_mode(u32::from(st.stx_mode))),
        disk: st.stx_blocks.saturating_mul(512),
        apparent: st.stx_size,
        links: Some(u64::from(st.stx_nlink)),
        id: Some(FileId {
            volume: device,
            file: u128::from(st.stx_ino),
        }),
        mount: if mount_ids { st.stx_mnt_id } else { device },
        flags: Flags::NONE,
    }
}

/// The `fstatat` fallback, with the device number as the mount key.
fn from_stat<Fd: AsFd, P: rustix::path::Arg>(dir: Fd, name: P) -> io::Result<EntryMeta> {
    let st = statat(dir, name, AtFlags::SYMLINK_NOFOLLOW)?;
    let device = st.st_dev;
    Ok(EntryMeta {
        kind: kind_of(FileType::from_raw_mode(st.st_mode)),
        disk: u64::try_from(st.st_blocks).unwrap_or(0).saturating_mul(512),
        apparent: u64::try_from(st.st_size).unwrap_or(0),
        #[allow(clippy::useless_conversion)] // u64 on x86_64, u32 on ARM64.
        links: Some(u64::from(st.st_nlink)),
        id: Some(FileId {
            volume: device,
            file: u128::from(st.st_ino),
        }),
        mount: device,
        flags: Flags::NONE,
    })
}

fn kind_of(file_type: FileType) -> Kind {
    match file_type {
        FileType::Directory => Kind::Dir,
        FileType::RegularFile => Kind::File,
        FileType::Symlink => Kind::Symlink,
        _ => Kind::Other,
    }
}

/// Opens a directory for listing. `O_NOFOLLOW | O_DIRECTORY` make a directory that was replaced by
/// a link fail instead of being followed (spec 17 §2). A path longer than the kernel accepts is
/// opened a piece at a time, each piece relative to the last.
/// How directories are opened: for listing, never through a link.
const DIR_FLAGS: OFlags = OFlags::RDONLY
    .union(OFlags::DIRECTORY)
    .union(OFlags::NOFOLLOW)
    .union(OFlags::CLOEXEC);

/// Opens a job's directory: relative to its parent's kept handle if there is one (one path
/// component, D-053), otherwise by its full path.
fn open_job(dir: &DirJob) -> io::Result<OwnedFd> {
    let parent = dir
        .parent
        .as_ref()
        .and_then(|handle| handle.as_ref().downcast_ref::<Kept>());
    if let Some(parent) = parent
        && let Some(name) = dir.path.file_name()
    {
        return openat(&parent.fd, name, DIR_FLAGS, Mode::empty()).map_err(Into::into);
    }
    open_dir(&dir.path)
}

fn open_dir(path: &Path) -> io::Result<OwnedFd> {
    let flags = DIR_FLAGS;
    match openat(CWD, path, flags, Mode::empty()) {
        Err(Errno::NAMETOOLONG) => {}
        result => return result.map_err(Into::into),
    }
    let mut fd: Option<OwnedFd> = None;
    let mut piece = PathBuf::new();
    let mut components = path.components().peekable();
    while let Some(component) = components.next() {
        match component {
            Component::RootDir => piece.push("/"),
            Component::Normal(name) => piece.push(name),
            // Scan paths are absolute and normalized; anything else is opened as given.
            _ => piece.push(component.as_os_str()),
        }
        let full = piece.as_os_str().as_bytes().len();
        let last = components.peek().is_none();
        let next = components
            .peek()
            .map_or(0, |c| c.as_os_str().as_bytes().len() + 1);
        if last || full + next > PATH_PIECE {
            let opened = match &fd {
                Some(at) => openat(at, &piece, flags, Mode::empty())?,
                None => openat(CWD, &piece, flags, Mode::empty())?,
            };
            fd = Some(opened);
            piece = PathBuf::new();
        }
    }
    fd.ok_or_else(|| io::Error::from(io::ErrorKind::NotFound))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_paths_open_in_pieces() {
        let root = tempfile::tempdir().unwrap();
        // 60 levels of 100-byte names: about 6,000 bytes, beyond PATH_MAX.
        let name = "d".repeat(100);
        let mut at = rustix::fs::open(
            root.path(),
            OFlags::RDONLY | OFlags::DIRECTORY,
            Mode::empty(),
        )
        .unwrap();
        let mut path = root.path().to_path_buf();
        for _ in 0..60 {
            rustix::fs::mkdirat(&at, name.as_str(), Mode::from_raw_mode(0o755)).unwrap();
            at = openat(
                &at,
                name.as_str(),
                OFlags::RDONLY | OFlags::DIRECTORY,
                Mode::empty(),
            )
            .unwrap();
            path.push(&name);
        }
        assert!(path.as_os_str().len() > 4096);
        let fd = open_dir(&path).unwrap();
        let here = rustix::fs::fstat(&fd).unwrap();
        let expected = rustix::fs::fstat(&at).unwrap();
        assert_eq!(
            (here.st_dev, here.st_ino),
            (expected.st_dev, expected.st_ino)
        );
        // Clean up from the bottom, relative to each parent (rm -r would hit the same limit).
        drop(at);
        let mut depth = 60;
        while depth > 0 {
            let mut parent = root.path().to_path_buf();
            let mut fd =
                rustix::fs::open(&parent, OFlags::RDONLY | OFlags::DIRECTORY, Mode::empty())
                    .unwrap();
            for _ in 0..depth - 1 {
                fd = openat(
                    &fd,
                    name.as_str(),
                    OFlags::RDONLY | OFlags::DIRECTORY,
                    Mode::empty(),
                )
                .unwrap();
                parent.push(&name);
            }
            rustix::fs::unlinkat(&fd, name.as_str(), AtFlags::REMOVEDIR).unwrap();
            depth -= 1;
        }
    }

    /// A listed directory's handle goes to its subdirectories, which open relative to it (one
    /// path component), until `MAX_KEPT` handles are kept; then full paths are used (D-053).
    #[test]
    fn subdirectories_open_relative_to_the_kept_parent() {
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir(root.path().join("sub")).unwrap();
        std::fs::write(root.path().join("sub/file"), b"x").unwrap();
        let backend = Linux::new();
        backend.root_meta(root.path()).unwrap();
        let job = |path: PathBuf, parent| DirJob {
            id: 0,
            path,
            depth: 0,
            mount: 0,
            parent,
        };

        let mut out = RecordBuilder::default();
        backend
            .read_dir(&job(root.path().to_path_buf(), None), &mut out)
            .unwrap();
        let handle = out.handle.take().expect("the handle is kept");
        assert_eq!(backend.kept.load(Ordering::Relaxed), 1);

        // Only the last component is used: the rest of this path doesn't exist.
        let mut out = RecordBuilder::default();
        let child = job(PathBuf::from("/no/such/folder/sub"), Some(handle));
        backend.read_dir(&child, &mut out).unwrap();
        assert_eq!(out.entries.len(), 1);
        drop((child, out));
        // The subdirectory's own handle was released with its builder; the root's with the job.
        assert_eq!(backend.kept.load(Ordering::Relaxed), 0);

        // At the limit, nothing more is kept.
        backend.kept.store(MAX_KEPT, Ordering::Relaxed);
        let mut out = RecordBuilder::default();
        backend
            .read_dir(&job(root.path().join("sub"), None), &mut out)
            .unwrap();
        assert!(out.handle.is_none());
        assert_eq!(out.entries.len(), 1);
        assert_eq!(backend.kept.load(Ordering::Relaxed), MAX_KEPT);
    }
}
