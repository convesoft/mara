---
title: Decide whether the selection check issue closes without a shorter check
status: done
type: task
tags:
  - maintainer
discovered_from: mara-9txztx
created_at: 2026-12-25T11:40:10Z
closed_at: 2026-12-25T12:01:03Z
---

Question for the maintainer: `mara-9txztx` asked to make `scripts/check-coverage-selection.sh` take clearly less than 206 s on x64. The measurement found no large avoidable part. May it close with the measurement and the timing notes alone, or should the check be shortened by other means?

Mara items: ADR-CI-CHECKS, ADR-NX-RUST-TASKS. Closing without the improvement changes the scope of `mara-9txztx`, which needs the maintainer's approval. An independent review of pull request #302 asked for this issue.

## Evidence

The numbers are in `mara-9txztx` under "Measurements". In short, on x64 in runs 51775300298 and 51777064252:

- The whole check took 113 s and 126 s. The 206 s of run 51761449781 came from a runner that needed 677 s for the collection's tests, against 340 s and 376 s here.
- The 49 selected tests take 60 to 68 s, a little over half. The check asserts which tests run.
- The rest: 16 to 20 s for cargo-affected's report, which builds the test binaries, about 20 s for the release build of the WebAssembly module, about 7 s for the two runs of `mara-in-process`.
- Reusing the WebAssembly builds in the clone was tried and did not shorten that build.

## Recommendation

Close `mara-9txztx` as done on the measurement. What remains could save about 20 s of a step that follows a collection of 10 to 15 minutes, and only by finding why the release build repeats in the clone.

## Options

- Close as recommended.
- Keep it open for the release build: find why a copy of `target/wasm32-unknown-unknown` does not make the build in the clone shorter, for at most about 20 s on x64.
- Change what the check runs, for example assert the selection without executing the host tests. That weakens the check and needs its own decision.

## Tasks

- [x] The maintainer chooses an option.
- [x] Apply it to `mara-9txztx`: close it, or rewrite its goal and tasks.

## Summary of Changes

The maintainer chose the recommended option on 2026-12-25: `mara-9txztx` closes on the measurement alone. It is closed in the same change, with this decision recorded in it.

Not taken: keeping it open for the release build of the WebAssembly module, about 20 s on x64 at most, and changing what the check runs, which would weaken it.

Proof: `pnpm exec zban check`, which reported "No problems found."
