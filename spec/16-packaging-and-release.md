# 16 — Packaging, Installation, and Releases

How tmdu gets from a tag to a user's machine, cleanly and easily on each OS. Decisions: D-007
(single binary), D-026 (CI), D-027 (artifacts and routes), D-028 (supply chain), D-029 (versioning).

## 1. Release artifacts
Every release `vX.Y.Z` attaches:

| File | For |
|------|-----|
| `tmdu-X.Y.Z-x86_64-linux.tar.gz` | Linux x86_64, any distribution (static musl) |
| `tmdu-X.Y.Z-aarch64-linux.tar.gz` | Linux ARM64, any distribution (static musl) |
| `tmdu_X.Y.Z-1_amd64.deb`, `tmdu_X.Y.Z-1_arm64.deb` | Debian, Ubuntu, Mint, and derivatives |
| `tmdu-X.Y.Z-1.x86_64.rpm`, `tmdu-X.Y.Z-1.aarch64.rpm` | Fedora, RHEL, openSUSE, and derivatives |
| `tmdu-X.Y.Z-universal-macos.tar.gz` | macOS 11+, Apple Silicon and Intel (one universal binary) |
| `tmdu-X.Y.Z-x86_64-windows.zip` | Windows 10 1809+ on x64 |
| `tmdu-X.Y.Z-aarch64-windows.zip` | Windows on ARM64 |
| `install.sh`, `install.ps1` | The install scripts (§3) |
| `SHA256SUMS` | SHA-256 of every other file |
| `tmdu-X.Y.Z.cdx.json` | SBOM (spec 15 §4) |
| `THIRD_PARTY_LICENSES.md`, `LICENSE` | License texts |

- **Archive contents:** one folder named like the archive (`tmdu-X.Y.Z-x86_64-linux/`) holding
  the binary (`tmdu` or `tmdu.exe`), `LICENSE`, `README.md`,
  `THIRD_PARTY_LICENSES.md`, the man page `tmdu.1` (not on Windows), and `completions/` (bash, zsh,
  fish, PowerShell, elvish).
- **Linux packages** install `/usr/bin/tmdu`, the man page, and completions in their standard places;
  built with `cargo-deb` and `cargo-generate-rpm` from the musl binaries, so they have no dependencies.
- Every artifact has a GitHub **build-provenance attestation** (`actions/attest-build-provenance`),
  whose Sigstore bundle is also attached as `tmdu-X.Y.Z.sigstore.json` (D-064).
- **`cargo xtask dist --target <triple>`** builds one platform's archive, and on Linux its `.deb`
  and `.rpm` (D-064); the release workflow runs it on each platform, and it runs locally too.

## 2. Install routes per OS
| OS | Route (recommended first) | Command |
|----|---------------------------|---------|
| macOS | Homebrew tap | `brew install richarddlarson/tap/tmdu` |
| macOS, Linux | Install script | `curl --proto '=https' --tlsv1.2 -LsSf https://github.com/richarddlarson/tmdu/releases/latest/download/install.sh \| sh` |
| Linux (Debian family) | `.deb` | `sudo apt install ./tmdu_X.Y.Z-1_amd64.deb` |
| Linux (Fedora family) | `.rpm` | `sudo dnf install ./tmdu-X.Y.Z-1.x86_64.rpm` |
| Linux | Homebrew tap | `brew install richarddlarson/tap/tmdu` |
| Windows | winget | `winget install richarddlarson.tmdu` |
| Windows | Scoop | `scoop bucket add tmdu https://github.com/richarddlarson/scoop-bucket` then `scoop install tmdu` |
| Windows | Install script | `powershell -ExecutionPolicy Bypass -c "irm https://github.com/richarddlarson/tmdu/releases/latest/download/install.ps1 \| iex"` |
| Any, with Rust | crates.io | `cargo install --locked tmdu`, or `cargo binstall tmdu` (prebuilt) |

