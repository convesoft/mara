#!/usr/bin/env bash
# Collects the coverage baseline in the main checkout when it is missing or stale, and builds the
# tests there, so that new worktrees copy a current baseline (scripts/copy-coverage-baseline.sh) and
# compiled dependencies (scripts/copy-dependency-builds.sh). Run it from any worktree after
# cloning, when you begin an issue and after a pull request merges. It leaves the main checkout
# alone unless that is on `main` with a clean tree, and then only fast-forwards it.
#
# A baseline is stale when its last refresh is 10 or more commits behind `main`, not counting those
# that change only the issues in `.zban/`, which no test reads, or when a commit since changed
# `Cargo.lock`, a `Cargo.toml` or `rust-toolchain.toml`: cargo-affected refuses a baseline of other
# dependencies or another toolchain, and nx-rust runs every test of a crate whose manifest differs.
# `--force` collects every test again.
#
# A refresh re-collects the tests that the commits since the last one affect, or every test where
# nx-rust finds that necessary. After commits that change no Rust code cargo-affected has nothing
# to store and ends with an error, and nx-rust keeps the baseline and its record. The script accepts
# that failure by the two messages that name it, and only if every test that ran passed, since
# cargo-affected reports the same when a test failed. After another failure it collects every test
# if the record is gone, and otherwise fails, since the record also stays where no collection
# started, as without a tool or while another collection holds the lock. The commit of the last
# refresh is kept beside the baseline, since the database names only the commits at which coverage
# was stored. It runs with 8 test threads through Berth where that is installed, so that other work
# on the machine goes on.
set -euo pipefail

# One refresh at a time: another waits, then finds the work done. The commands that this starts
# inherit the lock, so that a collection keeps it when this script is killed.
exec {lock}> "$(git rev-parse --path-format=absolute --git-common-dir)/refresh-coverage-baseline.lock"
flock "$lock"

force=false
if [[ ${1:-} == --force ]]; then force=true; fi

main=$(git worktree list --porcelain | sed -n '1s/^worktree //p')
cd "$main"
if [[ $(git branch --show-current) != main || -n $(git status --porcelain) ]]; then
    echo "refresh-coverage-baseline: $main is not on a clean main; nothing collected" >&2
    exit 0
fi
# Git can start a credential daemon, which would hold the lock for minutes, so Git does not get it.
# The subshell keeps it until the pull ends, even when this script is killed: a second pull beside
# the first can leave changes in the checkout. `&& :` stops Bash from replacing the subshell by Git.
(git pull --quiet --ff-only {lock}>&- && :)
# `main` can move while this runs, as when T3 Code pulls it. Recording the commit from before the
# collection then makes the next refresh look at the commits since.
start=$(git rev-parse HEAD)

queue=()
if command -v berth > /dev/null; then queue=(berth); fi
# Builds the tests for the worktrees to copy. A command for one crate uses the same builds of the
# dependencies (ADR-HAKARI-FEATURES).
warm() {
    ${queue[@]+"${queue[@]}"} cargo nextest run --workspace --locked --no-run \
        || echo "refresh-coverage-baseline: cannot build the tests; worktrees copy older builds" >&2
}

record=target/affected/nx-rust-context.json
refreshed=target/affected/refreshed-commit
if [[ $force == false && -s target/affected/coverage.db && -s $record && -s $refreshed ]]; then
    last=$(< "$refreshed")
    if git cat-file -e "$last^{commit}" 2> /dev/null; then
        behind=$(git rev-list --count "$last..HEAD" -- . ':(exclude).zban')
        builds=$(git diff --name-only "$last" HEAD -- Cargo.lock rust-toolchain.toml Cargo.toml 'crates/*/Cargo.toml')
        if (( behind < 10 )) && [[ -z $builds ]]; then
            echo "refresh-coverage-baseline: the baseline is $behind commits behind main; kept"
            # A missing build must not cause a collection, which can lose a current baseline.
            if [[ ! -d target/debug/build ]]; then warm; fi
            exit 0
        fi
    fi
fi

collect() {
    NX_DAEMON=false NX_USE_LOCAL=true NEXTEST_TEST_THREADS=8 ${queue[@]+"${queue[@]}"} \
        pnpm nx run cargo-workspace:coverage-baseline --output-style=static "$@"
}
# Whether nextest's last summary in the log counts as many passed tests as tests run, as in
# .github/workflows/coverage.yml.
all_passed() {
    local summary
    summary=$(sed 's/\x1b\[[0-9;]*m//g' "$log" | grep -E 'Summary \[' | tail -n 1)
    [[ $summary =~ ([0-9]+)\ tests?\ run:\ ([0-9]+)\ passed ]] \
        && [[ ${BASH_REMATCH[1]} == "${BASH_REMATCH[2]}" ]]
}
pnpm install --frozen-lockfile > /dev/null
warm
if [[ $force == true ]]; then
    collect --fullCollect
else
    log=$(mktemp)
    trap 'rm -f "$log"' EXIT
    if ! collect 2>&1 | tee "$log"; then
        if [[ ! -s $record ]]; then
            echo "refresh-coverage-baseline: the refresh lost the baseline; collecting every test" >&2
            collect --fullCollect
        elif grep -q 'refusing to overwrite stored coverage' "$log" \
            && grep -q 'and stored nothing' "$log" && all_passed; then
            echo "refresh-coverage-baseline: nothing new to store; the baseline is kept"
        else
            echo "refresh-coverage-baseline: the refresh failed, as its output above says; the baseline is as it was" >&2
            exit 1
        fi
    fi
fi
echo "$start" > "$refreshed"
