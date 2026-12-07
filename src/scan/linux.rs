//! The Linux fast backend (spec 07): each directory is opened once with `openat`, listed with
//! `getdents64` into a large per-thread buffer, and every entry is measured with `statx` relative
//! to the open directory, so the kernel never walks a path twice. Mount points are found by mount
//! id and classified from `/proc/self/mountinfo` without another system call.
//!
//! Everything here goes through `rustix`'s safe wrappers; no `unsafe` code is needed.

use std::cell::RefCell;
use std::ffi::CStr;
use std::io;
use std::path::Path;
use std::sync::{Mutex, OnceLock, PoisonError};
use std::thread;

use rustix::fd::{AsFd, OwnedFd};
use rustix::fs::{AtFlags, CWD, FileType, RawDir, Statx, StatxFlags, statat, statx};
use rustix::io::Errno;

use super::backend::{
    Backend, DirError, DirJob, EntryMeta, FileId, Flags, Kind, MountClass, MountKey, RecordBuilder,
};
use super::keep::{Keeper, MAX_KEPT};
use super::mounts::MountTable;
use super::unix::open_job;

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

/// Entries of a folder beyond this many are measured by several threads (R-027).
const SPLIT: usize = 4096;
/// How many entries a thread measures at a time when a folder's entries are shared.
const CHUNK: usize = 512;

thread_local! {
    static LISTING: RefCell<Vec<u8>> = RefCell::new(Vec::with_capacity(BUFFER));
    /// The names of the directory being listed, NUL-terminated, and where each starts.
    static NAMES: RefCell<(Vec<u8>, Vec<usize>)> = const { RefCell::new((Vec::new(), Vec::new())) };
}

/// What measuring one entry of a huge folder gave (R-027).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Status {
    Measured,
    /// Deleted between listing and measuring: it no longer uses space.
    Gone,
    Failed,
}

/// The metadata an entry holds until it is measured.
const UNMEASURED: EntryMeta = EntryMeta {
    kind: Kind::Other,
    disk: 0,
    apparent: 0,
    links: None,
    id: None,
    mount: 0,
    flags: Flags::NONE,
};
pub struct Linux {
    mounts: MountTable,
    /// Whether mount keys are mount ids (`statx` with `STATX_MNT_ID`, Linux 5.8 and later) or,
    /// failing that, device numbers. Decided once, from the starting directory.
    mount_ids: OnceLock<bool>,
    /// Keeps directory handles open for subdirectories (D-053).
    keeper: Keeper,
    /// The scan's worker threads: how many threads may measure one huge folder (R-027).
    threads: usize,
}

impl Linux {
    pub fn new(threads: usize) -> Linux {
        Linux {
            mounts: MountTable::load(),
            mount_ids: OnceLock::new(),
            keeper: Keeper::new(MAX_KEPT),
            threads: threads.max(1),
        }
    }

    fn uses_mount_ids(&self) -> bool {
        self.mount_ids.get().copied().unwrap_or(false)
    }
}

