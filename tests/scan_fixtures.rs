//! Scanner fixture tests (spec 18 §3): real folders built in a temporary directory, scanned, and
//! checked against expected names, kinds, sizes, counts, flags, and totals. They run on every CI
//! runner, so each one says what it can't check on a given platform.

use std::fs::{self, File};
use std::path::Path;

use tmdu::scan::backend::{Flags, Kind};
use tmdu::scan::tree::{NodeId, SizeMode, Tree};
use tmdu::scan::{ScanOptions, StartError, scan};

fn scan_dir(path: &Path) -> Tree {
    scan(path, &ScanOptions::default()).expect("scan starts").0
}

/// Finds a node by its path below the root, as `/`-separated stored names.
fn find(tree: &Tree, path: &str) -> NodeId {
    let mut at = Tree::ROOT;
    for part in path.split('/') {
        at = *tree
            .children(at)
            .iter()
            .find(|&&c| tree.name(c) == part.as_bytes())
            .unwrap_or_else(|| panic!("no {part} in {path}"));
    }
    at
}

fn write_file(path: &Path, len: usize) {
    fs::write(path, vec![b'x'; len]).unwrap();
}

/// Checks the invariants every complete tree must keep: each directory's sizes and counts are its
/// own entry plus its children, and children are sorted by size, then name.
fn check_invariants(tree: &Tree) {
    assert!(tree.is_complete());
    let mut stack = vec![Tree::ROOT];
    while let Some(id) = stack.pop() {
        let node = tree.node(id);
        if node.kind() != Kind::Dir {
            continue;
        }
        let children = tree.children(id);
        let (mut files, mut dirs) = (0u32, 0u32);
        let (mut disk, mut apparent) = (0u64, 0u64);
        for &c in children {
            let child = tree.node(c);
            disk += child.disk();
            apparent += child.apparent();
            if child.kind() == Kind::Dir {
                dirs += 1 + child.dirs();
                files += child.files();
            } else {
                files += 1;
            }
            stack.push(c);
        }
        assert_eq!((node.files(), node.dirs()), (files, dirs));
        assert!(node.disk() >= disk && node.apparent() >= apparent);
        for pair in children.windows(2) {
            let (a, b) = (tree.node(pair[0]), tree.node(pair[1]));
            let order = b
                .disk()
                .cmp(&a.disk())
                .then_with(|| tree.name(pair[0]).cmp(tree.name(pair[1])));
            assert_ne!(order, std::cmp::Ordering::Greater, "children out of order");
        }
    }
}

#[test]
fn nested_and_empty_folders() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    fs::create_dir_all(root.join("a/b/c")).unwrap();
    fs::create_dir(root.join("empty")).unwrap();
    write_file(&root.join("a/one.bin"), 1000);
    write_file(&root.join("a/b/c/two.bin"), 3000);
    File::create(root.join("zero")).unwrap();

    let tree = scan_dir(root);
    check_invariants(&tree);
    let top = tree.node(Tree::ROOT);
    assert_eq!((top.files(), top.dirs()), (3, 4));
    assert_eq!(tree.node(find(&tree, "a/b/c/two.bin")).apparent(), 3000);
    assert_eq!(tree.node(find(&tree, "a/one.bin")).kind(), Kind::File);
    let empty = tree.node(find(&tree, "empty"));
    assert_eq!(
        (empty.kind(), empty.files(), empty.dirs()),
        (Kind::Dir, 0, 0)
    );
    assert_eq!(tree.node(find(&tree, "zero")).apparent(), 0);
    if cfg!(unix) {
        assert_eq!(tree.node(find(&tree, "zero")).disk(), 0);
    }
    // The folder with the most data comes first.
    assert_eq!(tree.name(tree.children(Tree::ROOT)[0]), b"a");
    assert_eq!(tree.errors(), 0);
}

