//! JSON output (spec 11 §6): a small streaming writer, no `serde`. The tree is written without
//! recursion, so a very deep folder chain can't overflow the stack.

use std::io::{self, Write};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::render::text::{decode_name, is_unsafe_char};
use crate::scan::Summary;
use crate::scan::backend::Kind;
use crate::scan::names;
use crate::scan::tree::{NodeId, Tree};

/// Writes the whole scan as one JSON object on one line. `max_depth` (`--json-depth`) leaves out
/// the children of nodes at that depth and below; their totals are kept.
pub fn write(
    out: &mut impl Write,
    tree: &Tree,
    summary: &Summary,
    max_depth: Option<u32>,
) -> io::Result<()> {
    let root = tree.node(Tree::ROOT);
    out.write_all(b"{\"tmdu\":")?;
    write_str(out, env!("CARGO_PKG_VERSION"))?;
    out.write_all(b",\"root\":")?;
    write_str(
        out,
        &decode_name(&names::to_stored(summary.root.as_os_str())).0,
    )?;
    out.write_all(b",\"started\":")?;
    write_str(out, &rfc3339(summary.started))?;
    write!(
        out,
        ",\"duration_ms\":{},\"backend\":",
        summary.elapsed.as_millis()
    )?;
    write_str(out, summary.backend)?;
    write!(
        out,
        ",\"totals\":{{\"entries\":{},\"files\":{},\"dirs\":{},\"errors\":{},\"mounts_skipped\":{}}}",
        u64::from(root.files()) + u64::from(root.dirs()),
        root.files(),
        root.dirs(),
        tree.errors(),
        tree.mounts_skipped()
    )?;
    out.write_all(b",\"tree\":")?;

    let within = |depth: u32| max_depth.is_none_or(|max| depth < max);
    // Each open directory: (node, next child to write, depth).
    let mut open: Vec<(NodeId, usize, u32)> = Vec::new();
    write_node_head(out, tree, Tree::ROOT)?;
    if within(0) {
        out.write_all(b",\"children\":[")?;
        open.push((Tree::ROOT, 0, 0));
    } else {
        out.write_all(b"}")?;
    }
    while let Some(top) = open.last_mut() {
        let (dir, next, depth) = *top;
        let children = tree.children(dir);
        if next == children.len() {
            out.write_all(b"]}")?;
            open.pop();
            continue;
        }
        top.1 += 1;
        if next > 0 {
            out.write_all(b",")?;
        }
        let child = children[next];
        write_node_head(out, tree, child)?;
        if tree.node(child).kind() == Kind::Dir && within(depth + 1) {
            out.write_all(b",\"children\":[")?;
            open.push((child, 0, depth + 1));
        } else {
            out.write_all(b"}")?;
        }
    }
    out.write_all(b"}\n")
}

/// Writes `{"name":…,"kind":…,…` for one node, without the closing brace.
fn write_node_head(out: &mut impl Write, tree: &Tree, id: NodeId) -> io::Result<()> {
    let node = tree.node(id);
    let raw = tree.name(id);
    let (name, lossy) = decode_name(raw);
    out.write_all(b"{\"name\":")?;
    write_str(out, &name)?;
    if lossy {
        out.write_all(b",\"name_raw\":[")?;
        for (i, unit) in names::raw_units(raw).into_iter().enumerate() {
            if i > 0 {
                out.write_all(b",")?;
            }
            write!(out, "{unit}")?;
        }
        out.write_all(b"]")?;
    }
    out.write_all(b",\"kind\":")?;
    write_str(out, node.kind().as_str())?;
    write!(
        out,
        ",\"disk\":{},\"apparent\":{}",
        node.disk(),
        node.apparent()
    )?;
    if node.kind() == Kind::Dir {
        write!(out, ",\"files\":{},\"dirs\":{}", node.files(), node.dirs())?;
    }
    let mut flags = node.flags().names().peekable();
    if flags.peek().is_some() {
        out.write_all(b",\"flags\":[")?;
        for (i, flag) in flags.enumerate() {
            if i > 0 {
                out.write_all(b",")?;
            }
            write_str(out, flag)?;
        }
        out.write_all(b"]")?;
    }
    Ok(())
}

/// Writes a JSON string. Besides what JSON requires, characters that are unsafe in a terminal
/// (DEL, C1 controls, bidirectional controls) are escaped too, so the output is safe to `cat`.
fn write_str(out: &mut impl Write, text: &str) -> io::Result<()> {
    out.write_all(b"\"")?;
    let mut plain_from = 0;
    for (at, c) in text.char_indices() {
        let escape: Option<&[u8]> = match c {
            '"' => Some(b"\\\""),
            '\\' => Some(b"\\\\"),
            '\n' => Some(b"\\n"),
            '\r' => Some(b"\\r"),
            '\t' => Some(b"\\t"),
            _ => None,
        };
        if escape.is_none() && !is_unsafe_char(c) {
            continue;
        }
        out.write_all(&text.as_bytes()[plain_from..at])?;
        if let Some(bytes) = escape {
            out.write_all(bytes)?;
        } else {
            let mut units = [0u16; 2];
            for unit in c.encode_utf16(&mut units) {
                write!(out, "\\u{unit:04x}")?;
            }
        }
        plain_from = at + c.len_utf8();
    }
    out.write_all(&text.as_bytes()[plain_from..])?;
    out.write_all(b"\"")
}

/// Formats a time as UTC in RFC 3339 to the second, without a date library (spec 11 §6).
pub fn rfc3339(time: SystemTime) -> String {
    let secs = time
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(i64::MAX));
    let (days, day_secs) = (secs.div_euclid(86_400), secs.rem_euclid(86_400));
    // Civil date from days since 1970-01-01 (Howard Hinnant's algorithm).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        day_secs / 3600,
        day_secs % 3600 / 60,
        day_secs % 60
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn string(text: &str) -> String {
        let mut out = Vec::new();
        write_str(&mut out, text).unwrap();
        String::from_utf8(out).unwrap()
    }

    #[test]
    fn strings_are_escaped() {
        assert_eq!(string("plain 写真"), "\"plain 写真\"");
        assert_eq!(string("a\"b\\c"), "\"a\\\"b\\\\c\"");
        assert_eq!(string("line\nnext\ttab"), "\"line\\nnext\\ttab\"");
        assert_eq!(string("\u{1b}[31m"), "\"\\u001b[31m\"");
        assert_eq!(
            string("x\u{7f}\u{9b}\u{202e}"),
            "\"x\\u007f\\u009b\\u202e\""
        );
    }

    #[test]
    #[allow(clippy::duration_suboptimal_units)] // Epoch seconds, as `date +%s` prints them.
    fn timestamps() {
        assert_eq!(rfc3339(UNIX_EPOCH), "1970-01-01T00:00:00Z");
        let t = UNIX_EPOCH + Duration::from_secs(1_796_379_300);
        assert_eq!(rfc3339(t), "2026-12-04T10:15:00Z");
        let leap = UNIX_EPOCH + Duration::from_secs(951_782_400);
        assert_eq!(rfc3339(leap), "2000-02-29T00:00:00Z");
    }
}
