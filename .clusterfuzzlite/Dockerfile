# The ClusterFuzzLite build image (spec 18 §6, D-063), pinned by digest; Dependabot updates it.
FROM gcr.io/oss-fuzz-base/base-builder-rust@sha256:44ed96e71c8e1123618695f19e2ff18801db978a919ef97fbd5fd9d21b880fa9
# The image's nightly is older than tmdu's minimum Rust (1.100), so a newer one is pinned here. It
# also overrides rust-toolchain.toml, which names a stable toolchain that can't build fuzzers.
ENV RUSTUP_TOOLCHAIN=nightly-2026-12-05
RUN rustup toolchain install nightly-2026-12-05 --profile minimal --component rust-src
COPY . $SRC/tmdu
WORKDIR $SRC/tmdu
COPY .clusterfuzzlite/build.sh $SRC/
