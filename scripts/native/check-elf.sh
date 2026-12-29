#!/usr/bin/env bash
# `scripts/native/check-elf.sh x64|arm64 FILE` fails if glibc 2.35 could refuse the program FILE, or if
# FILE needs a library that a stock Linux with glibc may lack (docs/distribution.mara.md,
# ADR-PORT-TARGETS). It prints what FILE needs, and a line `refused: ...` for each problem.
# Needs llvm-readelf.
set -euo pipefail
export LC_ALL=C
floor=2.35
case ${1:-} in
x64) machine="Advanced Micro Devices X86-64" loader=/lib64/ld-linux-x86-64.so.2 ;;
arm64) machine=AArch64 loader=/lib/ld-linux-aarch64.so.1 ;;
*) echo "usage: scripts/native/check-elf.sh x64|arm64 FILE" >&2; exit 2 ;;
esac
[[ -f ${2:-} ]] || { echo "check-elf: no file ${2:-}" >&2; exit 2; }

read_elf() { llvm-readelf --wide "$@"; }
header=$(read_elf --file-header "$2")
segments=$(read_elf --program-headers "$2")
dynamic=$(read_elf --dynamic-table "$2")
symbols=$(read_elf --dyn-syms "$2")
status=0
refuse() { echo "refused: $*"; status=1; }

found=$(sed -n 's/^ *Machine: *//p' <<<"$header")
[[ $found == "$machine" ]] || refuse "machine $found"
found=$(sed -n 's/.*interpreter: \(.*\)\]$/\1/p' <<<"$segments")
[[ $found == "$loader" ]] || refuse "interpreter ${found:-none}"

needed=$(sed -n 's/.*(NEEDED).*\[\(.*\)\]$/\1/p' <<<"$dynamic" | sort)
echo "needs: ${needed//$'\n'/ }"
grep -qx 'libc.so.6' <<<"$needed" || refuse "no libc.so.6"
while read -r library; do
    case $library in
    libc.so.6 | libm.so.6 | "${loader##*/}") ;;
    *) refuse "library $library" ;;
    esac
done <<<"$needed"

# The loader checks every version that the file names, also those that are no number, such as
# GLIBC_ABI_DT_RELR.
versions=$(read_elf --version-info "$2" | sed -n 's/.*Name: \([^ ]*\) *Flags: .*Version: .*/\1/p' | sort -Vu)
echo "versions: ${versions//$'\n'/ }"
[[ -n $versions ]] || refuse "no symbol version found"
while read -r version; do
    if [[ $version =~ ^GLIBC_([0-9]+(\.[0-9]+)+)$ ]]; then
        [[ $(printf '%s\n' "${BASH_REMATCH[1]}" "$floor" | sort -V | tail -n 1) == "$floor" ]] ||
            refuse "$version is above $floor"
    else
        refuse "version $version"
    fi
done <<<"$versions"

if grep -qE '\((ANDROID_)?RELR(SZ|ENT)?\)' <<<"$dynamic"; then refuse "DT_RELR"; fi
unversioned=$(awk '$5 == "GLOBAL" && $7 == "UND" && $8 !~ /@/ { print $8 }' <<<"$symbols")
[[ -z $unversioned ]] || refuse "symbols without a version: ${unversioned//$'\n'/ }"
exit "$status"
