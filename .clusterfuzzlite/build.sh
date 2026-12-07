#!/bin/bash -eu
# Builds every fuzz target in fuzz/ for ClusterFuzzLite (D-063).
cd "$SRC/tmdu/fuzz"
cargo fuzz build -O
for target in $(cargo fuzz list); do
  cp "target/x86_64-unknown-linux-gnu/release/$target" "$OUT/"
done
