//! The arena tree (spec 05 §3, D-013): nodes in one vector, names in one byte arena, children as
//! sorted slices of one index vector. The tree owner merges scan records into it.

use super::backend::{DirError, Flags, Kind, Record};

/// Index of a node. Node 0 is the scan root.
pub type NodeId = u32;

const NO_PARENT: NodeId = u32::MAX;
/// `pending` before a directory's own record has been merged.
const NOT_LISTED: u32 = u32::MAX;

/// Which size orders the tree and is shown (spec 06 §2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SizeMode {
    /// Space allocated on disk (the default).
    Disk,
    /// Length of the data (`--apparent`).
    Apparent,
}

#[derive(Debug, Clone)]
pub struct Node {
    parent: NodeId,
    kind: Kind,
    flags: Flags,
    disk: u64,
    apparent: u64,
    /// Files (every non-directory entry) and directories below this node, not counting itself.
    files: u32,
    dirs: u32,
    name_start: u32,
    name_len: u32,
    children_start: u32,
    children_len: u32,
    /// Subdirectories still being scanned, or `NOT_LISTED`.
    pending: u32,
}

impl Node {
    pub fn kind(&self) -> Kind {
        self.kind
    }
    pub fn flags(&self) -> Flags {
        self.flags
    }
    /// Disk usage of this entry and everything below it.
    pub fn disk(&self) -> u64 {
        self.disk
    }
    /// Apparent size of this entry and everything below it.
    pub fn apparent(&self) -> u64 {
        self.apparent
    }
    pub fn files(&self) -> u32 {
        self.files
    }
    pub fn dirs(&self) -> u32 {
        self.dirs
    }
    pub fn parent(&self) -> Option<NodeId> {
        (self.parent != NO_PARENT).then_some(self.parent)
    }
    pub fn size(&self, mode: SizeMode) -> u64 {
        match mode {
            SizeMode::Disk => self.disk,
            SizeMode::Apparent => self.apparent,
        }
    }
}

#[derive(Debug)]
pub struct Tree {
    nodes: Vec<Node>,
    names: Vec<u8>,
    children: Vec<NodeId>,
    /// Scan directory id → node.
    dir_nodes: Vec<NodeId>,
    mode: SizeMode,
    errors: u64,
    mounts_skipped: u64,
    privacy_blocked: u64,
}

impl Tree {
    /// A tree holding only the scan root: its name (raw, as stored) and its own sizes.
    pub fn new(root_name: &[u8], disk: u64, apparent: u64, mode: SizeMode) -> Tree {
        let mut tree = Tree {
            nodes: Vec::new(),
            names: Vec::new(),
            children: Vec::new(),
            dir_nodes: vec![0],
            mode,
            errors: 0,
            mounts_skipped: 0,
            privacy_blocked: 0,
        };
        let (name_start, name_len) = tree.add_name(root_name);
        tree.nodes.push(Node {
            parent: NO_PARENT,
            kind: Kind::Dir,
            flags: Flags::SCANNING,
            disk,
            apparent,
            files: 0,
            dirs: 0,
            name_start,
            name_len,
            children_start: 0,
            children_len: 0,
            pending: NOT_LISTED,
        });
        tree
    }

    pub const ROOT: NodeId = 0;

    pub fn node(&self, id: NodeId) -> &Node {
        &self.nodes[id as usize]
    }

    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    /// The stored (raw) name of a node.
    pub fn name(&self, id: NodeId) -> &[u8] {
        let node = self.node(id);
        let start = node.name_start as usize;
        &self.names[start..start + node.name_len as usize]
    }

    /// The children of a directory, sorted by the active size once the directory is complete.
    pub fn children(&self, id: NodeId) -> &[NodeId] {
        let node = self.node(id);
        let start = node.children_start as usize;
        &self.children[start..start + node.children_len as usize]
    }

