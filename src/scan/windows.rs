//! The Windows fast backend (spec 09 §1–5, D-056) and the per-file attribute query the portable
//! backend uses (spec 09 §6).
//!
//! Each directory is opened once and listed with `GetFileInformationByHandleEx`, whose records
//! carry every entry's sizes, attributes, reparse tag, and file id, so no file is ever opened.
//! The records are parsed by `scan/dirinfo.rs`, which has no `unsafe` code.

#![allow(unsafe_code)] // Platform module (spec 17 §3): every block below has a SAFETY comment.

use std::cell::RefCell;
use std::fs::{File, OpenOptions};
use std::io;
use std::mem::{MaybeUninit, offset_of, size_of, size_of_val};
use std::os::windows::fs::OpenOptionsExt;
use std::os::windows::io::AsRawHandle;
use std::path::Path;
use std::ptr::{null, null_mut};
use std::sync::Once;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU64, Ordering};

use windows_sys::Win32::Foundation::{
    CloseHandle, ERROR_INVALID_FUNCTION, ERROR_INVALID_LEVEL, ERROR_INVALID_PARAMETER,
    ERROR_NO_MORE_FILES, ERROR_NOT_SUPPORTED, HANDLE, LUID,
};
use windows_sys::Win32::Security::{
    AdjustTokenPrivileges, LUID_AND_ATTRIBUTES, LookupPrivilegeValueW, SE_BACKUP_NAME,
    SE_PRIVILEGE_ENABLED, TOKEN_ADJUST_PRIVILEGES, TOKEN_PRIVILEGES,
};
use windows_sys::Win32::Storage::FileSystem::{
    FILE_ATTRIBUTE_TAG_INFO, FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT,
    FILE_ID_BOTH_DIR_INFO, FILE_ID_EXTD_DIR_INFO, FILE_ID_INFO, FILE_INFO_BY_HANDLE_CLASS,
    FILE_LIST_DIRECTORY, FILE_READ_ATTRIBUTES, FILE_SHARE_DELETE, FILE_SHARE_READ,
    FILE_SHARE_WRITE, FILE_STANDARD_INFO, FileAttributeTagInfo, FileIdBothDirectoryInfo,
    FileIdBothDirectoryRestartInfo, FileIdExtdDirectoryInfo, FileIdExtdDirectoryRestartInfo,
    FileIdInfo, FileStandardInfo, GetFileInformationByHandleEx, GetVolumeInformationByHandleW,
    SYNCHRONIZE,
};
use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

use super::backend::{
    Backend, DirError, DirJob, EntryMeta, FileId, Kind, MountClass, MountKey, RecordBuilder,
};
use super::dirinfo::{self, Class, Info, offsets};
use super::names;
use super::portable::{self, Portable};

// The parser's offsets must match the structs Windows writes.
const _: () = {
    assert!(offset_of!(FILE_ID_EXTD_DIR_INFO, NextEntryOffset) == offsets::NEXT_ENTRY);
    assert!(offset_of!(FILE_ID_EXTD_DIR_INFO, EndOfFile) == offsets::END_OF_FILE);
    assert!(offset_of!(FILE_ID_EXTD_DIR_INFO, AllocationSize) == offsets::ALLOCATION);
    assert!(offset_of!(FILE_ID_EXTD_DIR_INFO, FileAttributes) == offsets::ATTRIBUTES);
    assert!(offset_of!(FILE_ID_EXTD_DIR_INFO, FileNameLength) == offsets::NAME_LENGTH);
    assert!(offset_of!(FILE_ID_EXTD_DIR_INFO, ReparsePointTag) == offsets::EXTD_REPARSE_TAG);
    assert!(offset_of!(FILE_ID_EXTD_DIR_INFO, FileId) == offsets::EXTD_FILE_ID);
    assert!(offset_of!(FILE_ID_EXTD_DIR_INFO, FileName) == offsets::EXTD_NAME);
    assert!(offset_of!(FILE_ID_BOTH_DIR_INFO, EndOfFile) == offsets::END_OF_FILE);
    assert!(offset_of!(FILE_ID_BOTH_DIR_INFO, AllocationSize) == offsets::ALLOCATION);
    assert!(offset_of!(FILE_ID_BOTH_DIR_INFO, FileAttributes) == offsets::ATTRIBUTES);
    assert!(offset_of!(FILE_ID_BOTH_DIR_INFO, FileNameLength) == offsets::NAME_LENGTH);
    assert!(offset_of!(FILE_ID_BOTH_DIR_INFO, EaSize) == offsets::EA_SIZE);
    assert!(offset_of!(FILE_ID_BOTH_DIR_INFO, FileId) == offsets::BOTH_FILE_ID);
    assert!(offset_of!(FILE_ID_BOTH_DIR_INFO, FileName) == offsets::BOTH_NAME);
};

