# 14 — Roadmap and Backlog

The build plan and the to-do list. Each item has an id (`R-NNN`), a status, and the details known so
far. When work on an item starts, its design decisions go into `02-decisions.md` and the relevant
spec documents; here the item is marked **In progress** or **Done**, with links. The owner's
original wording is kept when an item comes from a request.

Status values: **Idea** (captured, not designed) · **Planned** (designed, scheduled) ·
**In progress** · **Done**.

## Where we left off (updated at the end of each working session)
**2026-12-04 (session 2, continued; branch `session/2026-12-04-linux-backend`, not pushed yet):**
PR #5 (R-010) was pushed and merged as the owner asked, after a fix for path separators in the
explorer snapshots on Windows: all checks passed on every runner, and CI, CodeQL, and Scorecard
passed on `main` at `c924c5c`. Then the owner asked to start R-006 while CI ran. Done:
- **R-006 done** (D-052): the parallel work-stealing engine and the Linux backend
  (`openat`, `getdents64`, `statx`, mount ids; no `unsafe` code). `/usr` (1.8 million entries)
  scans in 1.36 s against 6.00 s for the portable backend; `/` (7.1 million) in 6.1 s against
  26.0 s. `crossbeam-deque` and `rustc-hash` are added, and `rustix` now builds on Linux too.
- Every scanner fixture is checked against the oracle on one and eight threads and against
  `du -sk`; new fixtures for a wide tree, a 2,000-deep chain with a 24,000-byte path, and
  cancellation; privileged mount fixtures run in CI under `sudo` (checked here in a user namespace).
- Left for R-026: chunked records and cancellation inside very large directories.

- The owner accepted D-052 and asked to push and open the PR.

**Next:** the R-006 PR (CI runs the mount fixtures for the first time), merged when the owner asks.
Then R-007 or R-008 (macOS and Windows backends) or R-009 (benchmarks). Waiting on the owner: the
go-ahead to merge, a try of the explorer on Windows and macOS, R-025 when a Mac is at hand, and
deleting the remote branch `session/2026-12-04-explorer` (the agent was not allowed to).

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
    P-3: 80). R-009 measures and tightens the node layout and vector growth.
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
- **Status:** Planned
- **Scope:** directory information classes, reparse-tag rules, dedupe by file id, backup privilege,
  manifest (spec 09).

### R-009 — Benchmarks and performance targets
- **Status:** Planned
- **Scope:** `xtask corpus` and `xtask bench` (spec 13 §3), the `bench` workflow, a first pass at
  P-1 to P-8, decisions on the **[measure]** items in spec 07–09 and the allocator; the
  `realistic` corpus in the oracle-equivalence tests (spec 18 §4).

### R-026 — Very large directories in chunks
- **Status:** Planned (from R-006, D-052)
- **Scope:** send directories with more than 64K entries in several records, so the explorer shows
  them as they arrive and memory stays bounded (spec 05 §4, 17 §2), and check cancellation every
  few thousand entries inside a directory. The tree must accept a directory's children in several
  merges (today they are contiguous in the arena).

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
