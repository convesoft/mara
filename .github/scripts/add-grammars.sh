#!/usr/bin/env bash
# Puts the pinned grammars of this repository in Mara's per-user cache. `mara code add` downloads
# only a grammar that the cache lacks. A failed attempt is repeated after 5, 20 and 60 seconds,
# because the servers sometimes answer 503.
set -euo pipefail

add() {
  local delay
  for delay in 5 20 60; do
    if "${mara[@]}" code add "$1"; then return 0; fi
    echo "add-grammars: $1 failed; trying again in $delay s" >&2
    sleep "$delay"
  done
  "${mara[@]}" code add "$1"
}

cargo build --locked --quiet --bin mara
mara=("${CARGO_TARGET_DIR:-target}/debug/mara" --no-daemon)
for language in rust typescript; do add "$language"; done
