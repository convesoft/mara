#!/usr/bin/env bash
# Builds the WebAssembly module of the Lean 4 grammar, which has no release, from its pinned commit
# (ADR-LEAN-LAZY-GRAMMAR in docs/code.mara.md). The module and the grammar's licence replace those in
# crates/mara/tests/fixtures/grammars/lean, or go to the directory given. The same inputs give the
# same bytes. Needs git and the tree-sitter CLI of CLI_VERSION, which downloads its own WASI SDK.
set -euo pipefail

SOURCE=https://github.com/travitch/tree-sitter-lean-lazy
COMMIT=f5ff94e3b3c7dbbd0d8efbf788dadb9add57e867
CLI_VERSION=0.26.9

root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
out=${1:-$root/crates/mara/tests/fixtures/grammars/lean}

die() { echo "build-lean-grammar: $*" >&2; exit 1; }

for tool in git tree-sitter; do
    command -v "$tool" >/dev/null || die "missing tool: $tool"
done
[[ $(tree-sitter --version) == "tree-sitter $CLI_VERSION"* ]] || die "needs tree-sitter $CLI_VERSION"

mkdir -p "$out"
out=$(cd "$out" && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
git -C "$work" init --quiet
git -C "$work" fetch --quiet --depth 1 "$SOURCE" "$COMMIT"
git -C "$work" checkout --quiet FETCH_HEAD

tree-sitter build --wasm --output "$out/tree-sitter-lean-lazy.wasm" "$work"
cp "$work/LICENSE" "$out/LICENSE"
chmod 644 "$out/tree-sitter-lean-lazy.wasm" "$out/LICENSE"
sha256sum "$out/tree-sitter-lean-lazy.wasm"
