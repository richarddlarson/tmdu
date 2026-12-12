# 14 — Roadmap and Backlog

The build plan and the to-do list. Each item has an id (`R-NNN`), a status, and the details known so
far. When work on an item starts, its design decisions go into `02-decisions.md` and the relevant
spec documents; here the item is marked **In progress** or **Done**, with links. The owner's
original wording is kept when an item comes from a request.

Status values: **Idea** (captured, not designed) · **Planned** (designed, scheduled) ·
**In progress** · **Done**.

## Where we left off (updated at the end of each working session)
**2026-12-08 to 2026-12-11 (branches `session/2026-12-08-static-crt`,
`session/2026-12-09-after-0.1.3`, `session/2026-12-10-copy-path`, `session/2026-12-11-website`):** The winget validator's logs
showed every Windows release so far needed the Visual C++ runtime (D-007's `+crt-static` was never
set). At the owner's request **0.1.3 was published** with the runtime built in (PR #20, D-073
Proposed); the tap, the bucket, and crates.io were updated, the winget pull requests for 0.1.1 and
0.1.2 were closed, and **winget #501380 (0.1.3) passed validation**: `tmdu.exe` ran with exit code
0 on a clean machine, x64 and ARM64. It waits for a moderator's approval (automatic merge is on).
Then the owner asked for a way to copy the path the status line shows and left the design to the
assistant: **R-033 done** (D-074 Proposed): `y` copies the full path of the hovered or selected
item. On the owner's Cinnamon/X11 desktop the first version said it copied and nothing reached
the clipboard (no `xclip`/`xsel`, and VTE ignores OSC 52). After a survey of how other terminal
programs copy, the owner chose **`arboard`** (D-075): tmdu now sets the Windows, macOS, and X11
clipboards itself (`wl-copy` first under Wayland), and asks the terminal (DA1, XTGETTCAP `Ms`)
before saying a copy over SSH went through. Tried here on the real X11 desktop (pasted while tmdu
ran and after it quit, through `csd-clipboard`) and in a pseudo-terminal for each terminal answer;
the owner confirmed it works on Linux Mint (X11).
The owner made **copying beta** in notes, pull requests, and releases (D-076, R-034). PR #24
merged it. Then the owner asked for a homepage on GitHub Pages like FreeKards', more professional,
for people who live in the terminal: **R-035 in progress** (spec 19, D-077 Proposed). The draft in
`site/` plays a demo of the explorer that tmdu's own renderer draws (`cargo xtask site`), with the
install commands for each system; `pages.yml` deploys it.

