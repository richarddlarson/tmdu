//! Names as the tree stores them (spec 05 §3): the bytes the OS gave on Linux and macOS, and WTF-8
//! on Windows, so unpaired UTF-16 surrogates survive.

use std::ffi::{OsStr, OsString};

/// The stored form of an OS name.
#[cfg(unix)]
pub fn to_stored(name: &OsStr) -> Vec<u8> {
    use std::os::unix::ffi::OsStrExt;
    name.as_bytes().to_vec()
}

/// The stored form of an OS name.
#[cfg(windows)]
pub fn to_stored(name: &OsStr) -> Vec<u8> {
    use std::os::windows::ffi::OsStrExt;
    wtf8_from_wide(name.encode_wide())
}

/// The OS form of a stored name, for building paths.
#[cfg(unix)]
pub fn to_os(stored: &[u8]) -> OsString {
    use std::os::unix::ffi::OsStringExt;
    OsString::from_vec(stored.to_vec())
}

/// The OS form of a stored name, for building paths.
#[cfg(windows)]
pub fn to_os(stored: &[u8]) -> OsString {
    use std::os::windows::ffi::OsStringExt;
    OsString::from_wide(&wide_from_wtf8(stored))
}

/// The raw form JSON shows for a name that isn't valid Unicode (spec 11 §6): its bytes on Linux and
/// macOS, its UTF-16 code units on Windows.
pub fn raw_units(stored: &[u8]) -> Vec<u32> {
    if cfg!(windows) {
        wide_from_wtf8(stored).into_iter().map(u32::from).collect()
    } else {
        stored.iter().copied().map(u32::from).collect()
    }
}

/// Encodes UTF-16 code units, possibly with unpaired surrogates, as WTF-8.
pub fn wtf8_from_wide(units: impl IntoIterator<Item = u16>) -> Vec<u8> {
    let mut out = Vec::new();
    let mut buf = [0u8; 4];
    for decoded in char::decode_utf16(units) {
        match decoded {
            Ok(c) => out.extend_from_slice(c.encode_utf8(&mut buf).as_bytes()),
            Err(err) => {
                // An unpaired surrogate: encode its code point as UTF-8 would, as three bytes.
                let cp = u32::from(err.unpaired_surrogate());
                out.extend_from_slice(&three_byte(cp));
            }
        }
    }
    out
}

fn three_byte(cp: u32) -> [u8; 3] {
    // Each value is masked to its bit field first, so the casts never truncate.
    #[allow(clippy::cast_possible_truncation)]
    [
        0xE0 | ((cp >> 12) & 0x0F) as u8,
        0x80 | ((cp >> 6) & 0x3F) as u8,
        0x80 | (cp & 0x3F) as u8,
    ]
}

/// Decodes WTF-8 (or plain UTF-8) to UTF-16 code units. Bytes that are not well-formed become
/// U+FFFD; the tree only ever holds what `wtf8_from_wide` produced.
pub fn wide_from_wtf8(bytes: &[u8]) -> Vec<u16> {
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let (cp, len) = decode_one(&bytes[i..]);
        i += len;
        if let Ok(unit) = u16::try_from(cp) {
            out.push(unit);
        } else {
            let mut buf = [0u16; 2];
            let c = char::from_u32(cp).unwrap_or(char::REPLACEMENT_CHARACTER);
            out.extend_from_slice(c.encode_utf16(&mut buf));
        }
    }
    out
}

/// Decodes one generalized UTF-8 sequence (surrogates allowed). Returns the code point and the
/// number of bytes used; a malformed sequence gives U+FFFD for one byte.
fn decode_one(b: &[u8]) -> (u32, usize) {
    const BAD: (u32, usize) = (0xFFFD, 1);
    let cont = |i: usize| {
        b.get(i)
            .filter(|&&x| x & 0xC0 == 0x80)
            .map(|&x| u32::from(x & 0x3F))
    };
    let lead = u32::from(b[0]);
    match b[0] {
        0x00..=0x7F => (lead, 1),
        0xC2..=0xDF => cont(1).map_or(BAD, |c1| (((lead & 0x1F) << 6) | c1, 2)),
        0xE0..=0xEF => match (cont(1), cont(2)) {
            (Some(c1), Some(c2)) => {
                let cp = ((lead & 0x0F) << 12) | (c1 << 6) | c2;
                if cp < 0x800 { BAD } else { (cp, 3) }
            }
            _ => BAD,
        },
        0xF0..=0xF4 => match (cont(1), cont(2), cont(3)) {
            (Some(c1), Some(c2), Some(c3)) => {
                let cp = ((lead & 0x07) << 18) | (c1 << 12) | (c2 << 6) | c3;
                if (0x1_0000..=0x10_FFFF).contains(&cp) {
                    (cp, 4)
                } else {
                    BAD
                }
            }
            _ => BAD,
        },
        _ => BAD,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wtf8_round_trips_unpaired_surrogates() {
        let units = [0x0061, 0xD800, 0x0062, 0xDC00, 0xD83D, 0xDE00];
        let stored = wtf8_from_wide(units);
        assert_eq!(&stored[..4], b"a\xed\xa0\x80");
        assert_eq!(wide_from_wtf8(&stored), units);
    }

    #[test]
    fn utf8_decodes_to_utf16() {
        let text = "写真 📷 é";
        let units: Vec<u16> = text.encode_utf16().collect();
        assert_eq!(wide_from_wtf8(text.as_bytes()), units);
        assert_eq!(wtf8_from_wide(units), text.as_bytes());
    }

    #[test]
    fn stored_names_round_trip_through_the_os_form() {
        let name = OsStr::new("Ünïcode 名前");
        assert_eq!(to_os(&to_stored(name)), name);
    }
}