/// `FILE_SUPPORTS_HARD_LINKS`, from `GetVolumeInformationByHandleW`'s filesystem flags.
const FILE_SUPPORTS_HARD_LINKS: u32 = 0x0040_0000;

/// The listing buffer of each worker thread (spec 09 §1), in 8-byte words for the alignment the
/// call needs.
const BUFFER_WORDS: usize = listing_kib(option_env!("TMDU_LISTING_KIB")) * 1024 / 8;

/// The listing buffer's size in KiB: 256, or for measurements only, the value of
/// `TMDU_LISTING_KIB` when tmdu is built (4 to 4096; D-066). Release builds never set it.
const fn listing_kib(setting: Option<&str>) -> usize {
    let Some(text) = setting else {
        return 256;
    };
    let digits = text.as_bytes();
    let mut kib = 0;
    let mut i = 0;
    while i < digits.len() {
        assert!(
            digits[i].is_ascii_digit(),
            "TMDU_LISTING_KIB must be a number"
        );
        kib = kib * 10 + (digits[i] - b'0') as usize;
        assert!(kib <= 4096, "TMDU_LISTING_KIB must be at most 4096");
        i += 1;
    }
    assert!(kib >= 4, "TMDU_LISTING_KIB must be at least 4");
    kib
}

thread_local! {
    static LISTING: RefCell<Vec<u64>> = RefCell::new(vec![0; BUFFER_WORDS]);
}

/// Which listing the volume supports, tried in this order and remembered (spec 09 §1).
const LEVEL_EXTD: u8 = 0;
const LEVEL_BOTH: u8 = 1;
const LEVEL_PORTABLE: u8 = 2;

pub struct Windows {
    level: AtomicU8,
    /// Whether the scanned volume supports hard links: then every file's id goes into the dedupe
    /// set, since the listing has no link count (spec 09 §4).
    hard_links: AtomicBool,
    volume: AtomicU64,
    /// For volumes that support neither listing class.
    portable: Portable,
}

impl Windows {
    pub fn new() -> Windows {
        enable_backup_privilege();
        Windows {
            level: AtomicU8::new(LEVEL_EXTD),
            hard_links: AtomicBool::new(true),
            volume: AtomicU64::new(0),
            portable: Portable::new(),
        }
    }

    fn meta(&self, info: &Info) -> EntryMeta {
        let kind = dirinfo::kind(info.attributes, info.reparse_tag);
        let dedupe = kind != Kind::Dir && self.hard_links.load(Ordering::Relaxed);
        EntryMeta {
            kind,
            disk: info.allocation,
            apparent: info.end_of_file,
            links: None,
            id: dedupe.then(|| FileId {
                volume: self.volume.load(Ordering::Relaxed),
                file: info.file_id,
            }),
            mount: 0,
            flags: dirinfo::flags(info.attributes),
        }
    }
}

impl Default for Windows {
    fn default() -> Self {
        Windows::new()
    }
}

impl Backend for Windows {
    fn name(&self) -> &'static str {
        "windows"
    }

    fn root_meta(&self, path: &Path) -> io::Result<EntryMeta> {
        let meta = portable::root_meta(path)?;
        // One volume per scan: mount points are links and never entered (spec 09 §2).
        if let Some((serial, flags)) = open_dir(path).ok().and_then(|dir| volume_info(&dir)) {
            self.volume.store(u64::from(serial), Ordering::Relaxed);
            self.hard_links
                .store(flags & FILE_SUPPORTS_HARD_LINKS != 0, Ordering::Relaxed);
        }
        Ok(meta)
    }

    fn read_dir(&self, dir: &DirJob, out: &mut RecordBuilder) -> Result<(), DirError> {
        let mut level = self.level.load(Ordering::Relaxed);
        if level >= LEVEL_PORTABLE {
            return self.portable.read_dir(dir, out);
        }
        let file = open_dir(&dir.path).map_err(|err| DirError::from_io(&err))?;
        // The directory's own size, as the oracle reads it: a listing may report less for a
        // folder than its own record does (D-056).
        if let Ok(standard) = by_handle::<FILE_STANDARD_INFO>(handle(&file), FileStandardInfo) {
            out.own_size(
                u64::try_from(standard.AllocationSize).unwrap_or(0),
                u64::try_from(standard.EndOfFile).unwrap_or(0),
            );
        }
        LISTING.with(|buffer| {
            let mut buffer = buffer.borrow_mut();
            let mut first = true;
            loop {
                let class = if level == LEVEL_BOTH {
                    Class::Both
                } else {
                    Class::Extd
                };
                match fill(&file, class, first, &mut buffer) {
                    Ok(true) => {}
                    Ok(false) => return Ok(()),
                    Err(err) if first && unsupported(&err) => {
                        level += 1;
                        self.level.fetch_max(level, Ordering::Relaxed);
                        if level >= LEVEL_PORTABLE {
                            return self.portable.read_dir(dir, out);
                        }
                        continue;
                    }
                    Err(err) if first => return Err(DirError::from_io(&err)),
                    Err(_) => {
                        // The listing broke off: what was read is kept.
                        out.skip();
                        return Ok(());
                    }
                }
                first = false;
                for entry in dirinfo::entries(bytes(&buffer), class) {
                    match entry {
                        Ok(info) if info.is_dot() => {}
                        Ok(info) => {
                            let name = names::wtf8_from_wide(info.name.iter().copied());
                            out.push(&name, self.meta(&info));
                        }
                        Err(dirinfo::Malformed) => {
                            out.skip();
                            return Ok(());
                        }
                    }
                }
            }
        })
    }

    fn classify_mount(&self, path: &Path, mount: MountKey) -> MountClass {
        // Never called: every entry has the same mount key, as other volumes are not entered.
        self.portable.classify_mount(path, mount)
    }
}

