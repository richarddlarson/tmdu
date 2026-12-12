# tmdu

**TreeMap Disk Usage** — see what's eating your disk, right in the terminal.

**Website:** [tmdu.dev](https://tmdu.dev)

tmdu scans a folder as fast as your operating system allows and shows what takes up the space as a
WinDirStat-style **cushion-shaded treemap** drawn with terminal characters, plus a ranked list.
Explore it interactively with the keyboard and mouse, or print a one-shot picture. One small,
self-contained binary for **Linux, macOS, and Windows** (x64 and ARM64), with the same experience on
each.

[![CI](https://github.com/richarddlarson/tmdu/actions/workflows/ci.yml/badge.svg)](https://github.com/richarddlarson/tmdu/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![OpenSSF Scorecard](https://api.scorecard.dev/projects/github.com/richarddlarson/tmdu/badge)](https://scorecard.dev/viewer/?uri=github.com/richarddlarson/tmdu)
[![OpenSSF Best Practices](https://www.bestpractices.dev/projects/17656/badge)](https://www.bestpractices.dev/projects/17656)
![Status: beta](https://img.shields.io/badge/status-beta-yellow.svg)
![Platforms: Linux | macOS | Windows](https://img.shields.io/badge/platforms-Linux%20%7C%20macOS%20%7C%20Windows-informational.svg)

> **Status:** tmdu is a **beta**. The interactive explorer (`tmdu [PATH]`), print mode
> (`tmdu -p [PATH]`), and JSON output work on Linux, macOS, and Windows, each with its own fast
> parallel scanner. It is new, so please [report anything that looks wrong](https://github.com/richarddlarson/tmdu/issues/new/choose).

![tmdu's interactive explorer in the shaded style: a cushion treemap of a home folder above a ranked list](site/img/explorer-shaded.png)

<sub>Every picture here is drawn by tmdu's own renderer from a sample home folder. The
[website](https://tmdu.dev) plays the whole tour.</sub>

## Features

- **Two treemap styles.** *Shaded*: cushion-shaded tiles in 24-bit color, two pixels per character
  cell, showing every level of nesting. *Boxes*: clean box-drawing outlines with nested levels, no
  color needed.
- **Interactive explorer.** Drill into folders, go back, hover to see what's under the pointer,
  switch styles, color by item or by file extension, and switch between disk usage and apparent
  size, without rescanning. Results appear while the scan is still running.
- **Print mode** for a one-shot picture, and **JSON output** for scripts.
- **Fast on every OS.** A parallel scanner with a native fast path for each platform: `statx` on
  Linux, `getattrlistbulk` on macOS, and directory information classes on Windows, so sizes come
  with the listing instead of one call per file. On Linux it scans a million files and folders in
  0.75 s, about four times faster than `du -s`
  ([measurements](spec/13-performance.md#6-measurements)).
- **Accurate.** Disk usage by default (sparse files and compression included), hard links counted
  once, no link following, virtual and duplicate mounts skipped, unreadable folders flagged.
- **Safe.** Strictly read-only and offline: never writes, deletes, or reads file contents, never
  downloads cloud placeholders, and never connects to the network.

## More styles

| Colored by file extension, with a legend | The box style, two levels deep |
|---|---|
| ![The shaded style colored by file extension: .jpg, .mov, .mp4, and others each have a color](site/img/explorer-extensions.png) | ![The box style: outlined tiles with labels, two levels of nesting](site/img/explorer-boxes.png) |

Print mode works anywhere, even without color. This is `tmdu -p -s boxes --color never -W 80 -H 24 ~`
on the same folder:

```text
/home/alex  ·  116 GiB  ·  206 files  ·  20 dirs  ·  1.2s  ·  1 unreadable
┌──────────────────────────┬─────────────────────────┬────────────┬────────────┐
│Videos/                   │Photos/                  │Projects/   │Downloads/  │
│39.8 GiB 34%              │38.3 GiB 33%             │7.0 GiB 6%  │7.0 GiB 6%  │
│                          │                         │            │            │
│                          │                         │            │            │
│                          │                         │            │            │
│                          │                         │            │            │
│                          │                         │            │            │
│                          │                         │            │            │
│                          │                         ├────────────┴─┬──────────┤
│                          │                         │Games/        │backup-20…│
│                          │                         │7.0 GiB 6%    │5.0 GiB 4%│
│                          │                         │              │          │
│                          │                         │              │          │
│                          │                         │              │          │
│                          │                         │              │          │
│                          │                         ├─────────┬────┴───┬──────┤
│                          │                         │Music/   │.local/ │.cach…│
│                          │                         │4.4 GiB  │4.0 GiB │      │
│                          │                         │         │        │      │
│                          │                         │         │        │      │
│                          │                         │         │        │      │
│                          │                         │         │        ├──────┤
└──────────────────────────┴─────────────────────────┴─────────┴────────┴──────┘
  Videos/                 39.8 GiB  34.4% ██████████··················· 54 files
  Photos/                 38.3 GiB  33.0% █████████▋··················· 90 files
  Projects/                7.0 GiB   6.0% █▊···························  2 files
  Downloads/               7.0 GiB   6.0% █▊···························   1 file
  Games/                   7.0 GiB   6.0% █▊···························  2 files
  backup-2026-11.tar.zst   5.0 GiB   4.3% █▎···························
  Music/                   4.4 GiB   3.8% █▏··························· 50 files
  .local/                  4.0 GiB   3.5% █····························   1 file
  .cache/                  3.0 GiB   2.6% ▊····························   1 file
  Documents/               429 MiB   0.4% ▏····························  2 files
  notes.md                12.0 KiB   0.0% ·····························
  .bashrc                  4.0 KiB   0.0% ·····························
  … 1 more item (4.0 KiB)
```

## Install

| Platform | How |
|----------|-----|
| macOS, Linux (Homebrew) | `brew install richarddlarson/tap/tmdu` |
| macOS, Linux | `curl --proto '=https' --tlsv1.2 -LsSf https://github.com/richarddlarson/tmdu/releases/latest/download/install.sh \| sh` |
| Windows (Scoop) | `scoop bucket add tmdu https://github.com/richarddlarson/scoop-bucket`, then `scoop install tmdu` |
| Windows | `powershell -ExecutionPolicy Bypass -c "irm https://github.com/richarddlarson/tmdu/releases/latest/download/install.ps1 \| iex"` |
| Any system with Rust | `cargo install --locked tmdu` (builds it from source) |
| Debian, Ubuntu, Mint | download the `.deb` from the [latest release](https://github.com/richarddlarson/tmdu/releases/latest), then `sudo apt install ./tmdu_<version>-1_amd64.deb` (`arm64` on ARM) |
| Fedora, RHEL, openSUSE | download the `.rpm`, then `sudo dnf install ./tmdu-<version>-1.x86_64.rpm` (`aarch64` on ARM; `zypper install` on openSUSE) |
| Anything else | download the archive for your system from the [latest release](https://github.com/richarddlarson/tmdu/releases/latest) and put `tmdu` in a folder on your `PATH` |

The install scripts check the download's SHA-256 checksum and never need `sudo` or administrator
rights: they install to `~/.local/bin` (on Windows, `%LOCALAPPDATA%\Programs\tmdu`, added to your
`PATH`). Homebrew and Scoop update tmdu with the rest of your packages (`brew upgrade`,
`scoop update tmdu`); with the scripts, run the same command again. winget (`winget install
richarddlarson.tmdu`) is coming once Microsoft has reviewed the package.

Every release includes SHA-256 checksums, an SBOM, and GitHub build-provenance attestations
(`gh attestation verify <file> --repo richarddlarson/tmdu`). See [SECURITY.md](SECURITY.md).

## Usage

```sh
tmdu                 # explore the current folder
tmdu ~/Downloads     # explore a folder
tmdu -p /var         # print one picture and exit
tmdu -p -s boxes .   # print the box style
tmdu --json . > scan.json
```

| Key | Action |
|-----|--------|
| `↑` `↓` / `k` `j` | Select |
| `Enter` `→` | Open folder |
| `Backspace` `←` | Back |
| `s` | Shaded ⇄ boxes |
| `+` `-` | Box nesting depth |
| `c` | Color by item ⇄ by extension |
| `a` | Disk usage ⇄ apparent size |
| `v` | Map + list / map / list |
| `y` | Copy the full path of the item shown at the bottom (beta) |
| `o` | Show that item in Explorer, Finder, or your file manager (beta) |
| `?` | Help |
| `q` | Quit |

Mouse: hover shows the item under the pointer, click selects, double-click opens, right-click goes
back.

**Copying a path is in beta.** `y` puts the path on the system clipboard; over SSH it asks your
terminal to copy it, which works only in terminals that allow it. On Linux, paste it with Ctrl+V
(Ctrl+Shift+V in a terminal): middle-click and Shift+Insert paste the text you last highlighted
instead, which `y` leaves alone. It is new and still being tried on each system, so please
[report](https://github.com/richarddlarson/tmdu/issues/new/choose) anything that doesn't paste as
expected.

**Showing an item in the file manager is in beta too.** `o` opens the folder of the item shown at
the bottom in Explorer, Finder, or your desktop's file manager, with the item selected, like
"Open file location". tmdu never opens the item itself, so a program is shown, not started. It
doesn't work over SSH, or when tmdu runs as root on Linux or macOS.

## How it's built

tmdu is written in Rust and developed **spec-first**: every decision about how it looks, behaves,
scans, builds, and ships is recorded in [`spec/`](spec/README.md), complete enough to rebuild the
project from. Good places to start: [requirements](spec/01-requirements.md),
[decisions](spec/02-decisions.md), [rendering](spec/10-rendering.md), and the per-OS fast paths for
[Linux](spec/07-platform-linux.md), [macOS](spec/08-platform-macos.md), and
[Windows](spec/09-platform-windows.md).

## Contributing

Contributions are welcome. Please read [CONTRIBUTING.md](CONTRIBUTING.md) first. To report a
security problem, use [private reporting](https://github.com/richarddlarson/tmdu/security/advisories/new)
rather than a public issue.

## License

[MIT](LICENSE) © 2026 The tmdu Contributors.