    /// The node of a scan directory id (from a record), if its parent's record has been merged.
    pub fn dir_node(&self, dir: u32) -> Option<NodeId> {
        self.dir_nodes
            .get(dir as usize)
            .copied()
            .filter(|&n| n != NO_PARENT)
    }

    pub fn size_mode(&self) -> SizeMode {
        self.mode
    }

    /// True once every directory has been scanned.
    pub fn is_complete(&self) -> bool {
        !self.node(Self::ROOT).flags.contains(Flags::SCANNING)
    }

    /// Unreadable directories plus entries whose metadata could not be read (spec 06 §5).
    pub fn errors(&self) -> u64 {
        self.errors
    }

    pub fn mounts_skipped(&self) -> u64 {
        self.mounts_skipped
    }

    /// Folders macOS privacy protection kept the scan out of (spec 08 §3); they are also counted
    /// in `errors`.
    pub fn privacy_blocked(&self) -> u64 {
        self.privacy_blocked
    }

    /// Changes the active size and re-sorts every complete directory.
    pub fn set_size_mode(&mut self, mode: SizeMode) {
        if mode == self.mode {
            return;
        }
        self.mode = mode;
        for id in 0..self.nodes.len() {
            let node = &self.nodes[id];
            if node.kind == Kind::Dir && !node.flags.contains(Flags::SCANNING) {
                self.sort_children(id);
            }
        }
    }

    /// Merges one directory's record (spec 05 §3). The engine sends a directory's record before
    /// any of its subdirectories' records.
    /// How a directory's own size, as measured while listing it (D-056), changes its totals:
    /// what to add and what to take away, for disk and apparent sizes. Until its record is merged
    /// a node holds only the size its parent's listing gave, since a directory's record comes
    /// before its children's.
    fn own_change(&self, index: usize, own: Option<(u64, u64)>) -> ((u64, u64), (u64, u64)) {
        let Some((disk, apparent)) = own else {
            return ((0, 0), (0, 0));
        };
        let node = &self.nodes[index];
        (
            (
                disk.saturating_sub(node.disk),
                apparent.saturating_sub(node.apparent),
            ),
            (
                node.disk.saturating_sub(disk),
                node.apparent.saturating_sub(apparent),
            ),
        )
    }