/// Opens a directory for listing (spec 09 §1): sharing everything, so tmdu never blocks other
/// programs, with backup semantics, and as the link itself if it turned into one. The standard
/// library adds the extended-length `\\?\` prefix to long paths.
fn open_dir(path: &Path) -> io::Result<File> {
    OpenOptions::new()
        .access_mode(FILE_LIST_DIRECTORY | FILE_READ_ATTRIBUTES | SYNCHRONIZE)
        .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)
}

fn handle(file: &File) -> HANDLE {
    file.as_raw_handle() as HANDLE
}

/// Fills `buffer` with the next records of the listing (the first ones if `restart`). Returns
/// false when there are no more.
fn fill(dir: &File, class: Class, restart: bool, buffer: &mut [u64]) -> io::Result<bool> {
    let info_class = match (class, restart) {
        (Class::Extd, true) => FileIdExtdDirectoryRestartInfo,
        (Class::Extd, false) => FileIdExtdDirectoryInfo,
        (Class::Both, true) => FileIdBothDirectoryRestartInfo,
        (Class::Both, false) => FileIdBothDirectoryInfo,
    };
    let size = u32::try_from(size_of_val(buffer)).unwrap_or(u32::MAX);
    // SAFETY: `dir` is an open directory handle that outlives the call. `buffer` is `size`
    // writable bytes, 8-byte aligned as these classes require, and the call writes at most
    // `size` bytes.
    let ok = unsafe {
        GetFileInformationByHandleEx(handle(dir), info_class, buffer.as_mut_ptr().cast(), size)
    };
    if ok != 0 {
        return Ok(true);
    }
    let err = io::Error::last_os_error();
    if err.raw_os_error() == i32::try_from(ERROR_NO_MORE_FILES).ok() {
        Ok(false)
    } else {
        Err(err)
    }
}

/// The errors that mean "this volume doesn't support this listing class".
fn unsupported(err: &io::Error) -> bool {
    [
        ERROR_INVALID_PARAMETER,
        ERROR_NOT_SUPPORTED,
        ERROR_INVALID_LEVEL,
        ERROR_INVALID_FUNCTION,
    ]
    .iter()
    .any(|&code| err.raw_os_error() == i32::try_from(code).ok())
}

/// The listing buffer as bytes, for the parser.
fn bytes(words: &[u64]) -> &[u8] {
    // SAFETY: the words are initialized memory; viewing it as bytes keeps the same pointer and
    // extent (`size_of_val` bytes), and `u8` has alignment 1 and no invalid values. The borrow
    // of `words` keeps it alive and unchanged while the bytes are used.
    unsafe { std::slice::from_raw_parts(words.as_ptr().cast::<u8>(), size_of_val(words)) }
}

/// The volume's serial number and filesystem flags.
fn volume_info(dir: &File) -> Option<(u32, u32)> {
    let (mut serial, mut max_component, mut flags) = (0u32, 0u32, 0u32);
    // SAFETY: `dir` is an open handle that outlives the call; the name buffers are null with
    // size 0, which the API allows; the other pointers are to live locals.
    let ok = unsafe {
        GetVolumeInformationByHandleW(
            handle(dir),
            null_mut(),
            0,
            &raw mut serial,
            &raw mut max_component,
            &raw mut flags,
            null_mut(),
            0,
        )
    };
    (ok != 0).then_some((serial, flags))
}

