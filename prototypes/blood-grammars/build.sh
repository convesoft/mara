#!/usr/bin/env bash
# Builds the Blood prototype and the Rust reference. Linux x86-64; needs Blood 0.0.25, clang and Cargo.
set -euo pipefail
cd "$(dirname "$0")"
mkdir -p build proto/vendor/lib
archive=wasmtime-v48.0.8-x86_64-linux-c-api
if [ ! -d "build/$archive" ]; then
  curl -fsSL -o build/wasmtime.tar.xz "https://github.com/bytecodealliance/wasmtime/releases/download/v48.0.8/$archive.tar.xz"
  echo "6cd2e5a976d68932afb546c2d14d89ba9e5578127a9716a13500dde40fc1e0e6  build/wasmtime.tar.xz" | sha256sum -c -
  tar xJf build/wasmtime.tar.xz -C build --no-same-owner
fi
cargo build --release --locked --manifest-path refdump/Cargo.toml
# The C sources of the tree-sitter crate that Mara pins.
sources=$(ls -d "${CARGO_HOME:-$HOME/.cargo}"/registry/src/*/tree-sitter-0.27.2 | head -1)
clang -O2 -std=c11 -fPIC -w -DTREE_SITTER_FEATURE_WASM "-Dstatic_assert(...)=" -D_POSIX_C_SOURCE=200112L -D_DEFAULT_SOURCE \
  -I"$sources/src" -I"$sources/src/wasm" -I"$sources/include" -I"build/$archive/include" -c "$sources/src/lib.c" -o build/tree-sitter.o
ar rcs proto/vendor/lib/libtree-sitter.a build/tree-sitter.o
cp "build/$archive/lib/libwasmtime.a" proto/vendor/lib/
(cd proto && blood build proto.main -o ../build/proto --release)
