---
title: Start the two longest CI builds before the steps that wait for them
status: in-progress
type: task
created_at: 2026-12-25T13:52:26Z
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
- [ ] Measure Release and Hosts on at least five runs per side
