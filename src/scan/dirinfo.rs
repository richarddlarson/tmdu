//! The Windows directory-information buffers (spec 09 §1–2, 5), parsed as plain bytes: the
//! records `GetFileInformationByHandleEx` writes for the `FileIdExtdDirectoryInfo` and
//! `FileIdBothDirectoryInfo` classes, and what an entry's attributes and reparse tag mean. Pure,
//! bounds-checked code with no `unsafe`, so it is tested on every platform; only `scan/windows.rs`
//! makes the calls.

use super::backend::{Flags, Kind};

/// Which record layout a buffer holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Class {
    /// `FILE_ID_EXTD_DIR_INFO`: 128-bit file ids and the reparse tag.
    Extd,
    /// `FILE_ID_BOTH_DIR_INFO`: 64-bit file ids; the reparse tag is in `EaSize`.
    Both,
}

/// Field offsets of the two layouts (checked against `windows-sys` in `scan/windows.rs`).
pub mod offsets {
    pub const NEXT_ENTRY: usize = 0;
    pub const END_OF_FILE: usize = 40;
    pub const ALLOCATION: usize = 48;
    pub const ATTRIBUTES: usize = 56;
    pub const NAME_LENGTH: usize = 60;
    /// `EaSize`, which holds the reparse tag when the entry is a reparse point (MS-FSCC 2.4).
    pub const EA_SIZE: usize = 64;
    pub const EXTD_REPARSE_TAG: usize = 68;
    pub const EXTD_FILE_ID: usize = 72;
    pub const EXTD_NAME: usize = 88;
    pub const BOTH_FILE_ID: usize = 96;
    pub const BOTH_NAME: usize = 104;
}

/// One entry of a listing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Info {
    /// The name as UTF-16 code units, possibly with unpaired surrogates.
    pub name: Vec<u16>,
    pub attributes: u32,
    /// `EndOfFile`: the apparent size.
    pub end_of_file: u64,
    /// `AllocationSize`: the disk usage.
    pub allocation: u64,
    /// The reparse tag, or 0 for an entry that is not a reparse point.
    pub reparse_tag: u32,
    pub file_id: u128,
}

impl Info {
    /// True for the `.` and `..` entries every listing starts with.
    pub fn is_dot(&self) -> bool {
        const DOT: u16 = b'.' as u16;
        matches!(self.name.as_slice(), [DOT] | [DOT, DOT])
    }
}

/// A buffer whose records don't fit inside it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Malformed;

fn u32_at(buf: &[u8], at: usize) -> Option<u32> {
    let bytes = buf.get(at..at.checked_add(4)?)?;
    Some(u32::from_le_bytes(bytes.try_into().ok()?))
}

fn u64_at(buf: &[u8], at: usize) -> Option<u64> {
    let bytes = buf.get(at..at.checked_add(8)?)?;
    Some(u64::from_le_bytes(bytes.try_into().ok()?))
}

fn u128_at(buf: &[u8], at: usize) -> Option<u128> {
    let bytes = buf.get(at..at.checked_add(16)?)?;
    Some(u128::from_le_bytes(bytes.try_into().ok()?))
}

/// Parses one record at the start of `record`.
fn parse(record: &[u8], class: Class) -> Option<Info> {
    use offsets::{
        ALLOCATION, ATTRIBUTES, BOTH_FILE_ID, BOTH_NAME, EA_SIZE, END_OF_FILE, EXTD_FILE_ID,
        EXTD_NAME, EXTD_REPARSE_TAG, NAME_LENGTH,
    };
    let attributes = u32_at(record, ATTRIBUTES)?;
    let name_len = u32_at(record, NAME_LENGTH)? as usize;
    let (name_at, file_id, tag) = match class {
        Class::Extd => (
            EXTD_NAME,
            u128_at(record, EXTD_FILE_ID)?,
            u32_at(record, EXTD_REPARSE_TAG)?,
        ),
        Class::Both => (
            BOTH_NAME,
            u128::from(u64_at(record, BOTH_FILE_ID)?),
            u32_at(record, EA_SIZE)?,
        ),
    };
    let name_bytes = record.get(name_at..name_at.checked_add(name_len)?)?;
    if !name_len.is_multiple_of(2) {
        return None;
    }
    let name = name_bytes
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| u16::from_le_bytes(*pair))
        .collect();
    Some(Info {
        name,
        attributes,
        end_of_file: u64_at(record, END_OF_FILE)?,
        allocation: u64_at(record, ALLOCATION)?,
        reparse_tag: if attributes & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
            tag
        } else {
            0
        },
        file_id,
    })
}