**Website live** (PR #26): the owner checked it on a phone and a desktop. Then the README got real
pictures in place of the mockups. The owner's domain **tmdu.dev** now redirects to it; the
About box, `Cargo.toml`'s `homepage`, and the README link there (PR #27). Then the owner started
**release 0.2.0** (the owner chose the version: a new feature bumps the minor number) with copying
labeled beta in the CHANGELOG and the notes (D-076) and a line on the website, which the release
header also links. **0.2.0 was published** (PR #28, 2026-12-12 UTC): `publish.yml` passed, and
Homebrew, Scoop, and crates.io (with `homepage` tmdu.dev) carry 0.2.0, the website shows it, and
`releases/latest` serves it. winget: PR #504262 (0.2.0) is open with Needs-CLA, as #501380 (0.1.3)
was at first before it cleared; #501380 passed validation and still waits for a moderator.
**Next:** watch both winget PRs (once one merges, winget goes into the README, the website, and
the release header). The owner tries `y` on Windows (Command Prompt and Windows Terminal), macOS
(Terminal.app and iTerm2), and over SSH, including a path with non-ASCII letters; then R-034. Once winget #501380 is merged, winget goes into the README and release header.
Try `cargo binstall tmdu` where it is installed. The next full `bench.yml` run
measures the macOS backend on `realistic-1m` (P-1 to P-3) and gates Windows at 96.
Waiting on the owner: the explorer on macOS; R-025 when a Mac is at hand (it also checks why
Apple Silicon uses more memory, D-061); cold Windows runs on real hardware.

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
  using no space and memory over P-3; both fixed, and the buffer set to 128 KiB (D-068), confirmed
  by two more runs, the last of which ran the whole test suite on both Windows runners. Left:
  the application manifest of §10 (with R-011), and on real hardware cold runs, more cores, and
  network shares.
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
- **Status:** Done, apart from winget's approval (2026-12-07; D-070, PR #16). The owner published
  0.1.1 to crates.io and turned on trusted publishing; `publish.yml`, run by hand for `v0.1.1`,
  committed the formula to the tap and the manifest to the bucket and opened
  microsoft/winget-pkgs#499439, which waits on the owner's Microsoft CLA and then Microsoft's
  review. The README and the release header list Homebrew, Scoop, and `cargo install`; winget joins
  them once merged. `cargo binstall` is tried with the first release that carries its metadata.
- **Scope:** Homebrew tap `richarddlarson/homebrew-tap`, a Scoop bucket and a winget manifest,
  publishing to crates.io (claim the `tmdu` name with the first real release), each updated
  automatically when the owner publishes a release (spec 16 §4).

### R-029 — apt and dnf repository
- **Status:** Planned (the owner's request, 2026-12-07: "add the apt/dnf repo, AUR and nixpkgs to
  the roadmap"). Not needed for 1.0. How it is hosted is decided: D-071.
- **Scope:** a signed package repository for the Debian family (Debian, Ubuntu, Mint) and the
  Fedora family (Fedora, RHEL and its rebuilds, openSUSE), so `apt install tmdu` and
  `dnf install tmdu` work after a one-time setup and `apt upgrade` / `dnf upgrade` keep tmdu up to
  date. It serves the `.deb` and `.rpm` files every release already has (dependency-free, so one
  set fits every release of each family), from GitHub Pages, updated by `publish.yml`: apt's
  `InRelease` and the RPMs and `repomd.xml` signed with the project's key; the last few versions
  kept. The README gives the setup commands (`signed-by=` on apt), with the key's fingerprint.

### R-030 — AUR package `tmdu-bin`
- **Status:** Planned (the owner's request, 2026-12-07). Not needed for 1.0.
- **Scope:** a `tmdu-bin` recipe in the Arch User Repository that installs the release binary, the
  man page, and the completions, checked against `SHA256SUMS`; `publish.yml` updates it on each
  release (an AUR account and SSH key for the owner).

### R-031 — nixpkgs
- **Status:** Planned (the owner's request, 2026-12-07). Not needed for 1.0.
- **Scope:** a pull request to nixpkgs adding tmdu, built from source with `rustPlatform`, and its
  maintainer entry; later versions are usually updated by nixpkgs' own bots.

### R-032 — Smoother redraws in Windows 10's console
- **Status:** Planned (the owner, 2026-12-08: "We'll come back to it later if the need arises").
  Not needed for 1.0.
- **Scope:** with D-072, moving through the list in the shaded map still flashes in the console
  host (Command Prompt and PowerShell windows on Windows 10), which has no synchronized updates.
  Ideas, each to be measured there: hand each frame to the console in one call (Rust's standard
  output passes it in small pieces, and each may be painted; this needs `unsafe` outside the
  scanner modules, a spec 17 change); shorter color sequences, or 256 colors by default in the
  console host; fewer cells changing when the selection moves.

### R-033 — Copy the path shown in the status line
- **Status:** Done (2026-12-10; D-074; reworked 2026-12-11, D-075; beta, D-076).
- **The owner's request (2026-12-10):** "allowing the user to copy the currently highlighted
  file's full path to the clipboard. Whenever a file or folder path is shown in the bottom line of
  the TUI, such as when a user clicks or hovers over the treemap, we should provide a method for
  them to copy that path to the clipboard so that they can use it elsewhere. Decide on a way to
  allow the user to easily do that, then implement it."
- **Done:** `y` in the explorer (spec 11 §4, spec 12 §7).

### R-034 — Take copying out of beta
- **Status:** Planned.
- **The owner's request (2026-12-11):** "we need to mark the clipboard functionality as beta in our
  notes, pushes, and releases for the time being as we'll probably run into various issues as we
  test across all OS platforms. I want people to know that it's beta for a while."
- **Steps:** the owner tries copying on Windows, macOS, and Linux (X11, Wayland, over SSH); fix
  what turns up; then, when the owner decides, a decision lifts D-076 and the "(beta)" labels go
  from the CHANGELOG's next entry, the README, and the help.

### R-035 — Website
- **Status:** Done (2026-12-11): live at <https://tmdu.dev> (spec 19, D-077).
- **The owner's request (2026-12-11):** "create a nice useful homepage for people to land on in
  github pages, similar to the one I did for my other project, freekards. This one should be a
  little more professional of course since it's a terminal tool directed at people who live in the
  TUI most of the time."
- **Steps:** the owner reviews the page; then, when the owner asks, push and open the PR (the
  `pages` workflow builds it); before merging, set Pages to deploy from GitHub Actions and let the
  `github-pages` environment deploy from `main` and tags `v*` (spec 19 §5); merge; check the live
  page; add its address to the repository's About box.
- **Progress:** PR #26 merged (2026-12-11); the page is live at
  `https://richarddlarson.github.io/tmdu/` and the README links to it. The README's design mockups
  were replaced with pictures drawn by the renderer (spec 19 §3) and the real printed output.
- **The domain:** the owner pointed **tmdu.dev** at the page (a 301 redirect, also from `www`).
  The About box links to it (set 2026-12-11), and `Cargo.toml`'s `homepage` and the README use it.
- **Done when:** the page is live and linked from the README, and the domain is in the About box and
  `Cargo.toml` (crates.io shows it from the next release).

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
