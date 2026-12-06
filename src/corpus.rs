//! Benchmark corpora (spec 13 §3): folders of a fixed shape, generated from a seed, so every
//! machine scans the same tree. Used by `cargo xtask corpus`, `cargo xtask bench`, and the
//! oracle-equivalence tests (spec 18 §4); the tmdu binary never calls it.
//!
//! A corpus is first planned in memory (`Corpus::plan`), then created on disk (`Plan::create`).
//! The plan uses integer arithmetic only, so the same seed gives the same tree on every platform.

use std::fmt;
use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};
use std::thread;

/// The seed used unless another is given (the bytes of "tmdu").
pub const DEFAULT_SEED: u64 = 0x746d_6475;

/// The shapes of spec 13 §3.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shape {
    /// Folder depths, fan-out, names, and sizes like a developer's home folder.
    Realistic,
    /// One folder holding every file.
    Flat,
    /// A chain of folders, one inside the other, with one file at the bottom.
    Deep,
    /// Files with 2 to 5 hard links each, spread over 100 folders.
    Hardlinks,
}

/// A named corpus: a shape and a size, written `realistic-1m`, `flat-200k`, `deep-5k`,
/// `hardlinks-50k`. The size counts entries below the root, except for `hardlinks`, where it
/// counts files (each has several names).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Corpus {
    pub shape: Shape,
    pub size: u32,
}

impl Corpus {
    /// Parses a name such as `realistic-1m` or `flat-200000`.
    pub fn parse(name: &str) -> Option<Corpus> {
        let (shape, size) = name.rsplit_once('-')?;
        let shape = match shape {
            "realistic" => Shape::Realistic,
            "flat" => Shape::Flat,
            "deep" => Shape::Deep,
            "hardlinks" => Shape::Hardlinks,
            _ => return None,
        };
        let (digits, scale) = match size.as_bytes().last()? {
            b'k' => (&size[..size.len() - 1], 1_000),
            b'm' => (&size[..size.len() - 1], 1_000_000),
            _ => (size, 1),
        };
        let size = digits.parse::<u32>().ok()?.checked_mul(scale)?;
        (size > 0).then_some(Corpus { shape, size })
    }

    /// Plans the corpus from a seed.
    pub fn plan(&self, seed: u64) -> Plan {
        let mut planner = Planner {
            rng: Rng(seed),
            plan: Plan::default(),
        };
        match self.shape {
            Shape::Realistic => planner.realistic(self.size),
            Shape::Flat => planner.flat(self.size),
            Shape::Deep => planner.deep(self.size),
            Shape::Hardlinks => planner.hardlinks(self.size),
        }
        planner.plan
    }
}

impl fmt::Display for Corpus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let shape = match self.shape {
            Shape::Realistic => "realistic",
            Shape::Flat => "flat",
            Shape::Deep => "deep",
            Shape::Hardlinks => "hardlinks",
        };
        match self.size {
            n if n % 1_000_000 == 0 => write!(f, "{shape}-{}m", n / 1_000_000),
            n if n % 1_000 == 0 => write!(f, "{shape}-{}k", n / 1_000),
            n => write!(f, "{shape}-{n}"),
        }
    }
}

/// The parent of entries directly in the corpus root.
pub const ROOT: u32 = u32::MAX;

/// What one planned entry is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum What {
    Dir,
    /// A regular file of this apparent size.
    File(u64),
    /// A symbolic link to a name that doesn't exist (an empty file on Windows, where making links
    /// needs a privilege).
    Symlink,
    /// Another name for the file planned at this index.
    HardLink(u32),
}

/// One planned entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// The index of the folder it is in, or `ROOT`.
    pub parent: u32,
    pub name: String,
    pub what: What,
}

/// A planned corpus: every entry, each folder before anything inside it.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Plan {
    pub entries: Vec<Entry>,
}

/// Counts that describe a plan.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Stats {
    pub entries: u64,
    pub dirs: u64,
    pub files: u64,
    pub symlinks: u64,
    pub hard_links: u64,
    /// Apparent size of the files, counting each once.
    pub bytes: u64,
    /// Deepest entry: 1 is directly in the root.
    pub max_depth: u32,
    /// Most entries directly in one folder (the root included).
    pub widest: u64,
}

impl fmt::Display for Stats {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} entries: {} folders, {} files, {} symlinks, {} extra hard links; \
             {} bytes apparent; deepest {}, widest folder {}",
            self.entries,
            self.dirs,
            self.files,
            self.symlinks,
            self.hard_links,
            self.bytes,
            self.max_depth,
            self.widest
        )
    }
}

