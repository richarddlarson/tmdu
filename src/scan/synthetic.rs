//! Trees built in memory, without a filesystem: for rendering tests and benchmarks (spec 18 §5).

use std::collections::VecDeque;

use super::backend::{Flags, Kind, Record, RecordEntry};
use super::tree::{SizeMode, Tree};

/// One entry of a synthetic tree.
#[derive(Debug, Clone)]
pub enum Item {
    File {
        name: String,
        disk: u64,
        apparent: u64,
        flags: Flags,
    },
    Dir {
        name: String,
        items: Vec<Item>,
        flags: Flags,
    },
}

/// A file of `size` bytes: its disk usage is the size rounded up to 4 KiB blocks.
pub fn file(name: &str, size: u64) -> Item {
    Item::File {
        name: name.to_owned(),
        disk: size.div_ceil(4096) * 4096,
        apparent: size,
        flags: Flags::NONE,
    }
}

/// A folder.
pub fn dir(name: &str, items: Vec<Item>) -> Item {
    Item::Dir {
        name: name.to_owned(),
        items,
        flags: Flags::NONE,
    }
}

/// A folder with flags (for example `Flags::UNREADABLE`).
pub fn flagged_dir(name: &str, items: Vec<Item>, flags: Flags) -> Item {
    Item::Dir {
        name: name.to_owned(),
        items,
        flags,
    }
}

/// Builds a complete tree whose root is named `root` and holds `items`. Folders take 4 KiB on disk
/// and 4,096 bytes of apparent size, as on most Unix filesystems.
pub fn build(root: &str, items: Vec<Item>, mode: SizeMode) -> Tree {
    build_partial(root, items, mode, usize::MAX)
}

/// Builds the tree as a scan would have it after its first `records` directory records: a tree
/// still being scanned, for testing the explorer's progressive display.
pub fn build_partial(root: &str, items: Vec<Item>, mode: SizeMode, records: usize) -> Tree {
    let mut tree = Tree::new(root.as_bytes(), DIR_SIZE, DIR_SIZE, mode);
    for record in self::records(items).iter().take(records) {
        tree.merge(record);
    }
    tree
}

/// Folders take 4 KiB on disk and 4,096 bytes of apparent size.
const DIR_SIZE: u64 = 4096;

/// The records a scan of `items` would send, parents before children.
fn records(items: Vec<Item>) -> Vec<Record> {
    let mut out = Vec::new();
    let mut next_id = 1u32;
    // Records in breadth-first order, so a parent's record is merged before its children's.
    let mut queue: VecDeque<(u32, Vec<Item>, Flags)> = VecDeque::from([(0, items, Flags::NONE)]);
    while let Some((id, items, flags)) = queue.pop_front() {
        let mut record = Record {
            dir: id,
            ..Record::default()
        };
        if flags.contains(Flags::PRIVACY) {
            record.error = Some(super::backend::DirError::Privacy);
        } else if flags.contains(Flags::UNREADABLE) {
            record.error = Some(super::backend::DirError::PermissionDenied);
        }
        for item in items {
            let start = u32::try_from(record.names.len()).unwrap_or(u32::MAX);
            let (name, kind, disk, apparent, flags, child) = match item {
                Item::File {
                    name,
                    disk,
                    apparent,
                    flags,
                } => (name, Kind::File, disk, apparent, flags, None),
                Item::Dir { name, items, flags } => {
                    let child = next_id;
                    next_id += 1;
                    let entry_flags = if flags.contains(Flags::UNREADABLE) {
                        Flags::NONE
                    } else {
                        flags
                    };
                    queue.push_back((child, items, flags));
                    (
                        name,
                        Kind::Dir,
                        DIR_SIZE,
                        DIR_SIZE,
                        entry_flags,
                        Some(child),
                    )
                }
            };
            record.names.extend_from_slice(name.as_bytes());
            record.entries.push(RecordEntry {
                name_start: start,
                name_len: u32::try_from(name.len()).unwrap_or(u32::MAX),
                kind,
                flags,
                disk,
                apparent,
                child,
            });
        }
        out.push(record);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_a_complete_tree() {
        let tree = build(
            "home",
            vec![
                dir("Videos", vec![file("a.mp4", 10_000), file("b.mp4", 5000)]),
                file("notes.md", 100),
            ],
            SizeMode::Disk,
        );
        assert!(tree.is_complete());
        let root = tree.node(Tree::ROOT);
        assert_eq!(root.disk(), 4096 + 4096 + 12_288 + 8192 + 4096);
        assert_eq!((root.files(), root.dirs()), (3, 1));
    }
}
