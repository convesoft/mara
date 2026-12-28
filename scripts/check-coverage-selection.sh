#!/usr/bin/env bash
# Checks which tests an affected run executes for code that coverage does not reach. It works on a
# private clone of HEAD with a copy of the baseline in target/affected, so it changes neither the
# checkout nor the baseline. The clone starts from a copy of target/debug to save building the
# dependencies again.
#
# 1. An edit of one function of the engine must execute the tests that cargo-affected selects, no
#    others, and with them every case below. The list is written by hand, not read from the rules in
#    Cargo.toml, so that a renamed test or a changed filter shows up here.
# 2. An edit of a non-Rust file that coverage does not track (crates/mara/templates/lean/config.toml)
#    must select every test.
# 3. The engine edit selects a part of mara-in-process at most. Without target/affected/coverage.db,
#    the whole suite of that crate must run.
#
# Collect the baseline at HEAD, under the NEXTEST_PROFILE of this run. With an older one the commits
# since also select tests, which can hide a rule that does not match, so the check refuses it.
set -euo pipefail

# The tests that run Mara in Node or a browser, and those that end a `mara` by a signal.
expected='mara::daemon a_killed_daemon_leaves_a_socket_that_the_next_start_replaces
mara::daemon client::a_read_whose_daemon_is_killed_fails_with_daemon_lost
mara::daemon client::after_a_daemon_is_killed_the_next_read_runs_in_process_and_starts_another
mara::daemon stop_reports_a_daemon_that_ends_before_it_answers
mara::daemon writes::a_create_whose_daemon_is_killed_before_step_2_changes_nothing
mara::daemon writes::a_move_whose_daemon_is_killed_at_its_second_file_is_left_interrupted_and_reported
mara::hosts browser_corpus_programs
mara::hosts browser_limits
mara::hosts browser_programs
mara::hosts browser_unavailable
mara::hosts browser_work_counters
mara::hosts browser_workspace
mara::hosts library_daemon
mara::hosts library_parity
mara::hosts library_timing
mara::hosts library_types
mara::programs interrupt::a_signal_to_the_cli_ends_the_evaluation
mara::programs interrupt::a_signal_to_the_mcp_server_ends_the_evaluation'

note() { echo "check-coverage-selection: $*" >&2; }
fail() { note "$*"; exit 1; }
# Notes the seconds since the last call, or since the start, as the time of the step $*.
took() { note "$* took $((SECONDS - mark)) s"; mark=$SECONDS; }
mark=$SECONDS

export LC_ALL=C
here=$(git rev-parse --show-toplevel)
[[ -s $here/target/affected/coverage.db ]] || fail "target/affected/coverage.db is missing"
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
clone=$scratch/clone

git clone --quiet --shared "$here" "$clone"
mkdir -p "$clone/target/affected"
cp "$here/target/affected/coverage.db" "$clone/target/affected/"
for directory in debug souffle-2.5 souffle-2.5-wasm; do
    if [[ -d $here/target/$directory ]]; then
        cp -a --reflink=auto "$here/target/$directory" "$clone/target/"
    fi
done
for file in mara.wasm souffle.js souffle.wasm operations.d.ts; do
    if [[ -f $here/packages/mara-browser/$file ]]; then
        cp -a --reflink=auto "$here/packages/mara-browser/$file" "$clone/packages/mara-browser/$file"
    fi
done
cd "$clone"
took "the clone with its copy of the builds"
pnpm install --frozen-lockfile > /dev/null
took "pnpm install"

profile=${NEXTEST_PROFILE:-default}
junit=target/nextest/$profile/junit.xml
extra=()
if [[ $profile == ci-affected ]]; then
    extra=(-E 'not binary_id(=mara::performance)')
fi

# Runs `cargo affected run` with the nextest args after $1 and writes the cases of the JUnit
# report to $1.
execute() {
    rm -f "$junit"
    cargo affected run -- --workspace --locked "${@:2}" > "$scratch/log" 2>&1 ||
        { cat "$scratch/log" >&2; fail "the affected run failed"; }
    # Cargo's build times and nextest's summaries, which split the time of the run.
    sed 's/\x1b\[[0-9;]*m//g' "$scratch/log" | grep -E 'Finished `|Summary \[' | sed 's/^ */  /' >&2 || true
    [[ -s $junit ]] || fail "nextest wrote no JUnit report at $junit"
    sed -nE 's/.*<testcase name="([^"]+)" classname="([^"]+)".*/\2 \1/p' "$junit" | sort > "$1"
}

# Fails with $3 and the differing cases unless the files $1 and $2 hold the same cases.
same() {
    diff "$1" "$2" >&2 || fail "$3"
}

