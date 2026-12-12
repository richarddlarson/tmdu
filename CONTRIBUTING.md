# Contributing to tmdu

Thanks for your interest! tmdu aims to be small, fast, and correct on every platform, so the bar for a
change is: does it make tmdu better for users on Linux, macOS, *and* Windows, and can it be rebuilt
from the spec?

## Before you start

- **The [`spec/`](spec/README.md) folder is the source of truth.** Every decision about look,
  behavior, scanning, build, or process is recorded there, in the same commit that makes it. Read
  [`spec/README.md`](spec/README.md) and [`spec/04-process.md`](spec/04-process.md) first.
- For anything bigger than a fix, open an issue first so we can agree on the design.
- **Security problems:** please report them privately, as described in [SECURITY.md](SECURITY.md).
- Everyone taking part follows the [Code of Conduct](CODE_OF_CONDUCT.md).

## Building and running

You need [Rust](https://rustup.rs/). The exact toolchain is pinned in `rust-toolchain.toml`, and
`rustup` installs it automatically the first time you build.

```sh
cargo run -- ~/some/folder        # the explorer
cargo run -- -p ~/some/folder     # print mode
cargo test                        # the test suite
```

To have every commit that changes the app install itself as the `tmdu` on your `PATH` (in
`~/.cargo/bin`), turn on the repository's git hook once: `git config core.hooksPath .githooks`.

## Before every commit

Run the same checks CI runs, in this order, and commit only if all of them pass:

```sh
cargo xtask gate
```

which runs `cargo fmt --check`, `cargo clippy` (warnings are errors), `cargo test`, `cargo deny
check`, and a release build. `cargo fmt --all` fixes formatting. Install `cargo-deny` once with
`cargo install --locked cargo-deny`.

## Benchmarks

```sh
cargo install --locked hyperfine                            # once (version 2.0 or later)
cargo xtask bench --corpus-dir /some/plain/local/folder     # all four corpora
cargo xtask bench --quick                                   # 100,000 entries, a minute or two
```

`bench` builds release binaries, generates the test corpora (sparse files, so they take little
space), and compares tmdu with the "floor" and `du -s`. Put the corpora on a plain local
filesystem; an encrypted or network one slows the scan being measured. See
[spec 13](spec/13-performance.md) for the targets and the method.

## Rules worth knowing

- **Same experience everywhere:** a change must work on Linux, macOS, and Windows. CI tests all six
  targets; platform-specific behavior is documented in spec 07–09 and 12.
- **Read-only and offline:** tmdu never modifies or reads files and never uses the network
  ([spec 17](spec/17-security.md)).
- **Dependencies:** few, and permissively licensed ([spec 15](spec/15-licensing-and-sbom.md));
  `cargo deny check` enforces the license list. A new dependency is a decision in the spec.
- **`unsafe`:** only in the platform scanner modules, each block with a `// SAFETY:` comment.
- **Tests:** new behavior and every bug fix come with tests in the same pull request
  ([spec 18](spec/18-testing.md)); a new parser of outside data also gets a fuzz target in `fuzz/`.
- **Performance changes** come with benchmark numbers ([spec 13](spec/13-performance.md)).
- **Pull requests:** one per piece of work, merged with a merge commit after every CI check passes.
  Say what changed, which decisions (D-numbers) it records, and how you tested it.

## License

By contributing, you agree that your contribution is released under the project's
[MIT license](LICENSE).
