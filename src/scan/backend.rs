//! The `Backend` trait and the record a backend fills for each directory (spec 05 §4–5).

use std::any::Any;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// What an entry is (spec 06 §1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    Dir,
    File,
    /// Any link or reparse point that tmdu does not follow.
    Symlink,
    /// Devices, FIFOs, sockets, and anything else.
    Other,
}

impl Kind {
    /// The name used in JSON (spec 11 §6).
    pub fn as_str(self) -> &'static str {
        match self {
            Kind::Dir => "dir",
            Kind::File => "file",
            Kind::Symlink => "symlink",
            Kind::Other => "other",
        }
    }
}

/// Flags on a node (spec 06). A small bit set, so a node stays compact.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash)]
pub struct Flags(u16);

impl Flags {
    pub const NONE: Flags = Flags(0);
    /// A directory that could not be listed (spec 06 §5).
    pub const UNREADABLE: Flags = Flags(1 << 0);
    /// Unreadable because of macOS privacy protection (spec 08 §3); set with `UNREADABLE`.
    pub const PRIVACY: Flags = Flags(1 << 1);
    /// A later name of a file with several hard links: shown with size 0 (spec 06 §3).
    pub const HARD_LINK: Flags = Flags(1 << 2);
    /// A cloud file whose data is not on this computer (spec 08 §5, 09 §5).
    pub const CLOUD_PLACEHOLDER: Flags = Flags(1 << 3);
    /// Skipped mount points, by reason (spec 06 §4).
    pub const VIRTUAL: Flags = Flags(1 << 4);
    pub const IMAGE: Flags = Flags(1 << 5);
    pub const NETWORK: Flags = Flags(1 << 6);
    pub const OTHER_FILESYSTEM: Flags = Flags(1 << 7);
    pub const DUPLICATE_VIEW: Flags = Flags(1 << 8);
    /// A directory whose subtree is still being scanned (spec 05 §3).
    pub const SCANNING: Flags = Flags(1 << 9);

    /// The flags that are reported, with their names in JSON, in this order (spec 11 §6).
    pub const NAMED: [(Flags, &'static str); 9] = [
        (Flags::UNREADABLE, "unreadable"),
        (Flags::PRIVACY, "privacy"),
        (Flags::HARD_LINK, "hard link"),
        (Flags::CLOUD_PLACEHOLDER, "cloud placeholder"),
        (Flags::VIRTUAL, "virtual"),
        (Flags::IMAGE, "image"),
        (Flags::NETWORK, "network"),
        (Flags::OTHER_FILESYSTEM, "other filesystem"),
        (Flags::DUPLICATE_VIEW, "duplicate view"),
    ];

    /// The flags that mark a skipped mount point.
    pub const SKIPPED_MOUNT: Flags = Flags(
        Flags::VIRTUAL.0
            | Flags::IMAGE.0
            | Flags::NETWORK.0
            | Flags::OTHER_FILESYSTEM.0
            | Flags::DUPLICATE_VIEW.0,
    );

    pub fn contains(self, other: Flags) -> bool {
        self.0 & other.0 == other.0
    }

    pub fn intersects(self, other: Flags) -> bool {
        self.0 & other.0 != 0
    }

    pub fn insert(&mut self, other: Flags) {
        self.0 |= other.0;
    }

    pub fn remove(&mut self, other: Flags) {
        self.0 &= !other.0;
    }

    /// The names of the reported flags that are set.
    pub fn names(self) -> impl Iterator<Item = &'static str> {
        Flags::NAMED
            .into_iter()
            .filter(move |(flag, _)| self.contains(*flag))
            .map(|(_, name)| name)
    }
}

impl std::ops::BitOr for Flags {
    type Output = Flags;
    fn bitor(self, rhs: Flags) -> Flags {
        Flags(self.0 | rhs.0)
    }
}

/// Identifies a file for hard-link dedupe (spec 06 §3): (device, inode) on Unix, (volume serial
/// number, file id) on Windows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FileId {
    pub volume: u64,
    pub file: u128,
}

/// Which filesystem a directory is on, compared between a directory and its subdirectories to find
/// mount points: the mount id on Linux with the fast backend (spec 07 §2), otherwise the device
/// number on Unix; Windows never enters another volume (spec 09 §2), so 0.
pub type MountKey = u64;

/// What kind of filesystem is mounted at a directory (spec 06 §4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MountClass {
    /// Not a mount point after all (a btrfs subvolume, for example): part of its parent's
    /// filesystem.
    NotMount,
    Normal,
    Virtual,
    Image,
    Network,
    /// Another view of something already scanned (macOS `/System/Volumes/Data`, spec 08 §4).
    DuplicateView,
}

/// Something a backend keeps open for a directory's subdirectories, such as the directory's
/// open handle, so they can be opened relative to it (D-053). The engine passes it along without
/// looking inside; it is released when the last subdirectory job holding it is done.
pub type DirHandle = Arc<dyn Any + Send + Sync>;

/// One directory to list.
#[derive(Clone)]
pub struct DirJob {
    /// The id the engine assigned (spec 05 §4).
    pub id: u32,
    pub path: PathBuf,
    pub depth: u32,
    pub mount: MountKey,
    /// What the backend kept of the parent directory, if anything.
    pub parent: Option<DirHandle>,
}

