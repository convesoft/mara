#!/usr/bin/env bash
# Builds the WebAssembly module of a grammar that has no release, from its pinned commit:
#
#   scripts/build-grammar.sh lean|blood [directory]
#
# ADR-LEAN-LAZY-GRAMMAR and ADR-BLOOD-GRAMMAR in docs/code.mara.md give the reasons. The module and
# the grammar's licence replace those in crates/mara/tests/fixtures/grammars/<language>, or go to
# the directory given. The same inputs give the same bytes. Needs git and the tree-sitter CLI of
# CLI_VERSION, which downloads its own WASI SDK.
set -euo pipefail

CLI_VERSION=0.26.9

die() { echo "build-grammar: $*" >&2; exit 1; }

language=${1:-}
case $language in
    lean)
        source=https://github.com/travitch/tree-sitter-lean-lazy
        commit=f5ff94e3b3c7dbbd0d8efbf788dadb9add57e867
        directory=.
        module=tree-sitter-lean-lazy.wasm
        ;;
    blood)
        # The tag v0.0.28. The repository does not hold the generated parser.
        source=https://github.com/anomalyco/blood
        commit=c3b7430d145ebedb7248e0b92a86780d14c8c211
        directory=editors/tree-sitter
        module=tree-sitter-blood.wasm
        ;;
    *) die "usage: scripts/build-grammar.sh lean|blood [directory]" ;;
esac

root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
out=${2:-$root/crates/mara/tests/fixtures/grammars/$language}

for tool in git tree-sitter; do
    command -v "$tool" >/dev/null || die "missing tool: $tool"
done
[[ $(tree-sitter --version) == "tree-sitter $CLI_VERSION"* ]] || die "needs tree-sitter $CLI_VERSION"

mkdir -p "$out"
out=$(cd "$out" && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
git -C "$work" init --quiet
git -C "$work" remote add origin "$source"
# Only the files of the grammar: Blood's repository holds its compiler too.
git -C "$work" fetch --quiet --depth 1 --filter=blob:none origin "$commit"
git -C "$work" checkout --quiet FETCH_HEAD -- LICENSE "$directory"

if [[ ! -e $work/$directory/src/parser.c ]]; then
    # tree-sitter's own JavaScript runtime gives grammar.js no files and needs no Node.js.
    (cd "$work/$directory" && tree-sitter generate --js-runtime native --abi 15)
fi
# The module holds the name of its file.
tree-sitter build --wasm --output "$out/$module" "$work/$directory"
cp "$work/LICENSE" "$out/LICENSE"
chmod 644 "$out/$module" "$out/LICENSE"
sha256sum "$out/$module"