/// Files get their length without any data written, which takes no space on filesystems that keep
/// sparse files. Where the filesystem fills the length instead (NTFS reserves it, ecryptfs writes
/// encrypted zeros), sizes are capped at this; a scan's cost doesn't depend on them.
const DENSE_SIZE_CAP: u64 = 4 * 1024;

#[cfg(any(target_os = "linux", target_os = "macos"))]
/// Folders whose path is longer than this are created through open folder handles on Linux and
/// macOS, where a full path may not exceed `PATH_MAX`.
const LONG_PATH: usize = 3_000;

impl Plan {
    pub fn stats(&self) -> Stats {
        let mut stats = Stats {
            entries: self.entries.len() as u64,
            ..Stats::default()
        };
        let mut depth = vec![0u32; self.entries.len()];
        let mut width = vec![0u64; self.entries.len()];
        let mut root_width = 0u64;
        for (index, entry) in self.entries.iter().enumerate() {
            let parent_depth = if entry.parent == ROOT {
                root_width += 1;
                0
            } else {
                width[entry.parent as usize] += 1;
                depth[entry.parent as usize]
            };
            depth[index] = parent_depth + 1;
            stats.max_depth = stats.max_depth.max(depth[index]);
            match entry.what {
                What::Dir => stats.dirs += 1,
                What::File(size) => {
                    stats.files += 1;
                    stats.bytes += size;
                }
                What::Symlink => stats.symlinks += 1,
                What::HardLink(_) => stats.hard_links += 1,
            }
        }
        stats.widest = width.into_iter().max().unwrap_or(0).max(root_width);
        stats
    }

    /// Creates the planned entries inside `root`, which must exist and be empty, using up to
    /// `threads` threads.
    pub fn create(&self, root: &Path, threads: usize) -> io::Result<()> {
        let sparse = keeps_sparse_files(root);
        // Every folder's path; a file's path is its folder's joined with its name.
        let mut paths: Vec<Option<PathBuf>> = vec![None; self.entries.len()];
        let mut longest = 0;
        for (index, entry) in self.entries.iter().enumerate() {
            if entry.what == What::Dir {
                let path = Self::parent_path(root, &paths, entry).join(&entry.name);
                longest = longest.max(path.as_os_str().len());
                paths[index] = Some(path);
            }
        }
        #[cfg(any(target_os = "linux", target_os = "macos"))]
        if longest > LONG_PATH {
            return self.create_relative(root);
        }
        for (index, entry) in self.entries.iter().enumerate() {
            if entry.what == What::Dir {
                fs::create_dir(paths[index].as_ref().map_or(root, |p| p.as_path()))?;
            }
        }
        // Files and symlinks in parallel, then the hard links to them.
        let make = |first_pass: bool, index: usize| -> io::Result<()> {
            let entry = &self.entries[index];
            let path = Self::parent_path(root, &paths, entry).join(&entry.name);
            match (first_pass, entry.what) {
                (true, What::File(size)) => {
                    let size = if sparse {
                        size
                    } else {
                        size.min(DENSE_SIZE_CAP)
                    };
                    File::create_new(&path)?.set_len(size)
                }
                (true, What::Symlink) => symlink(&path),
                (false, What::HardLink(of)) => {
                    let target = &self.entries[of as usize];
                    fs::hard_link(
                        Self::parent_path(root, &paths, target).join(&target.name),
                        &path,
                    )
                }
                _ => Ok(()),
            }
        };
        let threads = threads.max(1);
        for first_pass in [true, false] {
            thread::scope(|scope| {
                let workers: Vec<_> = (0..threads)
                    .map(|worker| {
                        scope.spawn(move || {
                            (worker..self.entries.len())
                                .step_by(threads)
                                .try_for_each(|index| make(first_pass, index))
                        })
                    })
                    .collect();
                workers
                    .into_iter()
                    .try_for_each(|w| w.join().unwrap_or_else(|_| Err(io::Error::other("panic"))))
            })?;
        }
        Ok(())
    }

    fn parent_path<'a>(root: &'a Path, paths: &'a [Option<PathBuf>], entry: &Entry) -> &'a Path {
        if entry.parent == ROOT {
            root
        } else {
            paths[entry.parent as usize].as_deref().unwrap_or(root)
        }
    }

