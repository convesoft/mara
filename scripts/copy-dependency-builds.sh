#!/usr/bin/env bash
# Copies the compiled dependencies of the main checkout into this worktree, so that the first build
# here compiles only the workspace crates, as docs/distribution.mara.md (ADR-COPY-DEPENDENCY-BUILDS)
# specifies. scripts/refresh-coverage-baseline.sh keeps them current. Does nothing in the main
# checkout, when this worktree has a debug build, when Cargo builds in the main checkout or when the
# copy fails: Cargo then builds the dependencies here.
set -euo pipefail

here=$(git rev-parse --show-toplevel)
main=$(git worktree list --porcelain | sed -n '1s/^worktree //p')
from=$main/target/debug
note() { echo "copy-dependency-builds: $*" >&2; }
if [[ $main == "$here" || -e $here/target/debug ]]; then exit 0; fi
if [[ ! -d $from/build || ! -e $from/.cargo-build-lock ]]; then
    note "$main has no debug build; Cargo will build the dependencies"
    exit 0
fi

# Cargo's own lock, held until the script ends: a build in progress has half-written crates.
if ! exec {lock}< "$from/.cargo-build-lock" || ! flock --shared --nonblock "$lock"; then
    note "cannot lock the builds of $main, as while Cargo builds there; no dependencies copied"
    exit 0
fi

new=''
# Cleans up what it can: a failure here must not fail the setup either.
clean() {
    [[ -n $new && -e $new ]] || return 0
    chmod -R u+rwX "$new" && rm -rf "$new" || note "cannot remove $new"
}
trap clean EXIT
copy() {
    local package
    mkdir -p "$here/target" && new=$(mktemp -d "$here/target/debug.XXXXXX") || return 1
    mkdir "$new/build" && chmod 755 "$new" || return 1
    for package in "$from"/build/*; do
        # Cargo would build the workspace crates again: their sources are newer here.
        [[ ! -e $here/crates/${package##*/} ]] || continue
        cp -a --reflink=auto "$package" "$new/build/" || return 1
    done
    # Fails if another build has started here since.
    mv -T "$new" "$here/target/debug"
}
if copy; then
    note "copied the dependencies that $main built"
else
    note "cannot copy the dependencies that $main built; Cargo will build them"
fi
