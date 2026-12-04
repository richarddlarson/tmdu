# tmdu — TreeMap Disk Usage

A fast, cross-platform (Linux, macOS, Windows; x64 and ARM64) terminal disk-usage visualizer with
WinDirStat-style cushion treemaps, written in Rust. MIT-licensed, public at
`github.com/richarddlarson/tmdu`.

## Start every session here
1. Read `spec/README.md`, then `spec/04-process.md`.
2. Read **"Where we left off"** at the top of `spec/14-roadmap.md`: it says what is done, what is
   next, and what is waiting on the owner.
3. Read the spec documents the task touches before changing anything.

## The rules that matter most (full text in spec 04)
- **`/spec` is the source of truth.** Every decision about look, behavior, scanning, build,
  packaging, or process goes in `spec/02-decisions.md` (and the documents it affects) **in the same
  commit** as the change. `spec/00-provenance.md` is never edited.
- **Ask the owner** about anything users see or how tmdu is distributed; choose technical defaults
  yourself and record them as **Proposed** decisions.
- **Git:** work on a `session/YYYY-MM-DD-<topic>` branch; never commit to `main` (the only exception
  was the bootstrap commit, D-034). Push, open PRs, and merge **only when the owner asks**, through
  the background `ci-shipper` agent (`.claude/agents/ci-shipper.md`); a hook blocks those commands
  in the main session. Merge commits only.
- **Commit gate** — run before every commit; commit only if it all passes:
  `cargo fmt --all --check && cargo clippy --workspace --all-targets --locked -- -D warnings && cargo test --workspace --locked && cargo deny check && cargo build --release --locked`
  (`cargo xtask gate` once it exists). Until the Cargo workspace exists (R-002), check that the spec
  reads correctly and `git status` shows only intended files.
- **Same experience on every OS** (spec 01 N-5, 12). Platform-specific scanning lives in spec 07
  (Linux), 08 (macOS), 09 (Windows); the portable backend is the correctness oracle (spec 06 §7).
- **Read-only and offline** (D-010); `unsafe` only in the platform scanner modules (spec 17).
- **Lean:** only the dependencies in spec 05 §6; a new one is a recorded decision with its license
  checked (spec 15). Performance changes come with measurements (spec 13).
- Commits by the assistant end with its `Co-Authored-By` line.

## Toolchain
Rust is installed with `rustup` in the owner's account; the project pins its exact toolchain in
`rust-toolchain.toml` (1.100.1). If `cargo` isn't on `PATH` in a fresh shell, run
`. "$HOME/.cargo/env"`.
