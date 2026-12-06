//! What every renderer draws from: the tree, the current folder, the color mode, and the
//! extension ranking (spec 10 §7).

use std::collections::HashMap;

use super::frame::Frame;
use super::palette::{OTHER, Rgb, item_color};
use super::text::{decode_name, format_size, sanitize_name, sanitize_str};
use crate::scan::backend::{Flags, Kind};
use crate::scan::tree::{NodeId, Tree};

/// What colors the map (`--color-by`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorMode {
    /// One color per top-level item.
    Top,
    /// One color per file extension.
    Ext,
}

/// The top-level index of a rest tile or "+N more" box.
pub const REST: u16 = u16::MAX - 1;
/// No item (unpainted pixels, outlines).
pub const NONE: u16 = u16::MAX;

/// What a pixel or cell of the map belongs to, for hover and clicks (spec 11 §4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hit {
    /// The top-level item's index in the current folder, or `REST` or `NONE`.
    pub top: u16,
    /// The deepest node drawn there.
    pub node: NodeId,
}

impl Hit {
    pub const NOTHING: Hit = Hit { top: NONE, node: 0 };
}

/// A drawn map: its cells, and what each pixel (shaded style: two per cell, upper then lower) or
/// cell (box style) belongs to, row by row, `hits_width` per row. The rest is what showing a
/// selection needs without laying the map out again (spec 11 §4, Behavior details).
#[derive(Clone)]
pub struct MapRender {
    pub frame: Frame,
    pub hits: Vec<Hit>,
    pub hits_width: usize,
    /// Shaded style: the pixel colors before dimming, as `hits`.
    pub pixels: Vec<Rgb>,
    /// Per cell: the top-level index of the label drawn there, or `NONE`.
    pub label_top: Vec<u16>,
    /// Box style: each top-level box's index and outline `(x0, y0, x1, y1)`.
    pub outlines: Vec<(u16, (usize, usize, usize, usize))>,
}

/// One extension's totals over the current folder's subtree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtStat {
    /// `.ext`, lowercased, or `(none)`.
    pub label: String,
    pub size: u64,
    pub files: u64,
}

/// The input of every renderer.
pub struct Scene<'a> {
    pub tree: &'a Tree,
    pub folder: NodeId,
    pub color: ColorMode,
    pub si: bool,
    /// Extensions ranked by total size, descending (filled in extension mode only).
    pub exts: Vec<ExtStat>,
    ext_colors: HashMap<String, Rgb>,
}

impl<'a> Scene<'a> {
    pub fn new(tree: &'a Tree, folder: NodeId, color: ColorMode, si: bool) -> Scene<'a> {
        let exts = if color == ColorMode::Ext {
            extension_stats(tree, folder)
        } else {
            Vec::new()
        };
        let ext_colors = exts
            .iter()
            .take(12)
            .enumerate()
            .map(|(i, e)| (e.label.clone(), item_color(i)))
            .collect();
        Scene {
            tree,
            folder,
            color,
            si,
            exts,
            ext_colors,
        }
    }

    pub fn size(&self, id: NodeId) -> u64 {
        self.tree.node(id).size(self.tree.size_mode())
    }

    /// The current folder's size, which percentages are of.
    pub fn total(&self) -> u64 {
        self.size(self.folder)
    }

    /// The children of `dir` in size order (descending, ties in tree order), with their sizes.
    pub fn children(&self, dir: NodeId) -> Vec<(NodeId, u64)> {
        sorted_children(self.tree, dir)
    }

    /// The name as shown: sanitized, with `/` after folders.
    pub fn display_name(&self, id: NodeId) -> String {
        let mut name = sanitize_name(self.tree.name(id));
        if self.tree.node(id).kind() == Kind::Dir {
            name.push('/');
        }
        name
    }

    pub fn format_size(&self, bytes: u64) -> String {
        format_size(bytes, self.si)
    }

    /// `size` as a whole percentage of the current folder.
    pub fn percent(&self, size: u64) -> u64 {
        let total = self.total();
        if total == 0 {
            return 0;
        }
        #[allow(
            clippy::cast_precision_loss,
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss
        )]
        let pct = (size as f64 / total as f64 * 100.0).round() as u64;
        pct
    }

    /// The color of a painted leaf in extension mode: its extension's color for files, `OTHER`
    /// for folders.
    pub fn ext_color(&self, id: NodeId) -> Rgb {
        if self.tree.node(id).kind() == Kind::Dir {
            return OTHER;
        }
        self.ext_colors
            .get(&extension_label(self.tree.name(id)))
            .copied()
            .unwrap_or(OTHER)
    }

    /// The extension's color for a ranked extension label.
    pub fn ext_label_color(&self, label: &str) -> Rgb {
        self.ext_colors.get(label).copied().unwrap_or(OTHER)
    }
}

/// The children of `dir` in size order (descending, ties in tree order), with their active sizes.
/// The tree sorts a folder only once it is complete; this order also holds while it grows.
pub fn sorted_children(tree: &Tree, dir: NodeId) -> Vec<(NodeId, u64)> {
    let mode = tree.size_mode();
    let mut kids: Vec<(NodeId, u64)> = tree
        .children(dir)
        .iter()
        .map(|&c| (c, tree.node(c).size(mode)))
        .collect();
    // Stable, so the tree's order (by name) breaks ties.
    kids.sort_by_key(|k| std::cmp::Reverse(k.1));
    kids
}