/// Enables `SeBackupPrivilege` if the process holds it, which it does only when elevated
/// (D-033): with backup semantics, folders whose permissions exclude administrators can then be
/// listed. Otherwise nothing changes. Done once per process.
fn enable_backup_privilege() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let mut token: HANDLE = null_mut();
        // SAFETY: `GetCurrentProcess` returns a pseudo-handle that needs no closing; `token` is a
        // live local the call writes the opened token handle to.
        let opened = unsafe {
            OpenProcessToken(GetCurrentProcess(), TOKEN_ADJUST_PRIVILEGES, &raw mut token)
        };
        if opened == 0 {
            return;
        }
        let mut luid = LUID {
            LowPart: 0,
            HighPart: 0,
        };
        // SAFETY: `SE_BACKUP_NAME` is a static NUL-terminated wide string, a null system name
        // means this computer, and `luid` is a live local.
        if unsafe { LookupPrivilegeValueW(null(), SE_BACKUP_NAME, &raw mut luid) } != 0 {
            let privileges = TOKEN_PRIVILEGES {
                PrivilegeCount: 1,
                Privileges: [LUID_AND_ATTRIBUTES {
                    Luid: luid,
                    Attributes: SE_PRIVILEGE_ENABLED,
                }],
            };
            // SAFETY: `token` was opened with `TOKEN_ADJUST_PRIVILEGES`; `privileges` is a valid
            // one-entry struct; no previous state is asked for, so those pointers may be null.
            // A failure (the privilege isn't held) changes nothing and is ignored.
            unsafe {
                AdjustTokenPrivileges(token, 0, &raw const privileges, 0, null_mut(), null_mut())
            };
        }
        // SAFETY: `token` is the handle opened above, closed exactly once.
        unsafe { CloseHandle(token) };
    });
}

/// What the attribute query returns for one entry.
#[derive(Debug, Clone, Copy)]
pub struct FileInfo {
    pub allocation: u64,
    pub end_of_file: u64,
    pub links: u32,
    pub id: Option<FileId>,
    pub attributes: u32,
    pub reparse_tag: u32,
}

/// Opens `path` for attributes only (no data is read and cloud files are not downloaded), without
/// following a reparse point, and queries its sizes, link count, identity, and reparse tag.
pub fn query(path: &Path) -> io::Result<FileInfo> {
    let file = OpenOptions::new()
        .access_mode(FILE_READ_ATTRIBUTES)
        .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)?;
    let handle = file.as_raw_handle() as HANDLE;

    let standard: FILE_STANDARD_INFO = by_handle(handle, FileStandardInfo)?;
    let tag: FILE_ATTRIBUTE_TAG_INFO = by_handle(handle, FileAttributeTagInfo)?;
    // FileIdInfo is not supported everywhere (FAT, for example); without it there is no dedupe,
    // which is right on filesystems without hard links.
    let id = by_handle::<FILE_ID_INFO>(handle, FileIdInfo)
        .ok()
        .map(|info| FileId {
            volume: info.VolumeSerialNumber,
            file: u128::from_le_bytes(info.FileId.Identifier),
        });

    Ok(FileInfo {
        allocation: u64::try_from(standard.AllocationSize).unwrap_or(0),
        end_of_file: u64::try_from(standard.EndOfFile).unwrap_or(0),
        links: standard.NumberOfLinks,
        id,
        attributes: tag.FileAttributes,
        reparse_tag: tag.ReparseTag,
    })
}

/// Calls `GetFileInformationByHandleEx` for one fixed-size information class.
fn by_handle<T: Copy>(handle: HANDLE, class: FILE_INFO_BY_HANDLE_CLASS) -> io::Result<T> {
    let mut out = MaybeUninit::<T>::zeroed();
    let size = u32::try_from(size_of::<T>()).map_err(|_| io::Error::other("struct too large"))?;
    // SAFETY: `handle` is an open file handle owned by the caller's `File`, which outlives this
    // call. `out` points to `size` writable bytes, and `T` is the plain-data struct the API
    // defines for `class`, so the call writes at most `size` bytes into it.
    let ok = unsafe { GetFileInformationByHandleEx(handle, class, out.as_mut_ptr().cast(), size) };
    if ok == 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: the call succeeded, so it filled the struct; it was zeroed before, and every field
    // of these plain-data structs is valid for any bit pattern.
    Ok(unsafe { out.assume_init() })
}