    pub fn merge(&mut self, record: &Record) {
        let dir = self.dir_nodes[record.dir as usize];
        let dir_index = dir as usize;
        self.errors = self.errors.saturating_add(u64::from(record.skipped));
        if let Some(error) = record.error {
            self.nodes[dir_index].flags.insert(Flags::UNREADABLE);
            if error == DirError::Privacy {
                self.nodes[dir_index].flags.insert(Flags::PRIVACY);
                self.privacy_blocked += 1;
            }
            self.errors = self.errors.saturating_add(1);
        }

        let children_start = to_u32(self.children.len());
        let (mut disk, mut apparent, mut files, mut dirs, mut pending) =
            (0u64, 0u64, 0u32, 0u32, 0u32);
        for entry in &record.entries {
            let (name_start, name_len) = self.add_name(record.name(entry));
            let mut flags = entry.flags;
            if entry.child.is_some() {
                flags.insert(Flags::SCANNING);
            }
            if flags.intersects(Flags::SKIPPED_MOUNT) {
                self.mounts_skipped += 1;
            }
            let id = to_u32(self.nodes.len());
            self.nodes.push(Node {
                parent: dir,
                kind: entry.kind,
                flags,
                disk: entry.disk,
                apparent: entry.apparent,
                files: 0,
                dirs: 0,
                name_start,
                name_len,
                children_start: 0,
                children_len: 0,
                pending: if entry.child.is_some() { NOT_LISTED } else { 0 },
            });
            self.children.push(id);
            if let Some(child) = entry.child {
                let slot = child as usize;
                if self.dir_nodes.len() <= slot {
                    self.dir_nodes.resize(slot + 1, NO_PARENT);
                }
                self.dir_nodes[slot] = id;
                pending += 1;
            }
            disk = disk.saturating_add(entry.disk);
            apparent = apparent.saturating_add(entry.apparent);
            if entry.kind == Kind::Dir {
                dirs = dirs.saturating_add(1);
            } else {
                files = files.saturating_add(1);
            }
        }

        let (own_add, own_sub) = self.own_change(dir_index, record.own);
        let disk_change = disk.saturating_add(own_add.0);
        let apparent_change = apparent.saturating_add(own_add.1);

        let node = &mut self.nodes[dir_index];
        node.children_start = children_start;
        node.children_len = to_u32(record.entries.len());
        node.pending = pending;

        // Add this directory's entries to it and every ancestor.
        let mut at = dir;
        while at != NO_PARENT {
            let node = &mut self.nodes[at as usize];
            node.disk = node
                .disk
                .saturating_add(disk_change)
                .saturating_sub(own_sub.0);
            node.apparent = node
                .apparent
                .saturating_add(apparent_change)
                .saturating_sub(own_sub.1);
            node.files = node.files.saturating_add(files);
            node.dirs = node.dirs.saturating_add(dirs);
            at = node.parent;
        }

        // A directory is complete when its record is in and no subdirectory is pending; that may
        // complete its parent, and so on up.
        let mut at = dir;
        while self.nodes[at as usize].pending == 0 {
            self.nodes[at as usize].flags.remove(Flags::SCANNING);
            self.sort_children(at as usize);
            let parent = self.nodes[at as usize].parent;
            if parent == NO_PARENT {
                break;
            }
            let parent_node = &mut self.nodes[parent as usize];
            parent_node.pending = parent_node.pending.saturating_sub(1);
            at = parent;
        }
    }

    fn add_name(&mut self, name: &[u8]) -> (u32, u32) {
        let start = to_u32(self.names.len());
        self.names.extend_from_slice(name);
        (start, to_u32(name.len()))
    }

    /// Sorts a directory's children by the active size, descending, ties by name bytes, so output
    /// is deterministic (spec 05 §3).
    fn sort_children(&mut self, dir: usize) {
        let Tree {
            nodes,
            names,
            children,
            mode,
            ..
        } = self;
        let node = &nodes[dir];
        let start = node.children_start as usize;
        let slice = &mut children[start..start + node.children_len as usize];
        let name = |id: NodeId| {
            let n = &nodes[id as usize];
            &names[n.name_start as usize..(n.name_start + n.name_len) as usize]
        };
        slice.sort_unstable_by(|&a, &b| {
            let (na, nb) = (&nodes[a as usize], &nodes[b as usize]);
            nb.size(*mode)
                .cmp(&na.size(*mode))
                .then_with(|| name(a).cmp(name(b)))
        });
    }
}