/// The path of `node` below `from` (one of its ancestors, or itself), sanitized: names joined by
/// the platform's separator, empty for `from` itself.
pub fn relative_path(tree: &Tree, from: NodeId, node: NodeId) -> String {
    let mut parts = Vec::new();
    let mut at = node;
    while at != from {
        parts.push(sanitize_name(tree.name(at)));
        match tree.node(at).parent() {
            Some(parent) => at = parent,
            None => break,
        }
    }
    parts.reverse();
    parts.join(std::path::MAIN_SEPARATOR_STR)
}

/// The path of a node for display: `root` (the scan root as given), then the names below it.
pub fn node_path(tree: &Tree, root: &str, node: NodeId) -> String {
    let below = relative_path(tree, Tree::ROOT, node);
    let root = root.trim_end_matches(std::path::MAIN_SEPARATOR);
    if below.is_empty() {
        if root.is_empty() {
            std::path::MAIN_SEPARATOR_STR.to_owned()
        } else {
            root.to_owned()
        }
    } else {
        format!("{root}{}{below}", std::path::MAIN_SEPARATOR)
    }
}

/// How a folder macOS privacy protection kept the scan out of is labeled (spec 08 §3, D-060).
pub const PRIVACY_BLOCKED: &str = "privacy blocked";

/// The names of a node's flags as the explorer's status line shows them (spec 11 §4): those of
/// spec 06, except that a privacy-blocked folder is `privacy blocked` rather than `unreadable`
/// and `privacy` (D-060).
pub fn flag_labels(flags: Flags) -> impl Iterator<Item = &'static str> {
    let privacy = flags.contains(Flags::PRIVACY);
    Flags::NAMED.iter().filter_map(move |&(flag, name)| {
        if !flags.contains(flag) || (privacy && flag == Flags::UNREADABLE) {
            None
        } else if flag == Flags::PRIVACY {
            Some(PRIVACY_BLOCKED)
        } else {
            Some(name)
        }
    })
}

/// The count column text of a list row (spec 10 §6): file counts for folders, or why a folder
/// has none.
pub fn count_text(tree: &Tree, id: NodeId) -> String {
    let node = tree.node(id);
    if node.kind() != Kind::Dir {
        return String::new();
    }
    let flags = node.flags();
    if flags.contains(Flags::PRIVACY) {
        return PRIVACY_BLOCKED.to_owned();
    }
    if flags.intersects(Flags::UNREADABLE) {
        return "unreadable".to_owned();
    }
    if flags.intersects(Flags::SKIPPED_MOUNT) {
        // A skipped mount point is shown with its reason (spec 06 §4).
        if let Some((_, reason)) = Flags::NAMED
            .iter()
            .find(|(flag, _)| Flags::SKIPPED_MOUNT.contains(*flag) && flags.contains(*flag))
        {
            return (*reason).to_owned();
        }
    }
    if flags.contains(Flags::SCANNING) {
        return "scanning…".to_owned();
    }
    files_text(u64::from(node.files()))
}

/// `"1 file"`, `"1,234 files"`.
pub fn files_text(n: u64) -> String {
    if n == 1 {
        "1 file".to_owned()
    } else {
        format!("{} files", super::text::format_count(n))
    }
}

/// The extension label of a stored name (spec 10 §7): `.` plus the text after the last dot,
/// lowercased; `(none)` for names without a dot, starting with their only dot, or ending with
/// one.
pub fn extension_label(name: &[u8]) -> String {
    let (text, _) = decode_name(name);
    match text.rfind('.') {
        Some(dot) if dot > 0 && dot + 1 < text.len() => {
            format!(".{}", sanitize_str(&text[dot + 1..].to_lowercase()))
        }
        _ => "(none)".to_owned(),
    }
}

/// Totals per extension over the subtree of `folder`, largest first (ties by label).
pub fn extension_stats(tree: &Tree, folder: NodeId) -> Vec<ExtStat> {
    let mode = tree.size_mode();
    let mut map: HashMap<String, (u64, u64)> = HashMap::new();
    let mut stack = vec![folder];
    while let Some(dir) = stack.pop() {
        for &child in tree.children(dir) {
            let node = tree.node(child);
            if node.kind() == Kind::Dir {
                stack.push(child);
            } else {
                let entry = map.entry(extension_label(tree.name(child))).or_default();
                entry.0 = entry.0.saturating_add(node.size(mode));
                entry.1 += 1;
            }
        }
    }
    let mut stats: Vec<ExtStat> = map
        .into_iter()
        .map(|(label, (size, files))| ExtStat { label, size, files })
        .collect();
    stats.sort_by(|a, b| b.size.cmp(&a.size).then_with(|| a.label.cmp(&b.label)));
    stats
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extensions() {
        assert_eq!(extension_label(b"photo.JPG"), ".jpg");
        assert_eq!(extension_label(b"archive.tar.zst"), ".zst");
        assert_eq!(extension_label(b".bashrc"), "(none)");
        assert_eq!(extension_label(b"README"), "(none)");
        assert_eq!(extension_label(b"trailing."), "(none)");
        assert_eq!(extension_label(b"..x"), ".x");
        assert_eq!(extension_label(b"bad.\x1b[1m"), ".?[1m");
    }

    #[test]
    fn file_counts() {
        assert_eq!(files_text(1), "1 file");
        assert_eq!(files_text(0), "0 files");
        assert_eq!(files_text(1234), "1,234 files");
    }
}
