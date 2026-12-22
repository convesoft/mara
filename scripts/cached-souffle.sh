#!/usr/bin/env bash
# `cached-souffle.sh native|wasm` puts the pinned Soufflé in target/, as docs/distribution.mara.md
# (ADR-SOUFFLE-USER-CACHE) specifies: it copies a build of the same script and patches from the
# user's cache when target/ has none, then runs scripts/build-souffle.sh or
# scripts/build-souffle-wasm.sh, which checks the copy, or builds Soufflé when there is none. It
# keeps each build that passes in ${XDG_CACHE_HOME:-~/.cache}/mara-build/souffle/. The cache logic
# stays out of the build scripts because their own text is part of the key.
set -euo pipefail

scripts=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
target="$scripts/../target"

note() { echo "cached-souffle: $*" >&2; }
sha() { cat "$@" | sha256sum | cut -d ' ' -f 1; }

# `stamps` holds the checksums that the build script leaves beside its output. Each is part of the
# key. `files` is an entry's content, stamps last, so that an interrupted copy matches none.
declare -A stamps
case "${1:-}" in
native)
    script="$scripts/build-souffle.sh"
    out="$target/souffle-2.5"
    stamps[build.sha256]=$(sha "$script" "$scripts/souffle-records.patch")
    key="native-$(uname -m)-${stamps[build.sha256]}"
    files=(LICENSE souffle build.sha256)
    ;;
wasm)
    script="$scripts/build-souffle-wasm.sh"
    out="$target/souffle-2.5-wasm"
    stamps[build.sha256]=$(sha "$script" "$scripts/souffle-records.patch")
    stamps[souffle-emscripten.patch.sha256]=$(sha "$scripts/souffle-emscripten.patch")
    key="wasm-${stamps[build.sha256]}-${stamps[souffle-emscripten.patch.sha256]}"
    files=(LICENSE souffle.js souffle.wasm souffle-emscripten.patch.sha256 build.sha256)
    ;;
*)
    note "usage: cached-souffle.sh native|wasm"
    exit 2
    ;;
esac
cache="${XDG_CACHE_HOME:-$HOME/.cache}/mara-build/souffle"
entry="$cache/$key"

temporary=()
trap '[[ ${#temporary[@]} == 0 ]] || rm -rf "${temporary[@]}"' EXIT

# Whether directory $1 holds every file of a build of this script and these patches.
current() {
    local name
    for name in "${files[@]}"; do
        [[ -f $1/$name ]] || return 1
    done
    for name in "${!stamps[@]}"; do
        [[ $(<"$1/$name") == "${stamps[$name]}" ]] || return 1
    done
}

sums() { (cd "$1" && sha256sum "${files[@]}"); }

# Whether directory $1, an entry or a copy of one, is current and has the content that was saved.
intact() { current "$1" && [[ -f $1/SHA256SUMS && $(sums "$1") == "$(<"$1/SHA256SUMS")" ]]; }

# Copies the entry beside the output and checks the copy before it replaces anything.
restore() {
    [[ -d $entry ]] || return 1
    local copy name
    mkdir -p "$out" && copy=$(mktemp -d "$out.XXXXXX") || return 1
    temporary+=("$copy")
    if ! cp -p "$entry"/* "$copy/" || ! intact "$copy"; then
        note "ignoring the damaged cache entry $entry"
        return 1
    fi
    for name in "${files[@]}"; do
        mv -f "$copy/$name" "$out/$name" || return 1
    done
    note "copied $entry"
}

# Publishes the output as the entry with a rename, so that no other process sees part of it.
save() {
    local new name
    mkdir -p "$cache" && new=$(mktemp -d "$cache/new.XXXXXX") || return 1
    temporary+=("$new")
    mkdir "$new/entry" || return 1
    for name in "${files[@]}"; do
        cp -p "$out/$name" "$new/entry/" || return 1
    done
    sums "$new/entry" >"$new/entry/SHA256SUMS" || return 1
    if [[ -e $entry ]]; then
        mv -T "$entry" "$new/replaced" || return 1
    fi
    # Another process may have published the same key since.
    mv -T "$new/entry" "$entry" 2>/dev/null || intact "$entry" || return 1
    note "saved $entry"
}

restored=
if ! current "$out" && restore; then
    restored=1
fi
status=0
"$script" || status=$?
if [[ $status != 0 && -n $restored ]]; then
    note "the copy from the cache failed its check, building Soufflé"
    (cd "$out" && rm -f "${files[@]}")
    status=0
    "$script" || status=$?
fi
[[ $status == 0 ]] || exit "$status"

if ! current "$out"; then
    note "not saved: $out lacks one of ${files[*]}, or its checksums differ from this script's"
elif ! intact "$entry" || [[ -n $restored && $(sums "$out") != "$(<"$entry/SHA256SUMS")" ]]; then
    # The entry is missing or damaged, or its copy failed the check and was built again.
    save || note "cannot save $entry"
fi
