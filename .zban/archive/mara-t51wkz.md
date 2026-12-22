---
title: Run the host tests with Vitest and TypeScript
status: done
type: task
parent: mara-nz4zdy
blocked_by:
  - mara-wn2prp
created_at: 2026-12-22T18:11:41Z
closed_at: 2026-12-22T19:29:53Z
---

The ten test files in `crates/mara/tests/hosts/node` and their helpers run with Vitest and are TypeScript. The Rust tests in `crates/mara/tests/hosts/main.rs` still prepare the fixtures, start one file each and hold the `verifies` markers, so nextest keeps reporting them.

- [x] Start Vitest instead of `node --test` in `crates/mara/tests/hosts/node.rs`. A file that runs no test must fail
- [x] Convert the files. Every test that runs today still runs, with its assertions unchanged
- [x] Keep the check that no process is left after a file, including Vitest's own workers
- [x] Load the Node library from its installed package in a separate process where the tests do so today, and keep the limits of the timing tests
- [x] Add the files to the type check

## Summary of Changes

- The ten test files and their helpers in `crates/mara/tests/hosts/node` are TypeScript and run with Vitest. `hosts/node.rs` starts `vitest run` for one file.
- `vitest.config.mts` refuses `.only` and fails a file in which no test ran.
- `support/client-calls.mts` holds the calls that Playwright sends to the page and that import the installed library. Node loads the module itself, because Vite rewrites `import()`.
- The files that Node starts itself end in `.mts`. For `.ts` Node prints a warning with a process ID, which would change the Nx key of `mara:test` on every run.
- `mara:typecheck` checks the types.

Checks: the full local checks pass. The old and the new files each ran the same 80 tests by name, with the same number of assertions in each file. An empty file, a missing file, a file with only skipped tests, a `.only` and a process left after the file each fail. The timing test keeps its 200 ms limit.

## Decisions made

- ADR-VITEST-TYPESCRIPT: the Rust tests of `mara::hosts` run one Vitest file each and keep the markers. A file in which no test ran fails.
- A timeout on a suite is now the limit of each of its tests, as Vitest defines it, and hooks have a limit of 5 minutes. `node --test` applied it to the whole suite.
