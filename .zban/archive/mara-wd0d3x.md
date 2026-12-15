---
title: Include bundled Soufflé dependencies and runtime notices in npm packages
status: done
type: bug
priority: high
parent: mara-qzp1gd
discovered_from: mara-h5fde2
created_at: 2026-12-15T16:31:20Z
closed_at: 2026-12-15T16:56:48Z
---

For stable 0.4.0, extend `THIRD-PARTY-LICENSES` beyond Cargo. The two Soufflé builds use third-party sources and different runtimes. See the evidence and delegated decision in mara-h5fde2.

- [x] Vendor exact upstream texts and credits under `packages/mara-npm/licenses/`. Record repository, revision and source path for each. Append separate common and target-specific sections after the existing Rust inventory. Preserve all crate credits, including nested notices from mara-6z9z77, and keep `LICENSE-SOUFFLE`, the manifest expression `(MIT OR Apache-2.0) AND UPL-1.0` and script-free installation unchanged. Add no SDK or network requirement at pack time.
- [x] In all three packages include the four files under `licenses/` in [Soufflé 2.5](https://github.com/souffle-lang/souffle/tree/2.5/licenses). Keep `SOUFFLE-UPL.txt` with The Souffle Developers and Oracle, `JSON11.txt`, `TINYFORMAT.txt` and `TCBRINDLE SPAN.txt`. Add the Tristan Brindle 2018 credit from `src/include/souffle/utility/span.h`.
- [x] In the same common section retain the credits from `src/include/souffle/profile/`. Pair `htmlJsChartistMin.h` (Gion Kunz, 2016) with [Chartist.js 0.10.0 LICENSE-MIT](https://github.com/gionkunz/chartist-js/blob/v0.10.0/LICENSE-MIT). Include the tooltip plugin MIT notice from `htmlJsChartistPlugin.h` (Markus Padourek, 2015) and pair `htmlJsTableSort.h` with [Tablesort 4.1.0 LICENCE](https://github.com/tristen/tablesort/blob/72481c2bed958bf7728f092445a0e4dfb4f45936/LICENCE).
- [x] Only in the dispatcher, cover `souffle.js` and `souffle.wasm` with [Emscripten 6.0.12](https://github.com/emscripten-core/emscripten/tree/6.0.12) `LICENSE` including Joyent and Node contributors, `system/lib/libc/musl/COPYRIGHT` and `LICENSE.TXT` from each of `system/lib/{libcxx,libcxxabi,compiler-rt,llvm-libc}`. Check file-specific credits in these runtime sources against `tools/system_libs.py` and the build flags, including `system/lib/dlmalloc.c` (Doug Lea, CC0 reference), musl `src/stdlib/qsort.c` and exception support. Include applicable additional notices conservatively.
- [x] Only in Linux x64 and arm64 packages, credit static libstdc++ and libgcc and include GPLv3 `COPYING3` together with `COPYING.RUNTIME` version 3.1. Compare [GCC reference texts](https://github.com/gcc-mirror/gcc/tree/releases/gcc-11.4.0) against the GCC toolchain actually used to build release `bin/souffle`. Verify the compiler on each release path. The reference tag does not pin the runner's compiler minor or cover alternative developer toolchains.
- [x] Fail packing with the component and path for each missing or empty expected notice. Tie regression checks to the Soufflé archive and Emscripten SDK pins so upgrades require notice review. Include the vendored inputs in affected Nx checks.
- [x] Test offline with dependencies available locally. Check complete texts, credits, target separation, missing and empty files and pin changes. Exercise both Linux inventories. Inspect actual dispatcher and Linux x64 tarballs for notices, existing Rust credits, metadata and unchanged licences. Staged Ubuntu verification including arm64 stays in mara-a4m588.
- [x] In the implementation PR, document notice scope and upgrades in `docs/distribution.mara.md#packages`. Update the relevant Mara decisions alongside the packer and checks (ADR-ONE-MAIN-PACKAGE, ADR-SOUFFLE-AS-PROCESS and ADR-LINUX-BUILD-IMAGE). Preserve REQ-RUN-WITHOUT-TOOLCHAIN. Describe conservative coverage without claiming every component survives linking or that the notices establish legal sufficiency.


## Decisions made

- Keep source excerpts with their paths and group identical headers. Include the libunwind header licence for libc++abi and the Emscripten exception support notices. See ADR-SOUFFLE-AS-PROCESS.
- Use GCC 11 on both release runners. Compared GCC 11.2 through 11.5 against the 11.4.0 reference texts. See ADR-LINUX-BUILD-IMAGE.
- Cache locked target dependencies during build setup. Generate the inventory offline and keep the Rust text intact. See ADR-ONE-MAIN-PACKAGE.

## Summary of Changes

Added the common and target notices, compiler checks, pin tests, and upgrade instructions. Verified both build scripts and the notice directories select mara-npm:test. The offline fixtures rejected changed pins, missing or empty notices, and unexpected compilers.

Both local check suites, Mara validation, and zban check passed. The local dispatcher and Linux x64 tarballs matched the complete generated inventories, unchanged licences, and manifest expectations. Repacking offline without the SDK on PATH reproduced both tarballs. Checked the arm64 inventory with Cargo metadata. The local x64 build used GCC 16.2.1. Staged Ubuntu builds and installation checks for both architectures remain in mara-a4m588.
