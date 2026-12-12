# 05 — Architecture

How the code is organized and how data flows through it. Decisions: D-011 (scanner), D-012
(backends), D-013 (tree), D-020 (renderer), D-022 (dependencies), D-031 (xtask), D-035 (workspace
and lints).

## 1. Source tree

```
tmdu/
├── Cargo.toml            workspace root and the `tmdu` package (metadata, profiles, lints)
├── Cargo.lock            committed (D-028)
├── rust-toolchain.toml   pinned toolchain, components, and the six targets (D-004)
├── deny.toml             cargo-deny policy: licenses, advisories, bans, sources (spec 15)
├── about.toml, about.hbs cargo-about configuration and template for third-party notices
├── clippy.toml           Clippy settings: unwrap allowed in tests, "TreeMap" as a doc word (D-035)
├── build.rs              target triple for --version; embeds the third-party notices (spec 15 §4)
├── .cargo/config.toml    the `cargo xtask` alias (D-031, D-035)
├── .githooks/post-commit installs each commit that changes the app as the local `tmdu` (D-081)
├── src/
│   ├── main.rs           thin entry: parse the CLI, pick the mode, panic hook, exit codes
│   ├── lib.rs            the crate's internal API, used by main, tests, and xtask
│   ├── cli.rs            clap definitions (spec 11 §1)
│   ├── print.rs          print mode (spec 11 §3)
│   ├── json.rs           JSON writer (spec 11 §6)
│   ├── corpus.rs         benchmark corpora: planned from a seed, created on disk (spec 13 §3); used
│   │                     by xtask and the tests, never by the binary
│   ├── app/              the interactive explorer (spec 11 §4)
│   │   ├── mod.rs        event loop: input, resize, scan records, redraw scheduling
│   │   ├── state.rs      navigation state, selection, style, view, color mode, caches
│   │   ├── input.rs      keys and mouse → actions
│   │   ├── reveal.rs     showing an item in the file manager (spec 12 §8)
│   │   └── view.rs       compose(state, width, height) → Frame (pure, snapshot-tested)
│   ├── render/           everything that turns a tree into cells (spec 10)
│   │   ├── squarify.rs   squarified layout
│   │   ├── shaded.rs     pixel canvas, cushion shading, half-block encoding, labels
│   │   ├── boxes.rs      box-drawing layout, junction glyphs, labels, selection frame
│   │   ├── list.rs       the bar list
│   │   ├── palette.rs    palette, 256-color quantization, dimming, luminance
│   │   ├── frame.rs      cell grid, row diff, ANSI serialization
│   │   ├── scene.rs      what renderers draw from: folder, color mode, extension ranking, hit maps
│   │   └── text.rs       sanitizing, display width, truncation, size formatting
│   ├── scan/             the scanner (spec 06–09)
│   │   ├── mod.rs        public API: ScanOptions, start(), ScanEvent
│   │   ├── tree.rs       arena tree, merging records, totals, completion, sorting, extension stats
│   │   ├── engine.rs     worker pool, work stealing, termination, cancellation, dedupe sets
│   │   ├── backend.rs    the Backend trait and the entry record
│   │   ├── portable.rs   std::fs backend: fallback and correctness oracle (D-012)
│   │   ├── synthetic.rs  trees built in memory, for tests and benchmarks
│   │   ├── linux.rs      Linux fast backend (spec 07)
│   │   ├── macos.rs      macOS fast backend (spec 08)
│   │   ├── unix.rs       what both share: opening folders relative to a kept handle, long paths
│   │   ├── windows.rs    Windows fast backend (spec 09)
│   │   ├── keep.rs       folder handles kept for opening subfolders relative to them, on every
│   │   │                 platform (D-053, D-067)
│   │   ├── attrbuf.rs    macOS bulk-attribute buffers parsed as bytes; no `unsafe`, tested on
│   │   │                 every platform (D-057)
│   │   ├── dirinfo.rs    Windows listing records parsed as bytes, and what attributes mean; no
│   │   │                 `unsafe`, tested on every platform (D-056)
│   │   └── mounts.rs     mount tables and filesystem classification, per OS
│   └── term/
│       ├── caps.rs       color depth and size detection (spec 12)
│       ├── clipboard.rs  copying a path: the system clipboard, or OSC 52 (spec 12 §7)
│       └── session.rs    raw mode, alternate screen, mouse; restored on drop and on panic
├── xtask/                developer tasks (D-031): gate, corpus, floor, bench (D-054); later dist,
│                         completions, man, notices; site, the website's demo (spec 19 §3)
├── tests/                integration tests: scanner fixtures, oracle equivalence, print and explorer
│                         snapshots (`common/` holds the shared synthetic tree)
├── install/              install.sh and install.ps1 (spec 16 §3)
├── site/                 the website (spec 19): plain HTML, CSS, and JavaScript, and the demo
├── .github/              workflows, issue forms, PR template, Dependabot, release header, and
│                         `scripts/explorer-smoke.py` (the pseudo-terminal smoke test)
└── spec/                 this specification
```

