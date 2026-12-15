#!/usr/bin/env bash
# Builds the pinned Soufflé with Emscripten for the browser workspace, with the shared record patch
# and scripts/souffle-emscripten.patch, as docs/distribution.mara.md (Build Soufflé) specifies. Output:
# target/souffle-<version>-wasm/ with souffle.js, souffle.wasm and Soufflé's LICENSE. A rerun needs
# sha256sum to check both patches and node to smoke test the module before reuse.
# A build also needs curl, tar, patch, cmake, flex, bison, and emcc and emcmake of
# the Emscripten SDK of EMSDK_VERSION on PATH; ninja if present.
set -euo pipefail

VERSION=2.5
URL="https://github.com/souffle-lang/souffle/archive/refs/tags/${VERSION}.tar.gz"
SHA256=5d009ad6c74ccec10207d865c059716afac625759bff7c8070e529bd80385067
EMSDK_VERSION=6.0.12

root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
patch_file="$root/scripts/souffle-emscripten.patch"
records="$root/scripts/souffle-records.patch"
out="$root/target/souffle-$VERSION-wasm"
work="$out/work"

die() { echo "build-souffle-wasm: $*" >&2; exit 1; }

for tool in node sha256sum; do
    command -v "$tool" >/dev/null || die "missing tool: $tool"
done
patch_sha=$(sha256sum <"$patch_file")
patch_sha=${patch_sha%% *}
patch_stamp="$out/souffle-emscripten.patch.sha256"
build_sha=$(cat "$0" "$records" | sha256sum)
build_sha=${build_sha%% *}
stamp="$out/build.sha256"

# Mara's invocation of the module in a fresh instance on an in-memory
# filesystem, as the browser workspace's Soufflé worker runs it.
smoke() {
    node --disable-warning=MODULE_TYPELESS_PACKAGE_JSON "$root/scripts/souffle-wasm-smoke.mjs" "$1" </dev/null
}

if [[ -f $out/souffle.js && -f $out/souffle.wasm ]]; then
    if [[ ! -f $stamp || $(<"$stamp") != "$build_sha" ||
          ! -f $patch_stamp || $(<"$patch_stamp") != "$patch_sha" ]]; then
        echo "Rebuilding $out/souffle.wasm after a missing or mismatched build checksum" >&2
    elif smoke "$out"; then
        echo "$out/souffle.wasm is built and passes the smoke run"
        exit 0
    else
        echo "Rebuilding $out/souffle.wasm after a failed smoke run" >&2
    fi
fi

for tool in curl tar patch cmake bison; do
    command -v "$tool" >/dev/null || die "missing tool: $tool"
done
flex_version=$(flex --version 2>/dev/null) || flex_version=unavailable
[[ $flex_version == "flex 2.6.4" ]] \
    || die "Soufflé $VERSION needs Flex 2.6.4 (found: $flex_version). Put its bin directory first on PATH. See docs/distribution.mara.md#build-soufflé."

for tool in emcc emcmake; do
    command -v "$tool" >/dev/null || die "missing tool: $tool of the Emscripten SDK $EMSDK_VERSION: \
install it with emsdk (https://github.com/emscripten-core/emsdk: ./emsdk install $EMSDK_VERSION \
&& ./emsdk activate $EMSDK_VERSION) and put its upstream/emscripten directory on PATH"
done
emcc_version=$(emcc --version 2>/dev/null | head -n 1)
[[ $emcc_version == *" $EMSDK_VERSION ("* ]] \
    || die "the Emscripten SDK on PATH is not $EMSDK_VERSION: $emcc_version"

rm -rf "$work"
mkdir -p "$work"
curl -fsSL --retry 3 -o "$work/souffle.tar.gz" "$URL"
echo "$SHA256  $work/souffle.tar.gz" | sha256sum -c --quiet - \
    || die "checksum mismatch for $URL"
tar -xzf "$work/souffle.tar.gz" -C "$work"
patch -d "$work/souffle-$VERSION" -p1 --quiet <"$records" \
    || die "cannot apply $records"
patch -d "$work/souffle-$VERSION" -p1 --quiet <"$patch_file" \
    || die "cannot apply $patch_file"

# The module: an ES module factory (souffle.js) for workers and Node, a fresh
# instance per call, which runs main on its arguments and reports its exit
# status (EXIT_RUNTIME); its memory grows up to the memory limit of an
# evaluation, 1 GiB, past which it aborts with "OOM" (ABORTING_MALLOC), with a
# stack of 8 MiB, as Linux gives a process. Link the exception runtime for the interpreter's
# conversion errors (scripts/souffle-emscripten.patch).
flags=(
    -fexceptions
    -sEXPORT_ES6=1
    -sENVIRONMENT=worker,node
    -sEXIT_RUNTIME=1
    -sALLOW_MEMORY_GROWTH=1
    -sABORTING_MALLOC=1
    -sINITIAL_MEMORY=33554432
    -sMAXIMUM_MEMORY=1073741824
    -sSTACK_SIZE=8388608
    -sSTACK_OVERFLOW_CHECK=1
)
generator=()
command -v ninja >/dev/null && generator=(-G Ninja)
emcmake cmake -S "$work/souffle-$VERSION" -B "$work/build" "${generator[@]}" \
    -DFLEX_EXECUTABLE="$(command -v flex)" \
    -DCMAKE_BUILD_TYPE=Release \
    -DCMAKE_EXE_LINKER_FLAGS="${flags[*]}" \
    -DCMAKE_CROSSCOMPILING_EMULATOR="$(command -v node)" \
    -DPACKAGE_VERSION="$VERSION" \
    -DSOUFFLE_GIT=OFF \
    -DSOUFFLE_USE_OPENMP=OFF \
    -DSOUFFLE_USE_LIBFFI=OFF \
    -DSOUFFLE_USE_SQLITE=OFF \
    -DSOUFFLE_USE_ZLIB=OFF \
    -DSOUFFLE_USE_CURSES=OFF \
    -DSOUFFLE_BASH_COMPLETION=OFF \
    -DSOUFFLE_ENABLE_TESTING=OFF
cmake --build "$work/build" --target souffle --parallel "${JOBS:-$(nproc)}"

built="$work/build/src"
smoke "$built" || die "smoke run of $built/souffle.js failed"
cp "$work/souffle-$VERSION/LICENSE" "$out/LICENSE"
cp "$built/souffle.wasm" "$out/souffle.wasm.tmp"
cp "$built/souffle.js" "$out/souffle.js.tmp"
printf '%s\n' "$build_sha" >"$stamp.tmp"
mv "$out/souffle.wasm.tmp" "$out/souffle.wasm"
mv "$out/souffle.js.tmp" "$out/souffle.js"
printf '%s\n' "$patch_sha" >"$patch_stamp.tmp"
mv "$patch_stamp.tmp" "$patch_stamp"
mv "$stamp.tmp" "$stamp"
rm -rf "$work"
echo "built $out/souffle.wasm"
