#!/usr/bin/env bash
# `scripts/native/build.sh x64|arm64` builds the native libraries of the port in blood/ for Linux with
# glibc 2.35 (docs/distribution.mara.md, ADR-PORT-TARGETS), static and for every CPU of the
# architecture: tree-sitter and Wasmtime, curl and OpenSSL. It writes target/native/<target>/:
#
#   bin/clang     Clang for this target, with the headers and libraries below. Give it to
#                 scripts/blood as BLOOD_CC. The directory may be copied or moved as a whole.
#                 Missing until every part is built, so that no program links parts of an
#                 unfinished build
#   include/, lib/lib{mara_grammars,curl,ssl,crypto}.a
#   licenses/     the license texts of all that a program links from here: every file belongs in a
#                 package with such a program. From the sources that were built, but for those of
#                 GCC, which packages/mara-npm/licenses/ keeps
#   sysroot/      the C library and headers of Ubuntu 22.04
#
# Everything comes from sources.tsv and Cargo.lock, by checksum. Downloads stay in
# ${XDG_CACHE_HOME:-~/.cache}/mara-build/native/. No flags or other settings of the caller reach the
# build, and neither do the configuration and the crates of the user's Cargo. JOBS sets the number of
# jobs. A part is not built again while its inputs are the same and all that it wrote is still there
# unchanged: files, links and permissions. Needs cargo, node, clang, lld, llvm-ar, llvm-ranlib, cmake,
# make, perl, curl, jq, tar, xz and zstd.
set -euo pipefail
unset CDPATH
here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)
root=$(cd "$here/../.." && pwd -P)
fail() { echo "build-native: $*" >&2; exit 1; }

# Starts again with these variables alone. The compilers and build tools read too many others to name
# them, and one CFLAGS is enough for a library that not every CPU runs. OpenSSL writes the date into
# its library, and Cranelift the commit of a repository that Git finds around its source, as this one.
if [[ ${2:-} != --clean ]]; then
    clean=(PATH="$PATH" HOME="$HOME" LC_ALL=C SOURCE_DATE_EPOCH=0 GIT_DIR=/nonexistent)
    for name in TMPDIR XDG_CACHE_HOME RUSTUP_HOME JOBS \
        http_proxy https_proxy HTTPS_PROXY all_proxy ALL_PROXY no_proxy NO_PROXY; do
        [[ -z ${!name:-} ]] || clean+=("$name=${!name}")
    done
    exec env -i "${clean[@]}" "$BASH" "$here/build.sh" "${1:-}" --clean
fi
# Where rust-toolchain.toml selects the compiler.
cd "$root"

target=${1:-}
case $target in
x64) machine=x86_64 openssl_target=linux-x86_64-clang ;;
arm64) machine=aarch64 openssl_target=linux-aarch64 ;;
*) echo "usage: scripts/native/build.sh x64|arm64" >&2; exit 2 ;;
esac
triple=$machine-unknown-linux-gnu
gnu=$machine-linux-gnu
for tool in cargo rustc node clang ld.lld llvm-ar llvm-ranlib cmake make perl curl jq tar xz zstd sha256sum flock; do
    command -v "$tool" >/dev/null || fail "missing tool: $tool"
done

out=$root/target/native/$target
work=$out/work
downloads=${XDG_CACHE_HOME:-$HOME/.cache}/mara-build/native
mkdir -p "$out"/{bin,build,lib,include,licenses} "$work" "$downloads"
exec {lock}>"$work/lock"
flock "$lock"
jobs=${JOBS:-$(nproc)}

# Prints the path of a source of sources.tsv.
source_file() {
    local sum url
    IFS=$'\t' read -r sum url < <(awk -F'\t' -v t="$target" -v f="$1" \
        '($1 == t || $1 == "any") && $3 == f { print $2 "\t" $4 }' "$here/sources.tsv") ||
        fail "sources.tsv has no $1 for $target"
    download "$sum" "$url"
}

# download SUM URL: prints the path of a file whose bytes have this checksum.
download() {
    local sum=$1 url=$2 file=$downloads/$1 new
    if [[ ! -f $file ]]; then
        new=$(mktemp "$downloads/new.XXXXXXXX")
        if ! curl -fsSL --retry 3 --proto '=https' --proto-redir '=https' -o "$new" "$url"; then
            rm -f "${new:?}"
            fail "cannot download $url"
        fi
        if ! sha256sum --status -c - <<<"$sum  $new"; then
            rm -f "${new:?}"
            fail "checksum mismatch for $url"
        fi
        mv -f "$new" "$file"
    fi
    sha256sum --status -c - <<<"$sum  $file" || fail "checksum mismatch for $file: delete it"
    printf '%s\n' "$file"
}