/// The records of a filled buffer, in order. A record that doesn't fit ends the listing with
/// `Malformed`.
pub fn entries(buf: &[u8], class: Class) -> impl Iterator<Item = Result<Info, Malformed>> + '_ {
    let mut at = Some(0usize);
    std::iter::from_fn(move || {
        let start = at?;
        let record = buf.get(start..)?;
        if record.is_empty() {
            at = None;
            return None;
        }
        let Some(info) = parse(record, class) else {
            at = None;
            return Some(Err(Malformed));
        };
        let next = u32_at(record, offsets::NEXT_ENTRY).unwrap_or(0) as usize;
        at = (next != 0).then(|| start.checked_add(next)).flatten();
        Some(Ok(info))
    })
}

pub const FILE_ATTRIBUTE_DIRECTORY: u32 = 0x10;
pub const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
pub const FILE_ATTRIBUTE_OFFLINE: u32 = 0x1000;
pub const FILE_ATTRIBUTE_RECALL_ON_OPEN: u32 = 0x4_0000;
pub const FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS: u32 = 0x40_0000;
/// The bit of a reparse tag that marks a name surrogate: a link to another place.
const NAME_SURROGATE: u32 = 0x2000_0000;
/// `IO_REPARSE_TAG_WOF`: a file compressed by the Windows Overlay Filter, as Compact OS does.
pub const REPARSE_TAG_WOF: u32 = 0x8000_0017;

/// True if the listing's disk usage for a file may be wrong and must be read from the file itself
/// (spec 09 §3, D-068). A file compressed by the Windows Overlay Filter is listed with an
/// allocation of 0, as its data lives in a stream the listing doesn't count, while its own record
/// reports the compressed size; the filter hides its reparse point from listings, so such a file
/// is found by its sizes: data but no allocation, which a plain file never has (even a few bytes
/// kept inside the MFT record are listed as allocated). Cloud placeholders, whose data is
/// legitimately elsewhere, are not opened.
pub fn size_from_file(
    attributes: u32,
    reparse_tag: u32,
    allocation: u64,
    end_of_file: u64,
) -> bool {
    let cloud = FILE_ATTRIBUTE_OFFLINE
        | FILE_ATTRIBUTE_RECALL_ON_OPEN
        | FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS;
    attributes & FILE_ATTRIBUTE_DIRECTORY == 0
        && attributes & cloud == 0
        && (reparse_tag == REPARSE_TAG_WOF || (allocation == 0 && end_of_file > 0))
}

/// What an entry is, from its attributes and reparse tag (spec 09 §2): a reparse point is a link
/// only if its tag is a name surrogate (symbolic link, junction, volume mount point); other
/// reparse points (cloud files, deduplication, WOF compression) are ordinary files or folders.
pub fn kind(attributes: u32, reparse_tag: u32) -> Kind {
    if attributes & FILE_ATTRIBUTE_REPARSE_POINT != 0 && reparse_tag & NAME_SURROGATE != 0 {
        Kind::Symlink
    } else if attributes & FILE_ATTRIBUTE_DIRECTORY != 0 {
        Kind::Dir
    } else {
        Kind::File
    }
}

