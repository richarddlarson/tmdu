# 14 — Roadmap and Backlog

The build plan and the to-do list. Each item has an id (`R-NNN`), a status, and the details known so
far. When work on an item starts, its design decisions go into `02-decisions.md` and the relevant
spec documents; here the item is marked **In progress** or **Done**, with links. The owner's
original wording is kept when an item comes from a request.

Status values: **Idea** (captured, not designed) · **Planned** (designed, scheduled) ·
**In progress** · **Done**.

## Where we left off (updated at the end of each working session)
**2026-12-05 (session 3; branch `session/2026-12-05-benchmarks`, not pushed yet):** PR #6 (R-006)
was merged as the owner asked: all 11 checks passed, the privileged mount fixtures ran in CI for the
first time and passed, and CI, CodeQL, and Scorecard passed on `main` at `6cb3171`. The owner chose
R-009 next. Done:
- **R-009, first pass** (D-054): `src/corpus.rs` generates the four corpora of spec 13 from a seed
  (integer arithmetic only, the same tree on every platform; sparse files, capped at 4 KiB where
  the filesystem can't keep them sparse); `cargo xtask corpus`, `floor`, and `bench` (hyperfine
  2.0, which also measures peak memory, so tmdu needs no memory trace of its own); the
  `bench.yml` workflow (weekly on six runners with the P-3 and P-8 gates; on pull requests, a quick
  comparison with `main`); `realistic-100k` in the oracle-equivalence tests.
- **First numbers** (spec 13 §6): on `realistic-1m` tmdu takes 0.565 s, the same as the floor
  (P-1 0.99×) and 5.7× faster than `du -s` (P-2), at 77 bytes per entry (P-3). The musl build:
  0.745 s, 4.35×, 74 bytes. The binary is 1.18 MB (P-8).
- **D-053:** the benchmarks found the Linux backend 12× slower than `du` on `deep-5k`, because
  every folder was opened by its full path. Subfolders now open relative to their parent's kept
  handle (at most 256 kept): `deep-5k` 1.075 s → 0.089 s, neutral elsewhere.
- **D-055:** `mimalloc` was measured on musl and not adopted (it breaks P-3).
- Not measured (no hardware here): network threads and the spinning-disk rules of spec 07; they
  stay unimplemented. P-4 to P-7 need the explorer trace. The macOS and Windows [measure] items
  come with R-007 and R-008.
- On this machine the home folder is on ecryptfs, which can't keep sparse files: corpora go in a
  folder on plain ext4 (`--corpus-dir`).

- The owner accepted D-053 to D-055 and had PR #7 pushed and merged: all 16 checks passed,
  including the first `bench.yml` run on all six runners (spec 13 §6); CI, CodeQL, and Scorecard
  passed on `main` at `bfca817`. On branch `session/2026-12-05-followups` (not pushed): those
  numbers and the missing memory figure on Windows recorded in spec 13.

- The owner had the full `bench.yml` run started on `main` and chose R-008 next. Done on the same
  branch: **the Windows backend** (D-056): bulk listings with `FileIdExtdDirectoryInfo`, parsed by
  `scan/dirinfo.rs` (no `unsafe`, tested here), folders' own sizes from `FileStandardInfo`, every
  file id in the dedupe set on volumes with hard links, the backup privilege when held, and the
  `FileIdBothDirectoryInfo` and portable fallbacks. Linted for both Windows targets here; not yet
  run. The owner accepted D-056 on 2026-12-06 and asked for the push: PR #8. Its first Windows
  run passed every backend test; one `--version` test failed (the string still said "portable"),
  fixed. `realistic-100k` on Windows: 0.169 s (x64) and 0.131 s (ARM64), from 3.5 s and 4.3 s.

- The full `bench.yml` run on `main` (spec 13 §6) failed one gate: P-3 on macOS Apple Silicon,
  80.4 bytes per entry against 80 (51.9 on macOS Intel, about 73 on Linux). P-2 is missed on
  Linux ARM64 (2.72× warm) and cold on both Linux runners (3.36×). Recorded in spec 13; not yet
  pushed.

**Next:** push so CI runs the Windows backend for the first time (every fixture is compared with
the oracle there) and `bench.yml` shows its speed. Then R-007, or R-026 to R-028. Waiting on the
owner: how to handle the Apple Silicon P-3 miss (investigate first, then reduce memory or measure
P-3 per platform), the explorer on Windows and macOS, and R-025 when a Mac is at hand.

Earlier sessions are in [session-log.md](session-log.md). At the end of a session, the entry above
moves there (newest first) and is replaced by the new one.

---

## Phase 0: Bootstrap

### R-001 — Publish the repository on GitHub
- **Status:** Done (2026-12-04): <https://github.com/richarddlarson/tmdu>. The merge settings were
  applied here too (D-039).
- **Steps:**
  1. `gh repo create richarddlarson/tmdu --public --source . --remote origin --description "<the
     description in spec 04 §Repository protection>"`, then push `main` (with `TMDU_CI_AGENT=1`,
     spec 04 §CI hand-off step 6).
  2. Set the topics, turn off the wiki and projects, turn on discussions.
  3. Turn on private vulnerability reporting, Dependabot alerts and security updates, and secret
     scanning with push protection. (Rulesets wait for R-003, when CI check names exist.)
