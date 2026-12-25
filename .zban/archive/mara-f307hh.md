---
title: Keep only the program fixtures that a test reads
status: done
type: task
tags:
  - slop-audit
created_at: 2026-12-25T15:40:56Z
closed_at: 2026-12-25T16:07:48Z
---

Goal: `crates/mara-engine/tests/programs/` holds only what a test reads, and the two `programs` suites keep proving what they prove today.

Context: the audit of commit `11355cbd` found 187 removals in the review probes (`review4/`, `review5/`). Some cases repeat the verdict and message of another case. Others hold recorded Soufflé output that neither loader reads (`crates/mara-engine/tests/programs.rs` and `crates/mara/tests/programs/fixtures.rs`). The maintainer agreed that unread recordings go. Git keeps them, and the commit message names the last commit on `main` that holds them. No Mara item changes. The probes carry no `@mara` marker.

- [x] Remove the duplicate cases and the unread fields that the audit names
- [x] Compare the counts of probes, admitted programs and compared relations before and after, and name a kept case for each deleted one
- [x] Show that the suite still fails when a refused case is admitted

Out of scope: the 10 findings that ask for stronger assertions, and the unread lines of refused cases beyond the findings.

## Summary of Changes

- Removed 59 duplicate probe cases, 5 `.dl` files that repeat their neighbour `program.dl`, and the recorded fields that the audit names. `git diff --shortstat` counts 27 lines added and 4,315 removed in `crates/`.
- Removed `trial-errors/mara.dl`, a byte-identical copy of `trial/mara.dl`, which the loader falls back to.
- `crates/mara-engine/tests/programs.rs` checks the recorded stderr only when the verdict matches. A refused probe without `native` that the parser admits now fails with the verdict in place of an unwrap panic.
- Counts, printed by temporary instrumentation in both tests at `dd96849d` and after the removal: probes 281 and 222, admitted 126 and 125, compared relations 134 and 126, faulting 15 and 15. The one admitted case and its 8 relations are `review4/template-pass`, whose program, boundary, inputs and recorded results equal those of `review4/template-explain`.
- Every deleted case has a kept case with the same verdict and message. No kept case changed either.
- Failing control: with `review5/literal_3` changed to an admitted program, the suite failed with `expected program.dl:3:3, got admitted`. Reverted.
- `pnpm run checks:fast` exits 0 with 779 `mara` and 225 `mara-engine` tests, the same tests as before. `mara-engine:build:wasm32` and `mara-wasm:lint:wasm32` exit 0. `verification-changes` and `test-changes` report only `complete`.
- Ruled out: moving the recordings to an archive file, because Git keeps them and no test reads them.
- The unread lines beyond the findings are in mara-tnbnys. The reported gaps in `crates/mara/tests/programs/fixtures.rs` and the stronger assertions stay for a later unit.