impl Default for Linux {
    fn default() -> Self {
        Linux::new(1)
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
        let opened = self.keeper.keep(fd, out);
        let fd = opened.handle();
        let mount_ids = self.uses_mount_ids();
        // Up to `SPLIT` entries are measured as they are read; past that, the rest of a huge
        // folder's names are collected and measured by several threads (R-027).
        let share = self.threads > 1;
        NAMES.with(|names| {
            let (bytes, starts) = &mut *names.borrow_mut();
            bytes.clear();
            starts.clear();
            LISTING.with(|buffer| {
                let mut buffer = buffer.borrow_mut();
                let mut entries = RawDir::new(fd.as_fd(), buffer.spare_capacity_mut());
                let mut listed = 0usize;
                while let Some(entry) = entries.next() {
                    let Ok(entry) = entry else {
                        // The listing broke off (an I/O error): what was read is kept.
                        out.skip();
                        break;
                    };
                    let name = entry.file_name();
                    let bytes_of_name = name.to_bytes();
                    if bytes_of_name == b"." || bytes_of_name == b".." {
                        continue;
                    }
                    listed += 1;
                    if share && listed > SPLIT {
                        starts.push(bytes.len());
                        bytes.extend_from_slice(name.to_bytes_with_nul());
                        continue;
                    }
                    match measure(fd, name, mount_ids) {
                        Ok(meta) => out.push(bytes_of_name, meta),
                        // Deleted between listing and measuring: it no longer uses space.
                        Err(err) if err.kind() == io::ErrorKind::NotFound => {}
                        Err(_) => out.skip(),
                    }
                }
            });
            if !starts.is_empty() {
                let name = |i: usize| CStr::from_bytes_until_nul(&bytes[starts[i]..]).ok();
                let threads = self.threads.min(starts.len().div_ceil(CHUNK));
                measure_shared(fd, starts.len(), &name, mount_ids, threads, out);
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

/// Measures the `count` entries of a huge folder on `threads` threads, this one included, each
/// taking `CHUNK` entries at a time (R-027). The entries are added to `out` first, in listing
/// order, and measured in place; those that could not be measured are taken out again.
fn measure_shared<'a>(
    dir: &OwnedFd,
    count: usize,
    name: &(dyn Fn(usize) -> Option<&'a CStr> + Sync),
    mount_ids: bool,
    threads: usize,
    out: &mut RecordBuilder,
) {
    let base = out.entries.len();
    for i in 0..count {
        out.push(name(i).map_or(&[], CStr::to_bytes), UNMEASURED);
    }
    let mut status = vec![Status::Measured; count];
    let work = Mutex::new(
        out.entries[base..]
            .chunks_mut(CHUNK)
            .zip(status.chunks_mut(CHUNK))
            .enumerate(),
    );
    let measure_chunks = || {
        loop {
            let next = work.lock().unwrap_or_else(PoisonError::into_inner).next();
            let Some((chunk, (entries, statuses))) = next else {
                break;
            };
            for (k, (entry, status)) in entries.iter_mut().zip(statuses).enumerate() {
                let measured = name(chunk * CHUNK + k)
                    .ok_or_else(|| io::Error::from(io::ErrorKind::InvalidData))
                    .and_then(|name| measure(dir, name, mount_ids));
                match measured {
                    Ok(meta) => entry.2 = meta,
                    Err(err) if err.kind() == io::ErrorKind::NotFound => *status = Status::Gone,
                    Err(_) => *status = Status::Failed,
                }
            }
        }
    };
    thread::scope(|scope| {
        for _ in 1..threads {
            // A helper that can't start leaves its share to the others.
            let _ = thread::Builder::new()
                .name("tmdu-measure".to_owned())
                .spawn_scoped(scope, measure_chunks);
        }
        measure_chunks();
    });
    let failed = status.iter().filter(|&&s| s == Status::Failed).count();
    out.skipped = out
        .skipped
        .saturating_add(u32::try_from(failed).unwrap_or(u32::MAX));
    let mut index = 0;
    out.entries.retain(|_| {
        let keep = index < base || status[index - base] == Status::Measured;
        index += 1;
        keep
    });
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    /// A folder big enough to be measured by several threads gives the same entries, in the same
    /// order, as one thread (R-027).
    #[test]
    fn huge_folders_are_measured_the_same_on_several_threads() {
        let root = tempfile::tempdir().unwrap();
        // Past `SPLIT`, three chunks' worth: shared by three threads.
        for i in 0..SPLIT + 2 * CHUNK + 7 {
            std::fs::write(root.path().join(format!("f{i}")), vec![0; i % 3]).unwrap();
        }
        std::fs::create_dir(root.path().join("sub")).unwrap();
        let list = |threads| {
            let backend = Linux::new(threads);
            let meta = backend.root_meta(root.path()).unwrap();
            let job = DirJob {
                id: 0,
                path: PathBuf::from(root.path()),
                depth: 0,
                mount: meta.mount,
                parent: None,
            };
            let mut out = RecordBuilder::default();
            backend.read_dir(&job, &mut out).unwrap();
            let entries: Vec<(Vec<u8>, EntryMeta)> = out
                .entries
                .iter()
                .map(|&(start, len, meta)| {
                    (
                        out.names[start as usize..(start + len) as usize].to_vec(),
                        meta,
                    )
                })
                .collect();
            (entries, out.skipped)
        };
        let (one, skipped) = list(1);
        assert_eq!(one.len(), SPLIT + 2 * CHUNK + 8);
        assert_eq!(skipped, 0);
        assert!(one.iter().all(|(_, meta)| meta.kind != Kind::Other));
        assert_eq!(list(4), (one, 0));
    }
}
