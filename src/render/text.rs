//! Text safety and formatting (spec 10 §8, D-032): decoding stored names, sanitizing them for the
//! terminal, and formatting sizes and counts.

use std::fmt::Write as _;

use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

/// Decodes a stored name (raw bytes on Linux and macOS, WTF-8 on Windows; spec 05 §3) into text.
/// Every invalid sequence becomes one `?`; an encoded UTF-16 surrogate (WTF-8) counts as one
/// sequence. Returns the text and whether anything was replaced.
pub fn decode_name(bytes: &[u8]) -> (String, bool) {
    let mut out = String::with_capacity(bytes.len());
    let mut rest = bytes;
    let mut lossy = false;
    loop {
        match std::str::from_utf8(rest) {
            Ok(valid) => {
                out.push_str(valid);
                return (out, lossy);
            }
            Err(err) => {
                let (valid, after) = rest.split_at(err.valid_up_to());
                // `valid` was just checked to be UTF-8, so this never takes the error branch.
                out.push_str(std::str::from_utf8(valid).unwrap_or_default());
                out.push('?');
                lossy = true;
                let skip = if is_encoded_surrogate(after) {
                    3
                } else {
                    err.error_len().unwrap_or(after.len())
                };
                rest = &after[skip..];
            }
        }
    }
}

/// True if `bytes` starts with a WTF-8 encoded surrogate (U+D800–U+DFFF): `ED A0..BF 80..BF`.
fn is_encoded_surrogate(bytes: &[u8]) -> bool {
    matches!(bytes, [0xED, 0xA0..=0xBF, 0x80..=0xBF, ..])
}

/// True for characters that must never reach the terminal from a file name: C0 and C1 controls,
/// DEL, and Unicode bidirectional controls (spec 10 §8).
pub fn is_unsafe_char(c: char) -> bool {
    c.is_control()
        || matches!(
            c,
            '\u{061C}' | '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}'
        )
}

/// A stored name made safe to show: decoded, with unsafe characters replaced by `?`.
pub fn sanitize_name(bytes: &[u8]) -> String {
    let (text, _) = decode_name(bytes);
    sanitize_str(&text)
}

/// Replaces unsafe characters in already-decoded text with `?`.
pub fn sanitize_str(text: &str) -> String {
    if text.chars().any(is_unsafe_char) {
        text.chars()
            .map(|c| if is_unsafe_char(c) { '?' } else { c })
            .collect()
    } else {
        text.to_owned()
    }
}

/// The display width of one grapheme cluster: 0, 1, or 2 cells (spec 10 §8). East Asian
/// ambiguous characters count as narrow (spec 12 §4).
pub fn grapheme_width(grapheme: &str) -> usize {
    grapheme.width().min(2)
}

/// The display width of text, in cells.
pub fn width(text: &str) -> usize {
    text.graphemes(true).map(grapheme_width).sum()
}

/// Cuts `text` at a grapheme boundary so that it, plus `…` when something was cut, fits in
/// `max` cells (spec 10 §8). Text that already fits is returned unchanged.
pub fn truncate(text: &str, max: usize) -> String {
    if width(text) <= max {
        return text.to_owned();
    }
    if max == 0 {
        return String::new();
    }
    let mut out = String::new();
    let mut used = 0;
    for g in text.graphemes(true) {
        let w = grapheme_width(g);
        if used + w > max - 1 {
            break;
        }
        out.push_str(g);
        used += w;
    }
    out.push('…');
    out
}

/// Like `truncate`, but keeps the end of the text and cuts from the left (`…/alex/Photos`), for
/// paths.
pub fn truncate_left(text: &str, max: usize) -> String {
    if width(text) <= max {
        return text.to_owned();
    }
    if max == 0 {
        return String::new();
    }
    let mut kept = Vec::new();
    let mut used = 0;
    for g in text.graphemes(true).rev() {
        let w = grapheme_width(g);
        if used + w > max - 1 {
            break;
        }
        kept.push(g);
        used += w;
    }
    let mut out = String::from("…");
    out.extend(kept.into_iter().rev());
    out
}

/// Breaks a line of text into lines of at most `max` cells at spaces, for notes and overlays
/// (D-060). Wrapped lines keep the first line's indentation; a word wider than `max` is cut
/// with `…`.
pub fn wrap(text: &str, max: usize) -> Vec<String> {
    if width(text) <= max {
        return vec![text.to_owned()];
    }
    let indent = &text[..text.len() - text.trim_start_matches(' ').len()];
    let mut lines = Vec::new();
    let mut line = indent.to_owned();
    for word in text.split(' ').filter(|w| !w.is_empty()) {
        let fresh = line.len() == indent.len();
        let need = width(&line) + usize::from(!fresh) + width(word);
        if !fresh && need > max {
            lines.push(std::mem::replace(&mut line, indent.to_owned()));
        }
        if line.len() > indent.len() {
            line.push(' ');
        }
        line.push_str(word);
    }
    lines.push(line);
    lines.into_iter().map(|l| truncate(&l, max)).collect()
}

