//! What the Linux and macOS fast backends share: opening directories without following links,
//! relative to their parent's handle where it was kept (D-053), or a piece at a time when the
//! full path is longer than the kernel accepts.
//!
//! Everything here goes through `rustix`'s safe wrappers; no `unsafe` code is needed.

use std::io;
use std::os::unix::ffi::OsStrExt;
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use rustix::fd::OwnedFd;
use rustix::fs::{CWD, Mode, OFlags, openat};
use rustix::io::Errno;

use super::backend::{DirHandle, DirJob, RecordBuilder};

/// Paths longer than this are opened a piece at a time: Linux's `PATH_MAX` is 4,096 bytes,
/// macOS's 1,024.
#[cfg(target_os = "linux")]
const PATH_PIECE: usize = 3_800;
#[cfg(not(target_os = "linux"))]
const PATH_PIECE: usize = 900;

/// The most directory handles kept open for subdirectories at once (D-053). Beyond it, a
/// subdirectory is opened by its full path.
pub const MAX_KEPT: usize = 256;

/// How directories are opened: for listing, never through a link. `O_NOFOLLOW | O_DIRECTORY`
/// make a directory that was replaced by a link fail instead of being followed (spec 17 §2).
pub const DIR_FLAGS: OFlags = OFlags::RDONLY
    .union(OFlags::DIRECTORY)
    .union(OFlags::NOFOLLOW)
    .union(OFlags::CLOEXEC);

/// A directory handle kept open for its subdirectories, counted against the keeper's limit.
pub struct Kept {
    pub fd: OwnedFd,
    count: Arc<AtomicUsize>,
}

impl Drop for Kept {
    fn drop(&mut self) {
        self.count.fetch_sub(1, Ordering::Relaxed);
    }
}

/// Decides which listed directories keep their handle for their subdirectories.
pub struct Keeper {
    /// Handles kept right now.
    pub count: Arc<AtomicUsize>,
    limit: usize,
}

/// A listed directory's handle: kept for its subdirectories, or only this worker's.
pub enum Opened {
    Kept(Arc<Kept>),
    Own(OwnedFd),
}

impl Opened {
    pub fn fd(&self) -> &OwnedFd {
        match self {
            Opened::Kept(kept) => &kept.fd,
            Opened::Own(fd) => fd,
        }
    }
}

impl Keeper {
    pub fn new(limit: usize) -> Keeper {
        Keeper {
            count: Arc::new(AtomicUsize::new(0)),
            limit,
        }
    }

    /// Keeps `fd` for the subdirectories of the directory `out` is listing, unless too many are
    /// kept already (D-053).
    pub fn keep(&self, fd: OwnedFd, out: &mut RecordBuilder) -> Opened {
        if self.count.fetch_add(1, Ordering::Relaxed) < self.limit {
            let kept = Arc::new(Kept {
                fd,
                count: Arc::clone(&self.count),
            });
            out.keep_for_children(Arc::clone(&kept) as DirHandle);
            Opened::Kept(kept)
        } else {
            self.count.fetch_sub(1, Ordering::Relaxed);
            Opened::Own(fd)
        }
    }
}

/// Opens a job's directory: relative to its parent's kept handle if there is one (one path
/// component, D-053), otherwise by its full path.
pub fn open_job(dir: &DirJob) -> io::Result<OwnedFd> {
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

/// Opens a directory by its path. A path longer than the kernel accepts is opened a piece at a
/// time, each piece relative to the last.
pub fn open_dir(path: &Path) -> io::Result<OwnedFd> {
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
    use rustix::fs::AtFlags;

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
    /// path component), until the limit is reached; then full paths are used (D-053).
    #[test]
    fn subdirectories_open_relative_to_the_kept_parent() {
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir(root.path().join("sub")).unwrap();
        let keeper = Keeper::new(1);
        let job = |path: PathBuf, parent| DirJob {
            id: 0,
            path,
            depth: 0,
            mount: 0,
            parent,
        };

        let mut out = RecordBuilder::default();
        let fd = open_job(&job(root.path().to_path_buf(), None)).unwrap();
        let opened = keeper.keep(fd, &mut out);
        assert!(matches!(opened, Opened::Kept(_)));
        let handle = out.handle.take().expect("the handle is kept");
        assert_eq!(keeper.count.load(Ordering::Relaxed), 1);

        // Only the last component is used: the rest of this path doesn't exist.
        let child = job(PathBuf::from("/no/such/folder/sub"), Some(handle));
        let fd = open_job(&child).unwrap();
        // At the limit, nothing more is kept.
        let mut out = RecordBuilder::default();
        assert!(matches!(keeper.keep(fd, &mut out), Opened::Own(_)));
        assert!(out.handle.is_none());
        assert_eq!(keeper.count.load(Ordering::Relaxed), 1);
        drop((child, opened));
        assert_eq!(keeper.count.load(Ordering::Relaxed), 0);
    }
}