#[test]
fn apparent_mode_orders_by_length() {
    let tmp = tempfile::tempdir().unwrap();
    write_file(&tmp.path().join("small"), 10);
    write_file(&tmp.path().join("large"), 50_000);
    let options = ScanOptions {
        size_mode: SizeMode::Apparent,
        ..ScanOptions::default()
    };
    let (tree, _) = scan(tmp.path(), &options).unwrap();
    assert_eq!(tree.size_mode(), SizeMode::Apparent);
    assert_eq!(tree.name(tree.children(Tree::ROOT)[0]), b"large");
    assert!(tree.node(Tree::ROOT).apparent() >= 50_010);
}

#[cfg(unix)]
#[test]
fn sparse_file_uses_less_disk_than_its_length() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("sparse");
    File::create(&path).unwrap().set_len(1 << 30).unwrap();
    let tree = scan_dir(tmp.path());
    let node = tree.node(find(&tree, "sparse"));
    assert_eq!(node.apparent(), 1 << 30);
    assert!(
        node.disk() < 1 << 20,
        "a 1 GiB hole should allocate almost nothing"
    );
}

#[test]
fn hard_links_count_once() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    fs::create_dir(root.join("one")).unwrap();
    fs::create_dir(root.join("two")).unwrap();
    write_file(&root.join("one/data"), 40_000);
    fs::hard_link(root.join("one/data"), root.join("one/again")).unwrap();
    fs::hard_link(root.join("one/data"), root.join("two/elsewhere")).unwrap();

    let tree = scan_dir(root);
    check_invariants(&tree);
    let names = ["one/data", "one/again", "two/elsewhere"];
    let sized: Vec<_> = names
        .iter()
        .map(|n| tree.node(find(&tree, n)))
        .filter(|n| n.apparent() == 40_000)
        .collect();
    assert_eq!(sized.len(), 1, "exactly one name carries the size");
    let links = names
        .iter()
        .map(|n| tree.node(find(&tree, n)))
        .filter(|n| n.flags().contains(Flags::HARD_LINK) && n.disk() == 0 && n.apparent() == 0)
        .count();
    assert_eq!(links, 2);
    assert_eq!(
        tree.node(Tree::ROOT).files(),
        3,
        "every name is still listed"
    );
}

#[cfg(unix)]
#[test]
fn symlinks_are_listed_not_followed() {
    use std::os::unix::fs::symlink;
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    fs::create_dir(root.join("real")).unwrap();
    write_file(&root.join("real/big"), 100_000);
    symlink(root.join("real"), root.join("to-dir")).unwrap();
    symlink(root.join("real/big"), root.join("to-file")).unwrap();
    symlink("loop", root.join("loop")).unwrap();

    let tree = scan_dir(root);
    check_invariants(&tree);
    for name in ["to-dir", "to-file", "loop"] {
        let node = tree.node(find(&tree, name));
        assert_eq!(node.kind(), Kind::Symlink);
        assert!(node.apparent() < 1000, "{name} has the link's own size");
    }
    assert_eq!(tree.node(Tree::ROOT).dirs(), 1);
}

#[cfg(windows)]
#[test]
fn windows_directory_links_are_not_followed() {
    use std::os::windows::fs::symlink_dir;
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    fs::create_dir(root.join("real")).unwrap();
    write_file(&root.join("real/big"), 100_000);
    // Creating symbolic links needs Developer Mode or elevation; skip where it isn't allowed.
    if symlink_dir(root.join("real"), root.join("to-dir")).is_err() {
        eprintln!("skipped: this runner can't create directory symlinks");
        return;
    }
    let tree = scan_dir(root);
    let node = tree.node(find(&tree, "to-dir"));
    assert_eq!(node.kind(), Kind::Symlink);
    assert_eq!(tree.node(Tree::ROOT).dirs(), 1);
}

#[test]
fn starting_path_errors() {
    let tmp = tempfile::tempdir().unwrap();
    let file = tmp.path().join("file");
    write_file(&file, 1);
    assert!(matches!(
        scan(&file, &ScanOptions::default()),
        Err(StartError::NotADirectory(_))
    ));
    assert!(matches!(
        scan(&tmp.path().join("missing"), &ScanOptions::default()),
        Err(StartError::Unreadable(..))
    ));
}

