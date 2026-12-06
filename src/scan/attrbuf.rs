//! The macOS bulk-attribute buffers (spec 08 §1, D-057), parsed as plain bytes: the entries
//! `getattrlistbulk(2)` packs for the attributes in `COMMON` and `FILE`. Pure, bounds-checked code
//! with no `unsafe`, so it is tested on every platform; only `scan/macos.rs` makes the call.
//!
//! Each entry is its length (`u32`), the returned-attributes bitmap (five `u32`s), then each
//! returned attribute in a fixed order: `ATTR_CMN_ERROR` right after the bitmap, then the other
//! common attributes and the file attributes in the order of their bits. Fixed-size attributes
//! are packed at 4-byte alignment; the name is reached through an `attrreference_t` (an `i32`
//! offset from the reference itself and a `u32` length that counts the trailing NUL). Only the
//! returned attributes are packed (no `FSOPT_PACK_INVAL_ATTRS`), so the bitmap says exactly where
//! everything is. macOS is little-endian on both of its architectures.

use super::backend::Kind;

/// Attribute bits, as `<sys/attr.h>` defines them (checked against `libc` in `scan/macos.rs`).
pub mod bits {
    pub const CMN_NAME: u32 = 0x0000_0001;
    pub const CMN_OBJTYPE: u32 = 0x0000_0008;
    pub const CMN_FLAGS: u32 = 0x0004_0000;
    pub const CMN_FILEID: u32 = 0x0200_0000;
    pub const CMN_ERROR: u32 = 0x2000_0000;
    pub const CMN_RETURNED_ATTRS: u32 = 0x8000_0000;
    pub const FILE_LINKCOUNT: u32 = 0x0000_0001;
    pub const FILE_TOTALSIZE: u32 = 0x0000_0002;
    pub const FILE_ALLOCSIZE: u32 = 0x0000_0004;
}

/// The common attributes requested.
pub const COMMON: u32 = bits::CMN_RETURNED_ATTRS
    | bits::CMN_NAME
    | bits::CMN_ERROR
    | bits::CMN_OBJTYPE
    | bits::CMN_FLAGS
    | bits::CMN_FILEID;
/// The file attributes requested: link count, and size and allocation summed over all forks.
pub const FILE: u32 = bits::FILE_LINKCOUNT | bits::FILE_TOTALSIZE | bits::FILE_ALLOCSIZE;

/// `fsobj_type_t` values (`<sys/vnode.h>`).
pub const VREG: u32 = 1;
pub const VDIR: u32 = 2;
pub const VLNK: u32 = 5;

/// `SF_DATALESS` in `st_flags` and `ATTR_CMN_FLAGS`: a cloud file or folder whose data is not on
/// this computer (spec 08 §5).
pub const SF_DATALESS: u32 = 0x4000_0000;

/// One entry of a listing. Attributes that were not returned are `None`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Info<'a> {
    /// The name with its trailing NUL.
    pub name_with_nul: &'a [u8],
    /// A per-entry error (`ATTR_CMN_ERROR`): the other attributes may be missing.
    pub error: u32,
    pub obj_type: Option<u32>,
    pub flags: Option<u32>,
    pub file_id: Option<u64>,
    pub links: Option<u32>,
    pub total_size: Option<u64>,
    pub alloc_size: Option<u64>,
}

impl Info<'_> {
    /// The name without its trailing NUL.
    pub fn name(&self) -> &[u8] {
        &self.name_with_nul[..self.name_with_nul.len() - 1]
    }

    /// What the entry is, if its type was returned.
    pub fn kind(&self) -> Option<Kind> {
        self.obj_type.map(|t| match t {
            VREG => Kind::File,
            VDIR => Kind::Dir,
            VLNK => Kind::Symlink,
            _ => Kind::Other,
        })
    }

    /// The sizes, link count, and id of a regular file, if the listing has all of them and no
    /// error. Anything else is measured with `fstatat`, as the oracle measures it.
    pub fn regular_file(&self) -> Option<RegularFile> {
        if self.error != 0 || self.kind() != Some(Kind::File) {
            return None;
        }
        Some(RegularFile {
            disk: self.alloc_size?,
            apparent: self.total_size?,
            links: self.links?,
            file_id: self.file_id?,
            dataless: self.flags? & SF_DATALESS != 0,
        })
    }
}

/// What the listing says about a regular file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RegularFile {
    pub disk: u64,
    pub apparent: u64,
    pub links: u32,
    pub file_id: u64,
    pub dataless: bool,
}

/// A buffer whose entries don't fit inside it, or that holds attributes tmdu didn't ask for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Malformed;

/// Reads fixed-size fields one after another within one entry.
struct Fields<'a> {
    entry: &'a [u8],
    at: usize,
}

impl<'a> Fields<'a> {
    fn take<const N: usize>(&mut self) -> Option<([u8; N], usize)> {
        let start = self.at;
        let bytes = self.entry.get(start..start.checked_add(N)?)?;
        self.at = start + N;
        Some((bytes.try_into().ok()?, start))
    }