    /// Creates the entries one at a time relative to open folder handles, for folders too deep for
    /// a full path. Entries must be in depth-first order; hard links are not supported.
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    fn create_relative(&self, root: &Path) -> io::Result<()> {
        use rustix::fs::{Mode, OFlags, ftruncate, mkdirat, open, openat, symlinkat};
        let dir_flags = OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC;
        // The open folders from the root down to the current one, with their entry indexes.
        let mut stack = vec![(ROOT, open(root, dir_flags, Mode::empty())?)];
        for (index, entry) in self.entries.iter().enumerate() {
            while stack.last().is_some_and(|(dir, _)| *dir != entry.parent) {
                stack.pop();
            }
            let Some((_, at)) = stack.last() else {
                return Err(io::Error::other("corpus entries are not depth-first"));
            };
            match entry.what {
                What::Dir => {
                    mkdirat(at, entry.name.as_str(), Mode::from_raw_mode(0o755))?;
                    let fd = openat(at, entry.name.as_str(), dir_flags, Mode::empty())?;
                    stack.push((u32::try_from(index).unwrap_or(ROOT), fd));
                }
                What::File(size) => {
                    let flags = OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL | OFlags::CLOEXEC;
                    let fd = openat(at, entry.name.as_str(), flags, Mode::from_raw_mode(0o644))?;
                    ftruncate(&fd, size)?;
                }
                What::Symlink => symlinkat("missing-target", at, entry.name.as_str())?,
                What::HardLink(_) => {
                    return Err(io::Error::other("hard links in a deep corpus"));
                }
            }
        }
        Ok(())
    }
}

/// True if a file extended without writing takes (almost) no space in `root`: checked by making
/// one, on Unix. Windows (NTFS) reserves the space unless a file is marked sparse. If the check
/// fails, sizes are capped, which is the safe side.
fn keeps_sparse_files(root: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let probe = root.join(".tmdu-sparse-probe");
        let blocks = File::create_new(&probe).and_then(|file| {
            file.set_len(16 << 20)?;
            file.metadata().map(|m| m.blocks())
        });
        let removed = fs::remove_file(&probe);
        // `blocks` counts 512-byte units.
        removed.is_ok() && blocks.is_ok_and(|blocks| blocks * 512 < 1 << 20)
    }
    #[cfg(not(unix))]
    {
        let _ = root;
        false
    }
}

#[cfg(unix)]
fn symlink(path: &Path) -> io::Result<()> {
    std::os::unix::fs::symlink("missing-target", path)
}

#[cfg(not(unix))]
fn symlink(path: &Path) -> io::Result<()> {
    File::create_new(path).map(drop)
}

/// `SplitMix64`: small, fast, and the same everywhere.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// A number in `0..n` (`n` > 0).
    fn below(&mut self, n: u64) -> u64 {
        u64::try_from((u128::from(self.next()) * u128::from(n)) >> 64).unwrap_or(0)
    }

    /// True with probability `percent` / 100.
    fn chance(&mut self, percent: u64) -> bool {
        self.below(100) < percent
    }

    /// How many times in a row an event of probability `percent` / 100 happens, at most `max`:
    /// the source of every heavy tail here.
    fn streak(&mut self, percent: u64, max: u32) -> u32 {
        let mut n = 0;
        while n < max && self.chance(percent) {
            n += 1;
        }
        n
    }

    /// A number in `2^e .. 2^(e+1)` with `e = base + streak(percent, max)`: roughly log-uniform
    /// within each power of two, with a geometric tail of powers.
    fn magnitude(&mut self, base: u32, percent: u64, max: u32) -> u64 {
        let e = base + self.streak(percent, max);
        (1u64 << e) + self.below(1u64 << e)
    }
}

/// Words for names.
const WORDS: &[&str] = &[
    "src",
    "lib",
    "test",
    "docs",
    "build",
    "assets",
    "cache",
    "data",
    "config",
    "util",
    "core",
    "model",
    "view",
    "photo",
    "music",
    "notes",
    "report",
    "draft",
    "backup",
    "export",
    "release",
    "vendor",
    "module",
    "package",
    "index",
    "main",
    "server",
    "client",
    "image",
    "thumb",
    "invoice",
    "project",
    "archive",
    "sample",
    "fixture",
    "temp",
    "output",
    "shared",
    "common",
    "café",
    "naïve",
    "résumé",
    "写真",
    "データ",
    "über",
];

/// Size classes of files: (base power of two, chance of each further doubling, most doublings).
#[derive(Clone, Copy)]
struct SizeClass(u32, u64, u32);

