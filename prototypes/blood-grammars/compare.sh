#!/usr/bin/env bash
# compare.sh LANGUAGE LIST: compares the output of both programs for the files that LIST names, one absolute path a line.
set -uo pipefail
language=$1; list=$(realpath "$2"); cd "$(dirname "$0")"; repo=../..
fixtures=$repo/crates/mara/tests/fixtures/grammars/$language
wasm=$(ls "$fixtures"/*.wasm)
symbol=$(basename "$wasm" .wasm); symbol=${symbol#tree-sitter-}; symbol=${symbol//-/_}
tags=$fixtures/tags.scm; [ -f "$tags" ] || tags=$repo/queries/$language/tags.scm
tests=$repo/queries/$language/tests.scm; [ -f "$tests" ] || tests=-
# The reference copies the grammar to Mara's cache, so it gets a cache of its own.
mkdir -p build/cache; export XDG_CACHE_HOME=$PWD/build/cache
refdump/target/release/refdump "$language" "$wasm" "$tags" "$tests" "$list" > "build/$language.rust" || exit 1
build/proto "$symbol" "$wasm" "$tags" "$tests" "$list" > "build/$language.blood" || exit 1
[ -s "build/$language.rust" ] && diff -q "build/$language.rust" "build/$language.blood" &&
  echo "$language: same, $(wc -l < "$list") files, $(grep -c '^test ' "build/$language.rust") tests"
