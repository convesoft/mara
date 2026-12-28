#!/usr/bin/env bash
# Collects the coverage baseline in target/affected/coverage.db with cargo-affected directly.
# Prepares the native Soufflé binary, the Node addon and the browser WebAssembly package first so
# the CLI and host integration tests can run, and uses a lightweight rustc wrapper to skip coverage
# instrumentation for registry and git dependencies.
#
# Usage: scripts/collect-coverage.sh [--full]
set -euo pipefail

full=false
while [[ $# -gt 0 ]]; do
    case $1 in
        --full)
            full=true
            shift
            ;;
        -h | --help)
            echo "Usage: scripts/collect-coverage.sh [--full]"
            exit 0
            ;;
        *)
            echo "collect-coverage: unknown argument: $1" >&2
            exit 2
            ;;
    esac
done

root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
cd "$root"
affected=$root/target/affected
mkdir -p "$affected"

# One collection at a time, so concurrent collections cannot corrupt coverage.db and
# scripts/copy-coverage-baseline.sh can detect an active collection via flock.
exec {collect_lock}> "$affected/collect.lock"
flock "$collect_lock"

scratch=$(mktemp -d "${TMPDIR:-$affected}/collect.XXXXXXXX")
trap 'rm -rf "$scratch"' EXIT

# Prepare host artifacts with the caller's normal Cargo settings before switching to the
# instrumented collection build directory and dependency-skipping rustc wrapper.
"$root/souffle/cached.sh" native
cargo build --locked -p mara-node
cargo build --locked --release -p mara-wasm --target wasm32-unknown-unknown
"$root/souffle/cached.sh" wasm
node "$root/packages/mara-browser/copy-module.mjs"
"$root/scripts/coverage-artifacts.sh"

# Build a rustc wrapper that strips coverage instrumentation flags when compiling registry or git
# dependencies, chaining any pre-existing RUSTC_WRAPPER (such as sccache).
wrapper=$affected/rustc-wrapper.sh
host_triple=$(rustc -vV | awk '/^host:/ {print $2}')
cargo metadata --format-version 1 --all-features --filter-platform "$host_triple" --locked \
    | jq -r '.packages[] | select(.source != null) | .manifest_path | sub("/Cargo\\.toml$"; "")' \
    | sort -u > "$wrapper.crates.new"
mv "$wrapper.crates.new" "$wrapper.crates"

sh_quote() {
    printf "'%s'" "${1//\'/\'\\\'\'}"
}

existing_wrapper=${RUSTC_WRAPPER:-${CARGO_BUILD_RUSTC_WRAPPER:-}}
if [[ $existing_wrapper == "$wrapper" ]]; then
    existing_wrapper=
elif [[ -n $existing_wrapper && $existing_wrapper == */* && $existing_wrapper != /* ]]; then
    existing_wrapper=$root/$existing_wrapper
fi

exec_prefix=
if [[ -n $existing_wrapper ]]; then
    exec_prefix="$(sh_quote "$existing_wrapper") "
fi

cat > "$wrapper.new" <<EOF
#!/bin/sh
# Written by scripts/collect-coverage.sh to skip instrumenting registry and git dependencies.
# "\$0.crates" lists the folders of the crates to build without instrumentation.
if [ -n "\${CARGO_MANIFEST_DIR:-}" ] && grep -Fxq -e "\$CARGO_MANIFEST_DIR" "\$0.crates"; then
  left=\$#
  while [ "\$left" -gt 0 ]; do
    argument=\$1
    shift
    left=\$((left - 1))
    if [ "\$argument" = -Cinstrument-coverage ]; then
      continue
    fi
    if [ "\$argument" = -C ] && [ "\$left" -gt 0 ] && [ "\$1" = instrument-coverage ]; then
      shift
      left=\$((left - 1))
      continue
    fi
    set -- "\$@" "\$argument"
  done
fi
exec ${exec_prefix}"\$@"
EOF
chmod 0755 "$wrapper.new"
mv "$wrapper.new" "$wrapper"

extra=()
if [[ ${NEXTEST_PROFILE:-} == ci-affected ]]; then
    extra=(-E 'not binary_id(=mara::performance)')
fi

run_full=false
if [[ $full == true || ! -s $affected/coverage.db ]]; then
    run_full=true
else
    tmp_report=$scratch/status.json
    if cargo affected status --report-json "$tmp_report" -- --workspace --locked "${extra[@]}" > /dev/null 2>&1 \
        && jq -e '.cache.status == "hit-exact" or .cache.status == "hit-stale" or .cache.status == "hit-with-divergence"' "$tmp_report" > /dev/null 2>&1; then
        run_full=false
    else
        run_full=true
    fi
fi

export CARGO_BUILD_BUILD_DIR="$affected/build-local"
export RUSTC_WRAPPER="$wrapper"
git_config_count=${GIT_CONFIG_COUNT:-0}
export "GIT_CONFIG_KEY_${git_config_count}=diff.relative"
export "GIT_CONFIG_VALUE_${git_config_count}=true"
export GIT_CONFIG_COUNT=$((git_config_count + 1))

if [[ $run_full == true ]]; then
    echo "collect-coverage: collecting every test"
    rm -f "$affected"/coverage.db*
    status=0
    cargo affected collect -- --workspace --locked --no-fail-fast "${extra[@]}" || status=$?
    if (( status != 0 )); then
        rm -f "$affected"/coverage.db*
        exit "$status"
    fi
else
    before=$(sha256sum "$affected/coverage.db" | awk '{print $1}')
    status=0
    cargo affected collect --diff -- --workspace --locked --no-fail-fast "${extra[@]}" || status=$?
    if (( status != 0 )); then
        after=
        if [[ -s $affected/coverage.db ]]; then
            after=$(sha256sum "$affected/coverage.db" | awk '{print $1}')
        fi
        # Keep coverage.db intact if cargo-affected left it untouched (e.g., it refused to
        # overwrite stored coverage when nothing new had coverage). Remove it if a partial write
        # modified the database during a failed run.
        if [[ $after != "$before" ]]; then
            rm -f "$affected"/coverage.db*
        fi
        exit "$status"
    fi
fi
