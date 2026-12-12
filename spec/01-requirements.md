# 01 — Requirements

What tmdu must do. Each requirement has an id (`F-` functional, `N-` non-functional) that tests,
decisions, and roadmap items refer to. The detailed behavior lives in the documents linked from each
section.

## 1. Purpose
tmdu answers one question quickly and visually, in any terminal on any major operating system:
**what is taking up the space in this folder?** It shows the answer as a treemap, where each file
and folder is a rectangle whose area is proportional to its size, plus a ranked list.

## 2. Users and platforms
- **Users:** anyone comfortable typing a command in a terminal, from people cleaning a full laptop
  drive to administrators checking servers over SSH.
- **Platforms (D-003):** Linux (x86_64, ARM64), macOS (Apple Silicon, Intel), and Windows (x64,
  ARM64). The minimum versions are in D-003.
- **Same experience everywhere (N-5):** the same command, options, keys, mouse actions, visuals, and
  output on every platform. Differences are allowed only where a platform truly differs (for
  example a terminal without 24-bit color), and each is documented in spec 12.

## 3. Functional requirements

### Scanning (spec 06–09)
- **F-1** Scan a folder (default: the current folder) and every folder below it, recording each
  file's and folder's size, file count, and folder count.
- **F-2** Report **disk usage** (space actually allocated on disk) by default, and **apparent size**
  (the file's length) on request (`--apparent`) (D-009).
- **F-3** Count a file with several hard links **once** (D-015).
- **F-4** Never follow symbolic links, junctions, or other redirections (D-014).
- **F-5** Don't count virtual filesystems (`/proc`, `/sys`, …), image-backed mounts whose backing
  file is already counted, or network filesystems unless asked; optionally stay on one filesystem
  (`-x`) (D-014).
- **F-6** Keep going past anything unreadable; count and flag what couldn't be read, and say why
  where the platform tells us (for example macOS privacy protection).
- **F-7** Never change, open for reading, or download any file. Scanning must not wake cloud
  placeholders (OneDrive, iCloud) (D-010).
- **F-8** Be cancellable at any moment (Esc, `q`, Ctrl-C) with the terminal restored.

### Views (spec 10)
- **F-10** **Shaded style:** a cushion-shaded treemap in 24-bit (or 256) color, two pixels per
  character cell, showing every level of nesting.
- **F-11** **Box style:** a treemap of box-drawing lines that needs no color, with nested levels
  (1 to 6, chosen by the user) under title rows.
- **F-12** **Bar list:** the items of the current folder ranked by size, with name, size, percent,
  a 1/8-character-precision bar, and file count; colors match the map.
- **F-13** **Color by item or by extension:** tiles colored by their top-level item, or by file
  extension with a legend (shaded style).
- **F-14** Labels on tiles wherever a readable name fits; sizes are never truncated.

### Modes (spec 11)
- **F-20** **Interactive explorer** (default on a terminal): opens immediately, fills in while the
  scan runs, and lets the user select, drill in, go back, switch style, colors, and view, by
  keyboard and by mouse, with hover showing the path under the pointer, copy the full path
  of the item shown to the clipboard (D-074, D-075; beta, D-076), and show it in the system's
  file manager (D-079; beta).
- **F-21** **Print mode** (`-p`, and automatic when output is not a terminal): one picture of the
  folder (header, map, list) written to standard output, then exit.
- **F-22** **JSON output** (`--json`): the scan result as JSON, for scripts and other tools.
- **F-23** Help (`--help`, and `?` in the explorer), `--version`, shell completions, a man page, and
  `--credits` listing third-party licenses.

## 4. Non-functional requirements
- **N-1 Speed:** use every reasonable platform-specific technique to scan as fast as the hardware
  and operating system allow (spec 07–09). Targets and measurement: spec 13.
- **N-2 Memory:** stay lean for trees of tens of millions of entries (target in spec 13).
- **N-3 Responsiveness:** the explorer's first frame within 100 ms of launch, and every frame and
  key response well under the time a person notices (spec 13).
- **N-4 Correctness:** every fast platform path produces exactly the same tree as the portable
  reference scanner on the same files (the "oracle", spec 06 §7, 18).
- **N-5 Parity:** the same experience on every platform (§2, spec 12).
- **N-6 Easy install:** one self-contained executable with no runtime to install; native install
  routes for each OS with no administrator rights needed (spec 16).
- **N-7 Security:** read-only, offline, safe with hostile file names and hostile folder shapes, and a
  locked-down supply chain (spec 17).
- **N-8 Lean:** few, well-maintained, permissively licensed dependencies (spec 05 §6, 15); a small
  binary (target: under 5 MB).
- **N-9 Maintainable:** the spec is complete enough to rebuild from (spec 04); code is formatted,
  lint-clean, tested on every platform in CI, and every change goes through a pull request.
- **N-10 Accessible:** never rely on color alone: every tile with room has a text label, and the
  list names every item (a colorblind-safe palette is R-020).

## 5. Out of scope for 1.0
These are deliberately left out of the first release. Several are on the roadmap (spec 14).
- Deleting, moving, or opening files (tmdu 1.0 is strictly read-only; see Q4).
- Exclude patterns and filters (R-017).
- Saving and comparing scans over time (R-018); JSON output (F-22) is the building block.
- A graphical (windowed) version.
- Reading filesystem structures directly, such as the NTFS master file table (R-013).