# What each step leaves for the next ones and for a program, below target/native/<target>.
declare -A outputs=(
    [sysroot]="sysroot build/clang"
    [openssl]="include/openssl lib/libssl.a lib/libcrypto.a licenses/openssl.txt"
    [libcurl]="include/curl lib/libcurl.a licenses/curl.txt"
    [grammars]="include/tree_sitter include/wasmtime include/wasmtime.h include/wasmtime.hh
        include/wasm.h include/wasm.hh include/wasi.h include/doc-wasm.h
        lib/libmara_grammars.a licenses/rust-library.html licenses/rust-COPYRIGHT.txt
        licenses/rust-LICENSE-APACHE.txt licenses/rust-LICENSE-MIT.txt
        work/crates work/metadata.json work/cargo.json"
    [notices]="licenses/gcc-NOTICES.txt licenses/gcc-COPYING3.txt licenses/gcc-COPYING.RUNTIME.txt
        licenses/glibc.txt licenses/rust-library-more.txt licenses/crates.txt"
)

# written NAME: all that the step NAME wrote, each file with its checksum, each link with its target, and
# the permissions of both and of the directories. Fails if one of its outputs is missing.
written() {
    # The paths hold no spaces.
    # shellcheck disable=SC2086
    cd "$out" && find ${outputs[$1]} -printf '%y %m %p %l\n' | sort &&
        find ${outputs[$1]} -type f -print0 | sort -z | xargs -0 sha256sum
}

# stamp NAME KEY: what the stamp of the step NAME holds while its outputs are those that it wrote from
# the inputs KEY. It names no list that could lose a line.
stamp() {
    local sum
    sum=$(written "$1" | sha256sum) && printf '%s\n' "inputs $2" "outputs $sum"
}

# step NAME INPUT...: runs the function NAME, unless the same inputs built it before and what it wrote
# is still there.
step() {
    local name=$1 key now
    shift
    key=$({ clang --version; cat "$here/build.sh" "$here/sources.tsv" "$@"; } | sha256sum)
    if [[ -f $work/$name.stamp ]] && now=$(stamp "$name" "$key" 2>/dev/null) &&
        [[ $(<"$work/$name.stamp") == "$now" ]]; then return; fi
    rm -f "${work:?}/${name:?}.stamp" "${out:?}/bin/clang"
    # Not in a condition, where `set -e` would not hold inside the function.
    ("$name") >"$work/$name.log" 2>&1 &
    if ! wait $!; then
        tail -n 30 "$work/$name.log" >&2
        fail "cannot build $name for $target; the whole log is $work/$name.log"
    fi
    now=$(stamp "$name" "$key") || fail "$name for $target did not write all its files"
    printf '%s\n' "$now" >"$work/$name.stamp"
    echo "build-native: built $name for $target" >&2
}

unpack() {
    rm -rf "${2:?}"
    mkdir -p "$2"
    tar -xf "$1" -C "$2" --strip-components=1 --no-same-owner
}

sysroot() {
    local new=$work/sysroot package file link
    rm -rf "${work:?}/sysroot" "${out:?}/sysroot"
    # As on Ubuntu, where the directories of the root are links.
    mkdir -p "$new/usr/lib" "$new/usr/lib64"
    ln -s usr/lib "$new/lib"
    ln -s usr/lib64 "$new/lib64"
    for package in libc6 libc6-dev libgcc-11-dev linux-libc-dev; do
        file=$(source_file "$package.deb")
        llvm-ar p "$file" data.tar.zst | zstd -dc |
            tar -x -C "$new" --no-same-owner --keep-directory-symlink
    done
    # An absolute link would leave the sysroot.
    find "$new" -type l -lname '/*' | while read -r link; do
        ln -sfnr "$new$(readlink "$link")" "$link"
    done
    mv "$new" "$out/sysroot"

    # Finds everything beside itself. What it compiles names no path of this machine.
    cat >"$out/build/clang" <<EOF
#!/bin/sh
# Written by scripts/native/build.sh: Clang for $triple with glibc 2.35. No
# variable, such as CPATH, and no configuration file of the user changes what it compiles.
here=\$(cd "\$(dirname "\$0")/.." && pwd -P)
exec env -i PATH="\$PATH" LC_ALL=C SOURCE_DATE_EPOCH=0 \${TMPDIR:+"TMPDIR=\$TMPDIR"} \\
    "$(command -v clang)" --no-default-config --target=$triple --sysroot="\$here/sysroot" \\
    --gcc-install-dir="\$here/sysroot/usr/lib/gcc/$gnu/11" -fuse-ld=lld -static-libgcc \\
    -isystem "\$here/include" -L"\$here/lib" -ffile-prefix-map="\$here"=/native \\
    -Wno-unused-command-line-argument "\$@"
EOF
    chmod +x "$out/build/clang"
}