Each route installs the same binary and gives the same experience (N-5). Updating is the same route
again (or the package manager's upgrade command).

## 3. Install scripts
Both scripts are in `install/`, attached to each release, and kept short enough to read before
running.
- **`install.sh`** (POSIX `sh`; Linux and macOS): detects the OS (`uname -s`) and architecture
  (`uname -m`: `x86_64`/`amd64`, `aarch64`/`arm64`); downloads the archive and `SHA256SUMS` over HTTPS
  only (`curl --proto '=https' --tlsv1.2`, or `wget --https-only`); verifies the checksum
  (`sha256sum` or `shasum -a 256`) and stops on any mismatch; installs to `$XDG_BIN_HOME`, else
  `~/.local/bin`, plus the man page to `~/.local/share/man/man1`; says how to add the folder to `PATH`
  if it isn't there. Options: `--version X.Y.Z`, `--to DIR`. Never uses `sudo`.
- **`install.ps1`** (Windows PowerShell 5.1 and PowerShell 7): detects x64 or ARM64
  (`$env:PROCESSOR_ARCHITECTURE`, accounting for emulation); downloads the zip and `SHA256SUMS`;
  verifies with `Get-FileHash`; extracts to `%LOCALAPPDATA%\Programs\tmdu`; adds that folder to the
  **user** `PATH` if missing; never needs administrator rights. Options: `-Version`, `-InstallDir`.
- Both print what they did and how to uninstall (delete the binary; on Windows also the `PATH` entry).
- For testing, both install from a local folder of release files instead of GitHub when
  `TMDU_INSTALL_FROM` is set (with an explicit version); the release workflow's smoke tests use
  this (D-064).

## 4. Package-manager channels (R-012, D-070)
Updated by the `publish` workflow when the owner publishes a release (§5), never before. Its
manifests come from `cargo xtask manifests --version X.Y.Z --sums SHA256SUMS`, which writes them
from the release's checksums alone; the workflow checks each one against the real downloads
before sending it.
- **Homebrew:** the tap repository `richarddlarson/homebrew-tap`, formula `Formula/tmdu.rb`
  installing the prebuilt binaries (macOS universal, Linux musl) with their SHA-256s, the man page,
  and the bash, zsh, and fish completions. Checked by installing it from a local tap, `brew test`,
  and `brew audit --strict --online` on macOS and Linux. Submission to homebrew-core is Q2.
- **Scoop:** the bucket repository `richarddlarson/scoop-bucket`, manifest `bucket/tmdu.json` (x64
  and ARM64 URLs, hashes, and `extract_dir`; `bin`, `checkver`, `autoupdate`).
- **winget:** a pull request to `microsoft/winget-pkgs` for `richarddlarson.tmdu` (installer type
  zip, nested portable `tmdu.exe`, schema 1.28.0), sent with `wingetcreate submit`. Microsoft's
  reviewers merge it, usually within a few days; the first one takes longest.
- **Checks on Windows:** for Scoop and winget, each runner (x64 and ARM64) downloads the zip for
  its architecture, checks its SHA-256, unpacks it, and runs the `tmdu.exe` the manifest names. Where
  winget is installed, `winget validate` must pass; the one warning accepted is the schema-link
  warning a winget older than the manifests' schema gives.
- **crates.io:** `cargo publish` through crates.io **trusted publishing** (GitHub OIDC, tied to
  `publish.yml` and the `publish` environment), so no long-lived token is stored. The first
  version (0.1.1) was published by the owner by hand, as crates.io requires. `Cargo.toml` has
  `[package.metadata.binstall]` pointing at the release archives, and the crate leaves out the
  developer setup.
- **Tokens:** the publishing jobs run in the GitHub environment `publish`, which only `main` and
  `v*` tags can use. It holds `TAP_TOKEN` (fine-grained: contents write on the tap and the bucket
  only) and `WINGET_TOKEN` (classic, `public_repo`: wingetcreate accepts nothing narrower).
- Later (planned, not needed for 1.0): an apt and dnf repository on GitHub Pages signed with a key
  that doesn't expire (R-029, D-071), the AUR package `tmdu-bin` (R-030), and nixpkgs (R-031).

## 5. Workflows
All workflows: `permissions: contents: read` by default (a job raises only what it needs), every
action pinned to a full commit SHA with the version in a comment, `concurrency` cancelling outdated
runs, `cargo` always with `--locked`.

| Workflow | Trigger | Jobs |
|----------|---------|------|
| `ci.yml` | pull request, push to `main`, manual | **Check** (Linux): `cargo fmt --check`, `cargo deny check`. **Test** on six runners: `cargo clippy --all-targets -- -D warnings` (per OS, because platform modules only compile there), `cargo test`, then build release and smoke-test the binary (`--version`; print mode on a fixture with `--color never` and `--color always`). Linux also runs the privileged scanner tests (tmpfs and other mounts) with `sudo`. |
| `release.yml` | tag `v*`; pull requests touching the release files and manual runs (a dry run without the release) | **Build** with `cargo xtask dist` on native runners for the six targets, with build paths remapped (D-037) (macOS builds both architectures on `macos-15`, joins them with `lipo`, ad-hoc signs, and checks with `lipo -archs` and `codesign --verify`; Windows builds link the C runtime statically and fail if `tmdu.exe` imports any of its DLLs, D-073); packages (`.deb`, `.rpm`, archives); notices and SBOM in a job of their own; **smoke test** each artifact on its own runner kind (the macOS archive on both `macos-15` and `macos-15-intel`), installed with `install.sh` or `install.ps1` (Windows PowerShell 5.1 and PowerShell 7), plus the `.deb` installed and the `.rpm` inspected; **Release** (the only job with write access): check the tag equals `Cargo.toml`'s version, write `SHA256SUMS`, create the attestation, attach its bundle, and create a **draft** release whose notes are the version's CHANGELOG section as "What's new" (D-082), then `.github/release-header.md`, then the generated notes; `0.x` releases are titled and introduced as betas, not marked as pre-releases (D-065). Pull requests touching the release files run it as a dry run too (D-064). |
| `publish.yml` | release published; manual with a tag (to fill the channels for an existing release); pull requests touching it or `xtask/src/manifests.rs` (a dry run on the latest release) | **Manifests** with `cargo xtask manifests` from the release's `SHA256SUMS`; **checks**: the formula installed, tested, and audited on macOS and Linux, the Scoop and winget downloads verified and run on Windows x64 and ARM64; then, not on pull requests and in the `publish` environment: commit the formula to the tap and the manifest to the bucket, open the winget PR, publish to crates.io. Each publishing step is skipped when its channel already has the version (R-012, D-070). |
| `bench.yml` | weekly, manual; pull requests touching `src/scan/`, `src/render/`, or the benchmark code | Benchmarks on six runners (spec 13 §4, D-054): weekly, `realistic-1m` and `flat-200k` warm (gating P-3 and P-8) and `realistic-1m` cold on Linux and macOS; on pull requests, `realistic-100k` next to a build of `main`; by hand with `windows_measurements`, the Windows measurements instead (D-066). Linux benchmarks the musl build. hyperfine is built with `cargo install --locked` at the version in §7. Results are kept as an artifact for 30 days. Never a required check. |
| `pages.yml` | release published; push to `main` and pull requests touching `site/` or the workflow; manual | **Build:** copy `site/` and write the latest release's version and date into it; **deploy** to GitHub Pages (not on pull requests), with `pages: write` and `id-token: write` in that job only (spec 19 §5, D-077). |
| `scorecard.yml` | weekly, push to `main` | OpenSSF Scorecard, results to code scanning and the README badge. |
| `fuzz.yml` | pull requests touching the code or fuzzing files, weekly, manual | ClusterFuzzLite builds the targets in `fuzz/` with AddressSanitizer in the image of `.clusterfuzzlite/` and runs them: five minutes in code-change mode on pull requests, an hour in batch mode weekly (D-063). Never a required check. |
| `codeql.yml` | pull request, push to `main`, weekly, manual | CodeQL analysis of Rust, Actions, and Python, each with `build-mode: none`, results to code scanning (D-041). |

**Toolchain in CI (D-040):** every job installs the toolchain pinned in `rust-toolchain.toml` with
`rustup toolchain install`, after installing `rustup` itself on a runner image that lacks it, from
a pinned download checked by SHA-256 (`.github/scripts/install-rustup.sh`, D-062). No
third-party toolchain or cache action is used; `cargo-deny` is built with `cargo install --locked`
at the version in §7. The test job's smoke test runs `--version`, `--help`, and `--credits` until
print mode exists (R-005), when the print-mode runs of the table above are added.

**Runners:** `ubuntu-latest` (x64), `ubuntu-24.04-arm`, `macos-15` (Apple Silicon), `macos-15-intel`,
`windows-latest` (x64), `windows-11-arm`. Linux musl builds install `musl-tools` from the runner's
package manager.

## 6. Signing
- **macOS:** the universal binary is ad-hoc signed (required on Apple Silicon). It is not notarized
  (Q1). Binaries installed with Homebrew, `curl`, or the install script are not quarantined, so
  Gatekeeper does not block them. If a user downloads the archive with a browser, the release header
  explains `xattr -d com.apple.quarantine ./tmdu`.
- **Windows:** unsigned (Q1). A console program started from a terminal rarely triggers SmartScreen;
  the release header explains "More info → Run anyway" for anyone who starts it from Explorer.
- **Integrity for everyone:** `SHA256SUMS` and attestations (`gh attestation verify <file> --repo
  richarddlarson/tmdu`), described in SECURITY.md.

## 7. Tools and versions
Recorded here when installed (R-002), and updated with each change. Install them with
`cargo install --locked cargo-deny cargo-cyclonedx cargo-deb cargo-generate-rpm hyperfine` and
`cargo install --locked cargo-about --features cli` (its binary needs that feature).

| Tool | Version | License | Used for |
|------|---------|---------|----------|
| Rust toolchain | 1.100.1 | MIT OR Apache-2.0 | Building (pinned in `rust-toolchain.toml`) |
| cargo-deny | 0.22.3 | MIT OR Apache-2.0 | Policy checks |
| cargo-about | 0.9.3 | MIT OR Apache-2.0 | Third-party notices (install with `--features cli`) |
| cargo-cyclonedx | 0.5.10 | Apache-2.0 | SBOM |
| cargo-deb | 3.8.0 | MIT | `.deb` packages |
| cargo-generate-rpm | 0.21.1 | MIT | `.rpm` packages |
| hyperfine | 2.0.0 | MIT OR Apache-2.0 | Benchmarks |
| wingetcreate | 1.28.1.0 | MIT | Sending the winget pull request (standalone `wingetcreate.exe`, checked by SHA-256; D-070) |
| `rust-lang/crates-io-auth-action` | v1.0.6 | Apache-2.0 | crates.io trusted publishing (D-070) |
| `actions/checkout` | v7.0.1 | MIT | Checking out the code in every workflow |
| `ossf/scorecard-action` | v2.6.0 | Apache-2.0 | OpenSSF Scorecard |
| `actions/upload-artifact` | v7.0.2 | MIT | Keeping the Scorecard and benchmark results |
| `github/codeql-action` (`init`, `analyze`, `upload-sarif`) | v4.39.5 | MIT | CodeQL analysis (D-041); sending Scorecard results to code scanning |
| `actions/download-artifact` | v8.0.2 | MIT | Passing release files between jobs (D-064) |
| `actions/attest-build-provenance` | v4.2.2 | MIT | Release attestations (D-064) |
| `google/clusterfuzzlite/actions` (`build_fuzzers`, `run_fuzzers`) | v1 | Apache-2.0 | Fuzzing in CI (D-063; the one exception to D-040) |
| `base-builder-rust` image | pinned digest | Apache-2.0 | ClusterFuzzLite's build image |
| rustup (`rustup-init`) | 1.29.3 | MIT OR Apache-2.0 | Installing the toolchain on runners without it (D-062) |
| Rust nightly | 2026-12-05 | MIT OR Apache-2.0 | Building the fuzz targets only |
| cargo-fuzz | 0.13.2 | MIT OR Apache-2.0 | Building and running the fuzz targets locally |

## 8. Versioning and the release process (D-029)
1. On the session branch, bump `version` in `Cargo.toml` (and `Cargo.lock`), update `CHANGELOG.md`
   (a section for the version, in "Keep a Changelog" form), and update the README if needed. A
   feature in beta (D-076: copying paths; D-079: showing in the file manager) is labeled "(beta)" in the CHANGELOG and in the
   release's "What's new", with a line asking for reports. The draft's "What's new" is copied from
   this CHANGELOG section (D-082), so links in it are full URLs.
2. The PR is merged with a merge commit after CI passes.
3. The owner tags the merge commit `vX.Y.Z` and pushes the tag (or asks the assistant, which hands
   it to `ci-shipper`).
4. `release.yml` builds and creates the **draft** release. The owner reviews the files and notes and
   publishes it. A `0.x` release is a beta: so titled, but not marked as a pre-release (D-065).
5. Publishing triggers `publish.yml` for the package-manager channels.
