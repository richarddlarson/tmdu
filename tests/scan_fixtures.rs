//! Scanner fixture tests (spec 18 §3): real folders built in a temporary directory, scanned, and
//! checked against expected names, kinds, sizes, counts, flags, and totals. They run on every CI
//! runner, so each one says what it can't check on a given platform.

use std::fs::{self, File};
use std::num::NonZeroUsize;
use std::path::Path;

use tmdu::corpus::{self, Corpus};
use tmdu::scan::backend::{Flags, Kind};
use tmdu::scan::tree::{NodeId, SizeMode, Tree};
use tmdu::scan::{BackendKind, ScanOptions, StartError, scan};

/// Scans with the default (fast) backend, after checking it against the portable oracle
/// (spec 18 §4): on one thread the trees must be identical; with all threads only which name of a
/// hard-linked file carries its size may differ.
fn scan_dir(path: &Path) -> Tree {
    scan_checked(path, true)
}

/// `scan_dir`, with the `du -sk` check only if `du` is true (`du` enters every mount).
fn scan_checked(path: &Path, du: bool) -> Tree {
    let with = |backend, threads| {
        let options = ScanOptions {
            backend,
            threads: NonZeroUsize::new(threads),
            ..ScanOptions::default()
        };
        scan(path, &options).expect("scan starts").0
    };
    let oracle = with(BackendKind::Portable, 1);
    let fast_one = with(BackendKind::Auto, 1);
    compare(&oracle, &fast_one, true);
    let fast = with(BackendKind::Auto, 8);
    compare(&oracle, &fast, false);
    if cfg!(unix) && du {
        // `du` counts hard links once and doesn't follow links, like tmdu (spec 18 §4).
        let out = std::process::Command::new("du")
            .arg("-sk")
            .arg(path)
            .output()
            .expect("du runs");
        let text = String::from_utf8_lossy(&out.stdout);
        let du: u64 = text
            .split_whitespace()
            .next()
            .and_then(|n| n.parse().ok())
            .expect("du prints a total");
        assert_eq!(
            fast.node(Tree::ROOT).disk().div_ceil(1024),
            du,
            "disk usage differs from du -sk"
        );
    }
    fast
}