- **Done when:** the repository is public and shows the README, license, and community files.

### R-002 — Project skeleton and tooling
- **Status:** Done (2026-12-04; D-035 to D-038). `cargo-about` installs with `--features cli`
  (spec 16 §7).
- **Steps:**
  1. `rust-toolchain.toml` (1.100.1; `rustfmt`, `clippy`; the six targets), `Cargo.toml` (package
     metadata: name, version 0.1.0, edition 2024, `rust-version`, license MIT, repository,
     description, keywords, categories, `readme`; the release profile of D-023; workspace lints:
     `unsafe_code = "deny"`, `clippy::all`, `clippy::pedantic` selectively,
     `clippy::undocumented_unsafe_blocks = "deny"`).
  2. `src/` skeleton per spec 05 §1 with `tmdu --version` and `--help` working; `xtask` with `gate`.
  3. `deny.toml` (spec 15 §3), `about.toml` and template, `.editorconfig` check, `rustfmt.toml` only if
     defaults need changing.
  4. Install the local tools: `cargo install --locked cargo-deny cargo-about cargo-cyclonedx
     cargo-deb cargo-generate-rpm hyperfine`; record versions in spec 16 §7.
  5. `CODE_OF_CONDUCT.md`: Contributor Covenant 2.1, copied from its official source, with the
     private reporting link as the contact.
- **Done when:** the commit gate (spec 04) passes locally.

### R-003 — Continuous integration and repository protection
- **Status:** Done (2026-12-04): the workflows, Dependabot, and badges (D-040); the rulesets (spec
  04); CodeQL as advanced setup (D-041), since default setup can't analyze Rust. After PR #3, CI
  (all seven jobs), CodeQL, and Scorecard passed on `main`.
- **Steps:** `.github/workflows/ci.yml` (spec 16 §5), `dependabot.yml` (Cargo and Actions, weekly,
  grouped), Actions pinned to full SHAs; after the first green run on a pull request, create the
  rulesets of spec 04 §Repository protection with the real check names, enable CodeQL (advanced
  setup, D-041), add the OpenSSF Scorecard workflow and badge.
- **Done when:** a pull request shows all checks green on all six runners and `main` is protected.

## Phase 1: Portable core

### R-004 — Tree, portable scanner, and JSON
- **Status:** Done (2026-12-04; D-042 to D-045). `tmdu --json` works on all three platforms. Left
  for later, on purpose:
  - The 2,000-deep chain and the over-long path fixtures (spec 18 §3) need the relative
    `openat`-style operations of the fast backends; the portable backend, which opens by full
    path, records such folders as unreadable on Linux and macOS. They come with R-006 (done on
    Linux; macOS with R-007).
  - The privileged Linux mount fixtures (tmpfs, squashfs, proc under `sudo`) come with R-006
    (done, with overlay instead of squashfs; D-052).
  - Memory: about **103 bytes per entry** at peak on a 7.07-million-entry scan of `/` (target
    P-3: 80). R-009 measured 77 bytes per entry on `realistic-1m` (74 with musl), which meets
    P-3; real trees with longer names use more. A tighter node layout can wait.
- **Scope:** the arena tree with merging, totals, completion, and sorting (spec 05 §3); the engine
  with the portable backend (spec 06 §7); sanitizing and size formatting (spec 10 §8); JSON output
  (spec 11 §6); scanner fixture tests on all platforms (spec 18 §3).

### R-005 — Renderers and print mode
- **Status:** Done (2026-12-04; D-046 to D-049). Snapshots cover a representative set rather than
  every combination (spec 18 §5).
- **Scope:** squarify with property tests; the shaded canvas, cushion shading, labels; the box style;
  the bar list; color detection and conversion (spec 10, 12); print mode (spec 11 §3); snapshot tests
  that reproduce the mockups' structure on a synthetic tree.

