# Session log

What each working session did, newest first. The latest session is at the top of
[14-roadmap.md](14-roadmap.md) ("Where we left off"); it moves here when the next session ends.
Never edited after the fact, like the decision log.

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