/// Compares two trees node by node, children matched by name. `strict` also compares the sizes
/// of everything and the hard-link flags; otherwise only the root's sizes, and sizes of entries
/// that no hard link can have moved.
fn compare(a: &Tree, b: &Tree, strict: bool) {
    let mut mismatches = Vec::new();
    let root = (Tree::ROOT, Tree::ROOT, String::from("."));
    let mut stack = vec![root];
    while let Some((x, y, path)) = stack.pop() {
        let (nx, ny) = (a.node(x), b.node(y));
        let linked = nx.flags().contains(Flags::HARD_LINK) || ny.flags().contains(Flags::HARD_LINK);
        let mut fx = nx.flags();
        let mut fy = ny.flags();
        if !strict {
            fx.remove(Flags::HARD_LINK);
            fy.remove(Flags::HARD_LINK);
        }
        if nx.kind() != ny.kind() || fx != fy || (nx.files(), nx.dirs()) != (ny.files(), ny.dirs())
        {
            mismatches.push(format!("{path}: {nx:?} vs {ny:?}"));
        }
        let sizes_must_match = strict || x == Tree::ROOT || (nx.kind() != Kind::Dir && !linked);
        if sizes_must_match && (nx.disk(), nx.apparent()) != (ny.disk(), ny.apparent()) {
            mismatches.push(format!(
                "{path}: sizes {:?} vs {:?}",
                (nx.disk(), nx.apparent()),
                (ny.disk(), ny.apparent())
            ));
        }
        let mut kx: Vec<NodeId> = a.children(x).to_vec();
        let mut ky: Vec<NodeId> = b.children(y).to_vec();
        kx.sort_by(|&p, &q| a.name(p).cmp(a.name(q)));
        ky.sort_by(|&p, &q| b.name(p).cmp(b.name(q)));
        if kx.len() != ky.len() {
            mismatches.push(format!("{path}: {} vs {} children", kx.len(), ky.len()));
            continue;
        }
        for (&cx, &cy) in kx.iter().zip(&ky) {
            let name = String::from_utf8_lossy(a.name(cx)).into_owned();
            if a.name(cx) == b.name(cy) {
                stack.push((cx, cy, format!("{path}/{name}")));
            } else {
                mismatches.push(format!(
                    "{path}: child {name} vs {}",
                    String::from_utf8_lossy(b.name(cy))
                ));
            }
        }
        if strict {
            // Same sizes, so the same order: the sorted child lists must match too.
            let names = |t: &Tree, id| {
                t.children(id)
                    .iter()
                    .map(|&c| t.name(c).to_vec())
                    .collect::<Vec<_>>()
            };
            if names(a, x) != names(b, y) {
                mismatches.push(format!("{path}: children in a different order"));
            }
        }
    }
    assert!(
        mismatches.is_empty(),
        "the fast backend differs from the oracle (strict: {strict}):\n{}",
        mismatches
            .iter()
            .take(20)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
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

/// Paths far beyond Windows' 260-character `MAX_PATH`: the fast backend opens folders by their
/// extended-length paths (spec 09 §1).
#[cfg(windows)]
#[test]
fn windows_long_paths() {
    let tmp = tempfile::tempdir().unwrap();
    let mut path = tmp.path().to_path_buf();
    for level in 0..12 {
        path.push(format!("{level:02}-{}", "n".repeat(97)));
    }
    fs::create_dir_all(&path).unwrap();
    write_file(&path.join("deep.bin"), 5_000);
    assert!(path.as_os_str().len() > 1_200);
    let tree = scan_dir(tmp.path());
    let root = tree.node(Tree::ROOT);
    assert_eq!((root.files(), root.dirs()), (1, 12));
    assert_eq!(root.apparent(), 5_000 + directory_lengths(&tree));
}

/// The apparent sizes of every folder below the root (their own entries), which NTFS may report
/// as nonzero for an index.
#[cfg(windows)]
fn directory_lengths(tree: &Tree) -> u64 {
    let mut total = 0;
    let mut stack = tree.children(Tree::ROOT).to_vec();
    while let Some(id) = stack.pop() {
        let node = tree.node(id);
        if node.kind() == Kind::Dir {
            let below: u64 = tree
                .children(id)
                .iter()
                .map(|&c| tree.node(c).apparent())
                .sum();
            total += node.apparent() - below;
            stack.extend_from_slice(tree.children(id));
        }
    }
    total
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

/// The `realistic` benchmark corpus at 100,000 entries (spec 18 §4): the fast backend must agree
/// with the oracle and `du` on a tree shaped like a real home folder.
#[test]
fn the_realistic_corpus_matches_the_oracle() {
    let tmp = tempfile::tempdir().unwrap();
    let corpus = Corpus::parse("realistic-100k").unwrap();
    let plan = corpus.plan(corpus::DEFAULT_SEED);
    plan.create(tmp.path(), 8).unwrap();
    let tree = scan_dir(tmp.path());
    let stats = plan.stats();
    let root = tree.node(Tree::ROOT);
    assert_eq!(u64::from(root.files() + root.dirs()), stats.entries);
    assert_eq!(u64::from(root.dirs()), stats.dirs);
    check_invariants(&tree);
}

#[test]
#[should_panic(expected = "differs from the oracle")]
fn the_comparison_finds_differences() {
    use tmdu::scan::synthetic::{build, dir, file};
    let a = build("r", vec![dir("d", vec![file("x", 10)])], SizeMode::Disk);
    let b = build("r", vec![dir("d", vec![file("y", 10)])], SizeMode::Disk);
    compare(&a, &b, false);
}

/// Many folders, files, and hard links across folders: work for every worker, and hard links
/// whose first sighting depends on timing (spec 06 §3).
#[test]
fn a_wide_tree_on_many_threads() {
    let tmp = tempfile::tempdir().unwrap();
    for i in 0..60 {
        let d = tmp.path().join(format!("d{i:02}"));
        for j in 0..20 {
            let e = d.join(format!("e{j:02}"));
            fs::create_dir_all(&e).unwrap();
            for k in 0..5 {
                write_file(&e.join(format!("f{k}")), 100 * (i + j + k + 1));
            }
        }
    }
    write_file(&tmp.path().join("shared"), 50_000);
    #[cfg(unix)]
    for i in 0..60 {
        fs::hard_link(
            tmp.path().join("shared"),
            tmp.path().join(format!("d{i:02}/e00/link")),
        )
        .unwrap();
    }
    let tree = scan_dir(tmp.path());
    check_invariants(&tree);
    let root = tree.node(Tree::ROOT);
    assert_eq!(root.dirs(), 60 + 60 * 20);
    let links = if cfg!(unix) { 60 } else { 0 };
    assert_eq!(root.files(), 60 * 20 * 5 + 1 + links);
}

/// A chain 2,000 folders deep whose full path is far longer than `PATH_MAX`: the fast backend
/// opens long paths a piece at a time (spec 18 §3). Built and removed with relative operations.
#[cfg(target_os = "linux")]
#[test]
fn a_chain_2000_deep_with_a_very_long_path() {
    use rustix::fs::{Mode, OFlags, mkdirat, open, openat};
    let tmp = tempfile::tempdir().unwrap();
    let name = "deep-folder";
    let dir = OFlags::RDONLY | OFlags::DIRECTORY;
    let mut at = open(tmp.path(), dir, Mode::empty()).unwrap();
    for _ in 0..2000 {
        mkdirat(&at, name, Mode::from_raw_mode(0o755)).unwrap();
        at = openat(&at, name, dir, Mode::empty()).unwrap();
    }
    let leaf = openat(
        &at,
        "leaf",
        OFlags::WRONLY | OFlags::CREATE,
        Mode::from_raw_mode(0o644),
    )
    .unwrap();
    rustix::io::write(&leaf, b"x").unwrap();
    drop((leaf, at));

    let options = ScanOptions {
        threads: NonZeroUsize::new(4),
        ..ScanOptions::default()
    };
    let tree = scan(tmp.path(), &options).unwrap().0;
    check_invariants(&tree);
    let root = tree.node(Tree::ROOT);
    assert_eq!((root.files(), root.dirs()), (1, 2000));
    assert_eq!(tree.errors(), 0, "every level was listed");
    let mut at = Tree::ROOT;
    for _ in 0..2000 {
        at = tree.children(at)[0];
        assert!(!tree.node(at).flags().contains(Flags::UNREADABLE));
    }
    assert_eq!(tree.name(tree.children(at)[0]), b"leaf");
}

/// Cancelling stops the workers soon and still ends with `Finished`.
#[test]
fn cancelling_a_scan_finishes_it() {
    use std::time::{Duration, Instant};
    use tmdu::scan::{ScanEvent, start};
    let tmp = tempfile::tempdir().unwrap();
    for i in 0..300 {
        fs::create_dir_all(tmp.path().join(format!("a{i}/b/c"))).unwrap();
    }
    let options = ScanOptions {
        threads: NonZeroUsize::new(4),
        ..ScanOptions::default()
    };
    let (_tree, scan) = start(tmp.path(), &options).unwrap();
    scan.cancel();
    let began = Instant::now();
    loop {
        match scan.events().recv_timeout(Duration::from_secs(10)) {
            Ok(ScanEvent::Finished) => break,
            Ok(ScanEvent::Record(_)) => {}
            Err(err) => panic!("no Finished after cancelling: {err}"),
        }
    }
    assert!(began.elapsed() < Duration::from_secs(5));
}

/// The privileged mount fixtures (spec 18 §3), built by `.github/scripts/make-mounts.sh` in the
/// folder named by `TMDU_MOUNT_FIXTURE`: CI runs it under `sudo` on Linux, then this test with
/// `--ignored`. Locally: `unshare -rm` gives a namespace where the script can mount.
#[cfg(target_os = "linux")]
#[test]
#[ignore = "needs the mounts of .github/scripts/make-mounts.sh (TMDU_MOUNT_FIXTURE)"]
fn mount_classes() {
    let root = std::path::PathBuf::from(
        std::env::var_os("TMDU_MOUNT_FIXTURE").expect("TMDU_MOUNT_FIXTURE names the fixture"),
    );
    let flags = |tree: &Tree, name: &str| tree.node(find(tree, name)).flags();
    let files = |tree: &Tree, name: &str| tree.node(find(tree, name)).files();

    // Defaults: the tmpfs is entered, the overlay and proc are skipped and flagged.
    let tree = scan_checked(&root, false);
    assert_eq!(files(&tree, "tmpfs"), 1);
    assert!(flags(&tree, "overlay").contains(Flags::IMAGE));
    assert!(flags(&tree, "proc").contains(Flags::VIRTUAL));
    assert_eq!(files(&tree, "overlay") + files(&tree, "proc"), 0);
    assert_eq!(tree.mounts_skipped(), 2);

    for backend in [BackendKind::Auto, BackendKind::Portable] {
        // `-x`: the tmpfs is another filesystem.
        let options = ScanOptions {
            one_file_system: true,
            backend,
            ..ScanOptions::default()
        };
        let tree = scan(&root, &options).unwrap().0;
        assert!(flags(&tree, "tmpfs").contains(Flags::OTHER_FILESYSTEM));
        assert_eq!(files(&tree, "tmpfs"), 0);

        // `--all-mounts`: the overlay is entered; proc never is.
        let options = ScanOptions {
            all_mounts: true,
            backend,
            ..ScanOptions::default()
        };
        let tree = scan(&root, &options).unwrap().0;
        assert_eq!(files(&tree, "overlay"), 1);
        assert!(flags(&tree, "proc").contains(Flags::VIRTUAL));
    }
}
