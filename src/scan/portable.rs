//! The portable backend: `std::fs` plus the plainest per-file OS call where `std` lacks a field. It
//! is the fallback and the correctness oracle (spec 06 §7, D-012): slow on purpose, obviously right.

use std::fs::{self, Metadata};
use std::io;
use std::path::Path;

use super::backend::{
    Backend, DirError, DirJob, EntryMeta, Flags, Kind, MountClass, MountKey, RecordBuilder,
};
use super::mounts::MountTable;
use super::names;

pub struct Portable {
    mounts: MountTable,
}

impl Portable {
    pub fn new() -> Portable {
        Portable {
            mounts: MountTable::load(),
        }
    }
}

impl Default for Portable {
    fn default() -> Self {
        Portable::new()
    }
}

impl Backend for Portable {
    fn name(&self) -> &'static str {
        "portable"
    }

    fn read_dir(&self, dir: &DirJob, out: &mut RecordBuilder) -> Result<(), DirError> {
        let entries = fs::read_dir(&dir.path).map_err(|err| DirError::from_io(&err))?;
        for entry in entries {
            let entry = match entry {
                Ok(entry) => entry,
                Err(err) if err.kind() == io::ErrorKind::NotFound => continue,
                Err(_) => {
                    out.skip();
                    continue;
                }
            };
            let name = names::to_stored(&entry.file_name());
            // `DirEntry::metadata` does not follow links, like `symlink_metadata`.
            let meta = entry
                .metadata()
                .and_then(|metadata| entry_meta(&entry.path(), &metadata));
            match meta {
                Ok(meta) => out.push(&name, meta),
                // Deleted between listing and reading: it no longer uses space (spec 06 §5).
                Err(err) if err.kind() == io::ErrorKind::NotFound => {}
                Err(_) => out.skip(),
            }
        }
        Ok(())
    }

    fn root_meta(&self, path: &Path) -> io::Result<EntryMeta> {
        root_meta(path)
    }

    fn classify_mount(&self, path: &Path, _mount: MountKey) -> MountClass {
        self.mounts.classify(path)
    }
}

/// The metadata of the scan's starting directory, which is not listed by any parent.
pub fn root_meta(path: &Path) -> io::Result<EntryMeta> {
    let metadata = fs::symlink_metadata(path)?;
    entry_meta(path, &metadata)
}

/// Unix: everything comes from `lstat` (spec 06 §2). Infallible here, but Windows needs a `Result`.
#[cfg(unix)]
#[allow(clippy::unnecessary_wraps)]
fn entry_meta(_path: &Path, metadata: &Metadata) -> io::Result<EntryMeta> {
    use std::os::unix::fs::MetadataExt;
    let kind = kind_of(metadata);
    #[cfg_attr(not(target_os = "macos"), allow(unused_mut))]
    let mut flags = Flags::NONE;
    #[cfg(target_os = "macos")]
    {
        use std::os::macos::fs::MetadataExt as _;
        const SF_DATALESS: u32 = 0x4000_0000;
        if metadata.st_flags() & SF_DATALESS != 0 {
            flags.insert(Flags::CLOUD_PLACEHOLDER);
        }
    }
    Ok(EntryMeta {
        kind,
        disk: metadata.blocks().saturating_mul(512),
        apparent: metadata.size(),
        links: Some(metadata.nlink()),
        id: Some(super::backend::FileId {
            volume: metadata.dev(),
            file: u128::from(metadata.ino()),
        }),
        mount: metadata.dev(),
        flags,
    })
}

/// Windows: the listing's metadata gives the kind and attributes; disk usage, link count, and
/// identity come from opening the entry for attributes only (spec 09 §6).
#[cfg(windows)]
fn entry_meta(path: &Path, metadata: &Metadata) -> io::Result<EntryMeta> {
    use std::os::windows::fs::MetadataExt;
    const FILE_ATTRIBUTE_DIRECTORY: u32 = 0x10;
    const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
    const FILE_ATTRIBUTE_OFFLINE: u32 = 0x1000;
    const FILE_ATTRIBUTE_RECALL_ON_OPEN: u32 = 0x4_0000;
    const FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS: u32 = 0x40_0000;
    const NAME_SURROGATE: u32 = 0x2000_0000;

    let mut flags = Flags::NONE;
    let attributes = metadata.file_attributes();
    if attributes
        & (FILE_ATTRIBUTE_OFFLINE
            | FILE_ATTRIBUTE_RECALL_ON_OPEN
            | FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS)
        != 0
    {
        flags.insert(Flags::CLOUD_PLACEHOLDER);
    }
    match super::windows::query(path) {
        Ok(info) => {
            let is_link = info.attributes & FILE_ATTRIBUTE_REPARSE_POINT != 0
                && info.reparse_tag & NAME_SURROGATE != 0;
            let kind = if is_link {
                Kind::Symlink
            } else if info.attributes & FILE_ATTRIBUTE_DIRECTORY != 0 {
                Kind::Dir
            } else if metadata.file_type().is_file() || metadata.file_type().is_symlink() {
                // A non-link reparse point (cloud file, dedup, WOF) is an ordinary file.
                Kind::File
            } else {
                Kind::Other
            };
            Ok(EntryMeta {
                kind,
                disk: info.allocation,
                apparent: info.end_of_file,
                links: Some(u64::from(info.links)),
                id: info.id,
                mount: 0,
                flags,
            })
        }
        Err(err) if err.kind() == io::ErrorKind::NotFound => Err(err),
        // Some system files can't be opened even for attributes (pagefile.sys); fall back to the
        // listing's size for both (spec 09 §6).
        Err(_) => Ok(EntryMeta {
            kind: kind_of(metadata),
            disk: metadata.file_size(),
            apparent: metadata.file_size(),
            links: None,
            id: None,
            mount: 0,
            flags,
        }),
    }
}

fn kind_of(metadata: &Metadata) -> Kind {
    let file_type = metadata.file_type();
    if file_type.is_symlink() {
        Kind::Symlink
    } else if file_type.is_dir() {
        Kind::Dir
    } else if file_type.is_file() {
        Kind::File
    } else {
        Kind::Other
    }
}