source=crates/mara-engine/src/relink.rs
sed -i '/^pub fn rename(/a\    // An edit for the selection.' "$source"
git diff --quiet && fail "$source has no function rename to edit"
cargo affected status --report-json "$scratch/report.json" --report-detail full -- --workspace --locked "${extra[@]}" > "$scratch/log" 2>&1 ||
    { cat "$scratch/log" >&2; fail "cargo-affected gave no report"; }
jq -e '.cache.status == "hit-exact" and .selection.summary.skipped > 0' "$scratch/report.json" > /dev/null ||
    fail "the check needs a baseline collected at HEAD that narrows the tests: $(jq -c '[.cache.status, .selection.summary]' "$scratch/report.json")"
jq -r '.selection.selected_tests[] | "\(.binary_id) \(.test_name)"' "$scratch/report.json" | sort > "$scratch/selected"
missing=$(comm -23 <(sort <<< "$expected") "$scratch/selected")
[[ -z $missing ]] || fail "cargo-affected did not select these cases for $source. Correct the rules in Cargo.toml, or this script after a rename:"$'\n'"$missing"
took "cargo-affected's report"
execute "$scratch/executed" "${extra[@]}"
took "the affected run"
same "$scratch/selected" "$scratch/executed" "the run executed other cases (>) than cargo-affected selected (<)"
missing=$(comm -23 <(sort <<< "$expected") "$scratch/executed")
[[ -z $missing ]] || fail "an edit of $source does not run these cases. Correct the rules in Cargo.toml, or this script after a rename:"$'\n'"$missing"
note "an edit of $source ran $(wc -l < "$scratch/executed") cases, the $(wc -l <<< "$expected") expected ones among them"

# A non-Rust file that coverage cannot narrow must select every test.
git checkout -- "$source"
non_rust=crates/mara/templates/lean/config.toml
echo '# An edit for the selection.' >> "$non_rust"
cargo affected status --report-json "$scratch/non-rust.json" -- --workspace --locked "${extra[@]}" > "$scratch/log" 2>&1 ||
    { cat "$scratch/log" >&2; fail "cargo-affected gave no report for $non_rust"; }
jq -e '.cache.status == "hit-exact" and .selection.summary.skipped == 0 and (.selection.summary.selected > 0 or .selection.summary.mode != "selection")' "$scratch/non-rust.json" > /dev/null ||
    fail "an edit of $non_rust did not select every test: $(jq -c '[.cache.status, .selection.summary]' "$scratch/non-rust.json")"
git checkout -- "$non_rust"
took "the non-Rust path check"

# A JavaScript dependency change must select every host test.
lockfile=pnpm-lock.yaml
echo '# An edit for the selection.' >> "$lockfile"
cargo affected status --report-json "$scratch/lockfile.json" --report-detail full -- --workspace --locked "${extra[@]}" > "$scratch/log" 2>&1 ||
    { cat "$scratch/log" >&2; fail "cargo-affected gave no report for $lockfile"; }
jq -e '.cache.status == "hit-exact"' "$scratch/lockfile.json" > /dev/null ||
    fail "expected hit-exact for $lockfile: $(jq -c '[.cache.status, .selection.summary]' "$scratch/lockfile.json")"
jq -r '.selection.selected_tests[] | "\(.binary_id) \(.test_name)"' "$scratch/lockfile.json" | sort > "$scratch/lockfile-selected"
expected_hosts=$(grep '^mara::hosts ' <<< "$expected" | sort)
missing=$(comm -23 <(printf '%s\n' "$expected_hosts") "$scratch/lockfile-selected")
[[ -z $missing ]] || fail "cargo-affected did not select these host cases for $lockfile. Correct the rules in Cargo.toml:"$'\n'"$missing"
git checkout -- "$lockfile"
took "the JS lockfile host check"

cargo nextest list --workspace --locked -E 'package(=mara-in-process)' --message-format json 2> "$scratch/log" |
    jq -r '."rust-suites"[] | ."binary-id" as $binary | .testcases | to_entries[]
        | select(.value."filter-match".status == "matches") | "\($binary) \(.key)"' | sort > "$scratch/suite" ||
    { cat "$scratch/log" >&2; fail "cannot list the tests of mara-in-process"; }
[[ -n $(comm -13 "$scratch/executed" "$scratch/suite") ]] ||
    fail "the edit of $source already ran every listed test of mara-in-process, so the run below would prove nothing"
took "listing the suite of mara-in-process"
rm -r target/affected
execute "$scratch/absent" -E 'package(=mara-in-process)'
took "the run without a baseline"
same "$scratch/suite" "$scratch/absent" "without a baseline the run executed other cases (>) than the suite (<)"
note "without a baseline, the $(wc -l < "$scratch/suite") cases of mara-in-process ran"