const SMALL: SizeClass = SizeClass(7, 50, 14);
const MEDIUM: SizeClass = SizeClass(11, 50, 14);
const PICTURE: SizeClass = SizeClass(14, 55, 12);
const MEDIA: SizeClass = SizeClass(19, 50, 12);
const ARCHIVE: SizeClass = SizeClass(15, 60, 15);

/// File extensions with their weight (per thousand files) and size class.
const EXTENSIONS: &[(&str, u64, SizeClass)] = &[
    ("rs", 90, SMALL),
    ("js", 160, SMALL),
    ("ts", 60, SMALL),
    ("json", 80, SMALL),
    ("md", 40, SMALL),
    ("txt", 30, SMALL),
    ("py", 50, SMALL),
    ("c", 30, SMALL),
    ("h", 40, SMALL),
    ("html", 20, SMALL),
    ("css", 20, SMALL),
    ("toml", 10, SMALL),
    ("", 60, SMALL),
    ("o", 60, MEDIUM),
    ("log", 20, MEDIUM),
    ("svg", 30, MEDIUM),
    ("pdf", 15, ARCHIVE),
    ("png", 70, PICTURE),
    ("jpg", 80, PICTURE),
    ("zip", 8, ARCHIVE),
    ("gz", 10, ARCHIVE),
    ("mp3", 12, MEDIA),
    ("mp4", 3, MEDIA),
    ("mov", 2, MEDIA),
];

/// The integer cube root of `n`, rounded down.
fn cube_root(n: u64) -> u64 {
    let mut root = 0u64;
    while (root + 1).pow(3) <= n {
        root += 1;
    }
    root
}

/// The deepest folder of the realistic shape.
const MAX_REALISTIC_DEPTH: u32 = 24;

struct Planner {
    rng: Rng,
    plan: Plan,
}

impl Planner {
    fn push(&mut self, parent: u32, name: String, what: What) -> u32 {
        let index = u32::try_from(self.plan.entries.len()).unwrap_or(ROOT);
        self.plan.entries.push(Entry { parent, name, what });
        index
    }

