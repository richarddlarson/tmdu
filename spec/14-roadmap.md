# 14 — Roadmap and Backlog

The build plan and the to-do list. Each item has an id (`R-NNN`), a status, and the details known so
far. When work on an item starts, its design decisions go into `02-decisions.md` and the relevant
spec documents; here the item is marked **In progress** or **Done**, with links. The owner's
original wording is kept when an item comes from a request.

Status values: **Idea** (captured, not designed) · **Planned** (designed, scheduled) ·
**In progress** · **Done**.

## Where we left off (updated at the end of each working session)
**2026-12-06 (session 4; branch `session/2026-12-06-macos`, PR #9, then `session/2026-12-06-decisions`):** PR #8 (the Windows
backend, D-056) was pushed, fixed (the `--version` text), and merged as the owner asked: all 17
checks passed, the Windows backend's tests passed on its first run, and CI, CodeQL, and Scorecard
passed on `main` at `5e88c2e`. On Windows `realistic-100k` takes 0.167 s (x64) and 0.133 s (ARM64),
from 3.6 s and 4.0 s. The owner chose R-007 with R-027 and R-028, and to hold the Windows
measurements. Done:
- **R-007, the macOS backend** (D-057): `getattrlistbulk`, parsed by `scan/attrbuf.rs` (no
  `unsafe`, tested here), with regular files measured from the listing and everything else with
  `fstatat`, as the oracle does; relative opens shared with Linux (`scan/unix.rs`); the open-file
  limit raised. Linted for both macOS targets here; not yet run.
- **R-027** (D-058): past 4,096 entries, a folder's entries are measured by several threads on
  Linux: `flat-200k` 0.50 s → 0.25 s.
- **R-028** (D-059): merged records go back to the workers through a small pool: musl
  `realistic-1m` 0.728 s → 0.689 s, glibc unchanged.
- This machine was heavily loaded by other programs during the measurements; small differences
  (under 2%) are within noise.
- **PR #9** (the commit above) passed all 17 checks on its first run: the macOS backend passed
  every fixture against the oracle on both Mac runners. `realistic-100k` (quick run): Intel
  0.640 s → 0.127 s (floor 0.124 s), Apple Silicon 0.591 s → 0.251 s (floor 0.209 s); recorded
  in spec 13 §6.
- **Privacy-blocked folders** (D-060), following the owner's direction: labeled
  `privacy blocked`, counted in the print header, with a one-line pointer to a new
  `Privacy blocked folders` section of `--help`; in the explorer, opening one shows that text in
  an overlay drawn like the `?` help. Print-header counts that don't fit go on a second line.
  The owner accepted D-060; pushed to PR #9.
- The owner accepted D-057 to D-059, relaxed P-3 to 88 bytes per entry on Apple Silicon for now
  (D-061; `bench.yml` takes each runner's limit from its matrix entry), and asked for PR #9 to be
  merged once green.
- **PR #9 merged** as `c86b60a`; CI, CodeQL, and Scorecard passed on `main`. The owner then
  accepted D-037, D-039, and D-040 (D-040's list of Actions now includes the CodeQL and benchmark
  ones added since), then as a batch the 25 still Proposed from the kick-off session (D-003 to
  D-035) and D-004's toolchain version and edition. No decision is Proposed now.
- **OpenSSF Scorecard** (6.4 on 2026-12-06): the owner asked for what can be done now. The
  rustup install in CI is pinned and checked by hash (D-062, Pinned-Dependencies); the parsers
  are fuzzed with ClusterFuzzLite, the owner's one exception to D-040 (D-063, Fuzzing);
  `CONTRIBUTING.md` states the test policy. The owner registered the project at bestpractices.dev
  (project 17656) and it reached **passing** on 2026-12-07; its badge is in the README. What the score still lacks needs
  time (Maintained, after 2027-03-04), releases (Signed-Releases, Packaging), or other people
  (Code-Review, Contributors, Branch-Protection).
- **R-011 started** (D-064): `cargo xtask dist`, the install scripts, and `release.yml`, which
  runs as a dry run on pull requests that touch the release files and when started by hand.
- The owner accepted D-062, kept the `.deb` maintainer line of D-064, and decided that `0.x`
  releases are betas, not marked as pre-releases (D-065).

- The owner had the branch pushed as **PR #10**: every check passed, including the first release
  dry run and the first ClusterFuzzLite run (each target fuzzed for about a minute, no findings).
  Then the 0.1.0 commit: the changelog entry and the README's beta status and install section.

- The owner had PR #10 merged (`2b5beaa`) and the `v0.1.0` tag pushed; the release run passed
  and the owner published **tmdu 0.1.0 (beta)**. On branch `session/2026-12-06-after-0.1.0`: the
  release header no longer names package managers that don't exist yet, and at the owner's
  request the published 0.1.0 notes were corrected the same way. The owner had it pushed as a PR
  to merge once green, and accepted D-064; no decision is Proposed now.

**Next:** R-012
(Homebrew, Scoop, winget, crates.io), which brings the package managers back into the release
header and README. The next full `bench.yml` run measures the
macOS backend on `realistic-1m` (P-1 to P-3).
Waiting on the owner: the explorer on Windows and macOS; R-025 when a Mac is at hand (it also
checks why Apple Silicon uses more memory, D-061); the Windows measurements (on hold).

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
- **Status:** In progress (2026-12-06; D-057). Its tests (every fixture against the oracle)
  passed on both Mac runners in PR #9. Privacy-blocked folders are named and explained (D-060).
  Left: the [measure] thread cap, checking a real system volume against the oracle (R-025), and
  HFS+ directory hard links.
- **Scope:** `getattrlistbulk` backend, firmlinks and volume groups, privacy reporting (spec 08).

### R-008 — Windows backend
- **Status:** In progress (2026-12-05; D-056). Written and linted for both Windows targets; its
  tests (every fixture against the oracle, a new long-path fixture) run only in CI. Left:
  measuring it (the [measure] items of spec 09, relative opens, a memory measurement for the
  dedupe set) and the application manifest of §10 (with R-011).
  Measuring started 2026-12-07 at the owner's request (D-066): memory on Windows, thread
  counts, listing-buffer sizes, and compressed files, on the Windows runners. Relative opens
  written the same day (D-067). The first run (spec 13 §6) found WOF-compressed files listed as
  using no space and memory over P-3; both fixed, and the buffer set to 128 KiB (D-068). Left: a
  second run with D-067 and D-068 next to `main`, and cold runs on real hardware.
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
- **Status:** Done (2026-12-06; D-058). Linux only: on macOS and Windows a folder's listing
  already carries its entries' sizes, so there is nothing to share out.
- **Scope:** one folder is listed by one worker, so `flat-200k` gains nothing from threads (0.51 s
  on eight threads, the same as on one). Measuring the entries of a very large folder could be
  shared among idle workers once the listing is read. Kept only with a measured gain (D-024).

### R-028 — Fewer allocations per directory
- **Status:** Done (2026-12-06; D-059). About a sixth of the musl gap closed; the rest is mostly
  system time, left for later.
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
- **Status:** Done (2026-12-07; D-064, D-065): **v0.1.0 published** by the owner on 2026-12-07
  (06:14 UTC). `release.yml` built and smoke-tested every artifact and drafted the release with
  16 files; one archive was checked against `SHA256SUMS` and with `gh attestation verify`, and the
  README's `curl … | sh` command installed it from `/releases/latest`. The release header named
  package managers that don't exist yet; fixed for later releases (they come back with R-012).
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
