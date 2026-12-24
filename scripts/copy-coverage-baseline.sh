#!/usr/bin/env bash
# Copies the coverage baseline of the main checkout into this worktree, so that
# `NX_RUST_TEST_MODE=affected pnpm nx affected -t test` selects tests here at once. The baseline is
# the database and nx-rust's record of the context it was collected in, which
# `pnpm nx run cargo-workspace:coverage-baseline` writes to target/affected. Does nothing in the
# main checkout, or when it has no baseline: a worktree never collects one.
set -euo pipefail

here=$(git rev-parse --show-toplevel)
main=$(git worktree list --porcelain | sed -n '1s/^worktree //p')
if [[ $main == "$here" ]]; then
    exit 0
fi
from=$main/target/affected
if [[ ! -s $from/coverage.db || ! -s $from/nx-rust-context.json ]]; then
    echo "copy-coverage-baseline: $main has no baseline; affected runs here run whole suites" >&2
    exit 0
fi
# A collection in the main checkout holds this lock while it rewrites the database.
if [[ -e $from/nx-rust-collect.lock ]]; then
    echo "copy-coverage-baseline: a collection is running in $main; no baseline copied" >&2
    exit 0
fi
mkdir -p "$here/target/affected"
for file in coverage.db nx-rust-context.json; do
    cp "$from/$file" "$here/target/affected/$file.new"
    mv "$here/target/affected/$file.new" "$here/target/affected/$file"
done
