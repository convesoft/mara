#!/usr/bin/env bash
# Collects the coverage baseline in the main checkout when it is missing or stale, so that new
# worktrees copy a current one (scripts/copy-coverage-baseline.sh). Run it from any worktree after
# cloning and after a pull request merges. It leaves the main checkout alone unless that is on
# `main` with a clean tree, and then only fast-forwards it.
#
# A baseline is stale when it is 10 or more commits behind `main`, or when a commit since it changed
# `Cargo.lock`, a `Cargo.toml` or `rust-toolchain.toml`: cargo-affected refuses a baseline of other
# dependencies or another toolchain, and nx-rust runs every test of a crate whose manifest differs.
# `--force` collects in any case.
#
# The collection is a full one. A refresh of only the changed tests fails after a commit that
# changes no Rust code, and nx-rust then drops the baseline's record, also with 1.0.0-rc.6
# (mara-m69fdh, mara-969hnj). It runs with 8
# test threads through Berth where that is installed, so that other work on the machine goes on.
set -euo pipefail

force=false
if [[ ${1:-} == --force ]]; then force=true; fi

main=$(git worktree list --porcelain | sed -n '1s/^worktree //p')
cd "$main"
if [[ $(git branch --show-current) != main || -n $(git status --porcelain) ]]; then
    echo "refresh-coverage-baseline: $main is not on a clean main; nothing collected" >&2
    exit 0
fi
git pull --quiet --ff-only

database=target/affected/coverage.db
if [[ $force == false && -s $database && -s target/affected/nx-rust-context.json ]] && command -v sqlite3 > /dev/null; then
    collected=$(sqlite3 "$database" 'select collect_sha from test_regions limit 1')
    if [[ -n $collected ]] && git cat-file -e "$collected^{commit}" 2> /dev/null; then
        behind=$(git rev-list --count "$collected..HEAD")
        builds=$(git diff --name-only "$collected" HEAD -- Cargo.lock rust-toolchain.toml Cargo.toml 'crates/*/Cargo.toml')
        if (( behind < 10 )) && [[ -z $builds ]]; then
            echo "refresh-coverage-baseline: the baseline is $behind commits behind main; kept"
            exit 0
        fi
    fi
fi

queue=()
if command -v berth > /dev/null; then queue=(berth); fi
pnpm install --frozen-lockfile > /dev/null
NX_DAEMON=false NX_USE_LOCAL=true NEXTEST_TEST_THREADS=8 ${queue[@]+"${queue[@]}"} \
    pnpm nx run cargo-workspace:coverage-baseline --fullCollect --output-style=static