#[cfg(unix)]
#[test]
fn unreadable_folder_is_flagged() {
    use std::os::unix::fs::PermissionsExt;
    let tmp = tempfile::tempdir().unwrap();
    let locked = tmp.path().join("locked");
    fs::create_dir(&locked).unwrap();
    write_file(&locked.join("secret"), 10);
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o000)).unwrap();
    let readable_anyway = fs::read_dir(&locked).is_ok(); // running as root
    let tree = scan_dir(tmp.path());
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o755)).unwrap();
    if readable_anyway {
        eprintln!("skipped: permissions don't apply to this user");
        return;
    }
    let node = tree.node(find(&tree, "locked"));
    assert!(node.flags().contains(Flags::UNREADABLE));
    assert_eq!(tree.children(find(&tree, "locked")).len(), 0);
    assert_eq!(tree.errors(), 1);
    assert!(tree.is_complete());
}

#[test]
fn unicode_names() {
    let tmp = tempfile::tempdir().unwrap();
    let names = ["写真", "émoji 📷", "e\u{301}combining", "Ελληνικά"];
    for name in names {
        write_file(&tmp.path().join(name), 10);
    }
    let tree = scan_dir(tmp.path());
    for name in names {
        // NTFS, ext4, and APFS keep names as given (HFS+ would decompose them; CI doesn't use it).
        let found = tree
            .children(Tree::ROOT)
            .iter()
            .any(|&c| tree.name(c) == name.as_bytes());
        assert!(found, "{name}");
    }
    assert_eq!(tree.node(Tree::ROOT).files(), 4);
}

#[cfg(unix)]
#[test]
fn control_characters_and_invalid_names() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;
    let tmp = tempfile::tempdir().unwrap();
    write_file(&tmp.path().join("bell\u{7}\u{1b}[31m"), 1);
    let invalid = OsStr::from_bytes(b"bad\xff\xfename");
    // APFS rejects names that are not UTF-8; Linux filesystems accept any bytes.
    let invalid_ok = fs::write(tmp.path().join(invalid), b"x").is_ok();

    let tree = scan_dir(tmp.path());
    let id = find(&tree, "bell\u{7}\u{1b}[31m");
    assert_eq!(
        tmdu::render::text::sanitize_name(tree.name(id)),
        "bell??[31m"
    );
    if invalid_ok {
        let id = *tree
            .children(Tree::ROOT)
            .iter()
            .find(|&&c| tree.name(c) == b"bad\xff\xfename")
            .expect("invalid name kept byte for byte");
        assert_eq!(
            tmdu::render::text::sanitize_name(tree.name(id)),
            "bad??name"
        );
    }
}

#[cfg(windows)]
#[test]
fn unpaired_surrogate_names() {
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStringExt;
    let tmp = tempfile::tempdir().unwrap();
    let name = OsString::from_wide(&[0x61, 0xD800, 0x62]);
    fs::write(tmp.path().join(&name), b"x").unwrap();
    let tree = scan_dir(tmp.path());
    let id = tree.children(Tree::ROOT)[0];
    assert_eq!(tree.name(id), b"a\xed\xa0\x80b");
    assert_eq!(tmdu::render::text::sanitize_name(tree.name(id)), "a?b");
    assert_eq!(
        tmdu::scan::names::raw_units(tree.name(id)),
        [0x61, 0xD800, 0x62]
    );
}

#[test]
fn a_folder_with_100000_entries() {
    let tmp = tempfile::tempdir().unwrap();
    let big = tmp.path().join("big");
    fs::create_dir(&big).unwrap();
    for i in 0..100_000 {
        File::create(big.join(format!("f{i:06}"))).unwrap();
    }
    let tree = scan_dir(tmp.path());
    let node = find(&tree, "big");
    assert_eq!(tree.children(node).len(), 100_000);
    assert_eq!(tree.node(Tree::ROOT).files(), 100_000);
    // Equal sizes sort by name.
    assert_eq!(tree.name(tree.children(node)[0]), b"f000000");
    assert_eq!(tree.name(tree.children(node)[99_999]), b"f099999");
}