### R-025 — Check 256-color output on macOS Terminal.app
- **Status:** Planned (to do before 1.0; the owner's request, 2026-12-04: "move the color
  validation (D-047) on macOS to a todo item, but the decision stands for now").
- **Scope:** run `tmdu -p` in Terminal.app (which has no 24-bit color, spec 12 §2 rule 5) on a real
  folder and on the snapshot tree, in the shaded and box styles and by extension, and compare with
  the 24-bit picture. If the nearest-color mapping of D-047 looks wrong there, revise D-047.

## Phase 2: Fast scanners

### R-006 — Parallel engine and the Linux backend
- **Status:** Done (2026-12-04; D-052). Chunked records and cancellation inside a directory moved
  to R-026; the [measure] items of spec 07 to R-009.
- **Scope:** work stealing, termination, cancellation, dedupe sets (spec 05 §4); the Linux backend
  and mount classification (spec 07); oracle-equivalence tests (spec 18 §4).

### R-007 — macOS backend
- **Status:** Planned
- **Scope:** `getattrlistbulk` backend, firmlinks and volume groups, privacy reporting (spec 08).

### R-008 — Windows backend
- **Status:** In progress (2026-12-05; D-056). Written and linted for both Windows targets; its
  tests (every fixture against the oracle, a new long-path fixture) run only in CI. Left:
  measuring it (the [measure] items of spec 09, relative opens, a memory measurement for the
  dedupe set) and the application manifest of §10 (with R-011).
- **Scope:** directory information classes, reparse-tag rules, dedupe by file id, backup privilege,
  manifest (spec 09).

### R-009 — Benchmarks and performance targets
- **Status:** In progress (2026-12-05; D-053 to D-055). Done: the corpora, `xtask corpus`,
  `floor`, and `bench`, `bench.yml`, the `realistic` oracle test, the first numbers on Linux
  (spec 13 §6), the allocator decision, and the deep-tree fix it found. Left: the first runs of
  `bench.yml` on all six runners (macOS and Windows numbers, cold runs, the CI gates);
  the [measure] items that need hardware not at hand (network filesystems, spinning disks); P-4
  to P-7, which need the explorer's `TMDU_TRACE` timings.
- **Scope:** `xtask corpus` and `xtask bench` (spec 13 §3), the `bench` workflow, a first pass at
  P-1 to P-8, decisions on the **[measure]** items in spec 07–09 and the allocator; the
  `realistic` corpus in the oracle-equivalence tests (spec 18 §4).

### R-026 — Very large directories in chunks
- **Status:** Planned (from R-006, D-052)
- **Scope:** send directories with more than 64K entries in several records, so the explorer shows
  them as they arrive and memory stays bounded (spec 05 §4, 17 §2), and check cancellation every
  few thousand entries inside a directory. The tree must accept a directory's children in several
  merges (today they are contiguous in the arena).

### R-027 — Huge folders listed by several workers
- **Status:** Idea (from R-009)
- **Scope:** one folder is listed by one worker, so `flat-200k` gains nothing from threads (0.51 s
  on eight threads, the same as on one). Measuring the entries of a very large folder could be
  shared among idle workers once the listing is read. Kept only with a measured gain (D-024).

### R-028 — Fewer allocations per directory
- **Status:** Idea (from D-055)
- **Scope:** the engine allocates a few buffers and paths per directory, on workers, which the tree
  owner frees on its own thread. musl's allocator makes that about 30% slower on eight threads.
  Reusing buffers (for example, returning emptied records to the workers) would close most of the
  gap without changing the allocator. Measured on the musl build.

## Phase 3: The explorer

### R-010 — Interactive explorer
- **Status:** Done (2026-12-04; D-050, D-051). Run only on Linux so far; on Windows it is compiled
  and linted, and CI can't run it in a console.
- **Scope:** terminal session handling, the event loop with progressive scanning, keys, mouse,
  hover, views, styles, help overlay, row-diff redraws, resize (spec 11 §4, 12).

## Phase 4: Release

### R-011 — Packaging, release workflow, and v0.1.0
- **Status:** Planned
- **Scope:** `release.yml`, archives, `.deb`/`.rpm`, universal macOS binary, install scripts,
  completions and man page, checksums, attestations, SBOM, notices, release header; README install
  section; first draft release `v0.1.0` for the owner to publish (spec 16).

### R-012 — Package-manager channels
- **Status:** Planned
- **Scope:** Homebrew tap `richarddlarson/homebrew-tap`, a Scoop bucket and a winget manifest,
  publishing to crates.io (claim the `tmdu` name with the first real release), each updated
  automatically when the owner publishes a release (spec 16 §4).

**1.0** is R-001 to R-012 and R-025 done, the targets of spec 13 met, and a period of real use on all three
platforms.

## Later (after 1.0)
- **R-013 — NTFS master file table fast path** (Idea): spec 09 §9.
- **R-014 — `io_uring` batched metadata on Linux** (Idea): spec 07 §6.
- **R-015 — Profile-guided optimization builds** (Idea): spec 13 §5.
- **R-016 — Move to trash from the explorer** (Idea): needs the owner's answer to Q4.
- **R-017 — Exclude patterns** (Idea): `--exclude <glob>`, applied during the scan.
- **R-018 — Save and compare scans** (Idea): save JSON, then show growth between two scans.
- **R-019 — Reveal in the file manager** (Idea): open the selected item's folder in Explorer, Finder,
  or the desktop's file manager (this opens a program, not the file).
- **R-020 — Colorblind-safe palette and themes** (Idea): an alternative palette chosen for
  deuteranopia and protanopia, selectable by option.
- **R-021 — Braille mode** (Idea): `⣿` braille dots give 2 × 4 pixels per cell for a finer
  single-color map.
- **R-022 — Exact accounting of shared blocks** (Idea): btrfs compression and extents, APFS clones,
  ReFS block clones (spec 06 §3).
- **R-023 — Code signing** (Idea): see Q1.
- **R-024 — Rescan a folder** (Idea): `r` in the explorer rescans the selected folder in place.