# TLS 1.2 and 1.3 only. The library reads no openssl.cnf and loads no provider from the disk.
openssl() {
    unpack "$(source_file openssl.tar.gz)" "$work/openssl"
    cd "$work/openssl"
    # By its name alone: OpenSSL writes the command of the compiler into the library.
    export PATH=$out/build:$PATH CC=clang AR=llvm-ar RANLIB=llvm-ranlib
    ./Configure "$openssl_target" --prefix=/nonexistent/mara --libdir=lib \
        --openssldir=/nonexistent/mara no-shared no-tests no-docs no-apps no-module no-engine \
        no-legacy no-autoload-config no-ssl3 no-tls1 no-tls1_1 no-dtls no-quic no-comp -fPIC
    make -j"$jobs"
    make DESTDIR="$work/openssl/installed" install_sw
    rm -rf "${out:?}/include/openssl"
    cp -r installed/nonexistent/mara/include/openssl "$out/include/"
    cp installed/nonexistent/mara/lib/lib{ssl,crypto}.a "$out/lib/"
    cp LICENSE.txt "$out/licenses/openssl.txt"
    rm -rf "${work:?}/openssl"
}

# HTTP and HTTPS over HTTP/1.1 only. No default store of certificates: the program gives the roots.
libcurl() {
    local off=() name
    for name in DICT FILE FTP GOPHER IMAP IPFS LDAP LDAPS MQTT POP3 RTSP SMTP TELNET TFTP \
        WEBSOCKETS NETRC COOKIES HSTS ALTSVC AWS DOH KERBEROS_AUTH NEGOTIATE_AUTH HTTPSIG; do
        off+=("-DCURL_DISABLE_$name=ON")
    done
    unpack "$(source_file curl.tar.xz)" "$work/curl"
    rm -rf "${work:?}/curl-build"
    # Otherwise CMake asks pkg-config of this machine about its own OpenSSL.
    export PKG_CONFIG_LIBDIR=/nonexistent
    cmake -S "$work/curl" -B "$work/curl-build" "${off[@]}" \
        -DCMAKE_SYSTEM_NAME=Linux -DCMAKE_SYSTEM_PROCESSOR="$machine" \
        -DCMAKE_C_COMPILER="$out/build/clang" -DCMAKE_AR="$(command -v llvm-ar)" \
        -DCMAKE_RANLIB="$(command -v llvm-ranlib)" -DCMAKE_FIND_ROOT_PATH="$out;$out/sysroot" \
        -DCMAKE_FIND_ROOT_PATH_MODE_PROGRAM=NEVER -DCMAKE_FIND_ROOT_PATH_MODE_LIBRARY=ONLY \
        -DCMAKE_FIND_ROOT_PATH_MODE_INCLUDE=ONLY -DCMAKE_FIND_ROOT_PATH_MODE_PACKAGE=ONLY \
        -DCMAKE_BUILD_TYPE=Release -DCMAKE_POSITION_INDEPENDENT_CODE=ON \
        -DBUILD_SHARED_LIBS=OFF -DBUILD_STATIC_LIBS=ON -DBUILD_CURL_EXE=OFF -DBUILD_TESTING=OFF \
        -DBUILD_EXAMPLES=OFF -DBUILD_LIBCURL_DOCS=OFF -DBUILD_MISC_DOCS=OFF \
        -DENABLE_CURL_MANUAL=OFF -DCURL_USE_OPENSSL=ON -DOPENSSL_USE_STATIC_LIBS=ON \
        -DOPENSSL_ROOT_DIR="$out" -DCURL_DISABLE_OPENSSL_AUTO_LOAD_CONFIG=ON \
        -DCURL_CA_BUNDLE=none -DCURL_CA_PATH=none -DCURL_CA_FALLBACK=OFF -DCURL_USE_PKGCONFIG=OFF \
        -DUSE_NGHTTP2=OFF -DUSE_LIBIDN2=OFF -DCURL_USE_LIBPSL=OFF -DCURL_USE_LIBSSH2=OFF \
        -DCURL_ZLIB=OFF -DCURL_BROTLI=OFF -DCURL_ZSTD=OFF -DENABLE_UNIX_SOCKETS=OFF \
        -DENABLE_THREADED_RESOLVER=ON
    cmake --build "$work/curl-build" -j"$jobs"
    rm -rf "${out:?}/include/curl"
    cp -r "$work/curl/include/curl" "$out/include/"
    cp "$work/curl-build/lib/libcurl.a" "$out/lib/"
    cp "$work/curl/COPYING" "$out/licenses/curl.txt"
    rm -rf "${work:?}"/{curl,curl-build}
}