    fn u32(&mut self) -> Option<u32> {
        self.take::<4>().map(|(b, _)| u32::from_le_bytes(b))
    }

    fn u64(&mut self) -> Option<u64> {
        self.take::<8>().map(|(b, _)| u64::from_le_bytes(b))
    }

    /// The data an `attrreference_t` points to.
    fn reference(&mut self) -> Option<&'a [u8]> {
        let (bytes, at) = self.take::<8>()?;
        let offset = i32::from_le_bytes(bytes[..4].try_into().ok()?);
        let length = u32::from_le_bytes(bytes[4..].try_into().ok()?) as usize;
        let start = at.checked_add_signed(isize::try_from(offset).ok()?)?;
        self.entry.get(start..start.checked_add(length)?)
    }
}

/// Parses one entry (`entry` is exactly its bytes).
fn parse(entry: &[u8]) -> Option<Info<'_>> {
    use bits::{
        CMN_ERROR, CMN_FILEID, CMN_FLAGS, CMN_NAME, CMN_OBJTYPE, FILE_ALLOCSIZE, FILE_LINKCOUNT,
        FILE_TOTALSIZE,
    };
    let mut fields = Fields { entry, at: 4 };
    let common = fields.u32()?;
    let (volume, dir, file, fork) = (fields.u32()?, fields.u32()?, fields.u32()?, fields.u32()?);
    // Anything not asked for would shift the fields after it.
    if common & !COMMON != 0 || file & !FILE != 0 || (volume | dir | fork) != 0 {
        return None;
    }
    let has = |set: u32, bit: u32| set & bit != 0;
    let error = if has(common, CMN_ERROR) {
        fields.u32()?
    } else {
        0
    };
    let name_with_nul = if has(common, CMN_NAME) {
        fields.reference()?
    } else {
        return None;
    };
    // A name is non-empty and ends with its only NUL.
    match name_with_nul.split_last() {
        Some((0, name)) if !name.is_empty() && !name.contains(&0) => {}
        _ => return None,
    }
    let mut info = Info {
        name_with_nul,
        error,
        obj_type: None,
        flags: None,
        file_id: None,
        links: None,
        total_size: None,
        alloc_size: None,
    };
    if has(common, CMN_OBJTYPE) {
        info.obj_type = Some(fields.u32()?);
    }
    if has(common, CMN_FLAGS) {
        info.flags = Some(fields.u32()?);
    }
    if has(common, CMN_FILEID) {
        info.file_id = Some(fields.u64()?);
    }
    if has(file, FILE_LINKCOUNT) {
        info.links = Some(fields.u32()?);
    }
    if has(file, FILE_TOTALSIZE) {
        info.total_size = Some(fields.u64()?);
    }
    if has(file, FILE_ALLOCSIZE) {
        info.alloc_size = Some(fields.u64()?);
    }
    Some(info)
}