/// Tree positions fit in `u32` (spec 05 §3); past that the scan is far beyond any real folder.
fn to_u32(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scan::backend::RecordEntry;

    fn record(dir: u32, entries: &[(&str, Kind, u64, Option<u32>)]) -> Record {
        let mut rec = Record {
            dir,
            ..Record::default()
        };
        for &(name, kind, size, child) in entries {
            let name_start = u32::try_from(rec.names.len()).unwrap();
            rec.names.extend_from_slice(name.as_bytes());
            rec.entries.push(RecordEntry {
                name_start,
                name_len: u32::try_from(name.len()).unwrap(),
                kind,
                flags: Flags::NONE,
                disk: size,
                apparent: size / 2,
                child,
            });
        }
        rec
    }

    #[test]
    fn totals_completion_and_order() {
        let mut tree = Tree::new(b"root", 10, 5, SizeMode::Disk);
        tree.merge(&record(
            0,
            &[
                ("b.txt", Kind::File, 100, None),
                ("sub", Kind::Dir, 10, Some(1)),
                ("a.txt", Kind::File, 100, None),
            ],
        ));
        assert!(!tree.is_complete());
        assert_eq!(tree.node(Tree::ROOT).disk(), 220);
        tree.merge(&record(1, &[("big", Kind::File, 1000, None)]));
        assert!(tree.is_complete());

        let root = tree.node(Tree::ROOT);
        assert_eq!(
            (root.disk(), root.apparent()),
            (1220, 5 + 50 + 5 + 50 + 500)
        );
        assert_eq!((root.files(), root.dirs()), (3, 1));
        let names: Vec<&[u8]> = tree
            .children(Tree::ROOT)
            .iter()
            .map(|&c| tree.name(c))
            .collect();
        assert_eq!(names, [b"sub".as_slice(), b"a.txt", b"b.txt"]);
    }

    /// A directory's own size measured while listing it replaces the one its parent's listing
    /// gave, in it and every ancestor, up or down (D-056).
    #[test]
    fn own_size_replaces_the_listed_one() {
        let mut tree = Tree::new(b"root", 10, 5, SizeMode::Disk);
        tree.merge(&record(
            0,
            &[
                ("up", Kind::Dir, 0, Some(1)),
                ("down", Kind::Dir, 40, Some(2)),
            ],
        ));
        assert_eq!(tree.node(Tree::ROOT).disk(), 50);
        let mut up = record(1, &[("f", Kind::File, 100, None)]);
        up.own = Some((4096, 0));
        tree.merge(&up);
        let mut down = record(2, &[]);
        down.own = Some((8, 2));
        tree.merge(&down);
        assert!(tree.is_complete());
        let root = tree.node(Tree::ROOT);
        assert_eq!(
            (root.disk(), root.apparent()),
            (10 + 4096 + 100 + 8, 5 + 50 + 2)
        );
        let up_node = tree.node(tree.children(Tree::ROOT)[0]);
        assert_eq!((up_node.disk(), up_node.apparent()), (4196, 50));
    }

    #[test]
    fn size_mode_resorts() {
        let mut tree = Tree::new(b"r", 0, 0, SizeMode::Disk);
        let mut rec = record(
            0,
            &[("x", Kind::File, 10, None), ("y", Kind::File, 20, None)],
        );
        rec.entries[0].apparent = 1000;
        tree.merge(&rec);
        assert_eq!(tree.name(tree.children(Tree::ROOT)[0]), b"y");
        tree.set_size_mode(SizeMode::Apparent);
        assert_eq!(tree.name(tree.children(Tree::ROOT)[0]), b"x");
    }

    #[test]
    fn unreadable_directory_is_flagged_and_counted() {
        let mut tree = Tree::new(b"r", 0, 0, SizeMode::Disk);
        tree.merge(&record(0, &[("locked", Kind::Dir, 4096, Some(1))]));
        let mut locked = record(1, &[]);
        locked.error = Some(DirError::PermissionDenied);
        tree.merge(&locked);
        assert!(tree.is_complete());
        let child = tree.children(Tree::ROOT)[0];
        assert!(tree.node(child).flags().contains(Flags::UNREADABLE));
        assert_eq!(tree.errors(), 1);
        assert_eq!(tree.node(Tree::ROOT).disk(), 4096);
        assert_eq!(tree.privacy_blocked(), 0);
    }

    #[test]
    fn privacy_blocked_directory_is_flagged_and_counted() {
        let mut tree = Tree::new(b"r", 0, 0, SizeMode::Disk);
        tree.merge(&record(0, &[("Mail", Kind::Dir, 4096, Some(1))]));
        let mut mail = record(1, &[]);
        mail.error = Some(DirError::Privacy);
        tree.merge(&mail);
        let child = tree.children(Tree::ROOT)[0];
        assert!(
            tree.node(child)
                .flags()
                .contains(Flags::UNREADABLE | Flags::PRIVACY)
        );
        assert_eq!((tree.errors(), tree.privacy_blocked()), (1, 1));
    }
}
