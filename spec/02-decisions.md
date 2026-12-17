# 02 — Decision Log

One entry per decision, numbered `D-NNN`, newest at the bottom. Entries are never deleted. When a later
decision overrides one, the earlier entry is marked **Superseded by D-xxx**.

Status values: **Accepted** (the owner chose it, or it follows directly from the brief) ·
**Proposed** (the assistant chose a sensible default; the owner may change it) · **Superseded by
D-xxx**.

Template:

```
## D-NNN — Title
- Date: YYYY-MM-DD
- Status: Accepted | Proposed | Superseded by D-xxx
- Decision: what was decided
- Why: the reasoning and the alternatives considered
```

---

## Index

<!-- index:start -->
- [D-001](#d-001--project-name-location-and-version-control) Project name, location, and version control
- [D-002](#d-002--the-spec-folder-is-the-source-of-truth) The spec folder is the source of truth
- [D-003](#d-003--target-platforms-and-minimum-versions) Target platforms and minimum versions
- [D-004](#d-004--rust-with-a-pinned-toolchain) Rust, with a pinned toolchain
- [D-005](#d-005--public-github-repository-and-commit-identity) Public GitHub repository and commit identity
- [D-006](#d-006--mit-license-and-permissive-dependencies-only) MIT license and permissive dependencies only
- [D-007](#d-007--one-self-contained-executable-per-platform) One self-contained executable per platform
- [D-008](#d-008--interactive-by-default-on-a-terminal-print-mode-otherwise) Interactive by default on a terminal; print mode otherwise
- [D-009](#d-009--disk-usage-by-default-binary-units) Disk usage by default, binary units
- [D-010](#d-010--strictly-read-only-and-offline) Strictly read-only and offline
- [D-011](#d-011--scanner-architecture-parallel-workers-one-tree-owner) Scanner architecture: parallel workers, one tree owner
- [D-012](#d-012--platform-backends-with-a-portable-oracle) Platform backends, with a portable oracle
- [D-013](#d-013--compact-tree-in-arenas) Compact tree in arenas
- [D-014](#d-014--links-mounts-and-special-filesystems) Links, mounts, and special filesystems
- [D-015](#d-015--hard-links-counted-once-clones-counted-per-file) Hard links counted once; clones counted per file
- [D-016](#d-016--shaded-style-cushion-treemap-in-half-block-pixels) Shaded style: cushion treemap in half-block pixels
- [D-017](#d-017--box-style-box-drawing-treemap-with-title-rows) Box style: box-drawing treemap with title rows
- [D-018](#d-018--bar-list-with-18-character-bars) Bar list with 1/8-character bars
- [D-019](#d-019--color-depth-detection-and-fallbacks) Color depth detection and fallbacks
- [D-020](#d-020--own-renderer-on-crossterm-no-tui-framework) Own renderer on crossterm, no TUI framework
- [D-021](#d-021--progressive-scanning-in-the-explorer) Progressive scanning in the explorer
- [D-022](#d-022--initial-dependency-set) Initial dependency set
- [D-023](#d-023--release-build-profile) Release build profile
- [D-024](#d-024--performance-targets-measured-not-assumed) Performance targets measured, not assumed
- [D-025](#d-025--test-strategy) Test strategy
- [D-026](#d-026--continuous-integration-on-all-six-targets) Continuous integration on all six targets
- [D-027](#d-027--release-artifacts-and-install-routes) Release artifacts and install routes
- [D-028](#d-028--supply-chain-and-repository-protection) Supply-chain and repository protection
- [D-029](#d-029--versioning-and-releases) Versioning and releases
- [D-030](#d-030--development-process) Development process
- [D-031](#d-031--developer-tasks-in-cargo-xtask) Developer tasks in `cargo xtask`
- [D-032](#d-032--text-safety-for-file-names) Text safety for file names
- [D-033](#d-033--windows-backup-privilege-when-elevated) Windows: backup privilege when elevated
- [D-034](#d-034--bootstrap-the-first-commit-goes-directly-to-main) Bootstrap: the first commit goes directly to `main`
- [D-035](#d-035--workspace-layout-lints-and-package-metadata) Workspace layout, lints, and package metadata
- [D-036](#d-036----json-names-its-file-only-with-) `--json` names its file only with `=`
- [D-037](#d-037--build-paths-removed-with---remap-path-prefix) Build paths removed with `--remap-path-prefix`
- [D-038](#d-038--help-and-version-output) Help and version output
- [D-039](#d-039--merge-settings-applied-when-the-repository-was-created) Merge settings applied when the repository was created
- [D-040](#d-040--ci-installs-its-toolchain-with-rustup-only) CI installs its toolchain with rustup only
- [D-041](#d-041--codeql-advanced-setup-so-rust-is-scanned) CodeQL advanced setup, so Rust is scanned
- [D-042](#d-042--the-portable-scanner-and-the-first-working-mode) The portable scanner and the first working mode
- [D-043](#d-043--json-layout-and-details) JSON layout and details
- [D-044](#d-044--mount-classification-in-the-portable-backend) Mount classification in the portable backend
- [D-045](#d-045--windows-portable-backend-fallbacks) Windows portable backend: fallbacks
- [D-046](#d-046--print-mode-details) Print mode details
- [D-047](#d-047--256-color-output-uses-the-colors-terminals-really-show) 256-color output uses the colors terminals really show
- [D-048](#d-048--color-detection-edge-cases) Color detection edge cases
- [D-049](#d-049--renderer-internals-and-rendering-tests) Renderer internals and rendering tests
- [D-050](#d-050--explorer-details) Explorer details
- [D-051](#d-051--explorer-internals-and-tests) Explorer internals and tests
- [D-052](#d-052--parallel-engine-and-linux-backend-details) Parallel engine and Linux backend details
- [D-053](#d-053--linux-open-subdirectories-relative-to-the-parents-handle) Linux: open subdirectories relative to the parent's handle
- [D-054](#d-054--benchmark-corpora-the-floor-and-the-bench-workflow) Benchmark corpora, the floor, and the bench workflow
- [D-055](#d-055--no-mimalloc-for-now) No `mimalloc` for now
- [D-056](#d-056--windows-backend-details) Windows backend details
- [D-057](#d-057--macos-backend-details) macOS backend details
- [D-058](#d-058--linux-huge-folders-measured-by-several-threads) Linux: huge folders measured by several threads
- [D-059](#d-059--records-reused-through-a-pool) Records reused through a pool
- [D-060](#d-060--privacy-blocked-folders-and-explanation-overlays) Privacy-blocked folders and explanation overlays
- [D-061](#d-061--p-3-relaxed-to-88-bytes-per-entry-on-apple-silicon-for-now) P-3 relaxed to 88 bytes per entry on Apple Silicon, for now
- [D-062](#d-062--rustup-installed-in-ci-from-a-pinned-checked-download) rustup installed in CI from a pinned, checked download
- [D-063](#d-063--fuzzing-with-clusterfuzzlite) Fuzzing with ClusterFuzzLite
- [D-064](#d-064--the-release-pipeline) The release pipeline
- [D-065](#d-065--0x-releases-are-betas-not-pre-releases) `0.x` releases are betas, not pre-releases
- [D-066](#d-066--how-windows-is-measured) How Windows is measured
- [D-067](#d-067--windows-open-subdirectories-relative-to-the-parents-handle) Windows: open subdirectories relative to the parent's handle
- [D-068](#d-068--what-the-first-windows-measurements-changed) What the first Windows measurements changed
- [D-069](#d-069--p-3-relaxed-to-96-bytes-per-entry-on-windows-for-now) P-3 relaxed to 96 bytes per entry on Windows, for now
- [D-070](#d-070--package-manager-channels-how-they-are-published) Package-manager channels: how they are published
- [D-071](#d-071--the-apt-and-dnf-repository-is-self-hosted-with-a-key-that-doesnt-expire) The apt and dnf repository is self-hosted, with a key that doesn't expire
- [D-072](#d-072--explorer-redraws-write-only-the-cells-that-changed) Explorer redraws write only the cells that changed
- [D-073](#d-073--release-builds-check-that-windows-binaries-carry-their-c-runtime) Release builds check that Windows binaries carry their C runtime
- [D-074](#d-074--y-copies-the-full-path-the-status-line-describes) `y` copies the full path the status line describes
- [D-075](#d-075--copying-sets-the-system-clipboard-through-arboard-and-asks-the-terminal-before-claiming-a-copy) Copying sets the system clipboard through `arboard`, and asks the terminal before claiming a copy
- [D-076](#d-076--copying-paths-is-beta) Copying paths is beta
- [D-077](#d-077--a-website-on-github-pages-with-a-demo-drawn-by-tmdus-renderer) A website on GitHub Pages, with a demo drawn by tmdu's renderer
- [D-078](#d-078--copying-sets-the-clipboard-not-the-selection) Copying sets the clipboard, not the selection
- [D-079](#d-079--o-shows-the-item-in-the-file-manager-open-file-location) `o` shows the item in the file manager ("open file location")
- [D-080](#d-080--moving-the-selection-by-key-ends-the-hover) Moving the selection by key ends the hover
- [D-081](#d-081--each-commit-that-changes-the-app-installs-it-as-the-local-tmdu) Each commit that changes the app installs it as the local `tmdu`
- [D-082](#d-082--the-draft-releases-whats-new-is-the-changelogs-section) The draft release's "What's new" is the CHANGELOG's section
<!-- index:end -->

---

## D-001 — Project name, location, and version control
- Date: 2026-12-04
- Status: Accepted
- Decision: The project and its command are named **tmdu** ("TreeMap Disk Usage"), all lowercase.
  The files live in `~/dev/proj/tmdu`, a git repository with `main` as the default branch.
- Why: The brief named the app "tdu". The owner then asked: "let's consider looking at all the
  registries for the name "tdu" and seeing how clear it is for our usage. Also, how clear is the
  slightly more specific name "tmdu" relative to tdu?" On 2026-12-04 both names were free on
  crates.io, Homebrew (formulae and casks), Debian, Ubuntu, Arch and the AUR, Scoop's Main and
  Extras buckets, winget, and nixpkgs. But "tdu" already names two small GitHub disk-usage tools:
  `dse/tdu` (a text-mode disk usage visualizer, still active) and `josephpaul0/tdu` ("Top Disk
  Usage", whose `tdu.exe` is in at least six community Scoop buckets). "tmdu" had no software of
  note anywhere: only an unrelated university acronym and an unfinished, star-less "Time Machine +
  ncdu" repository. The owner chose tmdu: a name that is clear in every registry and on GitHub, at
  the cost of one more letter. Claiming the crates.io name early is part of R-012.

## D-002 — The spec folder is the source of truth
- Date: 2026-12-04
- Status: Accepted
- Decision: `/spec` holds every decision about look, feel, behavior, build, packaging, install,
  performance, and process, complete enough to rebuild tmdu from it alone. The kick-off brief is
  kept unedited in `00-provenance.md`. The rules for keeping it that way are in spec 04.
- Why: The owner's way of working: the spec survives any loss of code and keeps decisions explicit.

## D-003 — Target platforms and minimum versions
- Date: 2026-12-04
- Status: Accepted (by the owner, 2026-12-06)
- Decision: Six builds: Linux x86_64 and ARM64; macOS Apple Silicon and Intel (one universal
  binary); Windows x64 and ARM64. Minimum versions:
  - **Linux:** kernel 3.2 or later (Rust's own minimum), any distribution, any C library (the binary
    is fully static). The fastest path needs kernel 4.11 (`statx`) and falls back on older kernels.
  - **macOS:** 11 Big Sur or later.
  - **Windows:** Windows 10 version 1809 or later, or Windows Server 2019 or later.
- Why: These cover practically every machine still in use and match what the Rust toolchain
  supports well. Windows 10 1809 is the first version whose console reliably supports 24-bit
  color, mouse input, and UTF-8 output. Older systems would cost testing effort for very few users.

## D-004 — Rust, with a pinned toolchain
- Date: 2026-12-04
- Status: Accepted (language; version and edition by the owner, 2026-12-06)
- Decision: tmdu is written in Rust, **edition 2024**, built with a stable toolchain pinned exactly
  in `rust-toolchain.toml` (**1.100.1** at kick-off, with `rustfmt` and `clippy`). The pin moves
  forward deliberately, in its own commit, after the gate (spec 04) passes on every platform.
- Why: The owner chose Rust for speed. It also gives safe, data-race-free parallelism, a single
  self-contained binary, first-class support for all six targets, and direct access to each OS's
  native APIs. Go was the main alternative: equally portable, but with a garbage collector and less
  control over memory layout. C, C++, and Zig can match Rust's speed but make safety and packaging
  harder. Pinning the toolchain makes builds repeatable and keeps local and CI results identical.

## D-005 — Public GitHub repository and commit identity
- Date: 2026-12-04
- Status: Accepted
- Decision: The repository is public at `https://github.com/richarddlarson/tmdu`, remote `origin`,
  branch `main`, from the first push. Commits use the owner's GitHub no-reply address
  (`49679068+richarddlarson@users.noreply.github.com`), set in the repository's own git config, so
  no personal email appears in public history.
- Why: Owner's choice in the brief: free and open source on GitHub, with CI building the releases.

## D-006 — MIT license and permissive dependencies only
- Date: 2026-12-04
- Status: Accepted
- Decision: tmdu is MIT-licensed: "Copyright (c) 2026 The tmdu Contributors". Everything compiled
  into tmdu must be under a permissive license from the allow-list in spec 15 §2, enforced in CI by
  `cargo-deny`.
- Why: Owner's choice in the brief. Permissive-only dependencies keep tmdu simple to reuse and to
  package for any distribution.

## D-007 — One self-contained executable per platform
- Date: 2026-12-04
- Status: Accepted (by the owner, 2026-12-06)
- Decision: Each build is one executable, `tmdu` (`tmdu.exe` on Windows), with nothing else needed at
  run time. Linux builds target musl and are fully static; Windows builds link the C runtime
  statically (`+crt-static`), so no Visual C++ redistributable is needed; macOS ships one universal
  binary (Apple Silicon and Intel), linked only to the system libraries every Mac has.
- Why: The brief asks for clean, easy installation everywhere. A single file installs by copying,
  works on every Linux distribution regardless of its C library, and is simple to package.

## D-008 — Interactive by default on a terminal; print mode otherwise
- Date: 2026-12-04
- Status: Accepted (by the owner, 2026-12-06)
- Decision: `tmdu [PATH]` opens the interactive explorer when both standard input and standard output
  are terminals. `tmdu -p [PATH]` prints one picture and exits, and print mode is automatic when
  output is redirected or piped. `--json` writes JSON instead (spec 11).
- Why: The brief allows either; the explorer is the full experience and what people expect from a
  WinDirStat-like tool, while print mode keeps tmdu scriptable and good over a plain pipe.

## D-009 — Disk usage by default, binary units
- Date: 2026-12-04
- Status: Accepted (by the owner, 2026-12-06)
- Decision: Sizes are **disk usage** (space allocated on disk, which accounts for sparse files,
  compression, and cluster rounding where the OS reports them) by default; `--apparent` switches to
  apparent size (the file length). Sizes are shown in binary (IEC) units, `B`, `KiB`, `MiB`, `GiB`,
  `TiB`, `PiB`, `EiB`, the same on every platform; `--si` switches to decimal units (`kB`, `MB`,
  `GB`, …).
- Why: Disk usage answers "what fills my disk", which is the purpose of the tool, and is what `du`
  and WinDirStat report. One unit system on every OS keeps the experience the same (N-5); macOS
  users who prefer Finder's decimal units have `--si`.

## D-010 — Strictly read-only and offline
- Date: 2026-12-04
- Status: Accepted (by the owner, 2026-12-06)
- Decision: tmdu 1.x never creates, changes, deletes, renames, or opens a file for reading. It only
  lists directories and reads metadata. It never makes a network connection: no telemetry, no update
  check, no crash reporting. It has no configuration file in 1.0.
- Why: A disk-usage tool is pointed at sensitive places, often with administrator rights. Read-only
  and offline makes it safe to run anywhere and simple to audit. Opening files could also wake cloud
  placeholders and download them (OneDrive, iCloud). Deleting files is a separate question (Q4).

## D-011 — Scanner architecture: parallel workers, one tree owner
- Date: 2026-12-04
- Status: Accepted (by the owner, 2026-12-06)
- Decision: A pool of worker threads lists directories in parallel, with per-thread work-stealing
  queues (`crossbeam-deque`). A worker that finds a subdirectory gives it an id from a shared atomic
  counter and queues it at once. Workers send one compact record per finished directory over a
  channel to a single **tree owner** (the explorer's event loop, or the main thread in print mode),
  which merges records into the tree and updates ancestors' totals. There are no locks on the tree.
  Details in spec 05 §4.
- Why: Listing directories is the expensive part, and it parallelizes almost perfectly. Giving out
  ids with an atomic counter lets workers queue subdirectories without waiting on the tree owner.
  A single owner keeps the tree simple and lock-free and makes progressive display (D-021) natural.

## D-012 — Platform backends, with a portable oracle
- Date: 2026-12-04
- Status: Accepted (by the owner, 2026-12-06)
- Decision: The scanner has one **portable backend** built only on Rust's `std::fs`, and one **fast
  backend per platform** (Linux, macOS, Windows) using the native APIs in spec 07–09. The fast
  backend is the default on its platform. The portable backend is the fallback (`--backend
  portable`) and the correctness **oracle**: CI checks that each fast backend produces exactly the
  same tree on the same test folders (spec 18).
- Why: The brief asks for every platform-specific performance trick. Native APIs are where those
  tricks live, but they are also where bugs hide; a simple, obviously correct reference catches any
  difference.

## D-013 — Compact tree in arenas
- Date: 2026-12-04
- Status: Accepted (by the owner, 2026-12-06)
- Decision: The tree is stored in flat arrays indexed by `u32`: one array of fixed-size nodes, one
  byte arena holding all names, and one array of children lists sorted by size. No per-node heap
  allocation. Names keep the platform's raw form (bytes on Linux and macOS, UTF-16-derived WTF-8 on
  Windows) and are converted for display only. Details in spec 05 §3.
- Why: Memory and cache locality matter at tens of millions of entries (N-2). `u32` indices allow
  4 billion entries, far beyond any real filesystem tree a terminal can show.

## D-014 — Links, mounts, and special filesystems
- Date: 2026-12-04
- Status: Accepted (by the owner, 2026-12-06)
- Decision: tmdu never follows symbolic links, junctions, or other reparse points, and counts a link
  as the link itself. It does cross into other mounted filesystems by default, except:
  - **virtual filesystems** (for example procfs, sysfs, devtmpfs, cgroup, devfs), always skipped;
  - **image-backed mounts** whose backing file is already counted elsewhere (Linux squashfs, such as
    snaps, and overlay mounts, such as container roots), skipped unless `--all-mounts`;
  - **network filesystems** (NFS, SMB/CIFS, SSHFS, AFP, WebDAV), skipped unless `--network`.
  `-x` / `--one-file-system` stays on the starting filesystem. "Same filesystem" means the same
  mount, not the same device number, so btrfs subvolumes and APFS volume groups behave as people
  expect (spec 06 §4, 07, 08). Skipped mount points appear in the tree as empty, flagged folders so
  the user can see what was left out.
- Why: Following links risks loops and double counting. Virtual and image-backed filesystems would
  show phantom or double-counted space when scanning `/`. Network shares can be huge and slow; the
  user should opt in.

## D-015 — Hard links counted once; clones counted per file
- Date: 2026-12-04
- Status: Accepted (by the owner, 2026-12-06)
- Decision: A file with more than one hard link is counted once per scan, at the first place the
  scan meets it, identified by (device, inode) on Linux and macOS and by (volume, file id) on
  Windows. Files that share blocks without being the same file (APFS clones, btrfs and XFS reflinks,
  ReFS block clones, snapshots) are counted in full for each file, as `du` does; spec 06 §3
  documents this limitation.
- Why: Hard links are one file, and counting them twice (for example in Windows' `WinSxS` folder)
  would badly overstate usage. Exact shared-block accounting needs filesystem-specific and often
  privileged queries; it is R-022.

## D-016 — Shaded style: cushion treemap in half-block pixels
- Date: 2026-12-04
- Status: Accepted
- Decision: The shaded style draws a squarified treemap in a pixel grid twice as tall as the text
  area, encodes each pair of vertical pixels as one `▀` cell (foreground = upper pixel, background =
  lower pixel), and shades every tile as a cushion (van Wijk and van de Wetering), with tone mapping,
  1-pixel seams on larger tiles, and a darker border around top-level tiles. Exact formulas,
  parameters, palette, and label rules are in spec 10.
- Why: Owner-approved look. Half-blocks double the vertical resolution and make pixels nearly
  square, so the layout keeps true proportions. Cushions show nesting without spending scarce pixels
  on borders. Tone mapping keeps large tiles colorful, and seams separate same-colored neighbors at
  terminal resolution.

## D-017 — Box style: box-drawing treemap with title rows
- Date: 2026-12-04
- Status: Accepted
- Decision: The box style lays the treemap out on the character grid in half-cell units and draws
  it with box-drawing lines that join correctly at every junction. A box that is subdivided puts its
  title on its first inner row, over its children's top border, so nesting costs one row per level.
  Items too small to show are gathered into one "+N more" box. Nesting depth 1 to 6 is chosen by
  the user. The selected item gets a colored frame and a tint. Spec 10 §5.
- Why: Owner-approved ("looks very clean"). It needs no color, so it works in any terminal and in
  plain text; it is also far lighter to draw over slow connections.

## D-018 — Bar list with 1/8-character bars
- Date: 2026-12-04
- Status: Accepted
- Decision: Under the map, a ranked list shows each item's color swatch, name, size, percent of the
  current folder, a bar drawn with `▏▎▍▌▋▊▉█` (1/8-character precision), and the file count of
  folders. Spec 10 §6.
- Why: Owner-approved. The list names every item, including those too small to label on the map,
  and its colors connect it to the map.

## D-019 — Color depth detection and fallbacks
- Date: 2026-12-04
- Status: Accepted (by the owner, 2026-12-06)
- Decision: tmdu detects 24-bit color support and falls back to the 256-color palette, then to no
  color. With no color, the box style is used. `NO_COLOR` is honored. `--color auto|always|never` and
  `--color-depth auto|truecolor|256` override detection. Rules in spec 12 §2.
- Why: Terminals differ (macOS Terminal.app has no 24-bit color), and the same command must give
  the best picture each terminal can show (N-5).

## D-020 — Own renderer on crossterm, no TUI framework
- Date: 2026-12-04
- Status: Accepted (by the owner, 2026-12-06)
- Decision: tmdu draws into its own grid of cells (character, foreground, background, bold) and
  writes only the rows that changed, inside synchronized-update markers. `crossterm` provides raw
  mode, the alternate screen, input events (keys, mouse, resize), and Windows console support. No
  TUI framework (such as ratatui) is used.
- Why: The treemap is a custom pixel picture, not a layout of widgets; a framework would add
  dependencies and indirection without helping. `crossterm` is the most widely used portable
  terminal layer and handles the Windows console differences.

## D-021 — Progressive scanning in the explorer
- Date: 2026-12-04
- Status: Accepted (by the owner, 2026-12-06)
- Decision: The explorer opens before the scan finishes and redraws as results arrive (at most 20
  times a second). The header shows progress (entries, bytes, elapsed time, rate). Folders still
  being scanned are marked, and their totals grow live. The user can navigate while the scan runs.
  Spec 11 §4.
- Why: A cold scan of a large disk can take many seconds, especially on encrypted or network
  filesystems where the scan waits on I/O. Showing results at once makes the wait useful.

## D-022 — Initial dependency set
- Date: 2026-12-04
- Status: Accepted (by the owner, 2026-12-06)
- Decision: The dependencies allowed at the start are listed in spec 05 §6, each with its purpose
  and license. Adding any other dependency is a decision recorded here, with the license checked
  (spec 15).
- Why: Lean (N-8). Every dependency is code to trust, update, and audit.

## D-023 — Release build profile
- Date: 2026-12-04
- Status: Accepted (by the owner, 2026-12-06)
- Decision: Release builds use `opt-level = 3`, `lto = "fat"`, `codegen-units = 1`,
  `panic = "abort"` (with a panic hook that restores the terminal first), `strip = "symbols"`, and
  no CPU-specific tuning (`target-cpu` stays the default). Build-machine paths are removed from the
  binary. A faster global allocator (`mimalloc`) is adopted only if the benchmarks in spec 13 show a
  gain on that platform, which is most likely on musl. Profile-guided optimization is R-015.
- Why: Whole-program optimization helps a tight scanning loop; panic-abort shrinks the binary.
  Scanning is limited by system calls, not CPU features, so CPU tuning would cost compatibility for
  nothing. musl's default allocator is known to be slow under many threads.

## D-024 — Performance targets measured, not assumed
- Date: 2026-12-04
- Status: Accepted (by the owner, 2026-12-06)
- Decision: Performance claims are backed by the benchmark method in spec 13: deterministic
  synthetic corpora, warm-cache and cold-cache runs, a "floor" benchmark (a bare parallel walk with
  the same backend) to measure tmdu's overhead, and comparison with `du` and well-known tools. Every
  optimization that adds complexity must show a measured gain on at least one platform.
- Why: The brief asks for every performance trick; measurement keeps the ones that work and drops
  the ones that only add code.

## D-025 — Test strategy
- Date: 2026-12-04
- Status: Accepted (by the owner, 2026-12-06)
- Decision: Unit tests, snapshot tests of rendered output (`insta`), property tests of the layout
  (`proptest`), scanner integration tests on real temporary folders on all six CI runners, and
  oracle-equivalence tests (D-012). Spec 18.
- Why: Rendering is easiest to check by its output; scanning is easiest to get subtly wrong per
  platform, so it is tested on each platform against a reference.

## D-026 — Continuous integration on all six targets
- Date: 2026-12-04
- Status: Accepted (by the owner, 2026-12-06)
- Decision: Every pull request runs: format check, Clippy with warnings as errors, `cargo-deny`, and
  the test suite on native GitHub runners for Linux x86_64 and ARM64, macOS Apple Silicon and Intel,
  and Windows x64 and ARM64. Workflows are in spec 16 §5.
- Why: The parity requirement (N-5) and per-OS fast paths can only be trusted if every target is
  tested on real hardware of its kind.

## D-027 — Release artifacts and install routes
- Date: 2026-12-04
- Status: Accepted (by the owner, 2026-12-06)
- Decision: Each release attaches archives for all six builds, `.deb` and `.rpm` packages for Linux,
  install scripts for macOS/Linux (`install.sh`) and Windows (`install.ps1`) that verify checksums and
  need no administrator rights, shell completions, a man page, checksums, build-provenance
  attestations, and an SBOM. Package-manager channels follow in this order: Homebrew tap (macOS and
  Linux), Scoop and winget (Windows), crates.io. Spec 16.
- Why: The brief asks for clean, easy installation on each OS. Each route here is the one users of
  that OS reach for first, and none needs administrator rights.

## D-028 — Supply-chain and repository protection
- Date: 2026-12-04
- Status: Accepted (by the owner, 2026-12-06)
- Decision: `Cargo.lock` is committed and every build uses `--locked`. `cargo-deny` checks licenses,
  security advisories (RustSec), banned crates, and that every crate comes from crates.io. Actions are
  pinned to full commit SHAs. Dependabot updates Cargo and Actions weekly. CodeQL, secret scanning
  with push protection, private vulnerability reporting, and OpenSSF Scorecard are on. Rulesets
  protect `main` and the `v*` tags. Details in spec 04 §Repository protection and spec 17.
- Why: The brief asks tmdu to do "all the right things to make it secure". These are the current
  well-established practices for an open-source Rust project on GitHub, and they cost little to keep.

## D-029 — Versioning and releases
- Date: 2026-12-04
- Status: Accepted (by the owner, 2026-12-06)
- Decision: Semantic Versioning. `0.x` releases are marked as pre-releases (replaced by D-065:
  they are betas, not marked as pre-releases). A release starts when
  the owner pushes a tag `vX.Y.Z` that must equal the version in `Cargo.toml`. CI builds everything
  and creates a **draft** GitHub Release; the owner reviews and publishes it. `CHANGELOG.md` is
  updated in the release's pull request.
- Why: Predictable versions for package managers, and a person always checks a release before
  anyone can download it.

## D-030 — Development process
- Date: 2026-12-04
- Status: Accepted
- Decision: Spec discipline, one branch and one pull request per working session, merge commits,
  pushes and merges only when the owner asks, a background agent for CI waits, and a commit gate
  that must pass before every commit. Spec 04.
- Why: The owner's established way of working; it keeps `main` always releasable and every decision
  traceable.

## D-031 — Developer tasks in `cargo xtask`
- Date: 2026-12-04
- Status: Accepted (by the owner, 2026-12-06)
- Decision: Tasks beyond plain `cargo` commands (the full gate, generating benchmark corpora,
  running benchmarks, packaging, generating completions, the man page, and the third-party notices)
  are subcommands of an `xtask` binary in the workspace, written in Rust, so they run identically on
  every OS. There are no shell scripts in the build, apart from the two user-facing install scripts.
- Why: Shell scripts differ between Linux, macOS, and Windows; Rust code doesn't. `xtask` is the
  common Rust convention.

## D-032 — Text safety for file names
- Date: 2026-12-04
- Status: Accepted (by the owner, 2026-12-06)
- Decision: Every file name is sanitized before it reaches the terminal: control characters, escape
  sequences, and Unicode bidirectional controls are shown as `?`, and names that are not valid
  Unicode are shown with `?` in place of the invalid parts. Spec 10 §8.
- Why: File names are untrusted input. A crafted name could otherwise move the cursor, change
  colors, reorder text on screen, or, in some terminals, send input back.

## D-033 — Windows: backup privilege when elevated
- Date: 2026-12-04
- Status: Accepted (by the owner, 2026-12-06)
- Decision: When tmdu runs elevated on Windows, it enables `SeBackupPrivilege` and opens directories
  with backup semantics, so it can list folders whose permissions would otherwise block an
  administrator. It never asks for elevation itself. Reading the NTFS master file table directly is
  a later, optional fast path (R-013).
- Why: Administrators scanning a whole drive expect a complete answer, as other Windows disk tools
  give. Requesting elevation automatically would be surprising for a command-line tool.

## D-034 — Bootstrap: the first commit goes directly to `main`
- Date: 2026-12-04
- Status: Accepted
- Decision: The first commit (this spec, the repository files, and the assistant's project setup) is
  made directly on `main` before the repository exists on GitHub, and is pushed when the repository
  is created (R-001). Every later change follows the pull-request process in spec 04.
- Why: A new repository needs a first commit on its default branch before branch protection and
  pull requests can exist.

## D-035 — Workspace layout, lints, and package metadata
- Date: 2026-12-04
- Status: Accepted (by the owner, 2026-12-06)
- Decision: The repository is a Cargo workspace: the root package `tmdu` plus the member `xtask`
  (`publish = false`), run through the alias `cargo xtask` in `.cargo/config.toml`. Shared
  settings (edition 2024, `rust-version = "1.100"`, MIT, repository URL) and lints live in
  `[workspace.package]` and `[workspace.lints]`. Lints: `unsafe_code = "deny"`; Clippy's `all` and
  `pedantic` groups as warnings (errors in the gate), except `module_name_repetitions`,
  `must_use_candidate`, `missing_errors_doc`, and `missing_panics_doc`, which are allowed;
  `undocumented_unsafe_blocks` and `unwrap_used` are denied. `clippy.toml` allows `unwrap` in tests
  and treats "TreeMap" as a word in doc comments. `rust-toolchain.toml` uses the `minimal` profile
  plus `rustfmt` and `clippy`, and lists the six targets. A `build.rs` passes the target triple to
  `--version` and embeds the third-party notices (spec 15 §4). Package metadata: keywords
  `disk-usage`, `treemap`, `du`, `tui`, `cli`; categories `command-line-utilities`, `filesystem`;
  the published crate leaves out `spec/`, `xtask/`, `.github/`, `.claude/`, and `CLAUDE.md`.
- Why: Pedantic catches real mistakes in casts and API shape; the four allowed lints mostly ask for
  boilerplate. One workspace keeps `xtask` on the same lockfile, lints, and toolchain. The minimal
  profile avoids downloading documentation nobody uses.

## D-036 — `--json` names its file only with `=`
- Date: 2026-12-04
- Status: Accepted (by the owner, 2026-12-04)
- Decision: `--json` takes an output file only in the form `--json=FILE`. `tmdu --json ~/Music`
  scans `~/Music` and writes JSON to standard output; `tmdu --json=scan.json ~/Music` writes to
  `scan.json`. The help shows the option as `--json[=<FILE>]`.
- Why: With an optional value, `tmdu --json PATH` was ambiguous: the folder could be taken as the
  output file, and tmdu would then overwrite a file the user meant to scan. Requiring `=` removes
  the ambiguity, and the common case (JSON to standard output) stays the shortest to type.

## D-037 — Build paths removed with `--remap-path-prefix`
- Date: 2026-12-04
- Status: Accepted (by the owner, 2026-12-06)
- Decision: Release builds (the release workflow and `cargo xtask dist`) set
  `RUSTFLAGS="--remap-path-prefix=<cargo registry src>=/cargo --remap-path-prefix=<checkout>=/tmdu"`.
  Cargo's `trim-paths` profile option, the cleaner way, is not stable in Cargo 1.100.1; it replaces
  this once it is stable.
- Why: D-023 requires build-machine paths to be removed. A plain release build of the skeleton
  contained 20 paths under the builder's home folder (in panic locations); with the two prefixes it
  contained none (measured 2026-12-04 on Linux).

## D-038 — Help and version output
- Date: 2026-12-04
- Status: Accepted (by the owner, 2026-12-04)
- Decision: `-h` shows the short help and `--help` the long help, which adds a description and the
  notes on sizes, links, mounts, and platforms (spec 11 §1). Help text is lowercase, as in spec
  11 §1, with allowed values written inline (`auto | shaded | boxes | list [default: auto]`) and
  lines at most 100 columns wide. `-V`/`--version` prints `tmdu <version> (<target triple>, <backend>
  backend)`, for example `tmdu 0.1.0 (x86_64-unknown-linux-musl, portable backend)`, where the
  backend is the one `--backend auto` picks on that build. Until scanning exists (R-004), any other
  run prints `tmdu: scanning is not built yet in this development version` and exits with code 1.
- Why: The output matches the spec's help text; inline values are shorter than clap's
  `[possible values: …]` and keep every line of `-h` under 100 columns. Naming the target and
  backend in `--version` answers the first questions of most bug reports.

## D-039 — Merge settings applied when the repository was created
- Date: 2026-12-04
- Status: Accepted (by the owner, 2026-12-06)
- Decision: The repository settings "merge commits only" (squash and rebase merging turned off) and
  "delete merged branches" from spec 04 §Repository protection were applied in R-001, when the
  repository was created, instead of waiting for R-003. The rulesets still wait for R-003.
- Why: These settings don't depend on CI check names, and applying them early means the first pull
  request can't be squashed by accident.

## D-040 — CI installs its toolchain with rustup only
- Date: 2026-12-04
- Status: Accepted (by the owner, 2026-12-06)
- Decision: CI jobs install the pinned toolchain with `rustup toolchain install` (reading
  `rust-toolchain.toml`), installing `rustup` first on a runner image that lacks it, and build
  `cargo-deny` with `cargo install --locked`. No third-party Actions for toolchains or caching:
  the only Actions are `actions/checkout`; `ossf/scorecard-action` and
  `github/codeql-action/upload-sarif` in the Scorecard workflow; `github/codeql-action/init` and
  `analyze` in the CodeQL workflow (D-041); and `actions/upload-artifact` for the Scorecard and
  benchmark results. Each is pinned to a full commit hash and listed in spec 16 §7. (Since then:
  ClusterFuzzLite's Actions, the one exception, D-063; GitHub's own `actions/download-artifact`
  and `actions/attest-build-provenance` for releases, D-064; `rustup` itself comes from a checked
  download, D-062.) Every checkout
  sets `persist-credentials: false`. A cache can be added later as its own decision if CI time
  becomes a problem.
- Why: Each Action is code that runs with the repository's token; fewer of them means less to pin,
  update, and trust (D-028). `rust-toolchain.toml` already says exactly what to install, so a
  toolchain Action would add nothing.

## D-041 — CodeQL advanced setup, so Rust is scanned
- Date: 2026-12-04
- Status: Accepted
- Decision: Code scanning uses CodeQL **advanced setup**: the workflow `.github/workflows/codeql.yml`
  analyzes Rust, the Actions workflows, and Python (the hook script) with `build-mode: none`, on pull
  requests, on pushes to `main`, weekly, and on demand. GitHub's default setup is turned off. This
  replaces "CodeQL default setup" in spec 04 and spec 16.
- Why: GitHub's default setup can't analyze Rust (its API offers only Actions, C/C++, C#, Go,
  Java/Kotlin, JavaScript/TypeScript, Python, Ruby, and Swift, as of 2026-12-04), so it would have
  left all of tmdu's code unscanned. Default and advanced setup can't run together. The owner chose
  advanced setup over leaving Rust out.

## D-042 — The portable scanner and the first working mode
- Date: 2026-12-04
- Status: Accepted (by the owner, 2026-12-04)
- Decision: R-004 builds the engine with one worker thread running the portable backend on every
  platform; `--backend auto` means `portable` until the fast backends exist (R-006 to R-008), and
  `-j` has no effect yet. The worker sends one record per directory before queueing its
  subdirectories, as the parallel engine will. JSON mode (`--json`) is the first mode that works;
  any other run says `tmdu: only --json works yet in this development version` and exits with code
  1 until print mode exists (R-005; that message is gone since D-046). Counting rules, made explicit: a directory's file and directory
  counts are of everything below it, not itself; the scan's error total is unreadable directories
  plus entries whose metadata could not be read. Measured on Linux (ext4, 7.07 million entries):
  the portable scan of `/` took about 35 s on one thread, and its disk-usage total matched `du -s -B1`
  to the byte on smaller folders.
- Why: The oracle has to exist before the fast backends it checks (spec 06 §7), and one thread keeps
  it obviously right. JSON exercises the whole scanner without the renderer, so it can be tested
  now.

## D-043 — JSON layout and details
- Date: 2026-12-04
- Status: Accepted (by the owner, 2026-12-04)
- Decision: JSON is written as **one line** (no indentation) followed by a newline; tools such as
  `jq` format it for reading. Keys come in the order of spec 11 §6. `flags` is left out when empty,
  for the root too. Every directory within `--json-depth` has a `children` array, even an empty one;
  `--json-depth N` leaves out the children of directories at depth N (the root is depth 0). The
  root's `name` is the last component of the absolute starting path (`/` for the filesystem root).
  Besides what JSON requires, strings escape DEL, C1 controls, and bidirectional controls as
  `\uXXXX`, so printing the JSON to a terminal is safe (D-032). If the output file can't be written,
  tmdu reports it and exits with code 1.
- Why: Indentation roughly doubles the size of a large scan and every consumer is a program. The
  extra escaping costs nothing for programs and protects people who `cat` the file. Exit code 1 is
  for a failure that is neither a usage error nor an unreadable starting folder (spec 11 §7).

## D-044 — Mount classification in the portable backend
- Date: 2026-12-04
- Status: Accepted (by the owner, 2026-12-04)
- Decision: A subdirectory is checked as a possible mount point only when its device number
  differs from its parent's. **Linux:** `/proc/self/mountinfo` is read once per scan; a directory
  whose path is a mount point there gets the class of its filesystem type (spec 07 §2), and one that
  isn't (a btrfs subvolume) belongs to its parent's mount. If mountinfo can't be read, every new
  device counts as a normal mount. **macOS:** `statfs` gives the filesystem type, whether it is
  local, and where the volume is mounted: `devfs`, `autofs`, and `fdesc` are virtual; `nfs`,
  `smbfs`, `afpfs`, `webdav`, `ftp`, `cifs`, and anything not local are network; a volume mounted at
  `/` or under `/System/Volumes/` belongs to the system's volume group and counts as part of `/`
  (so `-x` doesn't stop at firmlinked folders such as `/Users`); `/System/Volumes/Data` met below
  the start is skipped as a duplicate view (spec 08 §4). **Windows:** another volume is never
  entered (spec 09 §2). The fast backends (R-006, R-007) may refine this with mount ids and
  volume-group attributes, and must classify the same way.
- Why: Device numbers are what `std` offers on every Unix. Looking the path up in mountinfo avoids
  treating btrfs subvolumes as boundaries, as spec 06 §4 requires. On macOS, the mount-on path is a
  simple and reliable sign of the system volume group without `getattrlist`.

## D-045 — Windows portable backend: fallbacks
- Date: 2026-12-04
- Status: Accepted (by the owner, 2026-12-04)
- Decision: The Windows portable backend opens each entry for attributes only and reads
  `FileStandardInfo`, `FileAttributeTagInfo`, and, where supported, `FileIdInfo`. An entry is a
  link only if it is a reparse point with a name-surrogate tag (spec 09 §2); other reparse points
  are files or folders. If an entry can't be opened even for attributes (some locked system files),
  its listed size is used for both sizes and it has no identity for hard-link dedupe; it is not
  counted as an error. Without `FileIdInfo` (FAT), there is no dedupe, which is right on filesystems
  without hard links. The fast backend (R-008) avoids opening files altogether.
- Why: A file the scan can see but not open still uses space; showing its listed size is closer to
  the truth than skipping it.

## D-046 — Print mode details
- Date: 2026-12-04
- Status: Accepted (by the owner, 2026-12-04)
- Decision: Print mode (spec 11 §3) is the first picture tmdu draws. Until the explorer exists
  (R-010), a run on a terminal gets print mode too, instead of an error (no longer so since D-050).
  Details chosen while building it:
  - With no color, the output has **no escape sequences at all**, not even bold, and no trailing
    spaces, so it can be saved or pasted as plain text.
  - **Header:** the path is shortened from the left with `…` when the line is too wide, so the
    totals stay; seconds have one decimal (`1.2s`); counts are singular when 1 (`1 file`, `1 dir`,
    `1 mount skipped`).
  - **List:** one blank column separates the percent from the bar; the swatch is left out without
    color (it would be the same block on every row); the count column says `1 file` for one file,
    `unreadable` for unreadable folders, the reason for skipped mount points (`network`, `virtual`,
    `image`, `other filesystem`, `duplicate view`), and `scanning…` while a folder is still being
    scanned (explorer). The "more" line is singular for one (`… 1 more item (4.0 KiB)`).
  - **Extension mode** lists the top extensions; files without an extension are ranked together as
    `(none)`.
  - An empty folder, or one whose size is 0, prints `(empty)` in place of the map.
  - The progress line on standard error uses only carriage returns and spaces, so it works on any
    console, including one without escape-sequence support.
  - `-W` accepts 20 to 1,000 columns, `-H` 2 to 1,000 rows, and `-d` at least 1; other values are
    usage errors (exit code 2).
  - Ctrl-C during the scan ends tmdu through the default signal handling (code 130 in Unix
    shells). A handler that erases the progress line was planned for R-010; D-051 leaves it out.
- Why: These are the small choices spec 10 and 11 left open. Plain output without escapes is what
  `| less`, files, and bug reports need. Shortening the path keeps the numbers people look for.
  Showing the reason for a skipped mount answers "why is this folder empty?" where it is asked.

## D-047 — 256-color output uses the colors terminals really show
- Date: 2026-12-04
- Status: Accepted (by the owner, 2026-12-04)
- Decision: In 256-color mode each color becomes the **nearest** color of the 256-color palette:
  per channel, the nearest of the cube levels 0, 95, 135, 175, 215, 255 that terminals actually
  display; for nearly neutral colors (channels within 24 of each other), the 24-step gray ramp when
  it is nearer. This replaces the even-step formula `round(c / 255 × 5)` of spec 10 §9.
  Still to be checked on macOS Terminal.app itself (R-025); the decision stands until then.
- Why: The cube's levels are not evenly spaced, so the even-step formula picked colors far brighter
  and paler than intended (a dark blue tile came out sky blue). Nearest-level mapping keeps the
  shaded style close to its 24-bit look, checked by rendering both snapshots side by side. Gray is
  used only for near-grays, so dim tinted tiles keep their hue.

## D-048 — Color detection edge cases
- Date: 2026-12-04
- Status: Accepted (by the owner, 2026-12-04)
- Decision: Two clarifications of spec 12 §2: `TERM=dumb` gives no color only with `--color auto`
  (with `--color always`, detection falls through to 256 colors); and on Windows, if
  virtual-terminal processing can't be enabled on a console, tmdu uses no color unless `--color
  always` is given. Print mode enables virtual-terminal processing (through `crossterm`) only when
  standard output is a console.
- Why: `--color always` is an explicit request and should not be overridden by a guess. A console
  that can't interpret escape sequences would print them as garbage (spec 12 §5).

## D-049 — Renderer internals and rendering tests
- Date: 2026-12-04
- Status: Accepted (by the owner, 2026-12-04)
- Decision: The squarified layout stores rectangles by their **edges** rather than position and
  size, so neighbors share the same floating-point edge exactly and rounding never leaves a gap or
  an overlap (spec 10 §1). A frame cell holds one grapheme (a character, or a longer cluster kept in
  a side list) plus the second half of wide graphemes. Renderers draw from a shared `Scene` (tree,
  current folder, color mode, extension ranking) and return their cells plus a hit map for the
  explorer. In the shaded style the depth-1 rest tile gets the darker top-level seam like other
  depth-1 tiles. `scan::synthetic` builds trees in memory for tests and benchmarks. Print snapshots
  (spec 18 §5) cover a representative set instead of every combination: box style without color at
  40 × 12, 80 × 24, 120 × 40, and 200 × 60; nested boxes (depths 2, 3); boxes with color; the list
  in both unit systems; shaded in 24-bit at two sizes, in 256 colors, and by extension; boxes by
  extension; and JSON of the same tree. Dependencies added, all from spec 05 §6: `crossterm` (only
  its `windows` feature until the explorer needs events), `unicode-width`, `unicode-segmentation`,
  and, for tests, `insta` and `proptest`.
- Why: Every combination at every size would be over a hundred snapshots, up to about 400 KB each
  in 24-bit color at 200 × 60, too large to review; the chosen set exercises each code path. Keeping
  `crossterm` minimal until R-010 avoids pulling in its event stack early.

## D-050 — Explorer details
- Date: 2026-12-04
- Status: Accepted (by the owner, 2026-12-04)
- Decision: The explorer (spec 11 §4) runs when standard input and output are both terminals and
  `--print` is not given (on Windows, also only when the console accepts escape sequences; otherwise
  print mode, spec 12 §5). Details chosen while building it:
  - **Header:** while scanning, the whole scan's progress (`scanning… <entries> · <size> ·
    <elapsed>s · <rate>/s`); after, the **current folder's** size and file count.
  - **Status line:** `<path below the current folder>  <size>  <percent>%` with one decimal, then
    for folders `<n> files  <n> dirs`, then each flag as `  · <flag name>` and `  · scanning…`
    while it is still being scanned. Hovering an outline, a rest tile, or a "+N more" box shows
    the selection instead. A click also moves the hover to where it was made.
  - **Messages** stay until the next key or click: `not a folder`, `empty folder`, `unreadable
    folder`, `at the starting folder`; `+ and - set the box style's levels: press s for boxes` (in
    the shaded style); `color by extension is for the shaded style: press s` (in the box style);
    `the shaded style needs a terminal with color` (`s` without color); `showing apparent sizes` /
    `showing disk usage` (`a`).
  - **Without color** the explorer uses only bold: the selected list row is bold and marked with
    `▶` in the swatch column; the selected box's outline and labels are bold. The shaded style is
    not available, as in print mode.
  - **Selection in the map:** when the selected item is too small for its own tile (it is in the
    rest tile or a "+N more" box), that tile stays lit instead of everything being dimmed.
  - In extension mode the list still shows the folder's items (it is what selection and opening
    act on), with gray swatches and bars (spec 10 §6); the legend row shows the extensions.
  - `--style list` starts with the list alone (view *list only*); `--style boxes` starts in the box
    style colored by top-level item. `-W`, `-H`, and `-n` apply to print mode only.
  - The `?` overlay and `tmdu --help` show the same key and mouse tables, from one text.
  - Quitting (`q`, `Esc`, Ctrl-C) exits with code 0.
- Why: These are the choices spec 11 §4 left open. The current folder's totals are what the user
  is looking at once the scan is done. Bold and a marker keep the selection visible where colors are
  turned off. Lighting the rest tile shows where a small item lives rather than blanking the map.

## D-051 — Explorer internals and tests
- Date: 2026-12-04
- Status: Accepted (by the owner, 2026-12-04)
- Decision:
  - **Event loop:** each turn merges scan records for at most 25 ms, redraws at once after input and
    at most 20 times a second otherwise, then waits for input (briefly while scanning, indefinitely
    when idle). While the current folder is still being scanned its layout is rebuilt at most every
    `max(50 ms, 4 × the last build's time)`; selection and hover only re-encode cells from the
    cached layout (pixel colors, hit map, label cells, top-level outlines).
  - **Redraws:** a changed row is written as cursor position, erase line (`CSI 2K`), then the row.
    Erasing first, not after, because erasing after a row that fills the width would clear its last
    cell (the cursor waits on that cell before wrapping). (Replaced by D-072: only changed cells
    are written, with no erase before them.)
  - **Windows code page:** not changed (spec 12 §5 said it would be). Rust's standard output writes
    to a console as UTF-16 (`WriteConsoleW`), so the code page does not affect what is shown, and
    changing it would need `unsafe` outside the scanner modules (spec 17 §3).
  - **Ctrl-C in print mode** keeps the default signal handling: catching it would need a signal
    crate as a direct dependency, and the progress line left behind is harmless.
  - `crossterm` gains its `events` feature (keys, mouse, resize), which brings `mio` and
    `signal-hook` (MIT or Apache-2.0) as indirect dependencies; `cargo deny` passes.
  - **Tests:** explorer snapshots from `view::compose` after scripted keys and mouse actions
    (`tests/explorer_snapshots.rs`; spec 18 §5), with a partial tree from
    `scan::synthetic::build_partial`; unit tests of key mapping and state. CI's smoke test also runs
    print mode with and without color and JSON mode on every runner, and on Linux and macOS starts
    the explorer in a pseudo-terminal (`.github/scripts/explorer-smoke.py`), sends keys, and checks
    that it draws, exits with code 0, and restores the terminal.
- Why: Measured on `/usr` (1.8 million entries, warm cache, release build): the explorer finished
  the scan in 5.2 s while redrawing about 18 times a second, against 5.6 s for print mode, so live
  drawing does not slow the scan. A pseudo-terminal test is the only way to check the terminal is
  restored; Python's `pty` module avoids a new Rust dependency or `unsafe` code.

## D-052 — Parallel engine and Linux backend details
- Date: 2026-12-04
- Status: Accepted (by the owner, 2026-12-04)
- Decision:
  - **Engine** (spec 05 §4) as designed: per-worker LIFO queues, a global injector for the root,
    stealing, an atomic count of outstanding jobs, a 64-way sharded hard-link set (`rustc-hash`).
    Idle workers wait on a condition variable with a 2 ms timeout, which bounds the cost of a missed
    wake-up. A worker that panics cancels the scan so the others don't wait forever.
  - **Not yet:** sending very large directories in 64K-entry chunks, and checking cancellation inside
    a directory (it is checked before each one). Both need the tree to accept a directory in several
    records; they move to R-026. A directory of 100,000 entries is listed in tens of milliseconds.
  - **Backend choice:** `--backend auto` is the Linux backend on Linux and the portable one
    elsewhere until R-007 and R-008. The portable backend always runs on one thread, whatever `-j`
    says, so the oracle stays obviously right. `--version` names the `auto` backend.
  - **Linux backend** (spec 07): `openat` + `getdents64` (128 KiB per-thread buffer) + `statx`
    relative to the open directory, all through `rustix`'s safe wrappers, so `scan/linux.rs` has no
    `unsafe` code. Differences from spec 07 §1–3:
    - Every entry is measured with `statx`, since its sizes are needed anyway, so `d_type` is not
      used; `STATX_MNT_ID` is asked for every entry (it costs nothing extra).
    - The starting folder's metadata comes from `statx` on its path (nothing is open yet).
    - The `fstatat` fallback for kernels without `statx` is chosen per call on `ENOSYS`;
      `rustix` remembers the answer, so it costs one failed call.
    - `RLIMIT_NOFILE` is not raised: a worker holds one directory open at a time, so at most
      32 descriptors are open. (Revised by D-053: up to 256 more are kept for subdirectories.)
    - Paths longer than the kernel accepts (`ENAMETOOLONG`) are opened a piece of under 3,800
      bytes at a time, each relative to the last.
    - A mount id missing from the table read at startup (mounted during the scan) counts as a
      normal mount.
  - **Not yet ([measure], R-009):** more threads on network filesystems, the spinning-disk rules of
    spec 07 §4, and `mimalloc`.
  - **Tests** (spec 18 §3–4): every scanner fixture is scanned by the portable backend, by the
    fast backend on one thread (trees must be identical, hard-link choice included), and on eight
    threads (identical except which name of a hard-linked file carries its size), and its total is
    compared with `du -sk` on Linux and macOS. New fixtures: a wide tree with hard links across 60
    folders, a 2,000-deep chain whose path is about 24,000 bytes (Linux; built with `mkdirat` and
    `openat`), and cancellation. The privileged mount fixtures (tmpfs, overlay, proc) are built by
    `.github/scripts/make-mounts.sh` under `sudo` on the Linux runners and checked with both
    backends, by default and with `-x` and `--all-mounts`; overlay replaces squashfs, which would
    need `squashfs-tools` on the runner. The `realistic` corpus comparison comes with the corpus
    generator in R-009.
- Why: Measured on an Intel i7-6700K (4 cores, 8 threads), ext4 on NVMe, Linux 6.8, warm cache,
  release build, `--json` to `/dev/null`:

  | Folder (entries) | portable | linux `-j1` | linux `-j4` | linux (8 threads) | `du -s` |
  |---|---|---|---|---|---|
  | `/usr` (1.81 M) | 6.00 s | 5.44 s | 1.69 s | **1.36 s** | 5.67 s |
  | `/` (7.09 M) | 25.98 s | | | **6.14 s** | |

  4.4× faster than the oracle on `/usr` and 4.2× on `/`. Peak memory is unchanged within 5%
  (764 MB against 733 MB on `/`). Both backends gave the same totals on `/usr`, to the byte. On
  `/` the JSON output of the first run (one 589 MB file, written to the scanned disk) accounted for
  the only difference. Mount ids make `-x` stop at bind mounts and ignore btrfs subvolumes, as
  spec 06 §4 asks.

## D-053 — Linux: open subdirectories relative to the parent's handle
- Date: 2026-12-05
- Status: Accepted (by the owner, 2026-12-05)
- Decision:
  - After the Linux backend lists a directory, it keeps the directory's open handle for its
    subdirectories: the engine passes it, unopened, inside each subdirectory's job
    (`DirJob::parent`, a type-erased `Arc` set through `RecordBuilder::keep_for_children`), and
    the backend opens the subdirectory with `openat(parent, name)`, one path component. The handle
    closes when the last of those jobs is done.
  - At most **256** handles are kept at once (an atomic count, released on drop); past that a
    directory is listed as before and its subdirectories are opened by full path. With 32 workers,
    a scan holds at most 288 descriptors, under the usual soft limit of 1,024, so
    `RLIMIT_NOFILE` is still left alone.
  - Opening by full path (in pieces past 3,800 bytes, D-052) remains for the starting folder and
    for directories whose parent kept no handle.
  - Revises D-052's "a worker holds one directory open at a time".
- Why: Opening every directory by its full path costs a walk of every component, so a chain
  N folders deep costs O(N²). The first benchmark run (D-054) found the Linux backend **12× slower
  than `du -s`** on `deep-5k` (1.075 s against 0.088 s). With relative opens: 0.089 s, the same as
  `du`. On the realistic corpus and on `/usr` the change is neutral (30 and 10 runs: 59.1 ms against
  59.5 ms on `realistic-100k`, 569 against 560 ms on `realistic-1m`, 1.046 against 1.055 s on
  `/usr`; each within one standard deviation). It is also safer: a folder replaced by a link
  after its parent was listed can no longer redirect a path walk (spec 17 §2). Keeping every
  handle without a cap could run out of descriptors in wide trees; raising the limit was the
  alternative, rejected as more intrusive.

## D-054 — Benchmark corpora, the floor, and the bench workflow
- Date: 2026-12-05
- Status: Accepted (by the owner, 2026-12-05)
- Decision:
  - **Corpora** (spec 13 §3) are generated by `src/corpus.rs` in the library, so `xtask` and the
    oracle test share it (the binary never calls it, and LTO leaves it out). A corpus is named
    `<shape>-<size>` (`realistic-1m`, `flat-200k`, `deep-5k`, `hardlinks-50k`; `k` and `m`
    suffixes). It is planned in memory from a seed with **integer arithmetic only** (SplitMix64,
    geometric streaks for every heavy tail, no floating-point library functions), so a seed gives
    the same tree on every platform; a snapshot test pins `realistic-10k`.
  - **Realistic shape:** each folder takes a heavy-tailed number of files, and its remaining
    budget is split among subfolders with heavy-tailed weights; the number of subfolders grows
    with the cube root of the budget, which keeps the depth like a real home folder's. Depth is
    capped at 24. Names come from a word list (with some non-ASCII words) plus a number that keeps
    them unique in their folder, and extensions from a weighted list of 24 (code, objects, pictures,
    media, archives), each with its own size class; about 3% of files are empty and 0.5% are
    symlinks. `realistic-1m` has 9.8% folders, a mean depth of 7.9, and its deepest entry at 21; a
    real home folder here (463,000 entries) has 11%, 9.1, and 21.
  - **Sizes on disk:** files get their length with `set_len` and no data, so a corpus takes almost
    no space where the filesystem keeps sparse files. `Plan::create` checks that first (on Unix, a
    16 MiB probe file must use under 1 MiB); where it doesn't (Windows NTFS, ecryptfs), sizes are
    capped at 4 KiB. A scan's cost doesn't depend on file sizes. Deep corpora are created through
    open folder handles on Linux and macOS, where a full path can't exceed `PATH_MAX`.
  - **`cargo xtask corpus <name> [--seed N] [--out DIR]`** creates one (default
    `target/corpus/<name>`) and leaves a stamp file beside it, so `bench` reuses it.
  - **The floor** is `scan::count`: the real scan's backend and threads, with the records counted
    and dropped instead of merged. `cargo xtask floor <dir>` runs it from `xtask`'s release build.
  - **`cargo xtask bench`** builds tmdu and `xtask` in release mode (optionally `--target`),
    creates the corpora (`--corpus-dir`), and runs hyperfine (`-N`, 3 warm-up runs, 10 measured)
    on: the floor, tmdu in print mode (`-p --color never -W 120 -H 40`), tmdu `-j 1`, the
    portable backend, and `du -s` on Unix; `--quick` runs `realistic-100k` with 5 runs and only
    the floor and tmdu; `--baseline <binary>` adds another tmdu build (main's, on pull requests);
    `--cold` drops the file cache before each run (`sudo`). It writes a Markdown table
    (`target/bench/summary.md`, and the GitHub job summary) with P-1, P-2, and P-3.
  - **Memory (P-3) comes from hyperfine 2.0**, which records each run's peak resident memory on
    every platform; tmdu needs no `TMDU_TRACE` memory report and no `unsafe` code for it. P-3 is
    gated only on `realistic-1m` (`--max-bytes-per-entry`), because smaller corpora are dominated
    by the process's fixed memory; P-8 by `--max-binary-size`.
  - **`bench.yml`** runs weekly and on demand on the six runners: `realistic-1m` and `flat-200k`
    warm, gating P-3 at 80 and P-8 at 5,000,000 bytes, and `realistic-1m` cold on Linux and
    macOS; Linux is measured as shipped, as the musl build. Pull requests that touch the scanner,
    the renderers, or the benchmark code run the quick comparison with a build of `main`. It is
    never a required check.
  - The oracle-equivalence test now includes `realistic-100k` (spec 18 §4).
- Why: Integer-only planning is the simplest way to make the same corpus everywhere; floating-point
  `ln`/`exp` may differ in the last bit between platforms. Real sizes would need over 100 GB for
  `realistic-1m`. Measuring memory inside tmdu would need platform calls (`getrusage`,
  `GetProcessMemoryInfo`) in `unsafe` code that spec 17 keeps out of the main code. The
  `ecryptfs` cap came from experience: the first corpus on an encrypted home folder took 21 GB.

## D-055 — No `mimalloc` for now
- Date: 2026-12-05
- Status: Accepted (by the owner, 2026-12-05)
- Decision: tmdu keeps each platform's own allocator. `mimalloc` is not added (spec 05 §6 keeps it
  as an option for later).
- Why: Measured on the static musl build, where it was expected to help most (D-023), on
  `realistic-1m` (Intel i7-6700K, 8 threads, ext4 on NVMe, warm cache):

  | Build | tmdu | Bytes per entry (P-3, target 80) |
  |---|---|---|
  | glibc, system allocator | 0.565 s | 77 |
  | musl, system allocator | 0.745 s | 74 |
  | musl, `mimalloc` 0.1.52 (v3) | 0.584 s | 207 |
  | musl, `mimalloc` without huge pages | 0.602 s | 146 |
  | musl, `mimalloc` v2 without huge pages | 0.600 s | 124 |

  `mimalloc` wins back most of musl's 32% time penalty but breaks P-3 in every configuration
  (it keeps per-thread pages, and the records are allocated on workers and freed on the tree
  owner's thread). Without it the musl build already meets P-1 (1.06× the floor), P-2 (4.35×
  faster than `du -s`), and P-3. It would also add a C build (`cc`, a musl C compiler) to every
  Linux build. Fewer allocations per directory in the engine would help musl without these
  costs (R-028). macOS and Windows were not measured; their allocators are not known to be slow.

## D-056 — Windows backend details
- Date: 2026-12-05
- Status: Accepted (by the owner, 2026-12-06)
- Decision:
  - **The backend** (spec 09, `scan/windows.rs`) is `--backend auto` on Windows. Each folder is
    opened once by its path (`OpenOptions` with `FILE_LIST_DIRECTORY | FILE_READ_ATTRIBUTES |
    SYNCHRONIZE`, sharing read, write, and delete, `FILE_FLAG_BACKUP_SEMANTICS |
    FILE_FLAG_OPEN_REPARSE_POINT`; the standard library adds the `\\?\` prefix to long paths) and
    listed with `GetFileInformationByHandleEx` and `FileIdExtdDirectoryInfo` into a 256 KiB
    per-thread buffer of 8-byte words. No file is opened.
  - **Fallbacks**, remembered for the scan: `FileIdBothDirectoryInfo` (64-bit ids; the reparse
    tag is in `EaSize`, MS-FSCC 2.4) when the first call says the class is unsupported, then the
    **portable backend** for every directory, instead of `FindFirstFileExW`: such volumes are rare
    (old FAT drivers, some network filesystems), and the oracle is already right for them.
  - **The records are parsed by `scan/dirinfo.rs`**, plain bounds-checked code with no `unsafe`
    and no platform `cfg`, so it is unit-tested on every runner, including malformed buffers. Its
    field offsets are checked against `windows-sys`'s structs at compile time. The same module
    decides kinds (a reparse point is a link only if its tag is a name surrogate) and the cloud
    placeholder flag.
  - **A folder's own size** comes from `FileStandardInfo` on the handle already open for listing
    (one call per folder), carried in the record (`Record::own`) and applied by the tree in place
    of what the parent's listing said, so it matches the oracle; a listing may report less for a
    folder than its own record.
  - **Hard links:** the listing has no link count, so on a volume with `FILE_SUPPORTS_HARD_LINKS`
    every file's id (volume serial number, 128-bit file id) goes into the dedupe set: the engine
    checks entries whose link count is unknown but whose identity is known. The set stores full
    identities for now, about 32 bytes per file plus the set's overhead rather than the 12 of spec
    13 P-3; folding them to 64 bits waits for a Windows memory measurement (R-009).
  - **Backup privilege (D-033):** `SeBackupPrivilege` is enabled once per process with
    `AdjustTokenPrivileges` if the token holds it, which only an elevated one does; there is no
    separate elevation check, since enabling a privilege the token lacks changes nothing.
  - **Not yet:** opening subfolders relative to the parent's handle (`NtCreateFile` with a root
    directory, the Windows form of D-053) and the buffer-size and thread-count [measure] items
    of spec 09 wait for Windows benchmark numbers.
  - `windows-sys` gains its `Win32_Security` and `Win32_System_Threading` features (the same
    crate and license).
- Why: Spec 09 asks for one system call per batch of entries; the oracle opens every file. The
  portable fallback keeps rare volumes correct with less code than a third listing method.
  Measuring each folder's own size costs one call per folder (about a tenth of the entries) and
  keeps the oracle comparison exact.

## D-057 — macOS backend details
- Date: 2026-12-06
- Status: Accepted (by the owner, 2026-12-06)
- Decision:
  - **The backend** (spec 08, `scan/macos.rs`) is `--backend auto` on macOS, named `macos` in
    `--version` and JSON. Folders are opened with the code the Linux backend uses, moved to
    `scan/unix.rs`: relative to the parent's kept handle (D-053), or by path in pieces of under
    900 bytes when longer than macOS's 1,024-byte `PATH_MAX`.
  - **Listing:** `getattrlistbulk` into a 256 KiB per-thread buffer, asking for
    `ATTR_CMN_RETURNED_ATTRS | NAME | ERROR | OBJTYPE | FLAGS | FILEID` and
    `ATTR_FILE_LINKCOUNT | TOTALSIZE | ALLOCSIZE` (sizes over all forks, as spec 08 §1 says).
    Unlike spec 08 as first written, **without `FSOPT_PACK_INVAL_ATTRS`**: then only returned
    attributes are packed, so the returned bitmap says exactly where each field is. A bitmap with
    anything not asked for is treated as malformed rather than guessed at. `ATTR_CMN_ERROR` comes
    right after the bitmap, as in the man page's example.
  - **Only regular files are measured from the listing.** Folders, links, other entries, and
    entries with an error or missing attributes are measured with `fstatat` relative to the open
    folder, exactly as the oracle's `lstat`. Unlike spec 08 as first written, there are no
    directory attributes and no `ATTR_DIR_MOUNTSTATUS`: `fstatat` gives a folder the device
    number the oracle sees, including at mount points (where the listing may describe the covered
    folder) and firmlinks, and its own sizes, so mount classification and folder sizes match the
    oracle with no special cases. It costs one call per folder, about a tenth of the entries.
    A file's identity is its directory's device and `ATTR_CMN_FILEID` (the inode number, as
    `st_ino`).
  - **Parser:** `scan/attrbuf.rs`, plain bounds-checked code with no `unsafe` and no platform
    `cfg`, unit-tested on every runner with buffers packed as the kernel packs them, and with
    malformed ones. Its attribute bits are checked against `libc` at compile time. The only
    `unsafe` block is the `getattrlistbulk` call.
  - **Fallback:** `ENOTSUP` or `EINVAL` on a folder's first call lists that folder with the
    portable backend, as on Windows (D-056), rather than with a `getdirentries` path.
  - **Open files:** the soft open-file limit is raised once to `min(hard limit, 10,240)`
    (`OPEN_MAX`); at most a quarter of the limit, and never more than 256, handles are kept for
    subdirectories.
  - **Dependencies:** `libc` (already listed in spec 05 §6 for this) is added on macOS;
    `rustix` gains its `process` feature, for `getrlimit` and `setrlimit` (the same crate and
    license).
  - **Not yet:** the [measure] thread cap of spec 08 §2 and checking the backend against the
    oracle on a real system volume (resource forks and compressed files, whose all-forks sizes
    can differ from `lstat`'s data-fork sizes) wait for a Mac (R-025). Directory hard links on HFS+
    (spec 08 §6) are not handled yet. The summary does not yet name privacy-protected folders
    separately (spec 08 §3); they count as unreadable. (Since D-060 it does.)
- Why: Spec 08 asks for no per-file `lstat`; files are most of a tree, so measuring only folders
  and links with `fstatat` keeps most of the gain while staying exactly as right as the oracle.
  Parsing by the returned bitmap removes any doubt about where packed invalid attributes go.

## D-058 — Linux: huge folders measured by several threads
- Date: 2026-12-06
- Status: Accepted (by the owner, 2026-12-06)
- Decision: (R-027) The Linux backend measures a folder's first 4,096 entries as it reads them, as
  before. Past that, it collects the remaining names, then measures them on several threads: this
  worker plus helper threads started for the folder (`std::thread::scope`), as many as the scan's
  `-j` and at most one per 512 entries, each taking 512 entries at a time from a shared list. The
  entries are added to the record first, in listing order, and measured in place; entries deleted
  meanwhile or that fail are taken out after. The backend learns the thread count when it is
  made (`Linux::new(threads)`).
- Why: one worker lists one folder, so a single huge folder took as long on eight threads as on
  one (R-009). Starting a few threads costs far less than measuring 4,096 entries, and folders
  that size are rare, so the cost is paid only where it helps. Idle engine workers would avoid
  starting threads, but would need a second kind of job in the engine; measured, this simpler
  form is enough. Measurements (i7, 8 threads, warm, median of 15; spec 13 §6): `flat-200k`
  0.504 s → 0.250 s (glibc) and 0.537 s → 0.285 s (musl), peak memory 40 → 45 MB; `realistic-1m`,
  `deep-5k`, `hardlinks-50k`, and `/usr` within 2% of before.

## D-059 — Records reused through a pool
- Date: 2026-12-06
- Status: Accepted (by the owner, 2026-12-06)
- Decision: (R-028) The tree owner hands each merged record back (`Scan::recycle`, called by print
  mode, JSON mode, the explorer, and `count`) to a pool (`RecordPool`, a `crossbeam-deque`
  `Injector`) that workers take their next record from. The pool keeps at most 32 records and
  frees records with more than 16 KiB of names or 512 entries of room, so it holds little memory.
  Names are copied into the reused record's buffer; each worker also reuses one list for its
  subdirectory jobs.
- Why: workers allocated a record's buffers and the tree owner freed them on its own thread,
  which musl's allocator handles slowly (D-055). Measured on the musl build (i7, 8 threads, warm,
  median of 15): `realistic-1m` 0.728 s → 0.689 s and 5.03 → 4.77 s of CPU, `/usr` 1.414 s →
  1.361 s; the glibc build is unchanged within noise. Peak memory is unchanged. Most of the gap
  between musl and glibc remains (more system time on musl); that is left for later.

## D-060 — Privacy-blocked folders and explanation overlays
- Date: 2026-12-06
- Status: Accepted (by the owner, 2026-12-06). The approach is the owner's: say "privacy blocked"
  so users know exactly why a folder wasn't counted; outside the explorer, add only a short line
  saying where the help explains it; long explanations only in the explorer, shown in the same way
  wherever they come up. The owner approved the wording and details below, which the assistant
  proposed.
- Decision:
  - **Label:** a folder macOS privacy protection kept the scan out of (`EPERM`, spec 08 §3) is
    labeled `privacy blocked` in the list's count column, the explorer's status line (instead of
    `unreadable` and `privacy`), and the print header. JSON keeps its flag names (`unreadable`,
    `privacy`; spec 11 §6).
  - **Print header:** `<n> privacy blocked` is counted on its own, and `<n> unreadable` counts the
    other errors. When the counts (unreadable, privacy blocked, mounts skipped) don't fit on the
    header line, they go on a second bold line instead of being cut off.
  - **Print note:** after the list, in gray, one line (wrapped on narrow terminals):
    `  Privacy blocked: see "Privacy blocked folders" in tmdu --help to include them.`
  - **`--help`:** a section `Privacy blocked folders (macOS):` explains which folders macOS
    protects, that tmdu shows only their own size, and the three steps to give the terminal app
    Full Disk Access (System Settings > Privacy & Security > Full Disk Access; turn on or add the
    terminal app; quit and reopen it). The Windows elevation note becomes its own `Windows:`
    section. The text is one constant, shared with the explorer.
  - **Explorer:** when the scan ends with privacy-blocked folders, the status line says
    `<n> folders privacy blocked: open one to see why` (`1 folder … open it …`). Selecting one shows
    `· privacy blocked, ⏎ explains`. Opening one (Enter, →, double-click) shows the explanation in
    an **overlay**. The status line no longer shows `0 files  0 dirs` for any unreadable folder.
  - **Overlays:** the `?` help and every explanation use one drawing: a titled box in the middle
    of the screen, in the status line's colors, with the text wrapped to fit and
    `Press any key to close.` at the bottom (the help's closing line was `… close this help.`).
    Any key closes it without doing anything else. Later explanations (for example Windows
    elevation, R-008) are added the same way: a `--help` section, a short pointer in print mode,
    and an overlay in the explorer.
- Why: "unreadable" didn't say why, and the fix (Full Disk Access for the terminal app) is
  something only the user can do. A pointer keeps print output short and pipe-friendly while
  still leading to the steps; the explorer has room to explain in place. Opening the folder is
  where the user meets the problem, so that is where the overlay appears, with no new key to
  learn. Alternatives considered: a dedicated key for notes (one more key to learn), and showing
  the overlay as soon as the scan ends (it would interrupt every scan of a home folder).

## D-061 — P-3 relaxed to 88 bytes per entry on Apple Silicon, for now
- Date: 2026-12-06
- Status: Accepted (by the owner, 2026-12-06: "relax the target for now as it seems we're not too
  far from it"). The figure, 88, is the assistant's.
- Decision: On macOS Apple Silicon the P-3 memory target (spec 13 §2) is at most **88** bytes per
  entry on `realistic-1m` until the miss is understood; everywhere else it stays 80. The
  `bench.yml` gate takes its limit from the runner's matrix entry (`p3`), so only that runner is
  relaxed. This is temporary: the cause (the 16 KiB pages of Apple Silicon inflating the peak
  resident size is the first guess) is to be checked when a Mac is at hand, and the target set
  back to 80 if it can be met.
- Why: the first full run measured 80.4 bytes per entry there (51.9 on macOS Intel, about 73 on
  Linux, with the same code), 0.5% over. 88 leaves about 10% of room over that figure, so a gate
  meant to catch real regressions doesn't fail on noise while the cause is unknown. That run used
  the portable backend; the macOS backend (D-057) is measured by the next full run.

## D-062 — rustup installed in CI from a pinned, checked download
- Date: 2026-12-06
- Status: Accepted (by the owner, 2026-12-06)
- Decision: A runner that lacks `rustup` gets it from `.github/scripts/install-rustup.sh`, used by
  every workflow that builds: it downloads `rustup-init` **1.29.3** for the runner's platform from
  `static.rust-lang.org/rustup/archive/`, checks it against a SHA-256 written in the script, and
  only then runs it. This replaces `curl https://sh.rustup.rs | sh` on Linux and macOS and an
  unchecked download on Windows. Moving to a newer rustup means changing the version and the six
  hashes together (the script says how); Dependabot can't do it.
- Why: OpenSSF Scorecard's Pinned-Dependencies check counted the two piped installs as unpinned
  (it scored 5 of 10 on 2026-12-06), and rightly: whatever the server sent would have run. One
  hash for the Linux x86_64 file was checked by downloading it.

## D-063 — Fuzzing with ClusterFuzzLite
- Date: 2026-12-06
- Status: Accepted (by the owner, 2026-12-06: "make a single exception to D-040 to allow for
  adding clusterfuzzlite since they don't accept rust's own fuzzer tool's output"). The details
  below are the assistant's.
- Decision:
  - **Targets:** the crate `fuzz/` (outside the workspace, never shipped, `cargo fuzz` with
    `libfuzzer-sys`, licensed `(MIT OR Apache-2.0) AND NCSA`, all permissive) has five targets: `text` (decoding, sanitizing, truncating, and wrapping
    names: nothing unsafe gets through, nothing is wider than asked), `layout` (squarified
    rectangles stay inside their area and fill it), `macos_listing` (`scan/attrbuf.rs`),
    `windows_listing` (`scan/dirinfo.rs` in both layouts, and names through WTF-8 and back), and
    `mountinfo` (`scan/mounts.rs`). Each ran for a minute here with no findings.
  - **In CI:** `fuzz.yml` runs every target through **ClusterFuzzLite** with AddressSanitizer: five
    minutes on pull requests that touch the code, an hour weekly (its corpus kept between weekly
    runs as an Actions artifact), and on demand. Never a required check. Its Actions,
    `google/clusterfuzzlite/actions/build_fuzzers` and `run_fuzzers`, are pinned by commit and are
    the **only exception to D-040**'s list of Actions; they receive the read-only token.
  - **The build image** (`.clusterfuzzlite/Dockerfile`) is `base-builder-rust`, pinned by digest.
    Its Rust is older than tmdu's minimum, so it installs **nightly-2026-12-05**, which is also
    the nightly for running the fuzzers locally (`cargo +nightly-2026-12-05 fuzz run <target>`).
  - Dependabot updates the fuzz crate's dependencies and the image digest weekly.
  - This replaces the plan in spec 18 §6 to fuzz in the weekly benchmark workflow.
- Why: Scorecard's Fuzzing check recognizes OSS-Fuzz and ClusterFuzzLite but not `cargo fuzz` on
  its own (its documentation, read 2026-12-06), and the parsers of untrusted bytes are exactly
  what fuzzing is for (spec 17). The owner preferred one exception to D-040 to leaving the check
  at 0. OSS-Fuzz itself would need Google to accept the project.

## D-064 — The release pipeline
- Date: 2026-12-06
- Status: Accepted (by the owner, 2026-12-06)
- Decision: (R-011) How spec 16's plan is built:
  - **`cargo xtask dist --target <triple>`** makes one platform's files: it writes the notices
    with cargo-about, builds the release binary with them embedded and the build paths remapped
    (D-037), generates the man page (`clap_mangen`) and completions for bash, zsh, fish,
    PowerShell, and elvish (`clap_complete`) from the command line's own definition, and packs
    `tmdu-<version>-<platform>.tar.gz` (`.zip` on Windows, with Windows' own `tar.exe`). The
    archive holds one folder of the same name, so unpacking it never scatters files. On Linux it
    also builds the `.deb` (cargo-deb) and `.rpm` (cargo-generate-rpm) from the musl binary, with
    the man page, completions, README, and notices; the `.deb` maintainer is
    `Rich <49679068+richarddlarson@users.noreply.github.com>` (the address of D-005; the owner
    chose to keep it, 2026-12-06). For
    `universal-apple-darwin` it builds both Mac targets, joins them with `lipo`, ad-hoc signs, and
    checks the result.
  - **`release.yml`**, on a `v*` tag: five build jobs (Linux and Windows on both architectures,
    the Mac universal binary on `macos-15`); a job writing `THIRD_PARTY_LICENSES.md` and the
    SBOM; six smoke-test jobs, one per runner kind (the Mac archive on both Mac runners), which
    install with the real install script (both PowerShells on Windows) and run the installed
    program, plus the explorer smoke test on Linux and macOS, and on Linux install the `.deb` and
    inspect the `.rpm`; then the release job (the only one with write access) checks the tag
    against `Cargo.toml`, writes `SHA256SUMS`, creates the build-provenance attestation, and
    creates the draft release. On pull requests that touch the release files (the workflow, the
    release header, the install scripts, `xtask/src/dist.rs`, the notices configuration, and
    `build.rs`), and when started by hand, it is a **dry run**: everything but the release. (A
    workflow can be started by hand only once it is on `main`, so pull requests are also how a
    change to it is tested before merging.)
  - **Signatures for Scorecard:** the attestation's Sigstore bundle is attached to the release as
    `tmdu-<version>.sigstore.json` (GitHub keeps attestations apart from the release files, where
    Scorecard's Signed-Releases check doesn't look).
  - **The install scripts** can install from a folder instead of GitHub when
    `TMDU_INSTALL_FROM` is set (with an explicit version); the smoke tests use it to test the
    scripts before a release exists.
  - Two GitHub-owned Actions are added, `actions/download-artifact` (v8.0.2) and
    `actions/attest-build-provenance` (v4.2.2), pinned by commit; `clap_complete` and
    `clap_mangen` (already approved, spec 05 §6) are dependencies of `xtask` only and are not in
    the binary or its notices.
- Why: Each artifact is tested where users will run it, through the same install script they will
  use, before anything is published. Packaging in `xtask` follows D-031 and runs the same way on
  a laptop. Measured locally (Linux x86_64): the archive, `.deb`, and `.rpm` build; the binary is
  static, has no build-machine paths, and prints its notices; `install.sh` (under `dash`)
  installs and stops on a checksum mismatch.

## D-065 — `0.x` releases are betas, not pre-releases
- Date: 2026-12-06
- Status: Accepted (by the owner, 2026-12-06: "let's not mark 0.x.0 as pre-release, we can call
  them "beta" releases and just not put the pre-release marking on them"). The wording below is
  the assistant's.
- Decision: `0.x` releases are **not** marked as pre-releases on GitHub. They are called betas:
  the release title is `tmdu X.Y.Z (beta)`, and the notes start with "**This is a beta
  release.** tmdu works and is tested on every platform, but it is new: please report anything
  that looks wrong." (linking to the issue forms). `CHANGELOG.md` says `0.x` releases are betas.
  This replaces D-029's "`0.x` releases are marked as pre-releases".
- Why: GitHub's `/releases/latest` address skips pre-releases, and the install commands
  (`…/releases/latest/download/install.sh`), the install scripts' "latest version", and
  SECURITY.md's supported-version link all rely on it; with only pre-releases, all of them would
  fail. The word "beta" still tells users what to expect.

## D-066 — How Windows is measured
- Date: 2026-12-07
- Status: Accepted (by the owner, 2026-12-07)
- Decision: (R-008, R-009; the owner asked to start the Windows measurements) The **[measure]**
  items of spec 09 are measured on the GitHub Windows runners (x64 and ARM64), as no Windows
  machine is at hand:
  - **Peak memory** (P-3): hyperfine doesn't record it on Windows, so `xtask bench` runs tmdu
    three more times and reads each finished process's **peak working set**
    (`K32GetProcessMemoryInfo` on its handle), the counterpart of the peak resident size used on
    Linux and macOS. This is `xtask/src/peak.rs`, the one module outside tmdu's platform modules
    allowed `unsafe` (spec 17 §3): one call with a SAFETY comment, in a tool that is never
    shipped. `xtask` gains `windows-sys` (already approved, spec 05 §6) on Windows. With memory
    measured, the weekly P-3 gate applies on Windows at 90.8 bytes per entry, spec 13 §2's 80
    plus 12 per file on `realistic-1m`.
  - **Other settings side by side:** `xtask bench --jobs 2,8,16` times tmdu with each thread
    count, and `--variant NAME=BINARY` times another build of it. The listing buffer's size is
    a build-time setting for measurements only, `TMDU_LISTING_KIB` (4 to 4096; 256 when unset,
    as every release build is), so the shipped program gains no option.
  - **Compressed files:** `.github/scripts/wof-sizes.ps1` stores the same three files plain,
    with NTFS compression, and with each Windows Overlay Filter algorithm (`compact.exe /exe`),
    and compares what the Windows backend lists with what the oracle reads, again after 10
    seconds.
  - **The run:** `bench.yml` started by hand with `windows_measurements` runs only these, on both
    Windows runners: the compressed files, then `realistic-1m`, `flat-200k`, and
    `hardlinks-50k` with the thread counts and the 64, 128, 512, and 1024 KiB buffers, then
    `deep-5k` (allowed to fail, as it was never run on Windows). Results are kept 90 days.
  Defaults change only after the numbers are in, each as its own decision (D-024).
- Why: Spec 09 fixed its Windows defaults (256 KiB, one thread per CPU, full 128-bit ids in the
  dedupe set) before anything could be measured, and P-3 was never checked on Windows. Measuring
  settings as builds side by side, on the same runner in the same job, keeps the comparison fair
  on noisy shared runners, and keeps measurement switches out of the shipped program.
  Relative opens, the remaining item, are new scanner code and come after these numbers.

## D-067 — Windows: open subdirectories relative to the parent's handle
- Date: 2026-12-07
- Status: Accepted (by the owner, 2026-12-07); the measurements next to `main` still confirm
  it (D-024)
- Decision: (R-008; spec 09 §1's "later [measure]"; the owner asked to start it while the
  measurements run) The Windows backend does what D-053 does on Linux and macOS:
  - After listing a directory it keeps the directory's handle for its subdirectories, and opens
    each with **`NtCreateFile`** relative to it (`OBJECT_ATTRIBUTES.RootDirectory`, one name),
    with the same access, sharing, and options as the full-path open: list and read
    attributes, share everything, `FILE_DIRECTORY_FILE`, synchronous, backup intent, and
    `FILE_OPEN_REPARSE_POINT`; names are matched case-insensitively, as `CreateFileW` does. A
    failure's status is turned into a Win32 error code (`RtlNtStatusToDosError`), so errors are
    classified as before.
  - At most 256 handles are kept at once, as on Linux; past that, and for the starting folder,
    directories are opened by full path as before.
  - The bookkeeping (which handles are kept, the limit, release on drop) moves from
    `scan/unix.rs` to a new safe module, `scan/keep.rs`, generic over the handle type and shared
    by all three platforms, with its own test; Linux and macOS behave as before.
  - `windows-sys` gains the features `Wdk_Foundation`, `Wdk_Storage_FileSystem`, and
    `Win32_System_IO`, for `NtCreateFile` (no new crate).
- Why: A full path is parsed and walked component by component on every open, so a chain N
  folders deep costs O(N²), the cost that made Linux 12× slower than `du` on `deep-5k` (D-053).
  `NtCreateFile` is the documented way to open relative to a handle on Windows; `CreateFileW` has
  none. It also opens names exactly as listed: a folder named with a trailing dot or space,
  which Win32 path rules would change, now opens instead of failing or opening another folder.
  The measurement run times it next to `main`'s build on every corpus (D-066).

## D-068 — What the first Windows measurements changed
- Date: 2026-12-07
- Status: Accepted (by the owner, 2026-12-07)
- Decision: (R-008; from the measurements of D-066, spec 13 §6)
  - **Compressed files:** a file compressed by the Windows Overlay Filter (as Compact OS and
    `compact.exe /exe` store files) is listed with an allocation of 0. The filter hides its
    reparse point from listings, so such files are found by their sizes: a file listed with
    data but no allocation, which a plain file never is (a few bytes kept inside the MFT record
    are listed as 8 allocated), or with the `IO_REPARSE_TAG_WOF` tag where it shows; cloud
    placeholders are excluded. For those files only, the Windows backend opens the file
    relative to its folder's handle, for attributes only as the oracle does, and takes its disk
    usage from `FileStandardInfo`; if that fails, the listing's value is kept. The rule is in
    `scan/dirinfo.rs` (`size_from_file`), tested on every platform; a Windows test compresses a
    file with `compact.exe` and compares with the oracle, skipped where the filter isn't
    available. NTFS (LZNT1) compression was already right. (Revised after the second run, which
    showed that a rule on the reparse tag alone never matched.)
  - **The dedupe set** keeps the usual case in 8 bytes: an id that fits in 64 bits on the first
    volume the scan sees (every NTFS file id, every Unix inode on the scan's own filesystem) is
    stored as that number, exactly; any other id (ReFS's 128-bit ids, other volumes) goes into
    a second set with its full identity. There is no hashing of ids into fewer bits, so no
    collisions. Each set's shard is now chosen from the hash's top bits, not the low bits the
    shard's own table uses. This applies on every platform; on Linux and macOS only files with
    several links are in the set.
  - **The listing buffer** is 128 KiB instead of 256 (spec 09 §1). The measurement variants are
    now 64, 256, 512, and 1024 KiB.
  - **Threads:** the default (logical CPUs, at most 32) is kept.
  - The compressed-files script also runs on the system drive, since one runner's data drive
    refused the filter, and shows the attributes listings and files report. The measurement job
    first runs the test suite on its runner (a failure is reported without stopping the
    measurements), so the Windows tests run without a pull request.
- Why: Measured on both Windows runners (spec 13 §6). WOF files reported as using no space
  would hide much of a Compact OS system folder; the oracle reads the compressed size, which is
  what they use. Memory was 122.7 and 129.6 bytes per entry against P-3's 90.8, and the dedupe
  set's 32-byte keys (a `u128` aligns to 16 bytes) explain most of the difference from Linux;
  spec 09 §4 planned 64-bit ids once memory was measured, and keeping exact 64-bit ids keeps
  dedupe exact. A 128 KiB buffer was 4 to 5% faster than 256 KiB on `realistic-1m` on both
  runners and within 2% elsewhere. More threads than CPUs gained up to 7% on `realistic-1m` but
  lost up to 11% on `hardlinks-50k`, on 4-CPU runners, which is not enough to change a default.

## D-069 — P-3 relaxed to 96 bytes per entry on Windows, for now
- Date: 2026-12-07
- Status: Accepted (by the owner, 2026-12-07, choosing "Relax Windows to 96 for now" over
  changing how P-3 is measured or holding the branch for more memory work)
- Decision: P-3's limit on Windows is **96 bytes per entry** for now, instead of 80 plus 12 per
  file (90.8 on `realistic-1m`); `bench.yml` gates both Windows runners at 96. How memory is
  measured doesn't change.
- Why: With D-068, Windows measured 92.1 (x64) and 95.1 (ARM64) bytes per entry on
  `realistic-1m`, from 122.7 and 129.6 (spec 13 §6). Most of the rest is Windows' larger fixed
  footprint (9 to 14 MB at 5,001 entries, against 4 MB on Linux), not the cost per entry. As with
  D-061, the limit can be tightened again after more memory work.

## D-070 — Package-manager channels: how they are published
- Date: 2026-12-07
- Status: Proposed. The owner chose the parts users see or that concern their accounts
  (2026-12-07): the assistant creates the tap and bucket repositories; winget is automatic, with
  its token kept in a guarded environment; the owner publishes 0.1.1 to crates.io by hand to claim
  the name; the new channels are filled for 0.1.1 at once. The rest is the assistant's.
- Decision:
  - **Manifests from the checksums.** `cargo xtask manifests --version X.Y.Z --sums SHA256SUMS`
    writes the Homebrew formula, the Scoop manifest, and the three winget manifests (schema
    1.28.0) from the release's `SHA256SUMS` alone, with no network access. They point at the
    release archives: Homebrew the universal macOS and the musl Linux ones, and installs the man
    page and the bash, zsh, and fish completions; Scoop and winget the Windows zips, `tmdu.exe`
    installed as a portable command. The one-line summary is "Fast terminal disk-usage visualizer
    with cushion treemaps"; the winget publisher is `richarddlarson`, the identifier
    `richarddlarson.tmdu`.
  - **`publish.yml`** runs when a release is published, or by hand with a tag (to fill the
    channels for an existing release). It writes the manifests, then checks them on real runners
    before anything is sent: the formula installed from a local tap, tested, and audited
    (`brew audit --strict --online`) on macOS and Linux; the Scoop and winget downloads verified,
    unpacked, and run on Windows x64 and ARM64. Then it commits the formula to
    `richarddlarson/homebrew-tap` (`Formula/tmdu.rb`) and the manifest to
    `richarddlarson/scoop-bucket` (`bucket/tmdu.json`), opens the winget pull request with
    `wingetcreate submit` (1.28.1.0, downloaded and checked by SHA-256), and publishes the crate
    with `cargo publish` through trusted publishing. Each step is skipped when its channel already
    has the version, so a run can be repeated. On pull requests that touch it, it is a dry run on
    the latest release, without the publishing jobs.
  - **Tokens.** The publishing jobs use the GitHub environment **`publish`**, which only `main`
    and `v*` tags can use, so pull requests and other branches never see its secrets:
    `TAP_TOKEN`, one fine-grained token with contents write on the tap and the bucket only, and
    `WINGET_TOKEN`, a classic token with `public_repo` (wingetcreate doesn't accept fine-grained
    ones). crates.io trusted publishing is tied to `publish.yml` and that environment; it needs no
    stored token. `main` is allowed as well as tags so a release can be filled in by hand
    (`main` changes only through reviewed pull requests).
  - **crates.io package.** The crate leaves out the developer setup (`.cargo/`, lint and policy
    files, `rust-toolchain.toml`, which would otherwise pin the toolchain of anyone building the
    downloaded source), and has `[package.metadata.binstall]` so `cargo binstall tmdu` downloads
    the release archive for the platform.
- Why: Writing the manifests in xtask keeps them in one reviewed place, testable without a
  release; checking what they point at on each platform catches a wrong hash or path before a
  package manager sees it. The environment is the strongest guard GitHub offers for a token that
  can write to every public repository of the owner's, without a manual approval on every
  release. `wingetcreate` is Microsoft's own tool and runs on the Windows runner; Komac (GPL-3.0,
  cross-platform) needs the same kind of token and adds nothing here.

## D-071 — The apt and dnf repository is self-hosted, with a key that doesn't expire
- Date: 2026-12-07
- Status: Accepted (by the owner, 2026-12-07: "let's go with self-hosting and a non-expiring
  key", decided ahead of R-029)
- Decision: R-029's apt and dnf repository is hosted on **GitHub Pages**, not by a package-hosting
  service, and signed with a GPG key that **doesn't expire**. Technical defaults, to be recorded
  when R-029 starts: an RSA 4096 primary key made on the owner's machine and kept offline with a
  backup; only a signing subkey, in the `publish` environment, used by `publish.yml`; the public
  key and its fingerprint on the site, in the README, and in SECURITY.md.
- Why: Self-hosting keeps the repository under the project's control with no other company in
  the chain. A key that expires would break every user's `apt update` on its expiry date unless
  they fetch the renewed key, since apt doesn't refresh keys itself; a key that doesn't expire
  avoids that recurring chore. The cost is the key's custody: if the subkey leaks it is revoked
  and replaced, and users fetch the key again; the offline primary key makes that possible.

## D-072 — Explorer redraws write only the cells that changed
- Date: 2026-12-08
- Status: Proposed
- Decision: The explorer keeps the last frame it drew and writes only the cells that look
  different, as runs: a cursor move, then the cells. Cells up to 4 apart are joined into one run,
  because a cursor move costs about as much as writing them. A run that reaches the row's empty end
  resets the style and erases to the end of the line (`CSI K`). This is safe there because the
  cursor stands before the last column. Nothing is erased before it is written. "Look different"
  means as the terminal shows them: the same grapheme, and the same colors at the output depth (a
  space shows only its background). A wide grapheme is always written whole. A new terminal size
  clears the screen and draws everything. The whole update is still one write inside
  synchronized-update markers. This replaces D-051's row redraws.
- Why: The owner saw the shaded map repaint visibly, line by line, when moving through the list
  in Command Prompt and PowerShell windows on Windows 10's console host (x64 and ARM64), but
  not on Linux. Moving the selection dims and
  undims a whole item, so nearly every map row changed, and each was rewritten in full: about
  130 KB per key at 200×55 in 24-bit color. Erasing each row before writing it also blanked the
  row for a moment. Terminals without synchronized updates show both: the console host
  (conhost) and Windows Terminal before 1.23. Writing only changed cells cuts the bytes about 3×
  on average (spec 13 §6). It removes the blank-then-paint step, so a terminal that shows a
  redraw as it arrives paints changed cells in place. The cost is a frame kept in memory, and
  a comparison of every cell per redraw, which is small next to composing the frame.

## D-073 — Release builds check that Windows binaries carry their C runtime
- Date: 2026-12-08
- Status: Proposed
- Decision: `cargo xtask dist` adds `-C target-feature=+crt-static` to `RUSTFLAGS` for the
  Windows targets, and after building reads `tmdu.exe`'s import table and fails if it imports
  any DLL of the Visual C++ runtime or the Universal C Runtime (`VCRUNTIME*`, `MSVCP*`,
  `ucrtbase.dll`, `api-ms-win-crt-*`). The reader is a short PE parser in xtask, with no new
  dependency. The fix shipped as 0.1.3.
- Why: D-007 asked for a statically linked C runtime, but nothing set it: `RUSTFLAGS` held
  only the path remapping (D-037), and it overrides Cargo's configured rustflags anyway. 0.1.0
  to 0.1.2 therefore needed `VCRUNTIME140.dll`, and the winget validator's clean machine got
  `0xC0000135` (DLL not found) running `tmdu.exe` on x64 and ARM64 (pull requests #499439 and
  #499841, `Validation-Executable-Error`). The release smoke tests didn't notice, because
  GitHub's Windows runners have the Visual C++ Redistributable installed. Checking the imports
  catches it on any runner, without needing a clean machine.

## D-074 — `y` copies the full path the status line describes
- Date: 2026-12-10
- Status: Proposed. The owner asked for a way to copy the path the bottom line shows and left the
  design to the assistant (2026-12-10: "Decide on a way to allow the user to easily do that, then
  implement it"). **How it is copied** and the copy messages are **Superseded by D-075**; the
  feature is beta (D-076).
- Decision:
  - **The key:** `y` (as in "yank", the copy key of vi and of many terminal programs) copies the
    **full path** of the item the status line describes: the one under the pointer, else the
    selected one. It works the same during a scan and in every style and view. There is no mouse
    action for it: moving the pointer from the map to the status line crosses other items and
    changes what the line shows, so "hover, then press `y`" is the mouse user's way.
  - **The full path** is the scan root as an absolute path (links not resolved, as the scan
    reports it, spec 06 §6) joined with the names below it, in the platform's form, exactly as
    stored, not as displayed: no `?` replacements, no quoting.
  - **What is refused:** a path that isn't valid Unicode (Linux and macOS bytes, Windows unpaired
    surrogates), since the clipboard holds text and the pasted path would name a different file:
    `can't copy: the path isn't valid text`; and a path with control characters (C0, DEL, C1),
    since pasting a line break into a shell could run what follows it: `can't copy: the path has
    control characters`. Nothing to describe gives `nothing to copy`.
  - **How it is copied** (spec 12 §7): on the user's own computer, by the system's clipboard
    tool: `clip.exe` from the Windows system folder (the text as UTF-16 with a byte-order mark),
    `/usr/bin/pbcopy` on macOS (with `LC_CTYPE=UTF-8`), and on Linux `wl-copy` in a Wayland
    session, then `xclip -selection clipboard` and `xsel --clipboard --input` under X11, found on
    `PATH`. The text goes to the tool's standard input; its output and errors go nowhere, and a
    tool that hasn't exited within 2 s is stopped. Over SSH (`SSH_CONNECTION`, `SSH_CLIENT`, or
    `SSH_TTY` set), or when no tool took the text, tmdu writes the OSC 52 sequence
    (`ESC ] 52 ; c ; <Base64> BEL`) to the terminal instead, which sets the clipboard of the
    computer the user sits at, if the terminal allows it.
  - **What the user sees:** the status line says `copied: <path>` when a tool took it, or
    `copied through the terminal: <path>` when OSC 52 was sent (whether the terminal allowed it
    can't be known), the path shortened from the left so its name stays, until the next key or
    click. The key hints gain `y copy path` (shortened to `y copy` by D-075); `--help` and the `?`
    overlay list `y`, and `--help`
    explains the routes under "Copying paths".
- Why: The status line shows a path relative to the current folder; users want the real path to
  use elsewhere. A key matches every other explorer action, and `y` is free and familiar. OSC 52
  alone would keep tmdu from running any other program, and works over SSH, but Windows 10's
  console host and macOS Terminal.app, the default terminals there, ignore it, as do some Linux
  terminals. The system tools work in all of them, so the experience is the same on every system
  (N-5); OSC 52 covers SSH and Linux desktops without a clipboard tool. A native clipboard API
  would need `unsafe` outside the scanner modules on Windows (spec 17 §3) and a new dependency on
  macOS (spec 05 §6); running the system's own tools needs neither. This is the only program tmdu
  runs, only when the user presses `y`, with no shell and the text never on a command line; it
  writes no file and makes no connection, so D-010 still holds. Spec 17 §1 says so.

## D-075 — Copying sets the system clipboard through `arboard`, and asks the terminal before claiming a copy
- Date: 2026-12-11
- Status: Accepted: the owner chose `arboard` and the terminal check (2026-12-11: "yes, let's try
  arboard"). The details below (routes, wording, the time limit) are the assistant's and Proposed.
- Decision:
  - **The system clipboard** is set through the `arboard` crate (3.7, default features off: text
    only), opened at the first copy and kept until the explorer ends: the Windows clipboard, the
    macOS pasteboard, and the X11 `CLIPBOARD` selection. Under X11 the text is served from tmdu
    while it runs; when the explorer ends, `arboard` hands it to the clipboard manager if one runs
    (the `CLIPBOARD_MANAGER` `SAVE_TARGETS` protocol, waiting at most 100 ms), so it can still be
    pasted after tmdu exits. Without a clipboard manager it is gone when tmdu exits.
  - **Wayland:** in a session with `WAYLAND_DISPLAY` set, `wl-copy` (found on `PATH`, text on its
    standard input, 2 s limit, as in D-074) is tried first, then `arboard` through XWayland.
    `arboard`'s own Wayland support is left off: it needs a protocol GNOME's compositor lacked
    and about twenty more crates.
  - `clip.exe`, `pbcopy`, `xclip`, and `xsel` are no longer run.
  - **The terminal (OSC 52)** is used over SSH, or when the system clipboard didn't take the text,
    as in D-074. Before that can happen (over SSH, or on Linux with neither `DISPLAY` nor
    `WAYLAND_DISPLAY`), tmdu asks the terminal once, as the explorer starts, whether it can set
    the clipboard, as Neovim does: XTGETTCAP for the `Ms` capability (`ESC P + q 4d73 ESC \`,
    left out when `TERM_PROGRAM` is `Apple_Terminal`, which prints requests it doesn't know), then
    primary device attributes (DA1, `ESC [ c`). Every terminal answers DA1, and in order, so its
    reply ends the wait; the limit is 1 s. The terminal can copy if DA1 lists `52`, or `Ms` is
    found and starts with OSC 52. The answer is read from `/dev/tty` with VMIN 0 and VTIME 1,
    since macOS can't poll a terminal; input that isn't the answer, such as a key pressed in that
    moment, is dropped. Windows doesn't ask (its terminal route is unconfirmed).
  - **What the user sees:** `copied: <path>` (system clipboard), `copied through the terminal:
    <path>` (the terminal said it can), or `sent to the terminal (may be ignored): <path>` (it
    didn't say, or wasn't asked). The path is shortened from the left as in D-074.
  - **The key hint** is `y copy`, not `y copy path`: with the longest style, color, and view
    names the line is then 99 columns, so `? help  q quit` shows in a 100-column terminal again,
    as before D-074 (CI's pseudo-terminal smoke test, at 100 columns, waits for `q quit`).
- Why: The first version (D-074) ran the system's clipboard tools, and fell back to OSC 52 with a
  message that sounded like success. On the owner's Linux Mint desktop (Cinnamon, X11) none of
  `xclip`, `xsel`, or `wl-copy` was installed, and the terminal (VTE-based) ignores OSC 52 (VTE's
  source lists it among sequences it doesn't handle), so `y` said it copied and nothing reached
  the clipboard. A survey of open-source terminal programs (2026-12-11, from their source) found
  two ways past this. gitui, Yazi, Helix, micro, and lazygit run the same tools and either assume
  OSC 52 worked or fail; broot (through `x11-clipboard`) and programs using `arboard` speak the
  X11 protocol themselves, needing nothing installed. Neovim asks the terminal (DA1, then
  XTGETTCAP `Ms`) and uses OSC 52 only when it says yes. `arboard` (1Password, MIT OR
  Apache-2.0) does X11 with the clipboard-manager hand-over, and replaces two more programs on
  Windows and macOS with system calls, so the only program tmdu still runs is `wl-copy`. Its
  `unsafe` stays inside the crate (spec 17 §3 covers tmdu's own code). New crates in the lockfile:
  `arboard`, `x11rb`, `x11rb-protocol`, `gethostname`, `percent-encoding` (Linux);
  `clipboard-win`, `error-code` (Windows; BSL-1.0); `objc2` and six `objc2-*` crates and
  `dispatch2` (macOS; MIT or Zlib OR Apache-2.0 OR MIT); all allowed by spec 15 §2, and
  `cargo deny check` passes. `x11rb` alone (three crates) would have meant writing the selection
  serving and the hand-over ourselves. Asking the terminal is still sending OSC 52 when it didn't
  say, because some terminals that copy (tmux set up for it, for one) don't say so; the message
  is what changes. Tried here: on Cinnamon/X11 the path was on the clipboard while tmdu ran and
  after it quit (Cinnamon's `csd-clipboard` took it); in a pseudo-terminal, DA1 with 52, `Ms`,
  VTE-like and silent terminals each gave the right message, and Terminal.app got DA1 only.

## D-076 — Copying paths is beta
- Date: 2026-12-11
- Status: Accepted (the owner, 2026-12-11: "we need to mark the clipboard functionality as beta in
  our notes, pushes, and releases for the time being as we'll probably run into various issues as
  we test across all OS platforms. I want people to know that it's beta for a while.")
- Decision: Until the owner says otherwise, copying (`y`, D-074, D-075) is called **beta**
  wherever it is described: the CHANGELOG entry ("Copy a path (beta)", asking for reports), the
  README key table and a note under it, `--help` ("Copying paths (beta)") and the key list in
  `--help` and the `?` overlay, the description of every pull request that changes or mentions
  it, and the "What's new" of every release whose notes mention it (spec 16 §8). The key hints
  line stays `y copy`, for room. Taking the label off is a decision of its own, after the
  owner has tried copying on Windows, macOS, and Linux (R-034).
- Why: Clipboards differ on every system and terminal, and so far copying has been tried only on
  Linux. Users should expect rough edges and know to report them.

## D-077 — A website on GitHub Pages, with a demo drawn by tmdu's renderer
- Date: 2026-12-11
- Status: Accepted that there is a homepage on GitHub Pages, like FreeKards' and more professional
  (the owner, 2026-12-11: "create a nice useful homepage for people to land on in github pages,
  similar to the one I did for my other project, freekards. This one should be a little more
  professional of course since it's a terminal tool directed at people who live in the TUI most of
  the time."). Proposed: everything else here, the content and look included, until the owner has
  reviewed the page.
- Decision: The website is described in spec 19. In short:
  - **Hosting:** `site/` deployed by `pages.yml` to `https://richarddlarson.github.io/tmdu/`; the
    owner's domain `tmdu.dev` redirects there. Plain HTML, CSS, and JavaScript, no build tool: the workflow only writes the
    latest release's version and date into the page.
  - **Look:** dark, the system's fonts, the treemap's palette as the only color, terminal windows,
    and commands with copy buttons.
  - **The picture is tmdu:** a demo of the explorer drawn by tmdu's own renderer on the snapshot
    tests' synthetic home folder, after a script of keys (`cargo xtask site`), played on a canvas
    with block and line characters drawn as shapes. A test keeps it current with the renderer.
    `Frame::grapheme` was added so the demo can read each cell's text.
  - **Claims come from the spec:** the speed section quotes spec 13's measurements, with how they
    were made; copying is marked beta (D-076); winget is "coming" until it is published.
  - **Install:** the quickest command for the visitor's system first, then tabs with every route
    of spec 16 §2 and direct links to the archives.
  - **The README's pictures** come from the same demo (spec 19 §3), in place of the design mockups,
    and its plain-text picture is the real print snapshot (2026-12-11). The crate leaves `site/`
    out.
  - **The address:** `https://tmdu.dev`, the owner's domain, redirecting to the page, in the About
    box, `Cargo.toml`'s `homepage`, and the README (Accepted, the owner, 2026-12-11: "I now have
    "tmdu.dev" pointed to the github page you just created. feel free to update the about box and
    the Cargo.toml with it as the link for the page.").
- Why: FreeKards' site is a download page for people who click; tmdu's visitors install from a
  shell and want to see the tool before they install it. A recording drawn by the renderer is
  exact, crisp at any size, small (73 KB compressed), and can't drift from what tmdu really does;
  screenshots or a video would need remaking by hand and hide the text. A GIF or asciinema player
  was the alternative: the first is large and blurry, the second a third-party script. No
  framework or web fonts keeps the page fast and the project's dependency list unchanged.

## D-078 — Copying sets the clipboard, not the selection
- Date: 2026-12-12
- Status: Accepted (the owner, 2026-12-12: "keep clipboard only, add the note to the spec and
  README").
- Decision: On Linux and other Unix systems `y` sets only the clipboard (X11 `CLIPBOARD`, or
  Wayland's regular clipboard through `wl-copy` without `--primary`), which Ctrl+V and terminals'
  Ctrl+Shift+V paste. It never sets the selection (X11 `PRIMARY`, Wayland's primary selection),
  which holds the text last highlighted with the mouse and which middle-click and Shift+Insert
  paste. Spec 12 §7, the README, and the website (spec 19) say so.
- Why: The owner tried `y` in Ghostty on Linux Mint (Cinnamon, X11) and found other programs
  pasted the path but the terminal still pasted older text: the paste was Shift+Insert, which
  Ghostty binds to `paste_from_selection`; Ctrl+Shift+V pasted the path. Setting the selection as
  well was considered (`arboard` can, and `wl-copy` has `--primary`) and turned down: clipboard
  managers save only `CLIPBOARD` (as `arboard`'s source notes), so the selection would empty when
  tmdu quits and Shift+Insert would paste the path only while tmdu runs; and it would replace
  whatever the user had highlighted, which a copy key isn't expected to do. Programs that copy on
  a key press set only the clipboard too.

## D-079 — `o` shows the item in the file manager ("open file location")
- Date: 2026-12-12
- Status: Accepted (the owner, 2026-12-12). The owner asked what opening the selected item with
  the system's default handler would take; after the risks (a program would be run, and with
  tmdu's rights) the owner proposed "always explore into the location where the file is located
  ... 'o' command becomes 'open file location'", and accepted the choices below ("yes, let's
  accept all those decisions"). Proposed: the wording of the messages and the time limits.
- Decision:
  - **`o`** in the explorer shows the item the status line describes (the hovered one, else the
    selected one, as `y`) in the system's file manager: its folder opens with the item selected.
    The same for a file and a folder (a folder is shown selected in its parent). tmdu never opens
    the item itself, so nothing is run through its file type: a program is shown, not started.
    D-010 holds: tmdu still never opens a file.
  - **How**, without a shell and with nothing connected to the tool's input or output:
    Windows: `%SystemRoot%\explorer.exe /select,"<path>"`, the argument passed as written (the
    quotes keep a comma in the path from ending it; Windows paths can't contain `"`); Explorer's
    exit code means nothing (1 even when it worked), so it isn't waited for. macOS:
    `/usr/bin/open -R <path>`. Linux and other Unix: `dbus-send` (on `PATH`) calls
    `org.freedesktop.FileManager1.ShowItems` on the session bus with the item's `file://` URI
    (every byte but the unreserved ones and `/` percent-encoded) and waits up to 5 s for the
    reply (Nemo, Nautilus, Dolphin, Caja, and Thunar provide it); if that fails, `xdg-open` (on
    `PATH`) opens the item's folder, without the selection. A tool expected to finish quickly is
    waited for at most 2 s; `xdg-open` and `open` still running then are left running (they may
    have become the file manager) and waited for on another thread.
  - **When it refuses** (a message, nothing run): over SSH (`can't show over SSH: the item is on
    the other computer`); on Linux without `DISPLAY` or `WAYLAND_DISPLAY` (`can't show: no
    display`); when tmdu runs as root on Linux or macOS (`can't show: tmdu is running as root`),
    so a file manager never runs with root's rights. On Windows an elevated tmdu may show items:
    Explorer opens the window in the user's unelevated session (to be confirmed on Windows).
    With no item: `nothing to show`. When the tool fails: `can't show: the file manager didn't
    open`.
  - **What the user sees:** `showing in Explorer: <path>`, `showing in Finder: <path>`,
    `showing in the file manager: <path>` (D-Bus), or `showing its folder: <path>` (`xdg-open`),
    the path shortened from the left as for copying (D-074).
  - **Beta**, as copying is (D-076): "(beta)" in the README, the website, `--help`, the key list
    in `--help` and the `?` overlay (`o  show that item in the file manager (beta)`), pull
    requests, the CHANGELOG, and release notes. The key hints line doesn't list `o`, for room
    (it is 99 columns, D-075).
- Why: Opening an item with its default handler means running it when it is a program (`.exe`,
  `.bat`, `.ps1`, `.app`, `.desktop`, an executable script), and with tmdu's rights, which are
  often root or Administrator for a disk-usage tool; recognizing programs by name or permission
  is never complete (macro documents, `.url`, `.command`). Showing the item where it lives is
  safe for every item, means one thing on every system (N-5), and suits a disk-usage tool: the
  user finds what takes the space and lands where they can move, delete, or open it. It was
  roadmap idea R-019. Running each system's own tool keeps the dependency list unchanged: the
  `open` and `opener` crates do the same in more code (several fallbacks on Linux, `cmd` in some
  cases on Windows), and `ShellExecuteW` or `SHOpenFolderAndSelectItems` would need `unsafe`
  outside the scanner modules (spec 17 §3). Tried here on Linux Mint (Cinnamon, X11): Nemo
  answered `ShowItems` for a path with a space and a comma in 9 ms.

## D-080 — Moving the selection by key ends the hover
- Date: 2026-12-12
- Status: Accepted (the owner, 2026-12-12: "When i use the up/down arrows to select a different
  folder on the list at the bottom, it should reset the selected path to be that folder instead of
  the file i clicked before, that way o will open that newly selected folder.")
- Decision: A key that moves the selection (`↑` `k`, `↓` `j`, `PgUp`, `PgDn`, `Home` `g`, `End`
  `G`, and the mouse wheel, which acts as `↑` and `↓`) ends the hover: the status line, `y`, and
  `o` describe the newly selected item until the pointer moves again. Other keys (`y`, `o`, `s`,
  `c`, …) keep the hover, so "hover, then press `y`" still works (D-074).
- Why: The status line describes the hovered item before the selected one (D-074). A terminal
  reports the pointer only when it moves, so a pointer left resting on the map kept describing
  that item after the arrows had moved the selection elsewhere, and `o` showed the wrong item.

## D-081 — Each commit that changes the app installs it as the local `tmdu`
- Date: 2026-12-12
- Status: Accepted that the local `tmdu` follows the dev build (the owner, 2026-12-12: "whenever
  we finish updates to the app in the current branch we automatically update the default path to
  the tmdu executable to be the most recent dev build, that way I can just start a new terminal
  window to test any changes we make"). Proposed: the mechanism below.
- Decision: A git `post-commit` hook, tracked as `.githooks/post-commit` and enabled per clone with
  `git config core.hooksPath .githooks`, runs `cargo install --path . --locked --force` after
  each commit that changes `src/`, `Cargo.toml`, `Cargo.lock`, or `build.rs` (spec 04 §Local dev
  build). It never fails the commit; `TMDU_NO_INSTALL=1` skips it once.
- Why: A commit is where a change is finished (the gate has passed), on any branch, by the owner
  or the assistant, so a git hook catches every case, and needs neither the assistant nor a
  watcher running; a Claude Code hook would miss the owner's own commits. Spec-only commits don't
  change the binary, so they don't reinstall. The owner's `tmdu` was already installed from this
  folder with `cargo install --path .`, so the hook keeps the same route.

## D-082 — The draft release's "What's new" is the CHANGELOG's section
- Date: 2026-12-12
- Status: Accepted (the owner, 2026-12-12, after adding it to the 0.2.0 and 0.3.0 drafts by hand:
  "yes, change the workflow to include What's new"). Proposed: the details below.
- Decision: `release.yml` copies the version's section of `CHANGELOG.md` (from its `## [X.Y.Z]`
  heading to the next heading or the link list) into the draft's notes as "## What's new in
  X.Y.Z", after the beta line and before `.github/release-header.md`; GitHub's generated list of
  pull requests still follows. If the CHANGELOG has no section for the version, the draft is
  still made, without "What's new", and the run shows a warning.
- Why: Spec 16 §8 already asks for the beta labels in the release's "What's new", and the
  CHANGELOG section is written and reviewed in the release PR, so the notes and the CHANGELOG
  can't disagree, and no draft goes out without them. A missing section only warns, because a
  release tag can't be moved or deleted (spec 04): failing would leave a tag with no release.
  Links in CHANGELOG entries must be full URLs, since relative ones break in the release notes.

## D-083 — Scorecard alerts that need a second maintainer are dismissed as "won't fix"
- Date: 2026-12-16
- Status: Accepted (the owner, 2026-12-16: "yes, dismiss #6 and #1, leave #5 open").
- Decision: The OpenSSF Scorecard alerts in code scanning for **Code-Review** (#6) and
  **Branch-Protection** (#1) are dismissed as "won't fix", each with its reason in the dismissal
  comment. **Maintained** (#5) stays open: it closes by itself once the repository is 90 days
  old (after 2027-03-04). The "Protect main" ruleset is unchanged: no required review, no
  up-to-date requirement, and the owner's bypass through a pull request stays (spec 04).
- Why: Both need a second person. GitHub doesn't let the author approve their own pull request,
  and merges are made by the author, so Code-Review can't pass. Branch-Protection's Tier 2 needs a
  required approving review (spec 04 deliberately requires none), so its score stays near 3 whatever
  else is turned on; "up to date before merging" alone would earn about a point and cost a full CI
  run on all seven runners each time `main` moves. Reconsider both if a second maintainer joins.
