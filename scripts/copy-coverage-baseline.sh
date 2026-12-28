#!/usr/bin/env bash
# Copies the coverage baseline of the main checkout into this worktree, so that
# `dev test --variant affected` selects tests here at once. The baseline is the database that
# `scripts/collect-coverage.sh` writes to target/affected/coverage.db. Does nothing in the main
# checkout, or when it has no baseline: a worktree never collects one.
set -euo pipefail

here=$(git rev-parse --show-toplevel)
main=$(git worktree list --porcelain | sed -n '1s/^worktree //p')
if [[ $main == "$here" ]]; then
    exit 0
fi
from=$main/target/affected
if [[ ! -s $from/coverage.db ]]; then
    echo "copy-coverage-baseline: $main has no baseline; affected runs here run whole suites" >&2
    exit 0
fi
# A collection in the main checkout holds an exclusive lock on this file while it rewrites the
# database. Take a shared lock for the copy so a collection cannot start mid-copy either.
if [[ -e $from/collect.lock ]]; then
    if ! exec {lock}< "$from/collect.lock" || ! flock --shared --nonblock "$lock"; then
        echo "copy-coverage-baseline: a collection is running in $main; no baseline copied" >&2
        exit 0
    fi
fi
mkdir -p "$here/target/affected"
cp "$from/coverage.db" "$here/target/affected/coverage.db.new"
mv "$here/target/affected/coverage.db.new" "$here/target/affected/coverage.db"
