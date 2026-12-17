# Session log

What each working session did, newest first. The latest session is at the top of
[14-roadmap.md](14-roadmap.md) ("Where we left off"); it moves here when the next session ends.
Never edited after the fact, like the decision log.

**2026-12-12 (branches `session/2026-12-12-clipboard-note`, `session/2026-12-12-open-location`,
`session/2026-12-12-release-0.3.0`, `session/2026-12-12-release-notes`):** At the owner's request the two
Dependabot pull requests were checked (both green; the gate also passed here with both merged onto
`main`) and merged by `ci-shipper`: #25 (`rustc-hash` 2.1.4, `unicode-segmentation` 1.14.0) and
#22 (the ClusterFuzzLite build image's digest). Then the owner, trying copying (beta) in Ghostty on
Linux Mint (X11), found the terminal still pasted older text after `y`: the paste was
Shift+Insert, which pastes the X11 selection, not the clipboard (Ctrl+Shift+V pasted the path).
The owner chose to keep setting only the clipboard and to say so (**D-078**, spec 12 §7, spec 11,
the README, and the website). PR #30 merged it, with the version taken out of the README's status
line and the website's beta panel. On winget, #501380 (0.1.3) was closed in favor of #504262
(0.2.0), which a moderator had marked Needs-Author-Feedback without a comment; the owner answered
there. Then the owner asked about opening the selected item with the system's default handler,
and chose instead to always show it in the file manager: **R-019 done** (**D-079**, beta): `o`
opens the item's folder in Explorer, Finder, or the desktop's file manager with the item selected
(spec 12 §8), refusing over SSH, without a display, and as root on Linux and macOS. Tried here:
Nemo's `ShowItems` over D-Bus. Trying it, the owner found the arrows moved the selection while
the bottom line and `o` stayed on the item under the resting pointer: keys that move the
selection now end the hover (**D-080**). PR #31 merged it, with a local post-commit hook that
installs each app change as the owner's `tmdu` (**D-081**). Then the owner started **release
0.3.0** (a new feature bumps the minor number, as for 0.2.0), with showing in the file manager
labeled beta in the CHANGELOG and the notes (D-079). PR #32 merged it; `v0.3.0` was tagged,
the draft's "What's new" was added from the CHANGELOG, and the owner **published 0.3.0**. So
that no draft needs that by hand again, `release.yml` now copies it (**D-082**).
**Next:** check that Homebrew, Scoop, crates.io, and the website have 0.3.0. The owner tries `o` on Windows (also elevated: does Explorer
open unelevated?) and macOS. Publishing opens a winget pull request for 0.3.0 beside #504262 (0.2.0), still waiting on its
moderator: watch both; once tmdu is in winget, winget goes into
the README, the website, and the release header. The owner tries `y` on Windows
(Command Prompt and Windows Terminal), macOS (Terminal.app and iTerm2), and over SSH, including a
path with non-ASCII letters; then R-034. Try `cargo binstall tmdu` where it is installed. The next
full `bench.yml` run measures the macOS backend on `realistic-1m` (P-1 to P-3) and gates Windows at
96.
Waiting on the owner: the explorer on macOS; R-025 when a Mac is at hand (it also checks why
Apple Silicon uses more memory, D-061); cold Windows runs on real hardware.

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