`unsafe` code is allowed only in `scan/linux.rs`, `scan/macos.rs`, `scan/windows.rs`, and
`scan/mounts.rs` (spec 17 §3); the crate root has `#![deny(unsafe_code)]` and those modules opt out
explicitly.

## 2. Data flow

```
             ┌──────────── worker threads (N) ────────────┐
 ScanOptions │  pop job → Backend::read_dir(dir) → record │──► channel ──► tree owner
  + root  ──►│  push subdirectory jobs (work stealing)    │                │ merge record
             └────────────────────────────────────────────┘                │ add to ancestors
                                                                           ▼
                                   print mode: wait for completion → render once → stdout
                                   explorer:   merge between frames → compose → diff → terminal
```

- **Print mode** runs the scan, waits for it to finish (showing a progress line on standard error
  when it is a terminal), renders one picture, and exits.
- **The explorer** owns the tree on its event-loop thread. Each loop turn it takes all queued scan
  records, merges them, handles input, and redraws if anything changed, at most 20 times a second
  while scanning (D-021).
- **JSON mode** waits for completion and streams the tree to the output (spec 11 §6).

## 3. The tree (D-013)

- **Nodes** live in one `Vec<Node>`, addressed by `u32` index; node 0 is the scan root. A node holds:
  parent index, kind (file, directory, symlink, other), flags (unreadable, skipped mount, network,
  image-backed, cloud placeholder, still scanning), disk size and apparent size (both `u64`, so the
  explorer can switch between them without rescanning), file and directory counts of the subtree
  (`u32`), the name's offset and length in the name arena, and the range of its children in the
  children array.
- **Names** are stored once, as raw bytes, in one growing byte arena: bytes as the OS gave them on
  Linux and macOS, WTF-8 on Windows (so unpaired UTF-16 surrogates survive). They are converted to
  display text only when drawn (spec 10 §8).
- **Children** of a directory are a contiguous slice of a `Vec<u32>`, sorted by the active size
  (descending), ties broken by name bytes (ascending), so output is deterministic. A directory's
  children are sorted once when it completes, and re-sorted only when the size mode changes.
