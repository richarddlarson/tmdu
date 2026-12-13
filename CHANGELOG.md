# Changelog

What's new in each tmdu release, newest first. Each release's full notes and downloads are on its
[GitHub release page](https://github.com/richarddlarson/tmdu/releases). The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/); `0.x` releases are betas.

## [Unreleased]

## [0.3.0] - 2026-12-12
A beta with one new feature, itself in beta: showing an item in the file manager.

### Added
- **Show in the file manager (beta).** In the explorer, `o` opens the folder of the item the
  bottom line shows in Explorer, Finder, or your desktop's file manager, with the item selected,
  like "Open file location". tmdu never opens the item itself, so a program is shown, not
  started. It doesn't work over SSH (the item is on the other computer), or when tmdu runs as
  root on Linux or macOS. Showing in the file manager is a beta feature: it is new on every
  system, so please [report](https://github.com/richarddlarson/tmdu/issues) anything that
  doesn't work.

### Changed
- **Copying (beta) on Linux: how to paste.** `y` sets the clipboard, not the text you last
  highlighted, so paste a copied path with Ctrl+V (Ctrl+Shift+V in a terminal); middle-click and
  Shift+Insert paste the highlighted text instead. The README and the website now say so.

### Fixed
- **The arrow keys now take over from the mouse.** After moving the selection with the keyboard,
  the bottom line (and `y` and `o`) showed the item under the resting mouse pointer instead of the
  newly selected one. Keys that move the selection now end the hover.

## [0.2.0] - 2026-12-11
A beta with one new feature, itself in beta: copying a path.

### Added
- **Copy a path (beta).** In the explorer, `y` copies the full path of the item the bottom line
  shows (the one under the mouse pointer, or else the selected one) to the clipboard, to use
  elsewhere. tmdu sets the system clipboard itself, with nothing else to install; over SSH it
  asks the terminal to copy it, and says whether the terminal confirmed it can. Copying is a
  beta feature: it is new on every system, so please
  [report](https://github.com/richarddlarson/tmdu/issues) anything that doesn't work.
- **A website:** [tmdu.dev](https://tmdu.dev) shows tmdu at work and every way to install it.

## [0.1.3] - 2026-12-08
A bug-fix beta for Windows.

### Fixed
- **Windows: tmdu didn't start on PCs without the Visual C++ Redistributable.** The Windows
  downloads (and the Scoop and winget packages made from them) needed Microsoft's C runtime
  installed separately, which many PCs have but a fresh Windows doesn't; without it, tmdu
  exited at once with a missing-DLL error. The runtime is now built into `tmdu.exe`, as intended
  from the start, so it runs on any Windows 10 or 11 PC. Builds from `cargo install` weren't
  affected.

## [0.1.2] - 2026-12-08
A bug-fix beta for the explorer on older Windows consoles.

### Fixed
- **Smoother redraws in the explorer.** Moving through the list in the shaded map no longer
  visibly repaints the screen line by line in the classic Command Prompt and PowerShell windows
  (Windows 10's console). The explorer now redraws only the parts of the screen that changed,
  and no longer blanks a line before drawing it, so it sends about a third as much to the
  terminal. Other terminals benefit too.

## [0.1.1] - 2026-12-07
A bug-fix beta for Windows.

### Fixed
- **Windows: compressed system files were counted as using no space.** Files compressed by
  Windows itself to save space (Compact OS, or `compact.exe /exe`), common in the Windows folder
  and in some apps, showed 0 bytes on disk, so tmdu underreported those folders. They now show
  the space they really take.

### Changed
- **Windows: faster, with less memory.** Each folder is opened from its parent instead of by its
  full path, and listed with a better-sized buffer: up to 18% faster in our benchmarks. Large
  scans use about a quarter less memory (on a million files and folders, 92 to 95 bytes each
  instead of 123 to 130).

## [0.1.0] - 2026-12-06
The first release, a beta.

### Added
- **The interactive explorer** (`tmdu [PATH]`): open folders and go back, select with the keyboard
  or mouse, hover to see what's under the pointer, switch between the shaded and box styles, color
  by item or by file extension, switch between disk usage and apparent size without rescanning,
  and choose map, list, or both. Results appear while the scan is still running; `?` shows the
  keys.
- **Print mode** (`tmdu -p`) for one picture, and **JSON output** (`tmdu --json`) for scripts.
- **Fast parallel scanners** for each system: `statx` on Linux, `getattrlistbulk` on macOS, and
  directory information classes on Windows, each checked against a portable scanner.
- **Accurate sizes:** disk usage by default (`--apparent` for apparent sizes), hard links counted
  once, links never followed, virtual and duplicate mounts skipped, unreadable folders flagged, and
  folders macOS keeps private shown as "privacy blocked", with how to include them in `--help`.
- **Safe:** strictly read-only and offline; never reads file contents or downloads cloud files.
- **Downloads** for Linux, macOS (one universal binary), and Windows, on x64 and ARM64: archives,
  `.deb` and `.rpm` packages, and install scripts that check checksums. Each includes a man page
  (not on Windows) and shell completions for bash, zsh, fish, PowerShell, and elvish.
- The complete design specification in [`spec/`](spec/README.md).

[Unreleased]: https://github.com/richarddlarson/tmdu/compare/v0.3.0...HEAD
[0.3.0]: https://github.com/richarddlarson/tmdu/releases/tag/v0.3.0
[0.2.0]: https://github.com/richarddlarson/tmdu/releases/tag/v0.2.0
[0.1.3]: https://github.com/richarddlarson/tmdu/releases/tag/v0.1.3
[0.1.2]: https://github.com/richarddlarson/tmdu/releases/tag/v0.1.2
[0.1.1]: https://github.com/richarddlarson/tmdu/releases/tag/v0.1.1
[0.1.0]: https://github.com/richarddlarson/tmdu/releases/tag/v0.1.0
