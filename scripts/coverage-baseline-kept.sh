# shellcheck shell=bash
# Sourced by scripts/refresh-coverage-baseline.sh and .github/workflows/coverage.yml, which both set
# pipefail.

# Whether a failed refresh of the coverage baseline, whose output is in the file $1, only had
# nothing to store. cargo-affected then refuses to overwrite the stored coverage and nx-rust keeps
# the baseline. Both say the same when a test failed, so every test that ran must also have passed:
# nextest's last summary counts as many passed tests as tests run.
baseline_kept() {
    local summary
    grep -q 'refusing to overwrite stored coverage' "$1" && grep -q 'and stored nothing' "$1" || return 1
    summary=$(sed 's/\x1b\[[0-9;]*m//g' "$1" | grep -E 'Summary \[' | tail -n 1)
    [[ $summary =~ ([0-9]+)\ tests?\ run:\ ([0-9]+)\ passed ]] \
        && [[ ${BASH_REMATCH[1]} == "${BASH_REMATCH[2]}" ]]
}
