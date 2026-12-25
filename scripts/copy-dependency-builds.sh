#!/usr/bin/env bash
# Copies the compiled dependencies of another worktree into this one, so that the first build here
# compiles only the workspace crates, as docs/distribution.mara.md (ADR-COPY-DEPENDENCY-BUILDS)
# specifies. It takes the worktree with the most compiled libraries among those with the same
# lockfile, workspace manifest and toolchain, and skips one that Cargo is building in or has not
# built in yet. Does nothing when this worktree has a debug build, no other one fits or the copy
# fails: Cargo then builds the dependencies.
set -euo pipefail

here=$(git rev-parse --show-toplevel)
note() { echo "copy-dependency-builds: $*" >&2; }
if [[ -e $here/target/debug ]]; then exit 0; fi

# Holds Cargo's locks of build directory $1 until the script ends. Fails if a build has one, or if
# Cargo has not made its build lock: a build could then start unseen during the copy.
lock() {
    local file fd
    [[ -e $1/.cargo-build-lock ]] || return 1
    for file in "$1"/.cargo*lock; do
        [[ -e $file ]] || continue
        exec {fd}< "$file"
        flock --shared --nonblock "$fd" || return 1
    done
}

from='' most=0
while IFS= read -r tree; do
    [[ $tree != "$here" && -d $tree/target/debug/build ]] || continue
    for file in Cargo.lock Cargo.toml rust-toolchain.toml; do
        cmp -s "$tree/$file" "$here/$file" || continue 2
    done
    # `cargo check` leaves no `.rlib`, which a build needs.
    count=$(find "$tree/target/debug/build" -name '*.rlib' 2> /dev/null | wc -l) || true
    if ((count > most)) && lock "$tree/target/debug"; then
        from=$tree most=$count
    fi
done < <(git worktree list --porcelain | sed -n 's/^worktree //p')
if [[ -z $from ]]; then
    note "no other worktree has a finished build of these dependencies"
    exit 0
fi

new=''
trap '[[ -z $new ]] || rm -rf "$new"' EXIT
copy() {
    local package
    mkdir -p "$here/target" && new=$(mktemp -d "$here/target/debug.XXXXXX") || return 1
    mkdir "$new/build" && chmod 755 "$new" || return 1
    for package in "$from"/target/debug/build/*; do
        # Cargo would build the workspace crates again: their sources are newer here.
        [[ ! -e $here/crates/${package##*/} ]] || continue
        cp -a --reflink=auto "$package" "$new/build/" || return 1
    done
    # Fails if another build has started here since.
    mv -T "$new" "$here/target/debug"
}
if copy; then
    note "copied the dependencies that $from built"
else
    note "cannot copy the dependencies that $from built; Cargo will build them"
fi