**2026-12-07 (session 5; branch `session/2026-12-07-windows-measurements`):** After 0.1.0: at the
owner's request the published v0.1.0 notes were corrected (no package managers yet), the project
reached the OpenSSF Best Practices **passing** level (bestpractices.dev project 17656, badge in the
README; PR #11), and the owner accepted D-064 (PR #12). Then the owner asked to start the Windows
measurements and, while they ran, relative opens:
- **D-066:** how Windows is measured: peak memory from the finished process's peak working set
  (`xtask/src/peak.rs`, the one `unsafe` module in xtask), `xtask bench --jobs` and `--variant`,
  the listing buffer as a build-time setting (`TMDU_LISTING_KIB`), a compressed-files script,
  and `bench.yml` started by hand with `windows_measurements` (it also runs the test suite).
- **D-067:** the Windows backend opens subfolders with `NtCreateFile` relative to the parent's
  kept handle; the keeping moved to `scan/keep.rs`, shared by all platforms.
- **Three runs on both Windows runners** (spec 13 §6): the Windows backend is 19× faster than the
  portable one and meets P-1. They found **WOF-compressed files listed as using no space** (also
  in 0.1.0), now read from the file itself when a file is listed with data but no allocation,
  and **memory over P-3** (122.7 and 129.6 bytes per entry), now 92.3 and 94.9 with exact 8-byte
  dedupe keys (D-068). The listing buffer is 128 KiB; the thread default stays. Relative opens
  are faster or equal in 14 of 16 comparisons. `deep-5k` stays near 0.8 s on Windows whatever
  tmdu does (Windows' own cost per open grows with depth).
- The owner accepted D-066 to D-068, and relaxed P-3 on Windows to 96 for now (D-069). No
  decision is Proposed.

- **0.1.1 published** by the owner on 2026-12-07 (PRs #13 to #15): the WOF fix, faster Windows
  scans with less memory. The changelog section heads its release notes.
- **R-012 started** (branch `session/2026-12-07-package-managers`, D-070 Proposed). The owner
  chose: the assistant creates `richarddlarson/homebrew-tap` and `richarddlarson/scoop-bucket`
  (done); winget automatic, its classic token in the `publish` environment; the owner publishes
  0.1.1 to crates.io by hand to claim the name; the channels are filled for 0.1.1 at once.
  Written: `cargo xtask manifests` and `publish.yml` (checks on all platforms, then the tap, the
  bucket, winget, crates.io). The binstall metadata is untested (building `cargo-binstall` here
  was refused); try `cargo binstall tmdu` after the first release that carries it.

- **R-012 done** apart from winget: the owner added the tokens, published 0.1.1 to crates.io, and
  turned on trusted publishing; `publish.yml` filled the tap
  and the bucket for `v0.1.1` and opened the winget pull request (#499439). The README and the
  release header list the new routes. The owner turned on GitHub's SHA-pinning requirement for
  actions, and allowed the shipper to start `publish.yml` by hand (a local permission rule).
- The owner asked for the apt/dnf repository, AUR, and nixpkgs on the roadmap (R-029 to R-031)
  and chose how the repository is hosted (D-071).

- **2026-12-08 (branch `session/2026-12-08-redraw`):** the winget pull request passed
  validation after a moderator found the Defender error was a clash between two scans, not a
  detection. It waits for a moderator's approval. The owner tried the explorer on Windows x64 and
  ARM64: it works, but in Windows 10's console (Command Prompt and PowerShell windows) the shaded
  map visibly repainted line by line when moving through the list. Redraws now write only changed
  cells, with no erase first (D-072, Proposed): about 3× fewer bytes per key (spec 13 §6).
- At the owner's request ("just do the full release now"), **0.1.2 published** with that fix
  (PR #18; the first run failed Clippy on Windows only, fixed by naming a type the Windows build
  couldn't infer). `publish.yml` updated the tap, the bucket, and crates.io, and opened a second
  winget pull request (#499841, 0.1.2) beside #499439 (0.1.1). Every `cargo binstall` download
  link in the published crate resolves to a release archive with the expected folder; binstall
  itself is still untried.
- The owner tried 0.1.2 on Windows 10's console: a bit faster, but moving through the list still
  shows a repaint flash there. No more work on it for now (R-032 holds the ideas).
- **0.1.3 prepared** (branch `session/2026-12-08-static-crt`, D-073 Proposed): the winget
  validator's logs for #499841 showed `tmdu.exe` exiting with `0xC0000135` (DLL not found) on x64
  and ARM64. Every Windows release so far needed `VCRUNTIME140.dll` and the Universal C Runtime:
  D-007's `+crt-static` was never set. `cargo xtask dist` now sets it and fails if `tmdu.exe`
  imports any C runtime DLL; the import reader was checked against the published 0.1.2 builds.
- At the owner's request, **0.1.3 published** on 2026-12-09 (PR #20). Both published Windows
  executables import only system DLLs. `publish.yml` updated the tap, the bucket, and crates.io,
  and opened winget pull request #501380; at the owner's request the assistant closed #499439
  and #499841 (the broken 0.1.1 and 0.1.2 builds), each with a comment pointing to #501380.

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

**2026-12-04 (session 2, continued; branch `session/2026-12-04-explorer`, not pushed yet):**
The owner accepted D-042 to D-049, made the check of D-047 on Terminal.app a to-do item (R-025),
and had PR #4 (R-005) pushed and merged: all 11 checks passed, including the first real runs of the
color and terminal code on macOS and Windows; CI, CodeQL, and Scorecard passed on `main` at
`7b9fa79`. Then the owner asked to start R-010 while CI ran. Done:
- **R-010 done** (D-050, D-051): `tmdu [PATH]` on a terminal now opens the explorer. Terminal
  session (raw mode, alternate screen, mouse; restored on exit, Ctrl-C, and panic), the event loop
  with progressive scanning, every key and mouse action of spec 11 §4, hover, views, both styles
  with selection, the extension legend, the help overlay, row-diff redraws in synchronized
  updates, and resize. Checked by driving the binary in a pseudo-terminal on `/usr` (1.8 million
  entries): live drawing doesn't slow the scan (5.2 s, against 5.6 s for print mode).
- 13 explorer snapshots (`tests/explorer_snapshots.rs`); CI's smoke test now also runs print and
  JSON modes on every runner and the explorer in a pseudo-terminal on Linux and macOS.
- `crossterm` gains its `events` feature (indirect: `mio`, `signal-hook`; `cargo deny` passes).

- The owner accepted D-050 and D-051 and asked to push and open the PR.

**Next:** the R-010 PR (the explorer has only been run on Linux here; on Windows it is compiled and
linted only, and CI can't run it in a console), merged when the owner asks. Then Phase 2 (R-006,
the parallel engine and Linux backend). Waiting on the owner: the go-ahead to merge, a try of the
explorer on Windows and macOS, and R-025 when a Mac is at hand.

**2026-12-04 (session 2, continued; branch `session/2026-12-04-print-mode`, not pushed yet):**
The owner had PR #3 (R-004) pushed and merged; CI, CodeQL, and Scorecard passed on `main` at
`058b591`, including both macOS jobs, so R-003 is fully done (the Apple Silicon job of the earlier
`main` run had been cancelled while queued, not failed). Then the owner asked to start R-005. Done:
- **R-005 done** (D-046 to D-049): squarified layout (edge-based rectangles; property tests for
  exact cover, proportional areas, determinism), the shaded canvas with cushion shading, seams,
  half-block cells, and labels; the box style with junctions, nesting, "+N more", and labels; the
  bar list; color detection (every rule of spec 12 §2 tested) and conversion; text width and
  truncation by grapheme; print mode with the progress line. `tmdu [PATH]` now draws a picture (a
  terminal gets print mode until the explorer exists). Snapshots of a synthetic home folder in
  `tests/snapshots/` match the mockups' structure; rendered to images for review, the shaded, box,
  and extension pictures look like `spec/img/`.
- 256-color output now maps to the nearest color terminals really show (D-047): the formula in
  spec 10 made the shaded style pale and too bright. Checking it on Terminal.app is now R-025.
- New dependencies, all from the approved list (spec 05 §6): `crossterm` (its `windows` feature
  only, for now), `unicode-width`, `unicode-segmentation`; for tests `insta` and `proptest`.

- The owner accepted D-042 to D-049 and asked to push and open the PR. The check of D-047 on
  macOS Terminal.app became a to-do item, R-025; the decision stands until then.

**Next:** the R-005 PR (CI on all platforms is the first real run of the macOS and Windows color
and terminal code), merged when the owner asks. Then Phase 2 (R-006, the parallel engine and Linux
backend) or R-010 (the explorer), as the owner prefers. Waiting on the owner: the go-ahead to merge,
and R-025 when a Mac is at hand.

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

**2026-12-04 (session 2, branch `session/2026-12-04-phase-0`, not pushed yet):** The owner said
"start at step 0", gave the go-ahead for R-001, and then let the assistant make the remaining
decisions alone overnight, to be reviewed afterwards. Done:
- **R-001 done:** <https://github.com/richarddlarson/tmdu> is public with the README, license, and
  community files; topics, wiki and projects off, discussions on; private vulnerability reporting,
  Dependabot alerts and security updates, secret scanning with push protection; merge commits only
  and merged branches deleted (D-039). `main` there holds only the bootstrap commit.
- **R-002 done** (D-035 to D-038): the Cargo workspace, `src/` skeleton with the full command line
  (`--help`, `--version`, `--credits` work; anything else says scanning isn't built yet),
  `cargo xtask gate`, `deny.toml`, `about.toml`/`about.hbs`, `CODE_OF_CONDUCT.md`, and the
  developer tools installed (versions in spec 16 §7). The gate passes locally.
- **R-003 nearly done** (D-040): `ci.yml`, `scorecard.yml`, `dependabot.yml`, and README badges.
  The first CI run on PR #1 passed all seven checks (the longest job, 2m26s, is the policy check,
  which builds `cargo-deny`). The owner then had the rulesets created ("Protect main" with the
  seven required checks; two for `v*` tags) and PR #1 merged.

- After the merge, GitHub's CodeQL default setup turned out not to support Rust; the owner chose
  advanced setup (D-041), shipped as PR #2 from `session/2026-12-04-codeql`.

**Next:** once `codeql.yml` and Scorecard have run green on `main`, mark R-003 done. Then Phase 1 (R-004).
Waiting on the owner: a review of the **Proposed** decisions, especially the user-facing D-036
(`--json=FILE`) and D-038 (help and version output).

**2026-12-04 (kick-off session):** The owner started tmdu and asked for a full spec, Rust installed,
and the git repository created first. Done:
- **Rust 1.100.1** installed with `rustup` in the owner's account (`~/.cargo`, `~/.rustup`), with
  `rustfmt` and `clippy`. `~/.profile` and `~/.bashrc` now load `~/.cargo/env`.
- The name was checked in every registry and changed from "tdu" to **tmdu** (D-001).
- The local repository `~/dev/proj/tmdu` was created on `main` with the commit identity of D-005,
  and the first commit made directly on `main` (D-034): this spec (D-001 to D-034), the repository
  files (README, LICENSE, CONTRIBUTING, SECURITY, CHANGELOG, `.github` forms and templates), and the
  assistant's setup (`CLAUDE.md`, `.claude/` with the `ci-shipper` agent and the CI guard hook).
- **Nothing is on GitHub yet.**

**Next:** Phase 0, starting with **R-001** (create the public GitHub repository and push), which
needs the owner's go-ahead. Then R-002 and R-003. Waiting on the owner: R-001's go-ahead, and a
review of the **Proposed** decisions in `02-decisions.md`.
