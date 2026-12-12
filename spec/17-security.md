# 17 — Security

Decisions: D-010 (read-only, offline), D-028 (supply chain), D-032 (text safety), D-033 (Windows
privileges).

## 1. Threat model
tmdu is often run on folders it didn't create, sometimes with administrator rights. What it must
withstand:
- **Hostile file names:** escape sequences, control characters, bidirectional overrides, invalid
  Unicode, very long names. → Sanitized before display (spec 10 §8); JSON escapes them.
- **Hostile folder shapes:** directories with millions of entries, chains thousands of levels deep,
  paths longer than any system limit, symlink loops, hard-link webs. → Streaming listings, iterative
  scanning, relative opens, no link following, dedupe sets.
- **Races:** folders replaced by links between listing and opening. → `O_NOFOLLOW | O_DIRECTORY`
  (Linux, macOS), `FILE_FLAG_OPEN_REPARSE_POINT` (Windows); a replaced folder is recorded, never
  followed.
- **Special files:** FIFOs, devices, sockets. → Never opened; their metadata only.
- **Lying filesystems:** impossible sizes or counts. → Saturating arithmetic; no `unwrap` on
  filesystem data.
- **Supply-chain attacks:** compromised dependencies or build steps. → §4.

What tmdu does **not** do, so there is nothing to attack: it never writes or deletes files, never
reads file contents, never connects to a network, has no configuration file, and runs no other
program (D-010), with one exception: when the user presses `y` in the explorer in a Wayland
session, it runs `wl-copy` (found on `PATH`) to copy a path (D-074, D-075, spec 12 §7), without a
shell, with the path on its standard input, never on its command line, and its output discarded.
When the user presses `o` in the explorer, it asks the system's file manager to show the item
(D-079, spec 12 §8): it runs `explorer.exe` (from `%SystemRoot%`), `/usr/bin/open -R`, or
`dbus-send` and then `xdg-open` (found on `PATH`), without a shell, with the path as one argument
or a percent-encoded URI, and nothing connected to their input or output. It never opens the item
itself, so no program is started through its file type; and it refuses over SSH, without a
display, and as root on Linux and macOS, so no file manager runs with root's rights.
Elsewhere the clipboard is set through `arboard`, in-process; under X11 that means tmdu answers
other programs' requests for the copied text, through the X server it already reaches, until it
exits. Over SSH or without a display, the explorer asks the terminal once whether it can copy
(spec 12 §7) and reads only the reply. Paths with control characters are never copied, so a paste can't
run commands hidden in a file name.

## 2. Robustness rules
- The scanner is iterative (job queues), so folder depth can't overflow a stack. Rendering recursion
  is bounded: the layout descends at most 256 levels (deeper content is drawn as part of its level-256
  ancestor), and box nesting at most 6.
- Memory grows with the number of entries only; per-directory buffers are reused, and huge
  directories are streamed in chunks (spec 05 §4).
- Every OS call's error is handled; a failure affects only the entry or folder it concerns.
- The terminal is restored on every exit path, including panics (a panic hook runs before abort).

## 3. Safe code
- `#![deny(unsafe_code)]` at the crate root. Only the platform modules (`scan/linux.rs`,
  `scan/macos.rs`, `scan/windows.rs`, `scan/mounts.rs`) may allow it, and every `unsafe` block has a
  `// SAFETY:` comment explaining why it is sound (`clippy::undocumented_unsafe_blocks` is denied).
  The never-shipped `xtask` follows the same rule, with one module allowed: `xtask/src/peak.rs`,
  which reads peak memory on Windows (D-066).
- Prefer safe wrappers (`rustix`) over raw `libc`; raw buffers from the OS (`getdents64`,
  `getattrlistbulk`, `FILE_ID_EXTD_DIR_INFO`) are parsed with bounds checks on every offset and
  length, and the parsers are fuzzed (spec 18 §6).
- No `unwrap` or `expect` on data from the filesystem or the user; Clippy's
  `unwrap_used` is denied outside tests.

## 4. Supply chain (D-028)
- **Dependencies:** few and permissive (spec 05 §6, 15); `Cargo.lock` committed; `--locked`
  everywhere; `cargo deny check` (licenses, RustSec advisories, bans, crates.io only) in the gate and
  in CI.
- **Updates:** Dependabot, weekly and grouped, for Cargo and Actions; each update passes the full
  gate.
- **CI:** Actions pinned to full commit SHAs (enforced by GitHub); read-only token by default;
  outside contributors' workflows need approval; release jobs get `contents: write`,
  `id-token: write`, and `attestations: write` only where needed; no secrets in pull-request
  workflows.
- **Scanning:** CodeQL (Rust and Actions), secret scanning with push protection, OpenSSF Scorecard.
- **Releases:** built only by CI from a protected tag; draft until the owner publishes;
  `SHA256SUMS`, build-provenance attestations, and an SBOM on every release; builds are reproducible
  in practice (pinned toolchain, locked dependencies, build paths removed).
- **Publishing:** crates.io via trusted publishing (no stored token); the Homebrew and Scoop token
  is fine-grained and limited to the tap and the bucket; the winget token is classic
  (`public_repo`), because wingetcreate accepts nothing narrower. Both are secrets of the GitHub
  environment `publish`, which only `main` and `v*` tags can use (D-070).

## 5. Reporting
`SECURITY.md` asks for private reports through GitHub's private vulnerability reporting, explains
which versions get fixes (the latest release), and shows how to check a download.
