## Which file do I download?

The easiest way is a package manager or the install script (see [tmdu.dev](https://tmdu.dev/#install)
or the [README](https://github.com/richarddlarson/tmdu#install)):

- **Homebrew** (macOS, Linux): `brew install richarddlarson/tap/tmdu`
- **Scoop** (Windows): `scoop bucket add tmdu https://github.com/richarddlarson/scoop-bucket`, then
  `scoop install tmdu`
- **Rust:** `cargo install --locked tmdu`

They are updated a few minutes after this release is published. To download by hand:

| Your computer | Download |
|---------------|----------|
| Windows on an Intel or AMD PC | `tmdu-<version>-x86_64-windows.zip` |
| Windows on ARM (Snapdragon, Surface Pro X/11) | `tmdu-<version>-aarch64-windows.zip` |
| Mac (Apple Silicon or Intel, macOS 11+) | `tmdu-<version>-universal-macos.tar.gz` |
| Debian, Ubuntu, Mint (x64 / ARM64) | `tmdu_<version>-1_amd64.deb` / `tmdu_<version>-1_arm64.deb` |
| Fedora, RHEL, openSUSE (x64 / ARM64) | `tmdu-<version>-1.x86_64.rpm` / `tmdu-<version>-1.aarch64.rpm` |
| Any other Linux (x64 / ARM64) | `tmdu-<version>-x86_64-linux.tar.gz` / `tmdu-<version>-aarch64-linux.tar.gz` |

Each archive holds one self-contained `tmdu` program (no installer, no runtime): put it in a folder
on your `PATH`.

### macOS says the program can't be checked for malicious software
Only if you downloaded the archive with a web browser: tmdu isn't notarized by Apple yet. Run
`xattr -d com.apple.quarantine ./tmdu` once in the folder you extracted it to. The install script
doesn't have this problem.

### Windows says "Windows protected your PC"
Only if you start `tmdu.exe` from File Explorer: it isn't code-signed yet. Click **More info**, then
**Run anyway**. tmdu is a command-line program, so it's normally started from a terminal, where this
doesn't appear. The install script doesn't have this problem.

### Checking a download (optional)
`SHA256SUMS` lists each file's SHA-256 checksum, and every file has a GitHub build-provenance
attestation proving it was built by this repository's workflow from this release's code:
`gh attestation verify <file> --repo richarddlarson/tmdu`. `tmdu-<version>.cdx.json` is the SBOM, and
`THIRD_PARTY_LICENSES.md` lists every component compiled into tmdu, with its license.

---