# The packages of a registry in a lock file, one per line with version, source and checksum.
locked() {
    awk '/^(name|version|source|checksum) = /{ printf "%s ", $0 } /^\[\[package\]\]/{ print "" }
        END { print "" }' "$1" | grep 'source = ' | sort
}

grammars() {
    local crate=$work/grammars crates=$work/crates rust=$work/rust metadata=$work/metadata.json
    local channel added name sum url file variable=${triple//-/_} flags
    # Every archive has its checksum before one of them is unpacked. Cargo itself trusts an archive
    # that it finds in its cache, and a source that it finds unpacked.
    node "$here/crates.mjs" "$root/Cargo.lock" tree-sitter >"$work/crates.tsv"
    while IFS=$'\t' read -r sum name url; do
        file=$(download "$sum" "$url")
        printf '%s\t%s\t%s\n' "$sum" "$name" "$file"
    done <"$work/crates.tsv" >"$work/archives.tsv"

    channel=$(sed -n 's/^channel = "\(.*\)"$/\1/p' "$root/rust-toolchain.toml")
    unpack "$(source_file rust-std.tar.xz)" "$rust.new"
    grep -q "^$channel " "$rust.new/version" ||
        fail "sources.tsv has Rust $(<"$rust.new/version"), but rust-toolchain.toml has $channel"
    # The crates in the standard library have their texts in the compiler of the same commit.
    [[ $(rustc -vV) == *"commit-hash: $(<"$rust.new/git-commit-hash")"* ]] ||
        fail "rust-std of sources.tsv is not from the commit of the installed Rust $channel"
    cp "$(rustc --print sysroot)/share/doc/rust/COPYRIGHT-library.html" "$out/licenses/rust-library.html"
    for name in COPYRIGHT LICENSE-APACHE LICENSE-MIT; do
        cp "$rust.new/$name" "$out/licenses/rust-$name.txt"
    done
    rm -rf "${rust:?}" "${crate:?}" "${crates:?}" "${work:?}"/{cargo,cargo-home}
    mv "$rust.new/rust-std-$triple" "$rust"
    rm -rf "${rust:?}.new"
    mkdir "$crate"
    cp "$here/grammars/"{Cargo.toml,lib.rs} "$root/Cargo.lock" "$root/rust-toolchain.toml" "$crate/"
    while IFS=$'\t' read -r sum name file; do
        unpack "$file" "$crates/$name"
        printf '{"files":{},"package":"%s"}\n' "$sum" >"$crates/$name/.cargo-checksum.json"
    done <"$work/archives.tsv"

    # A home of its own, whose only sources are these crates. The path is relative to $work.
    export CARGO_HOME=$work/cargo-home
    mkdir "$CARGO_HOME"
    cat >"$CARGO_HOME/config.toml" <<'EOF'
[source.crates-io]
replace-with = "pinned"
[source.pinned]
directory = "crates"
[net]
offline = true
EOF
    # Cargo also reads the configuration in every directory above the current one, such as ~/.cargo.
    # rust-toolchain.toml does not reach here, so the variable selects the compiler.
    export RUSTUP_TOOLCHAIN=$channel
    cd /
    [[ ! -e /.cargo ]] || fail "Cargo would read the configuration in /.cargo"

    # Drops from the copy of the lock file what tree-sitter does not need. What stays must be what
    # `mara` in Rust uses.
    cargo metadata --manifest-path "$crate/Cargo.toml" --format-version 1 \
        --filter-platform "$triple" >"$metadata"
    added=$(comm -23 <(locked "$crate/Cargo.lock") <(locked "$root/Cargo.lock"))
    [[ -z $added ]] || fail "Cargo.lock of the repository does not hold: $added"

    export CARGO_TARGET_DIR=$work/cargo
    export "CC_$variable=$out/build/clang" "AR_$variable=$(command -v llvm-ar)"
    # The standard library of the target comes from sources.tsv, so rustup needs no other target.
    printf -v flags '%s\x1f' "--sysroot=$rust" "--remap-path-prefix=$work=/native"
    export CARGO_ENCODED_RUSTFLAGS=${flags%$'\x1f'}
    cargo build --manifest-path "$crate/Cargo.toml" --locked --release --target "$triple" \
        --jobs "$jobs" --message-format=json-render-diagnostics >"$work/cargo.json"
    cp "$CARGO_TARGET_DIR/$triple/release/libmara_grammars.a" "$out/lib/"

    # The headers of this build: Wasmtime writes its own for the features that tree-sitter selects.
    local tree_sitter wasmtime
    tree_sitter=$(jq -er '.packages[] | select(.name == "tree-sitter").manifest_path | rtrimstr("/Cargo.toml")' "$metadata")
    wasmtime=$(jq -er 'select(.reason == "build-script-executed" and (.package_id | contains("wasmtime-c-api-impl@"))).out_dir' "$work/cargo.json")
    rm -rf "${out:?}"/include/{tree_sitter,wasmtime,wasmtime.h,wasmtime.hh,wasm.h,wasm.hh,wasi.h,doc-wasm.h}
    cp -r "$tree_sitter/include/tree_sitter" "$wasmtime/include/." "$out/include/"
    # `notices` reads both, perhaps after the directory was copied or moved.
    for file in "$metadata" "$work/cargo.json"; do
        jq -c --arg work "$work" '(.. | strings) |= (split($work) | join("@WORK@"))' "$file" >"$file.new"
        mv -f "$file.new" "$file"
    done
    # More than a gigabyte.
    rm -rf "${work:?}"/{cargo,cargo-home,rust}
}

notices() {
    local gcc=$root/packages/mara-npm/licenses/gcc name file
    # What the linker adds: libgcc, and the start code and static part of the C library.
    grep -q '/libgcc-11-dev_11\.4\.0-' "$here/sources.tsv" ||
        fail "the texts in $gcc are those of GCC 11.4.0, not of libgcc-11-dev in sources.tsv"
    for name in NOTICES COPYING3 COPYING.RUNTIME; do
        cp "$gcc/$name" "$out/licenses/gcc-$name.txt"
    done
    cp "$out/sysroot/usr/share/doc/libc6-dev/copyright" "$out/licenses/glibc.txt"
    for name in $(awk -F'\t' '$3 ~ /^std-.*\.crate$/ { print $3 }' "$here/sources.tsv"); do
        file=$(source_file "$name")
        # Each text below the name of its file, such as object-0.39.1/LICENSE-MIT.
        tar -tzf "$file" | grep -E '^[^/]+/LICENSE[^/]*$' | sort | while read -r name; do
            printf '==== %s\n\n' "$name"
            tar -xzOf "$file" "$name"
            echo
        done
    done >"$out/licenses/rust-library-more.txt"
    node "$here/licenses.mjs" "$work/metadata.json" "$triple" "$work/cargo.json" >"$work/crates.txt"
    mv -f "$work/crates.txt" "$out/licenses/crates.txt"
}

step sysroot
# curl needs OpenSSL. The grammars need neither.
crates=("$here/crates.mjs" "$here/grammars/Cargo.toml" "$here/grammars/lib.rs"
    "$root/Cargo.lock" "$root/rust-toolchain.toml")
step grammars "${crates[@]}" &
grammars=$!
{
    step openssl
    step libcurl
} &
transport=$!
status=0
wait "$grammars" || status=1
wait "$transport" || status=1
[[ $status == 0 ]] || exit 1
step notices "${crates[@]}" "$here/licenses.mjs" "$root/packages/mara-npm/licenses/gcc/"* \
    "$root/packages/mara-npm/scripts/third-party-licenses.mjs"
# Every time, whatever became of its bytes or permissions.
install -m 755 "$out/build/clang" "$out/bin/clang.new"
mv -fT "$out/bin/clang.new" "$out/bin/clang"
echo "$out/bin/clang"