impl std::fmt::Debug for DirJob {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DirJob")
            .field("id", &self.id)
            .field("path", &self.path)
            .field("depth", &self.depth)
            .field("mount", &self.mount)
            .field("parent", &self.parent.is_some())
            .finish()
    }
}

/// What a backend reports for each entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EntryMeta {
    pub kind: Kind,
    pub disk: u64,
    pub apparent: u64,
    /// Number of hard links, if the backend knows it (spec 05 §5).
    pub links: Option<u64>,
    /// Identity for hard-link dedupe, if known.
    pub id: Option<FileId>,
    /// The filesystem a directory entry is on.
    pub mount: MountKey,
    pub flags: Flags,
}

/// One entry of a record. Names live in the record's shared name buffer.
#[derive(Debug, Clone, Copy)]
pub struct RecordEntry {
    pub name_start: u32,
    pub name_len: u32,
    pub kind: Kind,
    pub flags: Flags,
    pub disk: u64,
    pub apparent: u64,
    /// For a subdirectory the scan enters, the directory id assigned to it.
    pub child: Option<u32>,
}

/// Why a directory could not be listed (spec 06 §5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DirError {
    PermissionDenied,
    /// macOS privacy protection (spec 08 §3).
    Privacy,
    /// Deleted while scanning.
    Vanished,
    Other,
}

impl DirError {
    /// Classifies an I/O error from listing a directory.
    pub fn from_io(err: &io::Error) -> DirError {
        if err.kind() == io::ErrorKind::NotFound {
            return DirError::Vanished;
        }
        // macOS reports privacy protection as EPERM; plain permissions give EACCES.
        if cfg!(target_os = "macos") && err.raw_os_error() == Some(1) {
            return DirError::Privacy;
        }
        if err.kind() == io::ErrorKind::PermissionDenied {
            return DirError::PermissionDenied;
        }
        DirError::Other
    }
}

/// The result of listing one directory: a few flat buffers, so sending it costs one allocation for
/// the whole directory rather than one per entry (spec 05 §4).
#[derive(Debug, Default)]
pub struct Record {
    pub dir: u32,
    pub error: Option<DirError>,
    pub names: Vec<u8>,
    pub entries: Vec<RecordEntry>,
    /// Entries skipped because their metadata could not be read (spec 06 §5).
    pub skipped: u32,
    /// The directory's own disk and apparent size, when the backend measured it while listing
    /// and it may differ from what the parent's listing said (Windows, D-056).
    pub own: Option<(u64, u64)>,
}

impl Record {
    pub fn name(&self, entry: &RecordEntry) -> &[u8] {
        let start = entry.name_start as usize;
        &self.names[start..start + entry.name_len as usize]
    }
}

/// Collects what a backend reports while it lists one directory, in flat buffers that are reused
/// from one directory to the next.
#[derive(Debug, Default)]
pub struct RecordBuilder {
    pub(crate) names: Vec<u8>,
    pub(crate) entries: Vec<(u32, u32, EntryMeta)>,
    pub(crate) skipped: u32,
    /// What the backend keeps for this directory's subdirectories.
    pub(crate) handle: Option<DirHandle>,
    pub(crate) own: Option<(u64, u64)>,
}

impl RecordBuilder {
    /// Reports the listed directory's own disk and apparent size, which replace the ones its
    /// parent's listing gave (D-056).
    pub fn own_size(&mut self, disk: u64, apparent: u64) {
        self.own = Some((disk, apparent));
    }

    /// Passes `handle` to every subdirectory of the directory being listed (D-053).
    pub fn keep_for_children(&mut self, handle: DirHandle) {
        self.handle = Some(handle);
    }

    /// Adds one entry. `name` is the raw name (bytes on Unix, WTF-8 on Windows).
    pub fn push(&mut self, name: &[u8], meta: EntryMeta) {
        let start = u32::try_from(self.names.len()).unwrap_or(u32::MAX);
        let len = u32::try_from(name.len()).unwrap_or(u32::MAX);
        self.names.extend_from_slice(name);
        self.entries.push((start, len, meta));
    }

    /// Counts an entry whose metadata could not be read.
    pub fn skip(&mut self) {
        self.skipped += 1;
    }

    pub(crate) fn clear(&mut self) {
        self.names.clear();
        self.entries.clear();
        self.skipped = 0;
        self.handle = None;
        self.own = None;
    }
}

/// Lists directories. Implementations must not follow links, must not open files for reading, and
/// must report every entry the OS returns, except `.` and `..` (spec 05 §5).
pub trait Backend: Send + Sync {
    /// The name shown in `--version` and JSON.
    fn name(&self) -> &'static str;

    /// The metadata of the scan's starting directory, which no parent lists. Its `mount` is the
    /// mount key the backend compares subdirectories with.
    fn root_meta(&self, path: &Path) -> io::Result<EntryMeta>;

    /// Lists one directory into `out`.
    fn read_dir(&self, dir: &DirJob, out: &mut RecordBuilder) -> Result<(), DirError>;

    /// Classifies the filesystem mounted at `path`, a directory whose mount key (`mount`) differs
    /// from its parent's.
    fn classify_mount(&self, path: &Path, mount: MountKey) -> MountClass;
}
