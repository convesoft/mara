---
title: Start the two longest CI builds before the steps that wait for them
status: done
type: task
created_at: 2026-12-25T13:52:26Z
closed_at: 2026-12-25T15:35:54Z
---

## Goal

Cut the wall time of CI at least 2x. This issue shortens the two jobs whose longest build waits behind steps that do not need it.

## Context

Measured on `main` at `11355cbd`, x64.

- Release runs lint for 10 to 17 s and the WebAssembly checks for 7 to 12 s before the optimized build of the performance tests, which takes 31 to 40 s. The three use different build directories.
- Hosts builds the WebAssembly module of the browser package for 17 to 25 s only after the debug builds, inside one Nx run. The module's build directory is its own too.

Locally, `cargo build --locked --release --target wasm32-unknown-unknown --package mara-wasm` leaves `mara-wasm:build` nothing to compile: 0.04 s.

## Tasks

- [x] Start each build in the background before the steps that precede its check
- [x] Leave the commands that check unchanged, so that they report any build error themselves
- [x] Measure Release and Hosts on at least five runs per side

## Summary of Changes

On a full run, Hosts starts the optimized WebAssembly build of the browser package before it installs the host prerequisites. Release starts the optimized build of the performance tests before lint, whenever it runs those tests. The later command runs the same build, waits for it and reports any error. A test keeps each pair of commands alike.

Measured on five reruns per side, alternated, of run 51796162084 (three Native jobs, without this change) and run 51796333938 (the same with this change and the toolchain cache of mara-t3fpwr, which touches none of these steps). Median seconds:

| Step | x64 before | x64 after | arm64 before | arm64 after |
| --- | --- | --- | --- | --- |
| Release: lint | 16 | 22 | 13 | 19 |
| Release: WebAssembly checks | 13 | 24 | 13 | 19 |
| Release: optimized tests | 71 | 29 | 56 | 29 |
| Hosts: host prerequisites | 6 | 9 | 7 | 9 |
| Hosts: the Nx run | 150 | 130 | 133 | 123 |

The steps beside a build slow down, because they share its four cores. Net, Release saves 25 s on x64 and 15 s on arm64, and Hosts saves 17 s and 8 s.

Alone, the change shortens no full run on `main`, where the Native job is the slowest by about 80 s. After mara-xfx1cp, Hosts is the slowest job, and the two changes with the toolchain cache bring the wall time from 209 s (199 to 238) to 194 s (168 to 217, four reruns).

Proof: `pnpm run checks:fast` exits 0 on `9ba2f9d6`. `ci-early-builds.test.ts` fails for each of four edits that make a pair of commands differ. An independent thermo-nuclear review cleared `9ba2f9d6`.

Ruled out:

- Starting the debug build of the workspace early. The steps beside it use the same build directory.
- A build that no later command waits for. It could still run while a step saves Cargo's build directories.
