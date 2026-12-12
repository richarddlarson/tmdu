# 18 — Testing

Decisions: D-012 (oracle), D-025 (strategy), D-026 (CI). Every test runs in CI on all six runners
unless marked otherwise, and locally with `cargo test`.

## 1. Unit tests
Next to the code they test (`#[cfg(test)]`):
- `render/text.rs`: sanitizing (every control and bidi character, invalid UTF-8 and WTF-8), width of
  wide and combining characters, truncation at grapheme boundaries, size formatting at every unit
  boundary in both unit systems.
- `render/squarify.rs`: known layouts for small inputs; edge cases (one item, equal sizes, zero-size
  rectangle).
- `render/shaded.rs`: shading of a single tile matches reference values; seams; half-block encoding;
  label placement rules (fits, doesn't fit, size never truncated).
- `render/boxes.rs`: the junction table for all 16 combinations; nesting and "+N more"; ownership.
- `render/list.rs`: bars at every eighth; column narrowing.
- `render/palette.rs` and `term/caps.rs`: 256-color quantization; every detection rule of spec 12 §2.
- `scan/tree.rs`: merging out of order within the ordering guarantee, totals, completion, sorting
  ties, saturating sums.
- Platform parsers: `getattrlistbulk` buffers (`scan/attrbuf.rs`) and `FILE_ID_EXTD_DIR_INFO`
  buffers (`scan/dirinfo.rs`) parse correctly or fail safely. They run on every platform, on
  buffers built by the tests the way the kernel packs them, plus malformed ones; buffers captured
  from real calls come when a Mac and a Windows machine are at hand (R-025).
- `scan/linux.rs`: a folder big enough to be measured by several threads (D-058) gives the same
  entries, in the same order, as one thread.

## 2. Property tests (`proptest`)
- Squarify: total area preserved within rounding; no overlaps; exact cover; deterministic.
- Shaded canvas: every pixel assigned; each top-level item's pixel count is proportional to its
  size within one pixel per edge.
- Text: sanitized output never contains a control or bidi character; truncated width never exceeds
  the limit.

## 3. Scanner fixture tests (`tests/scan_*.rs`)
Real folders built in a temporary directory on each runner:
- nested folders, empty folders, zero-byte and large sparse files;
- hard links (several per file, across folders), symlinks to files and folders, a symlink loop,
  Windows junctions and directory symlinks (where the runner allows creating them);
- unreadable folders (Unix permissions; Windows ACLs);
- Unicode names (CJK, emoji, combining marks), names with control characters, and invalid names
  (non-UTF-8 bytes on Linux; unpaired surrogates on Windows);
- a 2,000-deep chain and a path longer than 4,096 bytes (Linux, macOS) or 32,000 characters
  (Windows), built with relative operations; on Windows so far, 12 levels and over 1,200
  characters, past `MAX_PATH` (D-056);
- a folder with 100,000 entries;
- **Linux, privileged** (CI only, with `sudo`): a tmpfs mount (normal class, `-x` boundary), an
  overlay mount (image class), and a proc mount (virtual class), built by
  `.github/scripts/make-mounts.sh`; the `mount_classes` test is `#[ignore]`d and CI runs it with
  `--ignored` (D-052). Locally, `unshare -rmpf` gives a namespace where the script can mount.
Each test checks the full tree against expected values: names, kinds, both sizes (where predictable
on that filesystem), counts, flags, and totals.

## 4. Oracle equivalence (D-012)
For every fixture of §3 and for the `realistic` corpus at 100,000 entries: scan with the fast backend
and with the portable backend, sort both, and compare node by node (spec 06 §7). Any difference fails
with a readable diff of the first mismatches. The fast backend runs twice: on one thread, where even
the hard-link choice must match, and on eight (D-052). The `realistic` corpus is built by
`tmdu::corpus` from the fixed seed (D-054). On Linux and macOS, the disk-usage total of the scan
root is also compared with `du -sk` (both count hard links once).

## 5. Rendering snapshots (`insta`)
- Print mode on a fixed synthetic tree (built in memory by `scan::synthetic`, no filesystem;
  `tests/print_snapshots.rs`), on a representative set (D-049): the box style without color at
  40 × 12, 80 × 24, 120 × 40, and 200 × 60; nested boxes; boxes with color; the list in both unit
  systems; the shaded style in 24-bit at 40 × 12 and 80 × 24, in 256 colors, and by extension; and
  boxes by extension; and a Mac home folder with privacy-blocked folders, at 80 and 40 columns
  (D-060). Snapshots store the exact text, with escape sequences made visible as `␛`.
- Explorer frames from `view::compose` after scripted key and mouse sequences
  (`tests/explorer_snapshots.rs`, D-051): selection, drilling in and back, messages, style switch,
  depth changes, extension mode with its legend, views, help overlay, privacy-blocked folders and
  their overlay (D-060), hover and clicks, small terminals, no color, and a partial tree during
  scanning (`scan::synthetic::build_partial`). Most are plain text; the selection snapshots keep
  their escape sequences.
- JSON output for the same trees, including invalid names.
- The website's demo (`site/demo.js`) is the explorer drawn on the same tree; a test in `xtask`
  fails when it differs from what the renderer draws now (spec 19 §3).
- Snapshot changes are reviewed like code (`cargo insta review`), never accepted blindly.

## 6. Fuzzing (not in the per-PR CI)
`cargo fuzz` targets in `fuzz/` (D-063): `text` (the name sanitizer, truncation, and wrapping),
`layout`, `macos_listing` and `windows_listing` (the platform buffer parsers), and `mountinfo`.
The `fuzz` workflow runs them through ClusterFuzzLite with AddressSanitizer: five minutes on pull
requests that touch the code, an hour weekly. Before a release, each also runs locally for a few
minutes: `cd fuzz && cargo +nightly-2026-12-05 fuzz run <target> -- -max_total_time=300`. A new
parser of outside bytes gets a target in the same change.

## 7. Smoke and end-to-end tests
- CI builds the release binary on every runner and runs it: `--version`, `--help`, `--credits`,
  print mode on `tests/` with and without color, JSON mode, and the explorer in a pseudo-terminal
  (Linux and macOS; `.github/scripts/explorer-smoke.py`) with scripted keys, checking it draws,
  exits with code 0, and restores the terminal.
- The release workflow repeats the smoke test on every artifact on its own runner kind (spec 16 §5).

## 8. Benchmarks
Covered by spec 13: performance regressions are reported, not gated, apart from memory and size.