/// The flags an entry's attributes give: cloud placeholders (spec 09 §5).
pub fn flags(attributes: u32) -> Flags {
    let cloud = FILE_ATTRIBUTE_OFFLINE
        | FILE_ATTRIBUTE_RECALL_ON_OPEN
        | FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS;
    if attributes & cloud != 0 {
        Flags::CLOUD_PLACEHOLDER
    } else {
        Flags::NONE
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Builds one record of `class` with `next` as its `NextEntryOffset` (0 for the last).
    fn record(
        class: Class,
        name: &str,
        attributes: u32,
        tag: u32,
        id: u128,
        next: bool,
    ) -> Vec<u8> {
        use offsets::*;
        let name: Vec<u16> = name.encode_utf16().collect();
        let name_at = match class {
            Class::Extd => EXTD_NAME,
            Class::Both => BOTH_NAME,
        };
        let len = (name_at + name.len() * 2).next_multiple_of(8);
        let mut r = vec![0u8; len];
        if next {
            r[NEXT_ENTRY..NEXT_ENTRY + 4]
                .copy_from_slice(&u32::try_from(len).unwrap().to_le_bytes());
        }
        r[END_OF_FILE..END_OF_FILE + 8].copy_from_slice(&1000u64.to_le_bytes());
        r[ALLOCATION..ALLOCATION + 8].copy_from_slice(&4096u64.to_le_bytes());
        r[ATTRIBUTES..ATTRIBUTES + 4].copy_from_slice(&attributes.to_le_bytes());
        r[NAME_LENGTH..NAME_LENGTH + 4]
            .copy_from_slice(&u32::try_from(name.len() * 2).unwrap().to_le_bytes());
        match class {
            Class::Extd => {
                r[EXTD_REPARSE_TAG..EXTD_REPARSE_TAG + 4].copy_from_slice(&tag.to_le_bytes());
                r[EXTD_FILE_ID..EXTD_FILE_ID + 16].copy_from_slice(&id.to_le_bytes());
            }
            Class::Both => {
                r[EA_SIZE..EA_SIZE + 4].copy_from_slice(&tag.to_le_bytes());
                let id = u64::try_from(id).unwrap();
                r[BOTH_FILE_ID..BOTH_FILE_ID + 8].copy_from_slice(&id.to_le_bytes());
            }
        }
        for (i, unit) in name.iter().enumerate() {
            r[name_at + 2 * i..name_at + 2 * i + 2].copy_from_slice(&unit.to_le_bytes());
        }
        r
    }

    #[test]
    fn both_layouts_parse() {
        for class in [Class::Extd, Class::Both] {
            let mut buf = record(class, ".", FILE_ATTRIBUTE_DIRECTORY, 0, 1, true);
            buf.extend(record(class, "naïve.txt", 0x20, 0, 7, true));
            buf.extend(record(
                class,
                "link",
                FILE_ATTRIBUTE_REPARSE_POINT,
                0xA000_000C,
                9,
                false,
            ));
            // Bytes after the last record are ignored.
            buf.extend([0xFF; 16]);
            let all: Vec<Info> = entries(&buf, class).map(Result::unwrap).collect();
            assert_eq!(all.len(), 3);
            assert!(all[0].is_dot());
            assert_eq!(String::from_utf16(&all[1].name).unwrap(), "naïve.txt");
            assert_eq!(
                (all[1].end_of_file, all[1].allocation, all[1].file_id),
                (1000, 4096, 7)
            );
            assert_eq!(all[1].reparse_tag, 0);
            assert_eq!(all[2].reparse_tag, 0xA000_000C);
            assert_eq!(kind(all[2].attributes, all[2].reparse_tag), Kind::Symlink);
        }
    }

    #[test]
    fn truncated_records_are_malformed() {
        let full = record(Class::Extd, "file.bin", 0x20, 0, 3, false);
        for cut in [10, 60, offsets::EXTD_NAME + 3] {
            let mut results = entries(&full[..cut], Class::Extd);
            assert_eq!(results.next(), Some(Err(Malformed)), "cut at {cut}");
            assert_eq!(results.next(), None);
        }
        // A next offset pointing past the end stops the listing.
        let mut buf = record(Class::Extd, "a", 0x20, 0, 3, true);
        buf.truncate(offsets::EXTD_NAME + 2);
        assert_eq!(entries(&buf, Class::Extd).count(), 1);
        assert_eq!(entries(&[], Class::Extd).count(), 0);
    }

    #[test]
    fn kinds_and_flags() {
        // Junctions and symbolic links are links; cloud files and WOF files are not.
        assert_eq!(kind(0x410, 0xA000_0003), Kind::Symlink);
        assert_eq!(kind(0x400, 0xA000_000C), Kind::Symlink);
        assert_eq!(kind(0x410, 0x9000_601A), Kind::Dir);
        assert_eq!(kind(0x400, 0x8000_0017), Kind::File);
        assert_eq!(kind(0x20, 0), Kind::File);
        assert_eq!(
            flags(FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS),
            Flags::CLOUD_PLACEHOLDER
        );
        assert_eq!(flags(0x20), Flags::NONE);
    }

    #[test]
    fn files_listed_without_allocation_need_their_own_size() {
        // A WOF file as listed: data, no allocation, and the reparse point hidden; or with the
        // tag showing.
        assert!(size_from_file(0x20, 0, 0, 1_048_576));
        assert!(size_from_file(0x420, REPARSE_TAG_WOF, 0, 1_048_576));
        // Plain files, small ones inside the MFT record, and empty ones are listed correctly.
        assert!(!size_from_file(0x20, 0, 1_048_576, 1_048_576));
        assert!(!size_from_file(0x20, 0, 8, 6));
        assert!(!size_from_file(0x20, 0, 0, 0));
        // Folders and cloud placeholders are never opened for this.
        assert!(!size_from_file(0x10, 0, 0, 4096));
        assert!(!size_from_file(
            0x20 | FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS,
            0x9000_601A,
            0,
            4096
        ));
        assert!(!size_from_file(0x20 | FILE_ATTRIBUTE_OFFLINE, 0, 0, 4096));
    }
}
