---
title: Derive the suites that use a test support file from their includes
status: done
type: task
tags:
  - slop-audit
created_at: 2026-12-25T18:17:06Z
closed_at: 2026-12-25T18:23:15Z
---

CI selects the suites of `mara` for a changed file under `crates/mara/tests/support/` from a table in `.github/scripts/integration-scope.sh`. Every new support file would edit that sensitive script. Nine units of the cleanup add or edit support files and wait for this change (unit `X00`).

Implements ADR-TEST-SUPPORT-MODULES. Related: ADR-CI-CHECKS and ADR-NX-RUST-TASKS.

- [x] Record ADR-TEST-SUPPORT-MODULES as Draft before the code, and accept it when its test lands
- [x] Derive the suites from the includes in the checkout, and keep the fallback for a file that no suite includes and for a deleted or renamed one
- [x] Compare the old and new scripts for every support file on the current main
- [x] Update `AGENTS.md` and `docs/distribution.mara.md`

## Summary of Changes

`integration-scope.sh` finds the suites that name a changed support file in a string literal. It falls back to the affected and the optimized tests when no suite does, when another support file does, and when the change deletes or renames the file. ADR-TEST-SUPPORT-MODULES is accepted, with `ci-scope.test.ts` as its check. The npm tests now declare `crates/mara/tests/` as an input, because one of them reads it.

Proof:

- `pnpm run checks:fast` passes. The npm tests rise from 236 to 246 and the Rust tests stay the same.
- The old and the new script gave equal outputs for each of the 245 files below `crates/mara/tests/` at `origin/main` when changed alone. That covers all eight support files.
- With the old script, five of the new tests fail. With an include pattern that misses `../support/`, five fail. The review found that a match by file name alone counts `.mara/rules/facts.dl` as an include. The second review found that a support file can include another one as `./facts.dl`. The third review found that the script missed paths in single quotes, which the browser tests can use, and that the checkout test refused a fallback that the decision allows. The fourth review found that a file name with a leading hyphen ended the script, and that the checkout test took a name in a doc comment of a support file for an include. The tests now cover the script's faults and failed before each fix.

Ruled out:

- A copy of today's table in the test. Later units would edit it by hand for each support file. The test resolves the paths in this checkout instead.
- Matching only `support/<name>`. A support file that another support file includes by its name alone would then select too few suites if a suite also included it.
- Matching the file name alone in every suite. The suites hold paths of the projects that they write, such as `.mara/rules/facts.dl`.