/// The first `count` entries of a filled buffer, in order. An entry that doesn't fit, or can't
/// be parsed, ends the listing with `Malformed`.
pub fn entries(buf: &[u8], count: usize) -> impl Iterator<Item = Result<Info<'_>, Malformed>> {
    let mut at = 0usize;
    let mut left = count;
    std::iter::from_fn(move || {
        if left == 0 {
            return None;
        }
        let parsed = buf
            .get(at..at.checked_add(4)?)
            .and_then(|b| Some(u32::from_le_bytes(b.try_into().ok()?) as usize))
            .filter(|&length| length >= 24)
            .and_then(|length| {
                let entry = buf.get(at..at.checked_add(length)?)?;
                Some((parse(entry)?, length))
            });
        if let Some((info, length)) = parsed {
            at += length;
            left -= 1;
            Some(Ok(info))
        } else {
            left = 0;
            Some(Err(Malformed))
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What one test entry holds.
    #[derive(Default)]
    struct Spec<'a> {
        name: &'a str,
        error: Option<u32>,
        obj_type: Option<u32>,
        flags: Option<u32>,
        file_id: Option<u64>,
        links: Option<u32>,
        sizes: Option<(u64, u64)>,
    }

    /// Packs one entry the way the kernel does: fixed fields, then the name, padded to 4 bytes.
    fn entry(spec: &Spec) -> Vec<u8> {
        let mut common = bits::CMN_RETURNED_ATTRS | bits::CMN_NAME;
        let mut file = 0;
        let mut fixed = Vec::new();
        if let Some(error) = spec.error {
            common |= bits::CMN_ERROR;
            fixed.extend(error.to_le_bytes());
        }
        let reference_at = 24 + fixed.len();
        fixed.extend([0; 8]); // The name's reference, filled in below.
        if let Some(t) = spec.obj_type {
            common |= bits::CMN_OBJTYPE;
            fixed.extend(t.to_le_bytes());
        }
        if let Some(f) = spec.flags {
            common |= bits::CMN_FLAGS;
            fixed.extend(f.to_le_bytes());
        }
        if let Some(id) = spec.file_id {
            common |= bits::CMN_FILEID;
            fixed.extend(id.to_le_bytes());
        }
        if let Some(links) = spec.links {
            file |= bits::FILE_LINKCOUNT;
            fixed.extend(links.to_le_bytes());
        }
        if let Some((total, alloc)) = spec.sizes {
            file |= bits::FILE_TOTALSIZE | bits::FILE_ALLOCSIZE;
            fixed.extend(total.to_le_bytes());
            fixed.extend(alloc.to_le_bytes());
        }
        let mut out = vec![0u8; 4];
        for word in [common, 0, 0, file, 0] {
            out.extend(word.to_le_bytes());
        }
        out.extend(&fixed);
        let name_at = out.len();
        out.extend(spec.name.as_bytes());
        out.push(0);
        while !out.len().is_multiple_of(4) {
            out.push(0);
        }
        let offset = i32::try_from(name_at - reference_at).unwrap();
        out[reference_at..reference_at + 4].copy_from_slice(&offset.to_le_bytes());
        let length = u32::try_from(spec.name.len() + 1).unwrap();
        out[reference_at + 4..reference_at + 8].copy_from_slice(&length.to_le_bytes());
        let total = u32::try_from(out.len()).unwrap();
        out[..4].copy_from_slice(&total.to_le_bytes());
        out
    }

    fn file(name: &str, id: u64) -> Spec<'_> {
        Spec {
            name,
            error: Some(0),
            obj_type: Some(VREG),
            flags: Some(0),
            file_id: Some(id),
            links: Some(1),
            sizes: Some((1000, 4096)),
        }
    }

    #[test]
    fn files_folders_and_links_parse() {
        let mut buf = entry(&file("naïve.txt", 7));
        buf.extend(entry(&Spec {
            name: "folder",
            error: Some(0),
            obj_type: Some(VDIR),
            flags: Some(0),
            file_id: Some(8),
            ..Spec::default()
        }));
        buf.extend(entry(&Spec {
            name: "link",
            obj_type: Some(VLNK),
            ..Spec::default()
        }));
        buf.extend(entry(&Spec {
            flags: Some(SF_DATALESS),
            links: Some(2),
            ..file("cloud", 9)
        }));
        // Bytes after the last entry are ignored.
        buf.extend([0xFF; 16]);
        let all: Vec<Info> = entries(&buf, 4).map(Result::unwrap).collect();
        assert_eq!(all.len(), 4);
        assert_eq!(all[0].name(), "naïve.txt".as_bytes());
        assert_eq!(
            all[0].regular_file(),
            Some(RegularFile {
                disk: 4096,
                apparent: 1000,
                links: 1,
                file_id: 7,
                dataless: false,
            })
        );
        assert_eq!(all[1].kind(), Some(Kind::Dir));
        assert_eq!(all[1].regular_file(), None);
        assert_eq!(all[2].kind(), Some(Kind::Symlink));
        assert_eq!(all[2].error, 0);
        let cloud = all[3].regular_file().unwrap();
        assert!(cloud.dataless);
        assert_eq!(cloud.links, 2);
        // Only `count` entries are read.
        assert_eq!(entries(&buf, 2).count(), 2);
    }

    #[test]
    fn errors_and_missing_sizes_need_fstatat() {
        let failed = entry(&Spec {
            error: Some(13),
            ..file("locked", 3)
        });
        let info = entries(&failed, 1).next().unwrap().unwrap();
        assert_eq!(info.error, 13);
        assert_eq!(info.regular_file(), None);
        // exFAT and some network filesystems leave attributes out (spec 08 §6).
        let bare = entry(&Spec {
            sizes: None,
            ..file("bare", 4)
        });
        let info = entries(&bare, 1).next().unwrap().unwrap();
        assert_eq!(info.name(), b"bare");
        assert_eq!(info.regular_file(), None);
    }

    #[test]
    fn broken_buffers_are_malformed() {
        let full = entry(&file("file.bin", 3));
        for cut in [0, 3, 20, 40, full.len() - 1] {
            let mut results = entries(&full[..cut], 1);
            assert_eq!(results.next(), Some(Err(Malformed)), "cut at {cut}");
            assert_eq!(results.next(), None);
        }
        // An attribute that wasn't asked for.
        let mut odd = full.clone();
        odd[4..8].copy_from_slice(&(COMMON | 0x2).to_le_bytes());
        assert_eq!(entries(&odd, 1).next(), Some(Err(Malformed)));
        // A name reference pointing outside the entry.
        let mut far = full.clone();
        far[28..32].copy_from_slice(&1000i32.to_le_bytes());
        assert_eq!(entries(&far, 1).next(), Some(Err(Malformed)));
        // A name without its NUL.
        let mut unterminated = full;
        let name_end = unterminated.len() - 4;
        unterminated[name_end..].fill(b'x');
        assert_eq!(entries(&unterminated, 1).next(), Some(Err(Malformed)));
        // More entries promised than present.
        let one = entry(&file("a", 1));
        let results: Vec<_> = entries(&one, 2).collect();
        assert_eq!(results.len(), 2);
        assert_eq!(results[1], Err(Malformed));
    }
}
