# Security

tmdu is a read-only, offline tool: it lists folders and reads file metadata, but never changes,
deletes, or reads the contents of files, and never connects to the network. Because it is often run
on folders it didn't create, sometimes with administrator rights, we take its security seriously.

## Reporting a problem

Please **don't** open a public issue for a security problem. Report it privately instead:
**[Report a vulnerability](https://github.com/richarddlarson/tmdu/security/advisories/new)**
(GitHub's private vulnerability reporting). We'll reply as soon as we can, work on a fix with you, and
credit you in the release notes if you'd like.

## Supported versions

Only the [latest release](https://github.com/richarddlarson/tmdu/releases/latest) gets fixes.

## Checking a download

Every release has a `SHA256SUMS` file listing each file's SHA-256 checksum. The install scripts check
it for you. To check a download yourself, put it and `SHA256SUMS` in one folder and run:

- **Linux:** `sha256sum -c SHA256SUMS --ignore-missing`
- **macOS:** `shasum -a 256 -c SHA256SUMS --ignore-missing`
- **Windows** (PowerShell): `Get-FileHash .\tmdu-<version>-x86_64-windows.zip`, then compare the hash
  with that file's line in `SHA256SUMS` (case doesn't matter).

Every file also has a GitHub build-provenance attestation proving it was built by this repository's
release workflow from the release's tag. With the [GitHub CLI](https://cli.github.com/):

```sh
gh attestation verify tmdu-<version>-x86_64-linux.tar.gz --repo richarddlarson/tmdu
```

## How tmdu and this repository are protected

- **The tool:** read-only and offline; file names are sanitized before they reach your terminal;
  links are never followed; `unsafe` code is confined to the platform scanners
  ([spec/17-security.md](spec/17-security.md)).
- **The repository:** protected `main` branch and release tags, required CI checks on all
  platforms, Actions pinned to commit SHAs, `cargo-deny` license and advisory checks, Dependabot,
  CodeQL, and secret scanning ([spec/04-process.md](spec/04-process.md) §Repository protection).