/// Formats a size: `"<n> B"` below one unit, otherwise the value scaled below 1000 with one
/// decimal under 100 (`"12.3 GiB"`) and none from 100 (`"143 GiB"`). `si` selects powers of 1000
/// and `kB`, `MB`, … instead of powers of 1024 and `KiB`, `MiB`, … (spec 10 §8).
pub fn format_size(bytes: u64, si: bool) -> String {
    let (base, units): (u64, [&str; 6]) = if si {
        (1000, ["kB", "MB", "GB", "TB", "PB", "EB"])
    } else {
        (1024, ["KiB", "MiB", "GiB", "TiB", "PiB", "EiB"])
    };
    if bytes < base {
        return format!("{bytes} B");
    }
    #[allow(clippy::cast_precision_loss)] // Display only; three significant digits are shown.
    let (mut value, base) = (bytes as f64, base as f64);
    let mut unit = 0;
    value /= base;
    // Scale on the rounded value, so 1023.9 KiB shows as "1.0 MiB", never "1024 KiB".
    while value >= 999.5 && unit + 1 < units.len() {
        value /= base;
        unit += 1;
    }
    if value < 99.95 {
        format!("{value:.1} {}", units[unit])
    } else {
        format!("{value:.0} {}", units[unit])
    }
}

/// Formats a count with thousands separators: `1,234,567`.
pub fn format_count(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, d) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        let _ = out.write_char(d);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wrapping_keeps_the_indentation() {
        assert_eq!(wrap("  short", 20), ["  short"]);
        assert_eq!(
            wrap("  one two three four", 12),
            ["  one two", "  three four"]
        );
        assert_eq!(wrap("a verylongword b", 6), ["a", "veryl…", "b"]);
    }

    #[test]
    fn valid_names_pass_through() {
        assert_eq!(
            decode_name("notes.md".as_bytes()),
            ("notes.md".to_owned(), false)
        );
        assert_eq!(decode_name("写真 📷 é".as_bytes()).0, "写真 📷 é");
    }

    #[test]
    fn invalid_sequences_become_one_question_mark_each() {
        assert_eq!(decode_name(b"a\xffb"), ("a?b".to_owned(), true));
        assert_eq!(decode_name(b"a\xff\xfeb").0, "a??b");
        assert_eq!(decode_name(b"truncated\xe6\x97").0, "truncated?");
    }

    #[test]
    fn an_encoded_surrogate_is_one_question_mark() {
        // WTF-8 for an unpaired U+D800, as Windows names can contain.
        assert_eq!(decode_name(b"x\xed\xa0\x80y").0, "x?y");
    }

    #[test]
    fn controls_and_bidi_are_replaced() {
        assert_eq!(sanitize_name(b"a\x1b[31mred"), "a?[31mred");
        assert_eq!(sanitize_name("tab\there\u{7f}".as_bytes()), "tab?here?");
        assert_eq!(sanitize_name("c1\u{9b}x".as_bytes()), "c1?x");
        assert_eq!(
            sanitize_name("evil\u{202e}gpj.exe".as_bytes()),
            "evil?gpj.exe"
        );
        assert_eq!(sanitize_name("\u{2066}x\u{2069}".as_bytes()), "?x?");
    }

    #[test]
    fn widths_follow_graphemes() {
        assert_eq!(width("abc"), 3);
        assert_eq!(width("写真"), 4);
        assert_eq!(width("e\u{301}"), 1); // e + combining acute
        assert_eq!(width("📷"), 2);
        assert_eq!(width("👨‍👩‍👧"), 2); // one ZWJ cluster
    }

    #[test]
    fn truncation_keeps_whole_graphemes() {
        assert_eq!(truncate("notes.md", 8), "notes.md");
        assert_eq!(truncate("notes.md", 7), "notes.…");
        assert_eq!(truncate("写真写真", 5), "写真…");
        assert_eq!(truncate("写真写真", 4), "写…");
        assert_eq!(truncate("e\u{301}e\u{301}e\u{301}", 2), "e\u{301}…");
        assert_eq!(truncate("abc", 1), "…");
        assert_eq!(truncate("abc", 0), "");
        assert_eq!(truncate_left("/home/alex/Photos", 10), "…ex/Photos");
        assert_eq!(truncate_left("/home", 10), "/home");
    }

    #[test]
    fn binary_sizes() {
        assert_eq!(format_size(0, false), "0 B");
        assert_eq!(format_size(1023, false), "1023 B");
        assert_eq!(format_size(1024, false), "1.0 KiB");
        assert_eq!(format_size(12_900_000_000, false), "12.0 GiB");
        assert_eq!(format_size(153_545_080_832, false), "143 GiB");
        assert_eq!(format_size(1023 * 1024 + 1000, false), "1.0 MiB");
        assert_eq!(format_size(102_349, false), "100 KiB");
        assert_eq!(format_size(u64::MAX, false), "16.0 EiB");
    }

    #[test]
    fn decimal_sizes() {
        assert_eq!(format_size(999, true), "999 B");
        assert_eq!(format_size(1000, true), "1.0 kB");
        assert_eq!(format_size(12_345_678, true), "12.3 MB");
        assert_eq!(format_size(999_999_999, true), "1.0 GB");
    }

    #[test]
    fn counts_have_separators() {
        assert_eq!(format_count(0), "0");
        assert_eq!(format_count(999), "999");
        assert_eq!(format_count(1000), "1,000");
        assert_eq!(format_count(1_234_567), "1,234,567");
    }
}
