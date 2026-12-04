//! Windows: the per-file attribute query the portable backend uses (spec 09 §6). The fast backend
//! (spec 09 §1–5) arrives with R-008.

#![allow(unsafe_code)] // Platform module (spec 17 §3): every block below has a SAFETY comment.

use std::fs::OpenOptions;
use std::io;
use std::mem::{MaybeUninit, size_of};
use std::os::windows::fs::OpenOptionsExt;
use std::os::windows::io::AsRawHandle;
use std::path::Path;

use windows_sys::Win32::Foundation::HANDLE;
use windows_sys::Win32::Storage::FileSystem::{
    FILE_ATTRIBUTE_TAG_INFO, FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT,
    FILE_ID_INFO, FILE_INFO_BY_HANDLE_CLASS, FILE_READ_ATTRIBUTES, FILE_SHARE_DELETE,
    FILE_SHARE_READ, FILE_SHARE_WRITE, FILE_STANDARD_INFO, FileAttributeTagInfo, FileIdInfo,
    FileStandardInfo, GetFileInformationByHandleEx,
};

use super::backend::FileId;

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
