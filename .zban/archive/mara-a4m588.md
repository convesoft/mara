---
title: Verify native and browser packages for the stable release
status: done
type: feature
parent: mara-qzp1gd
blocked_by:
  - mara-k053zx
  - mara-jgtxk5
  - mara-865a2e
created_at: 2026-11-13T22:10:06Z
closed_at: 2026-12-16T10:15:42Z
---

Follow `docs/distribution.mara.md#packages`, REQ-RUN-WITHOUT-TOOLCHAIN and ADR-SCRIPT-FREE-NPM-PACKAGES.

- [x] The Node addon in both Linux native packages that mara-svq540 introduced in rc.1
- [x] Browser package with the engine and Soufflé WASM modules
- [x] The install verification of mara-svq540 also loads the Node addon and the browser package, without lifecycle scripts

Verify the three items from mara-865a2e in rc.2 (mara-xzfeyj) for stable 0.4.0.

- [x] Prepare the versioned registry check before publication and test it against staged Linux packages using an isolated registry. The check must cover the following scenario. On Linux x64 and arm64 with glibc, run `npx --yes --ignore-scripts @convesoft/mara@0.4.0` in a clean environment without an external toolchain. Exercise the CLI, MCP and daemon, including rule evaluation with the bundled Soufflé. Checking only `--version` or calling a local install does not cover this path. Leave the published registry result to mara-qzp1gd. This task can finish before publication.

See REQ-NODE-LIBRARY, REQ-BROWSER-LOCAL-WORKSPACE.

- [x] On the prepared 0.4.0 commit, run the ignored `adds_each_catalog_language_from_its_real_repository` test in the code suite. Confirm the shipped Rust and Python grammars both download and resolve the sample markers to their declarations. Record the commit and result. See REQ-ONLY-CODE-ADD-DOWNLOADS and mara-7ztypp.

## Decisions made

- Run the versioned npx check in the existing tarball verifier on each Build runner. Serve only the staged dispatcher and host package over loopback. Keep the published Registry check separate. See ADR-DISPATCHED-RELEASE and REQ-CLI-MCP-PARITY.

## Stable 0.4.0 verification

[CI](https://github.com/convesoft/mara/actions/runs/49768251901) and the [Release dry run](https://github.com/convesoft/mara/actions/runs/49769056012) passed on `main` commit `a41b58ddaf3a89d6322f7be53527337c48837f3b`. Prepare reported 0.4.0, `latest` and `dry_run=true`. Publish, Registry check and Tag were skipped. Afterward, npm had no 0.4.0 version of any of the three packages and the remote had no `v0.4.0` tag. Published registry verification stays with mara-qzp1gd.

Both Ubuntu 22.04 jobs, [Linux x64](https://github.com/convesoft/mara/actions/runs/49769056012/job/153326023118) and [Linux arm64](https://github.com/convesoft/mara/actions/runs/49769056012/job/153326023120), passed these checks.

- `bin/mara`, `bin/souffle` and `bin/mara.node` required no glibc symbol newer than 2.35.
- With a fresh cache and no toolchain on PATH, `npx --yes --ignore-scripts @convesoft/mara@0.4.0` fetched the dispatcher and matching native archive from the isolated loopback registry. Bundled Soufflé reported `requirement-has-basis`. The stdio MCP `project_validate` reply matched CLI JSON. The daemon started, served the same validation and stopped.
- The script-free tarball install ran validation through the embedded Node addon and in Chromium through `@convesoft/mara/browser` with the engine and Soufflé WASM modules. Both results matched the CLI.

Archive inspection confirmed both native ELF targets, exact optional dependencies, both WASM modules, 24 matching docs and the licence notices. Build and inspection digests matched `SHA256SUMS`. All three archives passed the dry run's checksum check.

| 0.4.0 package | SHA-256 |
| --- | --- |
| @convesoft/mara | `38779b0c3952108e5842adaf941d056250cb8e3af8a2a6716c45c1c524f2dde8` |
| @convesoft/mara-linux-x64-gnu | `79277ff9174b4d37694772eb86d5dac88c23957a8cb8ab8c26be5e5471bcb7ba` |
| @convesoft/mara-linux-arm64-gnu | `4216dfa7a1c819f834920deb2abaa3328b277f5dbcbb9026807f528b730d8591` |

On the same commit, the ignored code test `add::adds_each_catalog_language_from_its_real_repository` passed (1 passed, 0 failed). It fetched both Rust and Python grammars from their real repositories and resolved each `REQ-LOGIN` marker to its `login` declaration.

## Reference measurements on the same commit

On Linux omahawk (Ryzen 9 9950X3D, CPUs 0–7 on eight cores sharing 96 MiB L3), full checks passed, including 43 performance tests. All three separate 64× work-counter tests passed. Hyperfine 2.0.0 measured the release CLI on a corpus generated with seed `0x4d415241`.

The first attempt stopped in round one because the overlap check found that Soufflé had already exited. The full repeat passed all five rounds with confirmed overlap each time. The median and range exclude the incomplete attempt. Every 16× sample met its limit (REQ-TIME-BUDGETS, REQ-READS-DURING-VALIDATION).

| 16× operation (3,200 items) | Incomplete (ms) | Repeat samples (ms) | Median (ms) | Range (ms) | Limit (ms) |
| --- | ---: | --- | ---: | --- | ---: |
| Cold get | 61.433 | 62.165, 62.672, 63.802, 61.073, 61.614 | 62.165 | 61.073–63.802 | 200 |
| Warm get | 1.552 | 1.343, 1.387, 1.288, 1.461, 1.430 | 1.387 | 1.288–1.461 | 20 |
| Cold validation | 145.594 | 146.320, 142.568, 146.433, 146.066, 147.644 | 146.320 | 142.568–147.644 | 1,000 |
| Get after edit | 14.130 | 14.269, 16.312, 17.216, 16.746, 18.374 | 16.746 | 14.269–18.374 | 20 |
| Get during validation | 1.816 | 1.570, 1.543, 1.789, 1.640, 1.694 | 1.640 | 1.543–1.789 | 20 |

The 64× post-edit diagnostic (12,800 items) has no time limit. The incomplete attempt measured 52.895 ms. The repeat measured 53.717, 54.591, 54.484, 55.897 and 54.505 ms, with median 54.505 ms and range 53.717–55.897 ms.

## Earlier local 0.4.0-rc.2 result

The local Linux x64 verifier on glibc 2.44 exited 1 before and after the staged npx change. The CLI and addon required GLIBC_2.39 and Soufflé required GLIBC_2.36 and GLIBC_2.38. The staged npx, direct install, Node, Chromium, docs and file checks passed with Node 26.15.0 and npm 11.21.3. The Ubuntu jobs above establish the 0.4.0 glibc floor.

## Summary of Changes

Verified all five staged package and grammar criteria for 0.4.0 against the recorded runs. Cross-checked the archive hashes and recalculated the reference medians and ranges. The tracker check, schema and project validation, and fast local checks passed.