    fn word(&mut self) -> &'static str {
        WORDS[usize::try_from(self.rng.below(WORDS.len() as u64)).unwrap_or(0)]
    }

    /// A file with a realistic name and size; `n` keeps names unique within the folder.
    fn realistic_file(&mut self, parent: u32, n: u32) {
        let total: u64 = EXTENSIONS.iter().map(|e| e.1).sum();
        let mut pick = self.rng.below(total);
        let (ext, class) = EXTENSIONS
            .iter()
            .find(|e| {
                let hit = pick < e.1;
                pick = pick.saturating_sub(e.1);
                hit
            })
            .map_or(("", SMALL), |e| (e.0, e.2));
        let word = self.word();
        let name = if ext.is_empty() {
            format!("{word}{n}")
        } else {
            format!("{word}{n}.{ext}")
        };
        let what = if self.rng.chance(1) && self.rng.chance(50) {
            What::Symlink
        } else if self.rng.chance(3) {
            What::File(0)
        } else {
            let SizeClass(base, percent, max) = class;
            What::File(self.rng.magnitude(base, percent, max))
        };
        self.push(parent, name, what);
    }

    /// Fills a folder with `budget` entries below it: some files, then subfolders sharing the rest
    /// in heavy-tailed portions.
    fn realistic_dir(&mut self, dir: u32, depth: u32, budget: u32) {
        if budget == 0 {
            return;
        }
        let mut n = 0;
        let files = if depth >= MAX_REALISTIC_DEPTH {
            budget
        } else {
            let power = 3 + self.rng.streak(55, 10);
            let wanted = self.rng.below(2u64 << power);
            u32::try_from(wanted).unwrap_or(u32::MAX).min(budget)
        };
        for _ in 0..files {
            self.realistic_file(dir, n);
            n += 1;
        }
        let rest = budget - files;
        if rest == 0 {
            return;
        }
        // Larger subtrees fan out more, which keeps the depth near a real home folder's.
        let power = self.rng.streak(40, 7);
        let wanted = (1 + self.rng.below(2u64 << power)).max(cube_root(u64::from(rest)) / 3);
        let count = u32::try_from(wanted).unwrap_or(1).min(rest);
        let weights: Vec<u64> = (0..count)
            .map(|_| 1u64 << self.rng.streak(50, 12))
            .collect();
        let total: u64 = weights.iter().sum();
        let share = u64::from(rest - count);
        let mut budgets: Vec<u32> = weights
            .iter()
            .map(|w| u32::try_from(share * w / total).unwrap_or(0))
            .collect();
        // What rounding left over goes to the largest share.
        let given: u32 = budgets.iter().sum();
        let largest = (0..weights.len())
            .max_by_key(|&i| (weights[i], std::cmp::Reverse(i)))
            .unwrap_or(0);
        budgets[largest] += rest - count - given;
        for sub_budget in budgets {
            let name = format!("{}-{n}", self.word());
            n += 1;
            let sub = self.push(dir, name, What::Dir);
            self.realistic_dir(sub, depth + 1, sub_budget);
        }
    }

    fn realistic(&mut self, size: u32) {
        self.realistic_dir(ROOT, 0, size);
    }

    fn flat(&mut self, size: u32) {
        for i in 0..size {
            let SizeClass(base, percent, max) = SMALL;
            let what = What::File(self.rng.magnitude(base, percent, max));
            self.push(ROOT, format!("file-{i:07}.dat"), what);
        }
    }

    fn deep(&mut self, size: u32) {
        let mut parent = ROOT;
        for _ in 1..size {
            parent = self.push(parent, "d".to_owned(), What::Dir);
        }
        self.push(parent, "leaf.txt".to_owned(), What::File(100));
    }

    fn hardlinks(&mut self, files: u32) {
        let dirs: Vec<u32> = (0..100)
            .map(|i| self.push(ROOT, format!("dir-{i:02}"), What::Dir))
            .collect();
        let pick_dir = |rng: &mut Rng| dirs[usize::try_from(rng.below(100)).unwrap_or(0)];
        let mut originals = Vec::with_capacity(files as usize);
        for i in 0..files {
            let dir = pick_dir(&mut self.rng);
            let SizeClass(base, percent, max) = MEDIUM;
            let what = What::File(self.rng.magnitude(base, percent, max));
            originals.push(self.push(dir, format!("file-{i:06}"), what));
        }
        for (i, &original) in originals.iter().enumerate() {
            for link in 1..=1 + self.rng.below(4) {
                let dir = pick_dir(&mut self.rng);
                self.push(
                    dir,
                    format!("file-{i:06}-link{link}"),
                    What::HardLink(original),
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_parse_and_print() {
        for name in [
            "realistic-1m",
            "flat-200k",
            "deep-5k",
            "hardlinks-50k",
            "flat-123",
        ] {
            assert_eq!(Corpus::parse(name).unwrap().to_string(), name);
        }
        assert_eq!(Corpus::parse("realistic-100000").unwrap().size, 100_000);
        for bad in ["realistic", "wide-1k", "flat-0", "flat-k", "flat-99999999m"] {
            assert_eq!(Corpus::parse(bad), None, "{bad}");
        }
    }

    #[test]
    fn plans_are_deterministic_and_sized() {
        let corpus = Corpus::parse("realistic-20k").unwrap();
        let plan = corpus.plan(DEFAULT_SEED);
        assert_eq!(plan, corpus.plan(DEFAULT_SEED));
        assert_ne!(plan, corpus.plan(DEFAULT_SEED + 1));
        let stats = plan.stats();
        assert_eq!(stats.entries, 20_000);
        assert!(stats.dirs > 500 && stats.dirs < 5_000, "{stats}");
        assert!(stats.max_depth > 6 && stats.max_depth <= 25, "{stats}");
        assert_eq!(
            Corpus::parse("flat-1k").unwrap().plan(1).stats().widest,
            1000
        );
        assert_eq!(
            Corpus::parse("deep-50").unwrap().plan(1).stats().max_depth,
            50
        );
        let links = Corpus::parse("hardlinks-1k").unwrap().plan(1).stats();
        assert_eq!(links.files, 1000);
        assert!(links.hard_links >= 1000 && links.hard_links <= 4000);
    }

    #[test]
    fn names_are_unique_in_each_folder() {
        let plan = Corpus::parse("realistic-20k").unwrap().plan(7);
        let mut seen = std::collections::HashSet::new();
        for entry in &plan.entries {
            assert!(
                seen.insert((entry.parent, entry.name.as_str())),
                "{entry:?}"
            );
        }
    }

    /// The plan for the default seed is the same on every platform: integer arithmetic only.
    #[test]
    fn plan_is_stable() {
        let plan = Corpus::parse("realistic-10k").unwrap().plan(DEFAULT_SEED);
        let stats = plan.stats();
        insta::assert_snapshot!(stats.to_string());
    }
}
