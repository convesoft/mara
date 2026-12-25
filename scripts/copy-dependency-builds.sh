#!/usr/bin/env bash
# Copies the compiled dependencies of another worktree into this one, so that the first build here
# compiles only the workspace crates, as docs/distribution.mara.md (ADR-COPY-DEPENDENCY-BUILDS)
# specifies. It takes the worktree with the most built packages among those with the same lockfile,
# workspace manifest and toolchain, and skips one that Cargo is building in. Does nothing when this
# worktree has a debug build or no other one fits: Cargo then builds the dependencies.
set -euo pipefail

here=$(git rev-parse --show-toplevel)
note() { echo "copy-dependency-builds: $*" >&2; }
if [[ -e $here/target/debug ]]; then exit 0; fi

# Holds Cargo's locks of build directory $1 until the script ends, or fails if a build has one.
lock() {
    local file fd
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
    count=$(find "$tree/target/debug/build" -mindepth 1 -maxdepth 1 | wc -l)
    if ((count > most)) && lock "$tree/target/debug"; then
        from=$tree most=$count
    fi
done < <(git worktree list --porcelain | sed -n 's/^worktree //p')
if [[ -z $from ]]; then
    note "no other worktree has a finished build of these dependencies"
    exit 0
fi

mkdir -p "$here/target"
new=$(mktemp -d "$here/target/debug.XXXXXX")
trap 'rm -rf "$new"' EXIT
mkdir "$new/build"
for package in "$from"/target/debug/build/*; do
    # Cargo would build the workspace crates again: their sources are newer here.
    [[ -e $here/crates/${package##*/} ]] || cp -a --reflink=auto "$package" "$new/build/"
done
chmod 755 "$new"
# Another build may have started here since.
if mv -T "$new" "$here/target/debug" 2> /dev/null; then
    note "copied the dependencies that $from built"
fi
