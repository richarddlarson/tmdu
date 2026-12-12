# tmdu Specification

**tmdu** (TreeMap Disk Usage) is a free, open-source, command-line disk-usage visualizer for Linux,
macOS, and Windows. It scans a folder as fast as each operating system allows and shows what takes
up the space as a cushion-shaded treemap drawn with terminal characters, in the spirit of
WinDirStat, either as a one-shot picture or as an interactive explorer.

**The rule for this folder:** `/spec` is the single source of truth. If everything else in the
repository were lost, someone should be able to rebuild tmdu from these documents alone. Every
decision about look, feel, behavior, build, packaging, install, performance, or development process
is recorded here.

## Document index

| File | Purpose |
|------|---------|
| [00-provenance.md](00-provenance.md) | The project brief the owner gave at kick-off. Never edited. |
| [01-requirements.md](01-requirements.md) | What tmdu must do: goals, platforms, features, quality targets, and what is out of scope. |
| [02-decisions.md](02-decisions.md) | Decision log: one numbered entry (D-NNN) per decision, with the reasoning. |
| [03-open-questions.md](03-open-questions.md) | Questions not yet answered. Each moves to the decision log once answered. |
| [04-process.md](04-process.md) | How work is done: spec discipline, git, pull requests, the commit gate, and the AI assistant's rules. |
| [05-architecture.md](05-architecture.md) | Source layout, modules, data model, threading, and the dependency list. |
| [06-scanner.md](06-scanner.md) | What a scan means on every platform: sizes, links, mounts, errors, progress, and the correctness oracle. |
| [07-platform-linux.md](07-platform-linux.md) | Linux fast path and filesystem-specific behavior (ext4, XFS, btrfs, ZFS, network and virtual filesystems). |
| [08-platform-macos.md](08-platform-macos.md) | macOS fast path and filesystem-specific behavior (APFS, HFS+, firmlinks, privacy protection). |
| [09-platform-windows.md](09-platform-windows.md) | Windows fast path and filesystem-specific behavior (NTFS, ReFS, exFAT/FAT32, reparse points, cloud files). |
| [10-rendering.md](10-rendering.md) | Treemap layout, cushion shading, half-block pixels, box style, the bar list, labels, and text safety. |
| [11-cli-and-tui.md](11-cli-and-tui.md) | Command-line interface, print mode, the interactive explorer, keys, mouse, and JSON output. |
| [12-terminals.md](12-terminals.md) | Terminal capabilities across platforms: color depth, Unicode, input, and fallbacks. |
| [13-performance.md](13-performance.md) | Performance targets, the benchmark method and corpora, and build-level optimizations. |
| [14-roadmap.md](14-roadmap.md) | "Where we left off", the build plan in phases, and the backlog (R-NNN items). |
| [15-licensing-and-sbom.md](15-licensing-and-sbom.md) | MIT license, third-party license policy, SBOM, and third-party notices. |
| [16-packaging-and-release.md](16-packaging-and-release.md) | Release artifacts, install routes for each OS, CI workflows, signing, and versioning. |
| [17-security.md](17-security.md) | Threat model, safety rules for the code, and supply-chain and repository protection. |
| [18-testing.md](18-testing.md) | Test strategy: unit, snapshot, per-OS scanner, oracle-equivalence, and benchmark tests. |
| [19-website.md](19-website.md) | The website on GitHub Pages: content, look, the terminal demo drawn by tmdu's renderer, and deploying. |
| [session-log.md](session-log.md) | What each working session did, newest first (the latest is at the top of 14-roadmap.md). |
| [img/](img/) | Design mockups referenced by 10 and 11 (see 15 §5 for their origin). |

## Design mockups

These pictures are the visual target for the interactive explorer (spec 10, 11). They were rendered
from a synthetic home folder.

| Shaded style (default) | Box style | Shaded, colored by file extension |
|---|---|---|
| ![Shaded style](img/mockup-shaded.png) | ![Box style](img/mockup-boxes.png) | ![Extension colors](img/mockup-extensions.png) |

## Conventions

- Markdown only, so the spec reads well as plain text and diffs cleanly in git.
- Numbered prefixes (`NN-name.md`) set the reading order. New documents take the next free number.
- When a decision overrides an earlier one, the earlier entry in `02-decisions.md` is marked
  **Superseded by D-xxx** and left in place rather than deleted.
- US English. "The owner" is the project owner; "the assistant" is the AI coding assistant
  (Claude Code).
- Requirement ids (`F-`, `N-`), decision ids (`D-`), question ids (`Q`), and roadmap ids (`R-`) are
  never reused.
