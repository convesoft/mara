---
title: The Soufflé build scripts hide a failing emcc and a failing readelf
status: todo
type: bug
priority: low
tags:
  - slop-audit
  - deferred
discovered_from: mara-v4r24b
created_at: 2026-12-26T22:19:06Z
---

Deferred on purpose. The text of each build script is part of the key of the Soufflé cache (`scripts/cached-souffle.sh`), and CI hashes the scripts for its caches too. So an edit forces a rebuild on every machine and in CI, and the rebuild of the WebAssembly module needs the Emscripten SDK. Fix each script together with the next change that rebuilds its output anyway.

- `scripts/build-souffle-wasm.sh:63` runs `emcc --version 2>/dev/null | head -n 1` under `set -euo pipefail`. An `emcc` that fails ends the script with its status and no message (audit finding build-ci-02/f6).
- `scripts/build-souffle.sh:27` runs `readelf -d "$1" | grep NEEDED || true`. A `readelf` that fails reads as a binary without shared libraries, so `check_linkage` passes without having inspected it (audit finding build-ci-02/f7).

Checked: both lines were run alone at `40e41cec`, one with an `emcc` that fails and one with a file that does not exist. The first ended with status 1 and no output. The second printed the error of `readelf` and went on.

- [ ] A failing `emcc --version` ends the build with a message that holds what `emcc` printed
- [ ] A failing `readelf` ends the build, and a binary without a `NEEDED` entry still passes
