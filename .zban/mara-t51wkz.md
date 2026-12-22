---
title: Run the host tests with Vitest and TypeScript
status: in-progress
type: task
parent: mara-nz4zdy
blocked_by:
  - mara-wn2prp
created_at: 2026-12-22T18:11:41Z
---

The ten test files in `crates/mara/tests/hosts/node` and their helpers run with Vitest and are TypeScript. The Rust tests in `crates/mara/tests/hosts/main.rs` still prepare the fixtures, start one file each and hold the `verifies` markers, so nextest keeps reporting them.

- [ ] Start Vitest instead of `node --test` in `crates/mara/tests/hosts/node.rs`. A file that runs no test must fail
- [ ] Convert the files. Every test that runs today still runs, with its assertions unchanged
- [ ] Keep the check that no process is left after a file, including Vitest's own workers
- [ ] Load the Node library from its installed package in a separate process where the tests do so today, and keep the limits of the timing tests
- [ ] Add the files to the type check
