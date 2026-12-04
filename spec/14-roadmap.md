# 14 — Roadmap and Backlog

The build plan and the to-do list. Each item has an id (`R-NNN`), a status, and the details known so
far. When work on an item starts, its design decisions go into `02-decisions.md` and the relevant
spec documents; here the item is marked **In progress** or **Done**, with links. The owner's
original wording is kept when an item comes from a request.

Status values: **Idea** (captured, not designed) · **Planned** (designed, scheduled) ·
**In progress** · **Done**.

## Where we left off (updated at the end of each working session)
**2026-12-04 (session 2, continued; branch `session/2026-12-04-portable-core`, not pushed yet):**
After PR #1 (skeleton, tooling, CI) and PR #2 (CodeQL advanced setup, D-041) were merged, the owner
accepted D-036 and D-038 and asked to start Phase 1 with R-004. Done:
- **R-003 done:** rulesets in place; CodeQL and Scorecard green on `main`, and CI green there except
  the macOS Apple Silicon job, still queued for a runner at the time of writing.
- **R-004 done** (D-042 to D-045): the arena tree, the single-threaded engine with the portable
  backend on all three platforms, mount classification (Linux mountinfo, macOS `statfs`, the
  `/System/Volumes/Data` duplicate view), name storage (bytes, or WTF-8 on Windows), sanitizing and
  size formatting, and JSON output: `tmdu --json [PATH]` is the first mode that works. Fixture tests
  for spec 18 §3 (all but the deep-path and privileged-mount fixtures, which wait for R-006).
  Measured on this Linux machine: `/` (7.07 million entries) in about 30 s on one thread, at about
  103 bytes per entry; totals match `du`.
- New dependencies, all from the approved list (spec 05 §6): `windows-sys` (Windows), `rustix`
  (macOS), `tempfile` (tests).

**Next:** push the branch and open its PR when the owner asks (the Windows and macOS code has only
been compiled and linted here, so their first real test is CI). Then R-005 (renderers and print
mode). Waiting on the owner: the go-ahead to push, and a review of the **Proposed** decisions
D-042 to D-045 (D-043, the JSON layout, is user-facing).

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
  04); CodeQL as advanced setup (D-041), since default setup can't analyze Rust. After PR #2,
  CodeQL and Scorecard passed on `main`, and six of CI's seven jobs passed; the macOS Apple Silicon
  job was still waiting for a runner when this was written (it passed on the same code in PR #2).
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
    path, records such folders as unreadable on Linux and macOS. They come with R-006.
  - The privileged Linux mount fixtures (tmpfs, squashfs, proc under `sudo`) come with R-006;
    mount classification is unit-tested on sample mount tables for now.
  - Memory: about **103 bytes per entry** at peak on a 7.07-million-entry scan of `/` (target
    P-3: 80). R-009 measures and tightens the node layout and vector growth.
- **Scope:** the arena tree with merging, totals, completion, and sorting (spec 05 §3); the engine
  with the portable backend (spec 06 §7); sanitizing and size formatting (spec 10 §8); JSON output
  (spec 11 §6); scanner fixture tests on all platforms (spec 18 §3).

### R-005 — Renderers and print mode
- **Status:** Planned
- **Scope:** squarify with property tests; the shaded canvas, cushion shading, labels; the box style;
  the bar list; color detection and conversion (spec 10, 12); print mode (spec 11 §3); snapshot tests
  that reproduce the mockups' structure on a synthetic tree.

## Phase 2: Fast scanners

### R-006 — Parallel engine and the Linux backend
- **Status:** Planned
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
  P-1 to P-8, decisions on the **[measure]** items in spec 07–09 and the allocator.

## Phase 3: The explorer

### R-010 — Interactive explorer
- **Status:** Planned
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

**1.0** is R-001 to R-012 done, the targets of spec 13 met, and a period of real use on all three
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
