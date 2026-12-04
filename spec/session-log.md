# Session log

What each working session did, newest first. The latest session is at the top of
[14-roadmap.md](14-roadmap.md) ("Where we left off"); it moves here when the next session ends.
Never edited after the fact, like the decision log.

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
