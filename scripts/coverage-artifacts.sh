#!/usr/bin/env bash
# Puts what the tests look for beside the `mara` under test into target/affected/build, where
# cargo-affected builds the instrumented `mara` for a coverage collection
# (scripts/collect-coverage.sh): Soufflé at `../souffle-2.5/` from the binary, and the Node addon
# beside it. Both are links to the ordinary builds in target/, so the code that runs inside Node
# reports no coverage. The links have absolute targets because the host tests hard-link the addon
# into an installation, which would copy a relative link as it is.
set -euo pipefail

target=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)/target
for file in souffle-2.5/souffle debug/libmara_node.so; do
    if [[ ! -f $target/$file ]]; then
        echo "coverage-artifacts: $target/$file is missing; build it with souffle/cached.sh native and cargo build --locked -p mara-node" >&2
        exit 1
    fi
done
mkdir -p "$target/affected/build/debug"
ln -sfn "$target/souffle-2.5" "$target/affected/build/souffle-2.5"
ln -sfn "$target/debug/libmara_node.so" "$target/affected/build/debug/libmara_node.so"
