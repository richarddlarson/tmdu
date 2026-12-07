# Changelog

What's new in each tmdu release, newest first. Each release's full notes and downloads are on its
[GitHub release page](https://github.com/richarddlarson/tmdu/releases). The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/); `0.x` releases are betas.

## [Unreleased]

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

[Unreleased]: https://github.com/richarddlarson/tmdu/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/richarddlarson/tmdu/releases/tag/v0.1.0