- **Budget:** about 48 bytes per node plus the name bytes plus 4 bytes of child index (the first
  version's node is 56 bytes; R-009 measures and tightens it); target under
  80 bytes per entry on average (spec 13 §2).
- **Totals:** when a directory's record is merged, its files' sizes and counts are added to every
  ancestor (cost proportional to depth). Each directory tracks how many subdirectories are still
  pending; when that reaches zero after its own record is merged, it is **complete**, which
  propagates to its parent.
- **Extension statistics** (spec 10 §7) are computed on demand for the current folder and cached
  until the tree changes.

## 4. The scan engine (D-011)

- **Jobs:** a job is (directory id, path, depth, mount, parent handle). Directory ids come from a
  shared `AtomicU32` counter, so a worker can queue a subdirectory the moment it sees it. The tree
  owner maps directory ids to node indices. The parent handle is whatever the backend kept of the
  parent directory (on Linux its open handle, so the subdirectory opens relative to it, D-053); the
  engine passes it along without looking inside.
- **Ordering guarantee:** a worker sends a directory's record **before** it queues that directory's
  subdirectory jobs, so the owner always receives a parent's record before any of its children's.
- **Queues:** each worker has a `crossbeam-deque` LIFO queue (depth-first locally, which keeps paths
  hot in caches) and steals from others when idle; the root job goes in a global injector.
- **Termination:** an atomic count of outstanding jobs; idle workers park, and the last job to finish
  wakes everyone to exit.
- **Threads:** by default the number of logical CPUs, capped at 32 (`-j N` overrides). Platform
  documents may refine this default from benchmark results (spec 13).
- **Cancellation:** an atomic flag checked before each directory and every few thousand entries
  (inside a directory: R-026, D-052).
- **Hard links (D-015):** a set of file identities, sharded 64 ways to keep lock contention low,
  holds every file seen with a link count above 1 (Linux, macOS), or every file on volumes that
  support hard links (Windows, where the link count isn't in the directory listing; spec 09 §4). The
  first worker to insert an identity counts the file; later ones record a zero-size link entry.
- **Records:** a worker builds one record per directory: the directory's own metadata, and for each
  entry its name bytes, kind, sizes, flags, and (for subdirectories) the id it assigned. The record is
  a few flat buffers, so sending it costs one allocation, not one per entry. The tree owner hands
  merged records back (`Scan::recycle`) to a small pool the workers fill again, so the buffers are
  reused instead of allocated on one thread and freed on another (D-059). Very large directories
  are sent in chunks of 64K entries so the explorer can show them as they arrive (R-026; until then
  a directory is sent whole, D-052).
- **Channel:** `std::sync::mpsc` (unbounded).

## 5. The Backend trait (D-012)

```rust
/// Lists one directory. Implementations must not follow links, must not open files for reading,
/// and must report every entry the OS returns (except "." and "..").
pub trait Backend: Send + Sync {
    fn read_dir(&self, dir: &DirJob, out: &mut RecordBuilder) -> Result<(), DirError>;
    fn classify_mount(&self, path: &Path) -> MountClass; // normal, virtual, image, network
}
```

The entry record carries: name bytes, kind, disk size, apparent size, link count (if known), file
identity (if needed for dedupe), mount identity (for `-x` and mount classification), and flags.
Spec 06 defines what each field must mean, identically on every platform. A backend that measures
the listed directory's own size may report it with `RecordBuilder::own_size`; the tree uses it in
place of the size the parent's listing gave (Windows, D-056). While listing, a backend
may call `RecordBuilder::keep_for_children(handle)` to hand something (an `Arc<dyn Any + Send +
Sync>`) to every subdirectory's job as `DirJob::parent` (D-053).

## 6. Dependencies (D-022)

Only these crates may be used at the start. Each addition is a decision (spec 04 rule 7).

| Crate | Purpose | Used on | License |
|-------|---------|---------|---------|
| `crossterm` | Raw mode, alternate screen, key/mouse/resize events, Windows console | all | MIT |
| `clap` (derive) | Command-line parsing and help | all | MIT OR Apache-2.0 |
| `crossbeam-deque` | Work-stealing job queues | all | MIT OR Apache-2.0 |
| `unicode-width` | Display width of characters | all | MIT OR Apache-2.0 |
| `unicode-segmentation` | Grapheme clusters, for truncating names safely | all | MIT OR Apache-2.0 |
| `rustc-hash` | Fast hashing for dedupe sets and caches | all | Apache-2.0 OR MIT |
| `rustix` | Safe wrappers for `openat`, `statx`, `getdents64`, `statfs`, `fstatat`, and (macOS) the open-file limit; terminal settings, for reading the terminal's answer about copying (D-075); the effective user id, so a file manager is never started as root (D-079) | Linux, macOS | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| `libc` | `getattrlistbulk` and other calls rustix doesn't wrap | macOS | MIT OR Apache-2.0 |
| `windows-sys` | Win32 file, console, and security APIs, and `NtCreateFile` for relative opens (D-067); in `xtask`, peak memory for benchmarks (D-066) | Windows | MIT OR Apache-2.0 |
| `arboard` (text only) | The system clipboard, for copying a path (D-075): Windows clipboard, macOS pasteboard, X11 | all | MIT OR Apache-2.0 |
| `mimalloc` | Global allocator, only if benchmarks justify it (D-023); measured and not used (D-055) | per platform | MIT |

Development and build-time only (not shipped):

| Crate or tool | Purpose | License |
|---------------|---------|---------|
| `insta` | Snapshot tests of rendered output | Apache-2.0 |
| `proptest` | Property tests of the layout | MIT OR Apache-2.0 |
| `tempfile` | Temporary folders in tests | MIT OR Apache-2.0 |
| `clap_complete`, `clap_mangen` | Shell completions and man page, generated by xtask | MIT OR Apache-2.0 |
| `libfuzzer-sys` (with `arbitrary`) | Fuzz targets in `fuzz/` (D-063); never in the binary | (MIT OR Apache-2.0) AND NCSA (its bundled libFuzzer) |
| `cargo-deny` | License, advisory, ban, and source checks | MIT OR Apache-2.0 |
| `cargo-about` | Third-party license notices | MIT OR Apache-2.0 |
| `cargo-cyclonedx` | SBOM generation | Apache-2.0 |
| `cargo-deb`, `cargo-generate-rpm` | Linux packages | MIT |
| `hyperfine` | End-to-end benchmarks | MIT OR Apache-2.0 |

No `serde`, no `chrono`, no async runtime, no TUI framework: JSON and timestamps are small enough to
write by hand (spec 11 §6), and the scan is plain threads.
